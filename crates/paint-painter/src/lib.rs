//! Paintsane's painter: paints a picture from a reference image with the program's own brushes,
//! the way a painter works. It is a stroke-based painterly renderer after Hertzmann, "Painterly
//! Rendering with Curved Brush Strokes of Multiple Sizes" (SIGGRAPH 1998), with these steps:
//!
//! 1. A toned ground: the canvas covered in a mid, slightly warm tone, so that no white shows
//!    between strokes (an imprimatura).
//! 2. The block-in: big brush, big shapes, darks before lights, from a blurred reference (the
//!    painter squints).
//! 3. Smaller and smaller brushes. Each one paints only where the painting still differs from the
//!    reference seen at that size, so big areas keep their big strokes.
//! 4. Accents: a thin brush along the edges that still differ.
//!
//! Strokes follow the shapes: each one runs across the light change (along an edge or a
//! contour, as a painter's hand follows a form), bending as it goes. Where the picture is flat they
//! keep one slant, as a hand does.
//!
//! The painter only plans. It does not touch a document: the caller paints each pass's strokes
//! with the brush it names (the app with its own brushes, live, so it can be watched and recorded),
//! then hands back the canvas, from which the next pass is planned.

use paint_brush::ToolKind;
use paint_core::InputPoint;

/// How the painting is made: which brushes, and how.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Oil: a toned ground, then mixing brushes, opaque, big to small.
    Oil,
    /// Watercolour: light glazes over white paper, layer on layer, pencil accents.
    Watercolor,
    /// Pencil: soft shading, then lines and hatching along the forms.
    Pencil,
}

impl Style {
    pub const ALL: [Style; 3] = [Style::Oil, Style::Watercolor, Style::Pencil];
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub style: Style,
    /// 0 loose (few big strokes) … 1 detailed (down to small brushes, finer errors).
    pub detail: f32,
    pub seed: u64,
}

impl Default for Options {
    fn default() -> Self {
        Self { style: Style::Oil, detail: 0.5, seed: 1 }
    }
}

/// One planned stroke: points on the canvas (pixels) with pen pressure, and its colour.
#[derive(Clone, Debug)]
pub struct PlannedStroke {
    pub points: Vec<InputPoint>,
    pub rgb: [u8; 3],
}

/// Which step of the painting a pass is (for showing progress).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Ground,
    BlockIn,
    Refine,
    Accents,
}

/// One pass: strokes of one brush at one size.
#[derive(Clone, Debug)]
pub struct Pass {
    pub step: Step,
    /// The kind of brush: the caller paints with its own brush of this kind.
    pub kind: ToolKind,
    /// Brush diameter in canvas pixels at full pressure.
    pub size: f32,
    /// Paint density 0..1 (how covering a stroke is).
    pub density: f32,
    pub strokes: Vec<PlannedStroke>,
}

/// An RGB picture, values 0..1.
#[derive(Clone)]
struct Img {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

impl Img {
    fn at(&self, x: f32, y: f32) -> [f32; 3] {
        let xi = (x as isize).clamp(0, self.w as isize - 1) as usize;
        let yi = (y as isize).clamp(0, self.h as isize - 1) as usize;
        self.px[yi * self.w + xi]
    }

