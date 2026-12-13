//! Timelapse in the browser (iPad): the process recording (`recording.rs`) needs a writer thread
//! the browser does not have, so here, as Procreate does, a small copy of the picture
//! (at most 480 px a side) is kept up to date and one packed frame is stored after every step.
//! Only the tiles a step changed are redrawn, so drawing does not slow down. Memory stays
//! bounded: past `MAX_FRAMES` every other frame is dropped and later steps are taken more
//! sparsely. The GIF is made a few frames per screen refresh, so the app never freezes.

#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

use paint_core::document::{Change, Document};
use paint_core::tile::{Key, TILE};

const MAX_SIDE: usize = 480;
const MAX_FRAMES: usize = 400;

pub struct Timelapse {
    /// Canvas size the copy was made for.
    canvas: (u32, u32),
    w: usize,
    h: usize,
    /// The small picture, RGB on white.
    img: Vec<u8>,
    /// Packed (deflate) frames of `img`.
    frames: Vec<Vec<u8>>,
    /// Keep every `step`-th step; `steps` counts them.
    step: usize,
    steps: usize,
}

impl Timelapse {
    fn new(doc: &Document) -> Self {
        let (cw, ch) = (doc.width as usize, doc.height as usize);
        let k = (cw.max(ch) as f32 / MAX_SIDE as f32).max(1.0);
        let (w, h) = (((cw as f32 / k).round() as usize).max(1), ((ch as f32 / k).round() as usize).max(1));
        let mut t = Self { canvas: (doc.width, doc.height), w, h, img: vec![255; w * h * 3], frames: Vec::new(), step: 1, steps: 0 };
        t.redraw_all(doc);
        t
    }

    /// Bytes the stored frames take.
    pub fn bytes(&self) -> usize {
        self.frames.iter().map(Vec::len).sum::<usize>() + self.img.len()
    }

    pub fn frames(&self) -> usize {
        self.frames.len()
    }

    fn redraw_all(&mut self, doc: &Document) {
        let (tw, th) = ((doc.width as i32 + TILE - 1) / TILE, (doc.height as i32 + TILE - 1) / TILE);
        for ty in 0..th {
            for tx in 0..tw {
                self.redraw_tile(doc, (tx, ty));
            }
        }
    }

    /// Redraw the part of the small picture that canvas tile `key` covers (2×2 samples a pixel).
    fn redraw_tile(&mut self, doc: &Document, (tx, ty): Key) {
        let (cw, ch) = (self.canvas.0 as f32, self.canvas.1 as f32);
        let (sx, sy) = (cw / self.w as f32, ch / self.h as f32);
        let (x0, y0) = ((tx * TILE) as f32, (ty * TILE) as f32);
        let (u0, v0) = ((x0 / sx).floor() as usize, (y0 / sy).floor() as usize);
        let (u1, v1) = ((((x0 + TILE as f32) / sx).ceil() as usize).min(self.w), (((y0 + TILE as f32) / sy).ceil() as usize).min(self.h));
        if u0 >= u1 || v0 >= v1 {
            return;
        }
        let rgba = doc.render_tile((tx, ty));
        for v in v0..v1 {
            for u in u0..u1 {
                let (mut acc, mut n) = ([0u32; 3], 0u32);
                for (fx, fy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let (x, y) = (((u as f32 + fx) * sx) as i32 - tx * TILE, ((v as f32 + fy) * sy) as i32 - ty * TILE);
                    if !(0..TILE).contains(&x) || !(0..TILE).contains(&y) {
                        continue;
                    }
                    let i = ((y * TILE + x) * 4) as usize;
                    let a = rgba[i + 3] as u32;
                    for c in 0..3 {
                        // on white, as the picture is seen
                        acc[c] += (rgba[i + c] as u32 * a + 255 * (255 - a)) / 255;
                    }
                    n += 1;
                }
                if n > 0 {
                    let o = (v * self.w + u) * 3;
                    for c in 0..3 {
                        self.img[o + c] = (acc[c] / n) as u8;
                    }
                }
            }
        }
    }
}