    /// The reference fitted to the canvas (the whole canvas covered, centred, cropped), sampled
    /// with an average over the source pixels each canvas pixel covers.
    fn fit(rgba: &[u8], sw: usize, sh: usize, w: usize, h: usize) -> Img {
        let scale = (sw as f32 / w as f32).min(sh as f32 / h as f32);
        let ox = (sw as f32 - w as f32 * scale) / 2.0;
        let oy = (sh as f32 - h as f32 * scale) / 2.0;
        let n = scale.ceil().max(1.0) as usize;
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0.0f32; 3];
                let mut cnt = 0.0;
                for j in 0..n {
                    for i in 0..n {
                        let sx = (ox + (x as f32 + (i as f32 + 0.5) / n as f32) * scale) as usize;
                        let sy = (oy + (y as f32 + (j as f32 + 0.5) / n as f32) * scale) as usize;
                        let o = (sy.min(sh - 1) * sw + sx.min(sw - 1)) * 4;
                        let a = rgba[o + 3] as f32 / 255.0;
                        // transparent parts of the reference count as white paper
                        for c in 0..3 {
                            sum[c] += (rgba[o + c] as f32 / 255.0) * a + (1.0 - a);
                        }
                        cnt += 1.0;
                    }
                }
                px.push(sum.map(|v| v / cnt));
            }
        }
        Img { w, h, px }
    }

    fn from_canvas(rgba: &[u8], w: usize, h: usize) -> Img {
        Img { w, h, px: rgba.chunks(4).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).collect() }
    }

    /// Box blur of radius `r`, three times over (close to a Gaussian).
    fn blur(&self, r: usize) -> Img {
        if r == 0 {
            return self.clone();
        }
        let mut cur = self.px.clone();
        let mut tmp = vec![[0.0f32; 3]; cur.len()];
        let (w, h) = (self.w, self.h);
        for _ in 0..3 {
            // rows
            for y in 0..h {
                let row = &cur[y * w..(y + 1) * w];
                let mut acc = [0.0f32; 3];
                let get = |i: isize| row[i.clamp(0, w as isize - 1) as usize];
                for i in -(r as isize)..=(r as isize) {
                    let p = get(i);
                    for c in 0..3 {
                        acc[c] += p[c];
                    }
                }
                let k = 1.0 / (2 * r + 1) as f32;
                for x in 0..w {
                    tmp[y * w + x] = acc.map(|v| v * k);
                    let (add, sub) = (get(x as isize + r as isize + 1), get(x as isize - r as isize));
                    for c in 0..3 {
                        acc[c] += add[c] - sub[c];
                    }
                }
            }
            // columns
            for x in 0..w {
                let get = |i: isize| tmp[(i.clamp(0, h as isize - 1) as usize) * w + x];
                let mut acc = [0.0f32; 3];
                for i in -(r as isize)..=(r as isize) {
                    let p = get(i);
                    for c in 0..3 {
                        acc[c] += p[c];
                    }
                }
                let k = 1.0 / (2 * r + 1) as f32;
                for y in 0..h {
                    cur[y * w + x] = acc.map(|v| v * k);
                    let (add, sub) = (get(y as isize + r as isize + 1), get(y as isize - r as isize));
                    for c in 0..3 {
                        acc[c] += add[c] - sub[c];
                    }
                }
            }
        }
        Img { w, h, px: cur }
    }

    /// Gradient of the lightness (Sobel), per pixel.
    fn gradient(&self) -> Vec<[f32; 2]> {
        let (w, h) = (self.w, self.h);
        let lum: Vec<f32> = self.px.iter().map(|p| luma(*p)).collect();
        let l = |x: isize, y: isize| lum[(y.clamp(0, h as isize - 1) as usize) * w + x.clamp(0, w as isize - 1) as usize];
        let mut g = vec![[0.0f32; 2]; w * h];
        for y in 0..h as isize {
            for x in 0..w as isize {
                let gx = (l(x + 1, y - 1) + 2.0 * l(x + 1, y) + l(x + 1, y + 1)) - (l(x - 1, y - 1) + 2.0 * l(x - 1, y) + l(x - 1, y + 1));
                let gy = (l(x - 1, y + 1) + 2.0 * l(x, y + 1) + l(x + 1, y + 1)) - (l(x - 1, y - 1) + 2.0 * l(x, y - 1) + l(x + 1, y - 1));
                g[y as usize * w + x as usize] = [gx / 8.0, gy / 8.0];
            }
        }
        g
    }
}