/// Keep the timelapse of `doc` up to date; call once a screen refresh when no stroke is going.
/// `None` or a canvas of another size starts a new one.
pub fn capture(t: &mut Option<Timelapse>, doc: &mut Document) {
    let Some(changes) = doc.journal.as_mut().map(std::mem::take) else {
        // a new or reopened picture: start over
        doc.journal = Some(Vec::new());
        *t = Some(Timelapse::new(doc));
        return;
    };
    if changes.is_empty() {
        return;
    }
    let tl = t.get_or_insert_with(|| Timelapse::new(doc));
    if tl.canvas != (doc.width, doc.height) || changes.iter().any(|c| matches!(c, Change::Canvas | Change::Layer(_))) {
        if tl.canvas != (doc.width, doc.height) {
            *tl = Timelapse::new(doc);
        } else {
            tl.redraw_all(doc);
        }
    } else {
        let mut keys: Vec<Key> = changes.iter().flat_map(|c| if let Change::Tiles { keys, .. } = c { keys.clone() } else { Vec::new() }).collect();
        keys.sort_unstable();
        keys.dedup();
        for k in keys {
            tl.redraw_tile(doc, k);
        }
    }
    tl.steps += 1;
    if tl.steps % tl.step != 0 {
        return;
    }
    tl.frames.push(miniz_oxide::deflate::compress_to_vec(&tl.img, 1));
    if tl.frames.len() > MAX_FRAMES {
        // keep every other frame, and from now on every other step
        let mut i = 0;
        tl.frames.retain(|_| {
            i += 1;
            i % 2 == 1
        });
        tl.step *= 2;
    }
}

/// A GIF being made: a few frames each call of `work`.
pub struct GifJob {
    enc: gif::Encoder<Vec<u8>>,
    frames: Vec<Vec<u8>>,
    pick: Vec<usize>,
    pos: usize,
    w: usize,
    h: usize,
    delay: u16,
    hold: u16,
}

/// Start a GIF of about `seconds` at 12 frames a second, the finished picture held 2 s.
pub fn start_gif(t: &Timelapse, seconds: f32) -> Option<GifJob> {
    if t.frames.is_empty() {
        return None;
    }
    let fps = 12.0;
    let want = ((seconds * fps) as usize).max(2);
    let n = t.frames.len();
    let pick: Vec<usize> = if n <= want { (0..n).collect() } else { (0..want).map(|i| i * (n - 1) / (want - 1)).collect() };
    let mut enc = gif::Encoder::new(Vec::new(), t.w as u16, t.h as u16, &[]).ok()?;
    enc.set_repeat(gif::Repeat::Infinite).ok()?;
    let mut frames = t.frames.clone();
    // the picture as it is now ends the GIF
    frames.push(miniz_oxide::deflate::compress_to_vec(&t.img, 1));
    let mut pick = pick;
    pick.push(frames.len() - 1);
    Some(GifJob { enc, frames, pick, pos: 0, w: t.w, h: t.h, delay: (100.0 / fps) as u16, hold: 200 })
}

impl GifJob {
    /// Encode a few frames; `Some(bytes)` when done.
    pub fn work(&mut self) -> Option<Result<Vec<u8>, String>> {
        for _ in 0..3 {
            let Some(&i) = self.pick.get(self.pos) else {
                let enc = std::mem::replace(&mut self.enc, gif::Encoder::new(Vec::new(), 1, 1, &[]).ok()?);
                return Some(enc.into_inner().map_err(|e| e.to_string()));
            };
            let last = self.pos + 1 == self.pick.len();
            self.pos += 1;
            let Ok(rgb) = miniz_oxide::inflate::decompress_to_vec(&self.frames[i]) else { continue };
            let mut f = gif::Frame::from_rgb_speed(self.w as u16, self.h as u16, &rgb, 20);
            f.delay = if last { self.hold } else { self.delay };
            if let Err(e) = self.enc.write_frame(&f) {
                return Some(Err(e.to_string()));
            }
        }
        None
    }

    pub fn progress(&self) -> f32 {
        self.pos as f32 / self.pick.len().max(1) as f32
    }
}