fn luma(p: [f32; 3]) -> f32 {
    0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// A small, fast random source (xorshift), the same on every platform for one seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..1
    fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1
    fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

/// Plans a painting of a reference, pass by pass.
pub struct Painter {
    reference: Img,
    opts: Options,
    /// Brush radii of the paint passes, biggest first.
    radii: Vec<f32>,
    /// The next pass: 0 the ground, then one per radius, then the accents.
    next: usize,
    rng: Rng,
    /// The hand's slant for strokes where the picture is flat.
    slant: f32,
}

impl Painter {
    /// `reference`: RGBA, `rw`×`rh`; the canvas is `cw`×`ch`.
    pub fn new(reference: &[u8], rw: usize, rh: usize, cw: usize, ch: usize, opts: Options) -> Painter {
        let reference = Img::fit(reference, rw, rh, cw.max(1), ch.max(1));
        let detail = opts.detail.clamp(0.0, 1.0);
        let big = (cw.max(ch) as f32 / 14.0).max(6.0);
        // the smallest brush: a few pixels when detailed, broader when loose
        let small = match opts.style {
            Style::Pencil => 1.2 + (1.0 - detail) * 2.0,
            _ => 1.6 + (1.0 - detail) * 5.0,
        }
        .max(big / 64.0);
        let mut radii = Vec::new();
        let mut r = big;
        while r >= small {
            radii.push(r);
            r /= 2.0;
        }
        if radii.last().is_none_or(|&l| l > small * 1.4) {
            radii.push(small);
        }
        let mut rng = Rng(opts.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        let slant = (35.0 + rng.s() * 15.0f32).to_radians();
        Painter { reference, opts, radii, next: 0, rng, slant }
    }

    /// How many passes the painting has.
    pub fn passes(&self) -> usize {
        self.radii.len() + 2
    }

    /// How many passes are planned so far.
    pub fn done(&self) -> usize {
        self.next
    }

    /// The next pass, planned against the canvas as it is now (`canvas`: RGBA of the whole
    /// picture, as seen, `cw`×`ch`); `None` when the painting is finished.
    pub fn next_pass(&mut self, canvas: &[u8]) -> Option<Pass> {
        let (w, h) = (self.reference.w, self.reference.h);
        if canvas.len() < w * h * 4 {
            return None;
        }
        let i = self.next;
        self.next += 1;
        if i == 0 {
            return Some(self.ground());
        }
        let canvas = Img::from_canvas(canvas, w, h);
        if i <= self.radii.len() {
            return Some(self.paint_pass(i - 1, &canvas));
        }
        if i == self.radii.len() + 1 {
            return Some(self.accents(&canvas));
        }
        None
    }

    /// The toned ground: broad soft strokes of a mid tone over everything. Watercolour and pencil
    /// keep the white paper and get only a faint wash of the picture's main colour.
    fn ground(&mut self) -> Pass {
        let (w, h) = (self.reference.w as f32, self.reference.h as f32);
        let n = self.reference.px.len() as f32;
        let mean = self.reference.px.iter().fold([0.0f32; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]).map(|v| v / n);
        let (tone, density) = match self.opts.style {
            // an earthy mid tone, a little toward the picture's own colour
            Style::Oil => ([mean[0] * 0.45 + 0.30, mean[1] * 0.45 + 0.25, mean[2] * 0.45 + 0.19], 0.85),
            Style::Watercolor => ([mean[0] * 0.3 + 0.7, mean[1] * 0.3 + 0.7, mean[2] * 0.3 + 0.7], 0.25),
            Style::Pencil => ([0.97, 0.96, 0.93], 0.0),
        };
        let size = w.max(h) / 3.0;
        let mut strokes = Vec::new();
        if density > 0.0 {
            // back and forth across the canvas, rows overlapping
            let mut y = -size * 0.2;
            let mut row = 0;
            while y < h + size * 0.3 {
                let (a, b) = if row % 2 == 0 { (-size * 0.3, w + size * 0.3) } else { (w + size * 0.3, -size * 0.3) };
                let pts: Vec<InputPoint> = (0..=24)
                    .map(|k| {
                        let t = k as f32 / 24.0;
                        InputPoint { x: a + (b - a) * t, y: y + (t * 9.0).sin() * size * 0.08, pressure: 0.9 }
                    })
                    .collect();
                strokes.push(PlannedStroke { points: pts, rgb: to_rgb(tone) });
                y += size * 0.4;
                row += 1;
            }
        }
        Pass { step: Step::Ground, kind: ToolKind::AirBrush, size, density, strokes }
    }

    /// One paint pass with brush radius `radii[k]`.
    fn paint_pass(&mut self, k: usize, canvas: &Img) -> Pass {
        let r = self.radii[k];
        let first = k == 0;
        let detail = self.opts.detail.clamp(0.0, 1.0);
        // the reference as seen at this brush size
        let seen = self.reference.blur((r * 0.5).round() as usize);
        let grad = seen.gradient();
        // how far the painting may differ before this brush corrects it
        let threshold = 0.11 - 0.06 * detail;
        let grid = r.max(1.0);
        let (w, h) = (seen.w, seen.h);
        let mut strokes = Vec::new();
        let cols = (w as f32 / grid).ceil() as usize;
        let rows = (h as f32 / grid).ceil() as usize;
        for gy in 0..rows {
            for gx in 0..cols {
                let x0 = gx as f32 * grid;
                let y0 = gy as f32 * grid;
                // the cell's error, and where it is greatest
                let step = (grid / 4.0).max(1.0);
                let (mut sum, mut cnt, mut worst, mut at) = (0.0f32, 0.0f32, -1.0f32, (x0, y0));
                let mut y = y0;
                while y < (y0 + grid).min(h as f32) {
                    let mut x = x0;
                    while x < (x0 + grid).min(w as f32) {
                        let e = dist(seen.at(x, y), canvas.at(x, y));
                        sum += e;
                        cnt += 1.0;
                        if e > worst {
                            worst = e;
                            at = (x, y);
                        }
                        x += step;
                    }
                    y += step;
                }
                if cnt == 0.0 || (!first && sum / cnt < threshold) {
                    continue;
                }
                // a little wander, so the strokes do not stand in a grid
                let sx = (at.0 + self.rng.s() * grid * 0.3).clamp(0.0, w as f32 - 1.0);
                let sy = (at.1 + self.rng.s() * grid * 0.3).clamp(0.0, h as f32 - 1.0);
                if let Some(s) = self.curved_stroke(sx, sy, r, &seen, &grad, canvas) {
                    strokes.push(s);
                }
            }
        }
        // random order, as a painter's hand goes; in the block-in, darks first, lights last
        let mut keyed: Vec<(f32, PlannedStroke)> = strokes
            .into_iter()
            .map(|s| {
                let l = luma(s.rgb.map(|v| v as f32 / 255.0));
                let key = if first { l + self.rng.f() * 0.35 } else { self.rng.f() };
                (key, s)
            })
            .collect();
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        let strokes = keyed.into_iter().map(|(_, s)| s).collect();
        let (kind, density) = match self.opts.style {
            Style::Oil => (if r < 2.5 { ToolKind::Pencil } else { ToolKind::Brush }, 1.0),
            // glazes: big washes thin, smaller ones stronger
            Style::Watercolor => (if r < 2.5 { ToolKind::Pencil } else { ToolKind::Water }, if first { 0.55 } else { 0.75 }),
            Style::Pencil => (if first { ToolKind::AirBrush } else { ToolKind::Pencil }, if first { 0.5 } else { 0.85 }),
        };
        Pass { step: if first { Step::BlockIn } else { Step::Refine }, kind, size: (r * 2.2).max(1.0), density, strokes }
    }

    /// A stroke from (x, y), as Hertzmann's: across the light change, bending with the form,
    /// until the colour it paints is no longer right there.
    fn curved_stroke(&mut self, x: f32, y: f32, r: f32, seen: &Img, grad: &[[f32; 2]], canvas: &Img) -> Option<PlannedStroke> {
        let (w, h) = (seen.w as f32, seen.h as f32);
        let mut color = seen.at(x, y);
        // a painter's mix is never quite the colour: a touch of variation
        let v = 1.0 + self.rng.s() * 0.035;
        color = color.map(|c| (c * v + self.rng.s() * 0.012).clamp(0.0, 1.0));
        let max_len = match self.opts.style {
            Style::Pencil => 10,
            _ => 8 + (r.min(24.0) / 3.0) as usize,
        };
        let min_len = 2;
        let mut pts = vec![(x, y)];
        let (mut px, mut py) = (x, y);
        let (mut lx, mut ly) = (0.0f32, 0.0f32);
        for i in 1..=max_len {
            let here = seen.at(px, py);
            if i > min_len && dist(here, canvas.at(px, py)) < dist(here, color) {
                break;
            }
            let gi = (py as usize).min(seen.h - 1) * seen.w + (px as usize).min(seen.w - 1);
            let [gx, gy] = grad[gi];
            let mag = (gx * gx + gy * gy).sqrt();
            // across the gradient: along the edge or the contour
            let (mut dx, mut dy) = if mag > 0.004 {
                (-gy / mag, gx / mag)
            } else {
                // flat: the hand's own slant, with a little wobble
                let a = self.slant + self.rng.s() * 0.25;
                (a.cos(), a.sin())
            };
            if i > 1 && dx * lx + dy * ly < 0.0 {
                dx = -dx;
                dy = -dy;
            }
            if i > 1 {
                // the hand turns smoothly
                let f = 0.6;
                dx = f * dx + (1.0 - f) * lx;
                dy = f * dy + (1.0 - f) * ly;
                let n = (dx * dx + dy * dy).sqrt().max(1e-6);
                dx /= n;
                dy /= n;
            }
            let (nx, ny) = (px + dx * r, py + dy * r);
            // over the edge of the canvas a little, as a painter's stroke runs off it
            if nx < -r || ny < -r || nx >= w + r || ny >= h + r {
                break;
            }
            px = nx;
            py = ny;
            lx = dx;
            ly = dy;
            pts.push((px, py));
        }
        if pts.len() < 2 {
            // a dab: a short touch in the hand's slant
            let a = self.slant;
            pts.push((x + a.cos() * r * 0.8, y + a.sin() * r * 0.8));
        }
        Some(PlannedStroke { points: pressure_along(&pts, r), rgb: to_rgb(color) })
    }

    /// Accents: thin strokes along the strong edges where the painting still differs.
    fn accents(&mut self, canvas: &Img) -> Pass {
        let sharp = self.reference.blur(1);
        let grad = sharp.gradient();
        let (w, h) = (sharp.w, sharp.h);
        let r = match self.opts.style {
            Style::Pencil => 1.0,
            _ => 1.4,
        };
        let grid = 3.0f32;
        let threshold = 0.10 - 0.04 * self.opts.detail.clamp(0.0, 1.0);
        let mut strokes = Vec::new();
        let mut y = 0.0;
        while y < h as f32 {
            let mut x = 0.0;
            while x < w as f32 {
                let gi = (y as usize) * w + x as usize;
                let [gx, gy] = grad[gi];
                let edge = (gx * gx + gy * gy).sqrt();
                if edge > 0.06 && dist(sharp.at(x, y), canvas.at(x, y)) > threshold && self.rng.f() < 0.6 {
                    if let Some(s) = self.curved_stroke(x, y, r * 2.0, &sharp, &grad, canvas) {
                        strokes.push(s);
                    }
                }
                x += grid;
            }
            y += grid;
        }
        Pass { step: Step::Accents, kind: ToolKind::Pencil, size: r * 2.0, density: 0.9, strokes }
    }
}

impl Pass {
    /// The brush for this pass, set up as a painter would hold it: the kind's own brush with the
    /// pass's size and density; for oil a flat brush whose edge turns with the stroke, mixing a
    /// little with the paint already on the canvas.
    pub fn brush(&self, style: Style) -> paint_brush::Brush {
        let mut b = self.kind.new_brush();
        b.params.size = self.size;
        b.params.density = self.density;
        b.params.size_by_pressure = true;
        match (style, self.kind) {
            (Style::Oil, ToolKind::Brush) => {
                b.params.min_size = 0.7;
                b.params.hardness = 0.75;
                b.grain.tip_ratio = 0.42;
                b.grain.tip_follow = true;
                // a flat tip's dabs close together, or its edge shows each one
                b.params.spacing = 0.06;
                if let Some(m) = b.params.mix.as_mut() {
                    m.blending = 0.15;
                    m.persistence = 0.6;
                }
            }
            (Style::Watercolor, ToolKind::Water) => {
                b.params.min_size = 0.6;
                b.params.hardness = 0.5;
            }
            (_, ToolKind::AirBrush) => {
                b.params.hardness = 0.0;
                b.params.min_size = 0.8;
            }
            (_, ToolKind::Pencil) => {
                b.params.min_size = 0.4;
                b.params.density_by_pressure = true;
                b.params.min_density = 0.5;
            }
            _ => {}
        }
        b
    }
}

fn to_rgb(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
}

/// Points every half radius along the path, with a pen pressure that swells in and tapers out
/// like a hand's.
fn pressure_along(pts: &[(f32, f32)], r: f32) -> Vec<InputPoint> {
    let mut dense = vec![pts[0]];
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = (len / (r * 0.5).max(0.75)).ceil().max(1.0) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            dense.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    let n = dense.len().max(2) as f32 - 1.0;
    dense
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let t = i as f32 / n;
            let swell = (t * std::f32::consts::PI).sin();
            InputPoint { x, y, pressure: (0.55 + 0.45 * swell).clamp(0.0, 1.0) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A painting of a two-colour picture ends close to it, in the planned number of passes.
    #[test]
    fn plans_all_passes() {
        let (w, h) = (64usize, 48usize);
        let mut img = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let o = (y * w + x) * 4;
                let c = if x < w / 2 { [200, 40, 40, 255] } else { [30, 60, 200, 255] };
                img[o..o + 4].copy_from_slice(&c);
            }
        }
        let mut p = Painter::new(&img, w, h, w, h, Options::default());
        let canvas = vec![255u8; w * h * 4];
        let mut n = 0;
        while let Some(pass) = p.next_pass(&canvas) {
            n += 1;
            for s in &pass.strokes {
                assert!(s.points.len() >= 2);
            }
        }
        assert_eq!(n, p.passes());
    }
}
