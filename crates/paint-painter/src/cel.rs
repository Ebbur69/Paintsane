//! Anime as it is made: the drawing's lines taken off, every area filled with one flat colour
//! right up to its edge, the shadows and shines laid on as hard shapes of their own, a little
//! soft airbrush where the picture has soft shading (cheeks, skies, glow), and the lines, in
//! their own dark colours, drawn over it all.

mod manga;

pub(crate) use manga::INK;

use crate::{dist, kmeans, luma, nearest, to_rgb, Img, InputPoint, Options, PlannedStroke};

/// The picture taken apart into cels.
pub(crate) struct Cels {
    w: usize,
    h: usize,
    reference: Img,
    /// The picture without its drawn lines, small texture smoothed away and edges kept.
    pub clean: Img,
    /// The drawn lines.
    line: Vec<bool>,
    /// Each pixel's area; areas that only shade softly into each other are one.
    area: Vec<u32>,
    /// Each area's flat colour; `None`: a soft gradient (a sky), painted in the picture's colours.
    flat: Vec<Option<[f32; 3]>>,
    size: Vec<usize>,
    /// The shadows and shines: 0 where there is none, else 1 + the shape's place in `shade`.
    shape: Vec<u32>,
    shade: Vec<[f32; 3]>,
    shade_size: Vec<usize>,
    /// How far each pixel is from its area's edge.
    pub room: Vec<f32>,
    /// Brush radii, biggest first.
    pub radii: Vec<f32>,
    /// A thousandth of the picture's longer side.
    s: f32,
    /// Manga: how much of the paper the screentone covers at each pixel (anime: empty).
    cover: Vec<f32>,
}

/// The size a picture is taken apart at, and how many times bigger the canvas is: the strokes are
/// curves and grow with it, so a big canvas needs no longer wait, and its edges stay sharp.
pub(crate) fn small(w: usize, h: usize) -> (usize, usize, f32) {
    let f = (w.max(h) as f32 / 1400.0).max(1.0);
    (((w as f32 / f).round() as usize).max(1), ((h as f32 / f).round() as usize).max(1), f)
}

/// The brush radii cels are filled with, for a picture this big.
pub(crate) fn radii(w: usize, h: usize, brush_scale: f32) -> Vec<f32> {
    let side = w.max(h) as f32;
    let small = (side / 1300.0).max(1.0);
    let mut r = (side / 18.0 * brush_scale.clamp(0.2, 4.0)).max(small);
    let mut v = Vec::new();
    while r > small * 1.5 {
        v.push(r);
        r /= 2.4;
    }
    v.push(small);
    v
}

impl Cels {
    pub fn new(reference: Img, opts: &Options) -> Cels {
        let (w, h) = (reference.w, reference.h);
        let s = w.max(h) as f32 / 1000.0;
        let detail = opts.detail.clamp(0.0, 1.0);
        let line = drawn_lines(&reference, s, detail);
        // the colours beside a line reach in under it; the pixels right at it are half line
        let near = grow(&line, w, h);
        let mut clean = Img { w, h, px: spread(&reference.px, &near, w, h) };
        for _ in 0..3 {
            smooth(&mut clean, (2.0 * s).round().clamp(2.0, 6.0) as usize, 0.07 + 0.05 * (1.0 - detail));
        }
        // colours found by hue more than by lightness, so that a shadow stays with its colour
        let feature = |c: [f32; 3]| {
            let l = luma(c);
            c.map(|v| (v - l) * 2.2 + l * 0.9)
        };
        let feats: Vec<[f32; 3]> = clean.px.iter().map(|c| feature(*c)).collect();
        let k = if opts.palette > 0 { opts.palette.min(32) } else { (10.0 + detail * 16.0) as usize };
        let centres = kmeans(&feats, k);
        let tone: Vec<u32> = feats.iter().map(|c| nearest(&centres, *c) as u32).collect();
        // (the smallest are left to the fine touches at the end)
        let least = (26.0 * s * s * (1.6 - detail)).max(3.0) as usize;
        let mut part = without_specks(&tone, w, h, least);
        // parts that shade into each other without an edge are one gradient
        let n = join_soft(&mut part, &clean, s);
        let (area, count, parts) = n;
        let mut sum = vec![([0.0f32; 3], 0.0f32); count];
        for (i, &a) in area.iter().enumerate() {
            let e = &mut sum[a as usize];
            (0..3).for_each(|c| e.0[c] += clean.px[i][c]);
            e.1 += 1.0;
        }
        let size: Vec<usize> = sum.iter().map(|e| e.1 as usize).collect();
        let mean: Vec<[f32; 3]> = sum.iter().map(|e| e.0.map(|v| v / e.1.max(1.0))).collect();
        // the colour most of an area has: what is darker or lighter than that is its shade
        let mut hist = vec![[0u32; 64]; count];
        for (i, &a) in area.iter().enumerate() {
            hist[a as usize][(luma(clean.px[i]) * 63.0).clamp(0.0, 63.0) as usize] += 1;
        }
        let middle: Vec<f32> = hist
            .iter()
            .zip(&size)
            .map(|(b, &n)| {
                let mut left = n as i64 / 2;
                b.iter().position(|&c| { left -= c as i64; left < 0 }).unwrap_or(0) as f32 / 63.0
            })
            .collect();
        // shadow (1) and shine (2) shapes on the flat areas
        let mut kind = vec![0u32; w * h];
        for (i, &a) in area.iter().enumerate() {
            kind[i] = a * 3;
            if parts[a as usize] > 1 {
                continue;
            }
            let d = luma(clean.px[i]) - middle[a as usize];
            kind[i] += if d < -0.05 { 1 } else if d > 0.07 { 2 } else { 0 };
        }
        let kind = without_specks(&kind, w, h, least * 2);
        let (ids, shapes) = components(&kind, w, h);
        // (tidied up, a shape may reach a pixel into the area beside: that pixel is not its own)
        let own = |i: usize| kind[i] / 3 == area[i];
        let mut acc = vec![([0.0f32; 3], 0.0f32); shapes];
        let mut crisp = vec![(0.0f32, 0.0f32); shapes];
        let reach = (2.0 * s).round().max(1.0) as usize;
        for y in 0..h {
            for x in 0..w {
                let i = y * w + x;
                if own(i) {
                    let e = &mut acc[ids[i] as usize];
                    (0..3).for_each(|c| e.0[c] += clean.px[i][c]);
                    e.1 += 1.0;
                }
                for (j, a, b) in [(i + 1, (x.saturating_sub(reach), y), ((x + 1 + reach).min(w - 1), y)), (i + w, (x, y.saturating_sub(reach)), (x, (y + 1 + reach).min(h - 1)))] {
                    if (j == i + 1 && x + 1 >= w) || j >= w * h || ids[j] == ids[i] || area[j] != area[i] {
                        continue;
                    }
                    let d = dist(clean.px[a.1 * w + a.0], clean.px[b.1 * w + b.0]);
                    for id in [ids[i], ids[j]] {
                        crisp[id as usize].0 += d;
                        crisp[id as usize].1 += 1.0;
                    }
                }
            }
        }
        // the lit colour of an area: without its shadows and shines
        let mut lit = vec![([0.0f32; 3], 0.0f32); count];
        let mut of = vec![(0u32, 0u32); shapes];
        for (i, &id) in ids.iter().enumerate() {
            of[id as usize] = (kind[i] / 3, kind[i] % 3);
        }
        for (id, e) in acc.iter().enumerate() {
            let (a, t) = of[id];
            if t == 0 {
                let l = &mut lit[a as usize];
                (0..3).for_each(|c| l.0[c] += e.0[c]);
                l.1 += e.1;
            }
        }
        let flat: Vec<Option<[f32; 3]>> = (0..count)
            .map(|a| (parts[a] <= 1).then(|| if lit[a].1 > 0.0 { lit[a].0.map(|v| v / lit[a].1) } else { mean[a] }))
            .collect();
        // a soft shade is left to the airbrush
        let mut place = vec![0u32; shapes];
        let (mut shade, mut shade_size) = (Vec::new(), Vec::new());
        for id in 0..shapes {
            let (a, t) = of[id];
            let edge = crisp[id].0 / crisp[id].1.max(1.0);
            if t == 0 || acc[id].1 == 0.0 || flat[a as usize].is_none() || edge < 0.035 {
                continue;
            }
            shade.push(acc[id].0.map(|v| v / acc[id].1.max(1.0)));
            shade_size.push(acc[id].1 as usize);
            place[id] = shade.len() as u32;
        }
        let shape: Vec<u32> = ids.iter().enumerate().map(|(i, &id)| if own(i) { place[id as usize] } else { 0 }).collect();
        let room = room(&area, w, h);
        Cels { w, h, reference, clean, line, area, flat, size, shape, shade, shade_size, room, radii: radii(w, h, opts.brush_scale), s, cover: Vec::new() }
    }

    /// Whether a pixel lies in a soft gradient, not in a flat colour.
    pub fn soft(&self, i: usize) -> bool {
        self.flat[self.area[i] as usize].is_none()
    }

    /// The flat colours, a list of strokes for each brush radius.
    pub fn flats(&self) -> Vec<Vec<PlannedStroke>> {
        // each a little over its edge, so that no paper shows between two areas
        fill(&self.area, &self.room, self.w, self.h, &self.radii, 0.6, |a| Some(self.size[a as usize]), |a, i| self.flat[a as usize].unwrap_or(self.clean.px[i]))
    }

    /// The shadows and shines, a list of strokes for each brush radius.
    pub fn shades(&self) -> Vec<Vec<PlannedStroke>> {
        // held inside their areas: the room to the area's edge counts too
        let own = room(&self.shape, self.w, self.h);
        let room: Vec<f32> = own.iter().zip(&self.room).map(|(a, b)| a.min(*b)).collect();
        fill(&self.shape, &room, self.w, self.h, &self.radii, 0.3, |k| (k > 0).then(|| self.shade_size[k as usize - 1]), |k, _| self.shade[k as usize - 1])
    }

    /// The line art: strokes whose pressure is the line's width, and the pen's size.
    /// Drawn only where they bring the painting (`canvas`) closer to the picture.
    pub fn ink(&self, canvas: &Img, opts: &Options) -> (Vec<PlannedStroke>, f32) {
        let (w, h, s) = (self.w, self.h, self.s);
        let detail = opts.detail.clamp(0.0, 1.0);
        let inside = room(&self.line.iter().map(|&b| b as u32).collect::<Vec<_>>(), w, h);
        let mut line = self.line.clone();
        // where areas meet sharply but no line was drawn (a photo): one is drawn there
        let reach = (7.0 * s).max(4.0);
        let far = edt(&self.line, w, h);
        let step = (2.0 * s).round().max(1.0) as usize;
        for y in step..h.saturating_sub(step + 1) {
            for x in step..w.saturating_sub(step + 1) {
                let i = y * w + x;
                if far[i] < reach {
                    continue;
                }
                let across = |j: usize, a: usize, b: usize| self.area[i] != self.area[j] && dist(self.clean.px[a], self.clean.px[b]) > 0.3 - 0.1 * detail;
                line[i] |= across(i + 1, i - step, i + step) || across(i + w, i - step * w, i + step * w);
            }
        }
        thin(&mut line, w, h);
        let shortest = (14.0 * s * (1.5 - detail)).max(5.0);
        let paths = crate::join_lines(
            trace(&line, w, h).into_iter().filter(|p| p.len() >= 3).map(|p| (p.iter().map(|&i| ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect(), [0.0; 3])).collect(),
            (4.0 * s).max(3.0),
        );
        let widest = 5.0 * s.max(0.6);
        let least = 1.1 * s.max(0.7);
        // the picture's lightness between its pixels, and across a line: how far off the path the
        // line's middle is, and how wide it is
        let light: Vec<f32> = self.reference.px.iter().map(|c| (luma(*c) + c[0].max(c[1]).max(c[2])) * 0.5).collect();
        let look = |x: f32, y: f32| {
            let (x, y) = ((x - 0.5).clamp(0.0, w as f32 - 1.001), (y - 0.5).clamp(0.0, h as f32 - 1.001));
            let (i, fx, fy) = (y as usize * w + x as usize, x.fract(), y.fract());
            let (r, d) = (if w > 1 { 1 } else { 0 }, if h > 1 { w } else { 0 });
            (light[i] * (1.0 - fx) + light[i + r] * fx) * (1.0 - fy) + (light[i + d] * (1.0 - fx) + light[i + d + r] * fx) * fy
        };
        let half = (3.6 * s).max(2.5);
        let across = |p: (f32, f32), nx: f32, ny: f32| -> Option<(f32, f32)> {
            let n = (half * 2.0).ceil() as i32;
            let v: Vec<(f32, f32)> = (-n..=n).map(|k| { let t = k as f32 * 0.5; (t, look(p.0 + nx * t, p.1 + ny * t)) }).collect();
            let low = v.iter().filter(|q| q.0.abs() <= 1.6 * s.max(1.0)).min_by(|a, b| a.1.total_cmp(&b.1))?;
            let side = |sign: f32| v.iter().filter(|q| (q.0 - low.0) * sign >= 0.0).map(|q| q.1).fold(low.1, f32::max);
            let (a, b) = (side(-1.0), side(1.0));
            if (a - low.1).min(b - low.1) < 0.04 {
                return None;
            }
            let (mut mid, mut sum) = (0.0, 0.0);
            for sign in [-1.0f32, 1.0] {
                let top = if sign < 0.0 { a } else { b };
                let mut t = low.0;
                // out to where the line ends on this side
                while (t - low.0).abs() < half {
                    let l = look(p.0 + nx * t, p.1 + ny * t);
                    let dark = (top - l) / (top - low.1);
                    if dark < 0.15 {
                        break;
                    }
                    mid += t * dark * 0.25;
                    sum += dark * 0.25;
                    t += sign * 0.25;
                }
            }
            (sum > 0.0).then(|| (mid / sum, sum))
        };
        let width_at = |p: (f32, f32)| {
            let (x, y) = ((p.0 as usize).min(w - 1), (p.1 as usize).min(h - 1));
            let i = y * w + x;
            if self.line[i] { (inside[i] * 2.0 - 0.6).clamp(least, widest) } else { least * 1.25 }
        };
        let mut strokes = Vec::new();
        for (mut path, _) in paths {
            if (path.len() as f32) < shortest {
                continue;
            }
            // an outline that comes back to where it began is closed, and the pen isn't lifted there
            let (a, b) = (path[0], path[path.len() - 1]);
            let closed = path.len() as f32 > 12.0 * s.max(1.0) && (a.0 - b.0).hypot(a.1 - b.1) < (4.0 * s).max(3.0);
            if closed {
                path.push(a);
            }
            // the pen follows the middle of the drawn line, not its pixels
            let pts = curve(&path, 1.8 * s.max(0.8));
            let n = pts.len();
            let found: Vec<Option<(f32, f32, f32, f32)>> = (0..n)
                .map(|i| {
                    let (a, b) = (pts[i.saturating_sub(3)], pts[(i + 3).min(n - 1)]);
                    let l = (b.0 - a.0).hypot(b.1 - a.1).max(1e-3);
                    let (nx, ny) = ((b.1 - a.1) / l, -(b.0 - a.0) / l);
                    across(pts[i], nx, ny).map(|(off, wide)| (nx * off, ny * off, wide, 1.0))
                })
                .collect();
            let raw: Vec<f32> = (0..n).map(|i| found[i].map_or_else(|| width_at(pts[i]), |f| f.2.clamp(least, widest))).collect();
            let pts: Vec<(f32, f32)> = (0..n)
                .map(|i| {
                    let (a, b) = (i.saturating_sub(4), (i + 4).min(n - 1));
                    let (x, y, k) = found[a..=b].iter().flatten().fold((0.0, 0.0, 0.0), |t, f| (t.0 + f.0, t.1 + f.1, t.2 + f.3));
                    let k = f32::max(k, 1.0);
                    (pts[i].0 + x / k, pts[i].1 + y / k)
                })
                .collect();
            let pts = curve(&pts, 2.2 * s.max(0.8));
            let reach = (8.0 * s).max(4.0) as usize;
            let last = pts.len().saturating_sub(1);
            let points = pts
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    let (a, b) = (i.saturating_sub(reach), (i + reach).min(last));
                    let wide = raw[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
                    // the pen comes down and lifts at the ends
                    let end = if closed { 1.0 } else { (i.min(last - i) as f32 / (reach as f32 * 1.5)).min(1.0) };
                    // the pen's smallest size is 0.15 of its full one
                    InputPoint { x: p.0, y: p.1, pressure: ((wide / widest - 0.15) / 0.85 * (0.35 + 0.65 * end)).clamp(0.02, 1.0) }
                })
                .collect();
            let points: Vec<InputPoint> = points;
            // the line's own colour here: the darkest across its middle, evened along it
            let dark: Vec<[f32; 3]> = pts
                .iter()
                .map(|p| {
                    let near = [(0.0, 0.0), (0.7, 0.0), (-0.7, 0.0), (0.0, 0.7), (0.0, -0.7)].map(|d| self.reference.at(p.0 + d.0, p.1 + d.1));
                    near.into_iter().fold(near[0], |a, b| if luma(b) < luma(a) { b } else { a })
                })
                .collect();
            let colour: Vec<[f32; 3]> = (0..=last)
                .map(|i| {
                    let (a, b) = (i.saturating_sub(reach), (i + reach).min(last));
                    [0, 1, 2].map(|k| dark[a..=b].iter().map(|c| c[k]).sum::<f32>() / (b - a + 1) as f32)
                })
                .collect();
            let gain: Vec<f32> = pts
                .iter()
                .zip(&colour)
                .enumerate()
                .map(|(i, (p, c))| {
                    let r = (raw[i.min(raw.len() - 1)] * 0.35).max(0.4);
                    [(0.0, 0.0), (r, 0.0), (-r, 0.0), (0.0, r), (0.0, -r)].iter().map(|d| { let want = self.reference.at(p.0 + d.0, p.1 + d.1); dist(canvas.at(p.0 + d.0, p.1 + d.1), want) - dist(*c, want) }).sum::<f32>() / 5.0
                })
                .collect();
            let good: Vec<bool> = (0..=last)
                .map(|i| {
                    let (a, b) = (i.saturating_sub(reach), (i + reach).min(last));
                    gain[a..=b].iter().sum::<f32>() / (b - a + 1) as f32 > 0.02
                })
                .collect();
            let mut from = 0;
            while from <= last {
                if !good[from] {
                    from += 1;
                    continue;
                }
                let to = (from..=last).find(|&i| !good[i] || dist(colour[i], colour[from]) > 0.1).unwrap_or(last);
                if (to - from) as f32 > 5.0 * s.max(0.7) || strokes.last().is_some_and(|_| from > 0 && good[from - 1]) {
                    let part = points[from..=to].iter().enumerate().filter(|(i, _)| i % 2 == 0 || from + *i == to).map(|(_, p)| *p).collect();
                    let c = colour[(from + to) / 2];
                    strokes.push(PlannedStroke { points: part, rgb: to_rgb(c.map(|v| v * 0.95)) });
                }
                from = to.max(from + 1);
                if from == last {
                    break;
                }
            }
        }
        (strokes, widest * opts.line_width.clamp(0.1, 5.0))
    }

    /// The edges between areas gone over with a fine pen, in the paint already beside them: each
    /// edge one smooth curve, whose corners stay sharp. The strokes and the pen's size.
    pub fn edges(&self, canvas: &Img) -> (Vec<PlannedStroke>, f32) {
        let (w, h) = (self.w, self.h);
        let count = self.size.len() as u32;
        let label: Vec<u32> = self.area.iter().zip(&self.shape).map(|(&a, &k)| if k > 0 { count + k - 1 } else { a }).collect();
        let big = |l: u32| if l >= count { self.shade_size[(l - count) as usize] } else { self.size[l as usize] };
        let at = |p: (f32, f32)| -> Option<usize> { (p.0 >= 0.0 && p.1 >= 0.0 && p.0 < w as f32 && p.1 < h as f32).then(|| p.1 as usize * w + p.0 as usize) };
        let pen = 2.8 * self.s.max(0.7);
        let mut out = Vec::new();
        for (crack, left, right) in cracks(&label, w, h) {
            // a short or faint edge is left as it is: nobody sees its steps
            let faint = {
                let of = |l: u32| if l >= count { Some(self.shade[(l - count) as usize]) } else { self.flat[l as usize] };
                of(left).zip(of(right)).is_some_and(|(a, b)| dist(a, b) < 0.05)
            };
            if (crack.len() as f32) < 10.0 * self.s.max(0.5) || faint {
                continue;
            }
            let line = curve(&crack, 2.2 * self.s.clamp(0.8, 1.6));
            let n = line.len();
            let normal: Vec<(f32, f32)> = (0..n)
                .map(|i| {
                    let (a, b) = (line[i.saturating_sub(2)], line[(i + 2).min(n - 1)]);
                    let l = (b.0 - a.0).hypot(b.1 - a.1).max(1e-3);
                    ((b.1 - a.1) / l, -(b.0 - a.0) / l)
                })
                .collect();
            // the smaller of the two last: its edge is the one that is seen
            let mut sides = [(left, 1.0f32), (right, -1.0)];
            sides.sort_by_key(|s| std::cmp::Reverse(big(s.0)));
            for (turn, (own, sign)) in sides.into_iter().enumerate() {
                let under = if turn == 0 { 0.6 } else { 0.0 };
                // how wide the area is here, up to the pen's width
                let room: Vec<f32> = (0..n)
                    .map(|i| {
                        let mut t = 0.6;
                        while t < pen && at((line[i].0 + normal[i].0 * sign * t, line[i].1 + normal[i].1 * sign * t)).is_some_and(|j| label[j] == own) {
                            t += 0.4;
                        }
                        t.min(pen)
                    })
                    .collect();
                let mut points: Vec<InputPoint> = Vec::new();
                let mut colour = [0.0f32; 3];
                let mut lay = |points: &mut Vec<InputPoint>, c: [f32; 3]| {
                    if points.len() > 1 {
                        out.push(PlannedStroke { points: points.clone(), rgb: to_rgb(c) });
                    }
                    let last = points.last().copied();
                    points.clear();
                    points.extend(last);
                };
                for i in 0..n {
                    if i % 2 != 0 && i + 1 != n {
                        continue;
                    }
                    let (a, b) = (i.saturating_sub(3), (i + 3).min(n - 1));
                    let wide = room[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
                    let off = |t: f32| (line[i].0 + normal[i].0 * sign * t, line[i].1 + normal[i].1 * sign * t);
                    // the paint a little way in, where no edge has frayed it
                    let c = [pen + 0.8, pen * 0.6, 1.0]
                        .into_iter()
                        .filter_map(|t| at(off(t)).filter(|&j| label[j] == own && t < room[i] + 1.0))
                        .map(|j| canvas.px[j])
                        .next()
                        .or_else(|| at(off(0.7)).map(|j| if own >= count { self.shade[(own - count) as usize] } else { self.flat[own as usize].unwrap_or(self.clean.px[j]) }));
                    let Some(c) = c else { continue };
                    if points.is_empty() {
                        colour = c;
                    } else if dist(c, colour) > 0.025 {
                        lay(&mut points, colour);
                        colour = c;
                    }
                    let p = off(wide * 0.5 - under);
                    points.push(InputPoint { x: p.0, y: p.1, pressure: pressure(wide / pen) });
                }
                lay(&mut points, colour);
            }
        }
        (out, pen)
    }

    /// The last fine touches, where the painting is not yet what the picture shows: the lights
    /// in an eye, a strand, a fold. Each is laid only if it brings the painting closer.
    pub fn touches(&self, k: usize, canvas: &Img, opts: &Options) -> (Vec<PlannedStroke>, f32) {
        let (w, h) = (self.w, self.h);
        let s = self.s.max(0.7);
        let r = ([2.6, 1.3, 0.0, 0.0][k] * s).max(0.55);
        let thr = (0.13 - 0.07 * opts.detail.clamp(0.0, 1.0)) * [1.0, 1.0, 1.0, 1.2][k];
        // a painting without line art has none drawn here either
        let near = grow(&self.line, w, h);
        let want = Img { w, h, px: (0..w * h).map(|i| if near[i] && !opts.edges { self.clean.px[i] } else { self.reference.px[i] }).collect() };
        let grad = want.blur(1).gradient();
        let mut have = canvas.clone();
        let cell = (r * 0.8).round().max(1.0) as usize;
        let disc: Vec<(i32, i32)> = {
            let q = (r * 0.8).max(0.6);
            let n = q as i32;
            (-n..=n).flat_map(|y| (-n..=n).map(move |x| (x, y))).filter(|p| ((p.0 * p.0 + p.1 * p.1) as f32) <= q * q).collect()
        };
        let under = |x: f32, y: f32| disc.iter().map(move |d| (x as i32 + d.0, y as i32 + d.1)).filter(|p| p.0 >= 0 && p.1 >= 0 && p.0 < w as i32 && p.1 < h as i32).map(|p| p.1 as usize * w + p.0 as usize);
        let mut out = Vec::new();
        for cy in (0..h).step_by(cell) {
            for cx in (0..w).step_by(cell) {
                let mut best = (thr, None);
                for y in cy..(cy + cell).min(h) {
                    for x in cx..(cx + cell).min(w) {
                        let e = dist(want.px[y * w + x], have.px[y * w + x]);
                        if e > best.0 {
                            best = (e, Some((x, y)));
                        }
                    }
                }
                let Some((x, y)) = best.1 else { continue };
                let first = want.px[y * w + x];
                let look = |p: (f32, f32)| mixed(&want, p.0, p.1);
                let mut path = std::collections::VecDeque::from([(x as f32 + 0.5, y as f32 + 0.5)]);
                for back in [false, true] {
                    let (mut p, mut dir) = (path[0], (0.0f32, 0.0f32));
                    if back {
                        p = (x as f32 + 0.5, y as f32 + 0.5);
                    }
                    let mut idle = 0;
                    for step in 0..(40.0 * s) as usize {
                        let [gx, gy] = grad[(p.1 as usize).min(h - 1) * w + (p.0 as usize).min(w - 1)];
                        let g = gx.hypot(gy);
                        let mut t = if g > 0.004 { (-gy / g, gx / g) } else if step > 0 { dir } else { break };
                        if step == 0 && back || step > 0 && t.0 * dir.0 + t.1 * dir.1 < 0.0 {
                            t = (-t.0, -t.1);
                        }
                        // along the line, not its pixels: a little to the side where its colour is
                        let q = [0.0f32, 0.2, -0.2, 0.45, -0.45]
                            .map(|o| (p.0 + t.0 - t.1 * o, p.1 + t.1 + t.0 * o))
                            .into_iter()
                            .map(|q| (dist(look(q), first), q))
                            .fold((f32::INFINITY, p), |a, b| if b.0 < a.0 - 0.004 { b } else { a })
                            .1;
                        if q.0 < 0.0 || q.1 < 0.0 || q.0 >= w as f32 || q.1 >= h as f32 {
                            break;
                        }
                        let i = q.1 as usize * w + q.0 as usize;
                        let there = look(q);
                        if dist(there, first) > 0.09 {
                            break;
                        }
                        // over a stretch that is right already, but not on and on
                        idle = if dist(there, have.px[i]) < thr * 0.5 { idle + 1 } else { 0 };
                        if idle > 4 || dist(first, there) > dist(have.px[i], there) + 0.05 {
                            break;
                        }
                        // (a steady hand: the way changes little by little)
                        dir = if step == 0 { t } else { (dir.0 * 0.5 + t.0 * 0.5, dir.1 * 0.5 + t.1 * 0.5) };
                        p = q;
                        if back { path.push_front(q) } else { path.push_back(q) }
                    }
                }
                // dots make beads of a line: a short touch waits for the last pass, if still needed
                if k < 3 && (path.len() as f32) < 6.0 * s.max(1.0) {
                    continue;
                }
                let n = path.len() as f32;
                let mut c = [0.0f32; 3];
                path.iter().for_each(|p| { let v = look(*p); (0..3).for_each(|j| c[j] += v[j] / n) });
                // does it help?
                let (mut gain, mut area) = (0.0f32, 0.0f32);
                for i in path.iter().flat_map(|p| under(p.0, p.1)) {
                    gain += dist(have.px[i], want.px[i]) - dist(c, want.px[i]);
                    area += 1.0;
                }
                if gain < area * thr * 0.4 {
                    continue;
                }
                for i in path.iter().flat_map(|p| under(p.0, p.1)).collect::<Vec<_>>() {
                    have.px[i] = c;
                }
                let path: Vec<(f32, f32)> = path.into();
                let path = if path.len() > 4 { curve(&path, 1.2) } else { path };
                let last = path.len() - 1;
                let mut points: Vec<InputPoint> = path
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| i % 2 == 0 || *i == last)
                    .map(|(i, p)| InputPoint { x: p.0, y: p.1, pressure: pressure(if last > 6 { (0.6 + i.min(last - i) as f32 * 0.15).min(1.0) } else { 0.8 }) })
                    .collect();
                // a short touch is pressed on the spot
                if last < 4 {
                    let once = points.clone();
                    for k in 0..4 {
                        points.extend(once.iter().map(|p| InputPoint { x: p.x + if k % 2 == 0 { 0.3 } else { 0.0 }, ..*p }));
                    }
                }
                out.push(PlannedStroke { points, rgb: to_rgb(c) });
            }
        }
        (out, r * 2.0)
    }
}

/// A picture's colour between its pixels.
fn mixed(img: &Img, x: f32, y: f32) -> [f32; 3] {
    let (x, y) = ((x - 0.5).clamp(0.0, img.w as f32 - 1.0), (y - 0.5).clamp(0.0, img.h as f32 - 1.0));
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1, fx, fy) = ((x0 + 1).min(img.w - 1), (y0 + 1).min(img.h - 1), x.fract(), y.fract());
    let c = |x: usize, y: usize| img.px[y * img.w + x];
    let (a, b, d, e) = (c(x0, y0), c(x1, y0), c(x0, y1), c(x1, y1));
    [0, 1, 2].map(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (d[k] * (1.0 - fx) + e[k] * fx) * fy)
}

/// The pressure at which the fine pen draws this part of its full width (its least is 0.15).
fn pressure(part: f32) -> f32 {
    ((part - 0.15) / 0.85).clamp(0.02, 1.0)
}

/// The edges between areas, corner to corner of the pixels, each from one meeting of three areas
/// to the next or right round: its points and the areas to its left and right.
fn cracks(id: &[u32], w: usize, h: usize) -> Vec<(Vec<(f32, f32)>, u32, u32)> {
    const WAY: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let at = |x: i32, y: i32| (x >= 0 && y >= 0 && x < w as i32 && y < h as i32).then(|| id[y as usize * w + x as usize]);
    // the pixels to the left and right of the step from a corner
    let beside = |(x, y): (i32, i32), d: usize| -> Option<(u32, u32)> {
        let (l, r) = match d {
            0 => ((x, y - 1), (x, y)),
            1 => ((x, y), (x - 1, y)),
            2 => ((x - 1, y), (x - 1, y - 1)),
            _ => ((x - 1, y - 1), (x, y - 1)),
        };
        let (l, r) = (at(l.0, l.1)?, at(r.0, r.1)?);
        (l != r).then_some((l, r))
    };
    let ways = |c: (i32, i32)| (0..4).filter(|&d| beside(c, d).is_some()).count();
    let mut used = vec![0u8; (w + 1) * (h + 1)];
    let place = |c: (i32, i32)| c.1 as usize * (w + 1) + c.0 as usize;
    let mut out = Vec::new();
    for ring in [false, true] {
        for y in 0..=h as i32 {
            for x in 0..=w as i32 {
                let n = ways((x, y));
                if n == 0 || (n == 2) != ring {
                    continue;
                }
                for d in 0..4 {
                    let Some((l, r)) = beside((x, y), d).filter(|_| used[place((x, y))] & (1 << d) == 0) else { continue };
                    let (mut c, mut d) = ((x, y), d);
                    let mut path = vec![(x as f32, y as f32)];
                    loop {
                        used[place(c)] |= 1 << d;
                        c = (c.0 + WAY[d].0, c.1 + WAY[d].1);
                        used[place(c)] |= 1 << ((d + 2) % 4);
                        path.push((c.0 as f32, c.1 as f32));
                        if c == (x, y) || ways(c) != 2 {
                            break;
                        }
                        let Some(next) = (0..4).find(|&e| e != (d + 2) % 4 && beside(c, e).is_some()) else { break };
                        d = next;
                    }
                    out.push((path, l, r));
                }
            }
        }
    }
    out
}

/// A stepped path as the curve a hand would draw: smoothed along its way, less near a corner, so
/// that the corner stays one. Its ends stay where they are; a closed one is smoothed all round.
fn curve(p: &[(f32, f32)], soft: f32) -> Vec<(f32, f32)> {
    let n = p.len();
    let closed = n > 8 && p[0] == p[n - 1];
    let get = |v: &[(f32, f32)], i: isize| -> (f32, f32) {
        let last = n as isize - 1;
        if closed {
            v[i.rem_euclid(last) as usize]
        } else if i < 0 {
            let q = v[(-i).min(last) as usize];
            (2.0 * v[0].0 - q.0, 2.0 * v[0].1 - q.1)
        } else if i > last {
            let q = v[(2 * last - i).max(0) as usize];
            (2.0 * v[n - 1].0 - q.0, 2.0 * v[n - 1].1 - q.1)
        } else {
            v[i as usize]
        }
    };
    let blur = |v: &[(f32, f32)], sigma: &dyn Fn(usize) -> f32| -> Vec<(f32, f32)> {
        (0..n)
            .map(|i| {
                let q = sigma(i).max(0.3);
                let m = (q * 2.6).ceil() as isize;
                let (mut x, mut y, mut t) = (0.0, 0.0, 0.0);
                for k in -m..=m {
                    let f = (-((k * k) as f32) / (2.0 * q * q)).exp();
                    let c = get(v, i as isize + k);
                    x += c.0 * f;
                    y += c.1 * f;
                    t += f;
                }
                (x / t, y / t)
            })
            .collect()
    };
    let rough = blur(p, &|_| 1.3);
    // the corners: where the way turns by more than 60° within a few pixels
    let span = (soft * 2.5).round().max(4.0) as isize;
    let turn: Vec<f32> = (0..n as isize)
        .map(|i| {
            if !closed && (i < span || i >= n as isize - span) {
                return 1.0;
            }
            let (a, b, c) = (get(&rough, i - span), get(&rough, i), get(&rough, i + span));
            let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
            (u.0 * v.0 + u.1 * v.1) / (u.0.hypot(u.1) * v.0.hypot(v.1)).max(1e-3)
        })
        .collect();
    let mut from = vec![f32::INFINITY; n];
    for i in 0..n {
        let near = i.saturating_sub(3)..=(i + 3).min(n - 1);
        if turn[i] < 0.5 && near.clone().all(|j| turn[j] >= turn[i]) {
            from[i] = 0.0;
        }
    }
    (1..n).for_each(|i| from[i] = from[i].min(from[i - 1] + 1.0));
    (0..n - 1).rev().for_each(|i| from[i] = from[i].min(from[i + 1] + 1.0));
    blur(p, &|i| (0.7 + from[i] * 0.45).min(soft))
}

/// The picture's own drawn lines: what is thin and darker than on both sides of it.
fn drawn_lines(img: &Img, s: f32, detail: f32) -> Vec<bool> {
    let (w, h) = (img.w, img.h);
    // a dark red line on red is hardly darker to the eye's lightness, but its strongest channel is
    let l: Vec<f32> = img.px.iter().map(|c| (luma(*c) + c[0].max(c[1]).max(c[2])) * 0.5).collect();
    // (a line is at most twice this wide; one that is wider only here and there would fall to pieces)
    let r = (3.4 * s).round().clamp(2.0, 14.0) as usize;
    let closed = window(&window(&l, w, h, r, f32::max), w, h, r, f32::min);
    let need = 0.13 - 0.05 * detail;
    let mask: Vec<bool> = l.iter().zip(&closed).map(|(l, c)| c - l > need).collect();
    // specks are not lines
    let (id, n) = components(&mask.iter().map(|&b| b as u32).collect::<Vec<_>>(), w, h);
    let mut size = vec![0usize; n];
    id.iter().for_each(|&i| size[i as usize] += 1);
    // a line is long for its width; a pupil or a nostril is a small area of its own
    let inside = room(&id, w, h);
    let mut wide = vec![0.0f32; n];
    id.iter().zip(&inside).for_each(|(&i, &d)| wide[i as usize] = wide[i as usize].max(d));
    let long = 14.0 * s * (1.5 - detail);
    mask.iter().zip(&id).map(|(&m, &i)| { let l = size[i as usize] as f32 / (wide[i as usize] * 1.6).max(1.0); m && l > long && l > wide[i as usize] * 5.0 }).collect()
}

/// The largest (or smallest) value in the square around each pixel.
fn window(v: &[f32], w: usize, h: usize, r: usize, pick: fn(f32, f32) -> f32) -> Vec<f32> {
    let row: Vec<f32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); v[y * w + x.saturating_sub(r)..=y * w + (x + r).min(w - 1)].iter().copied().fold(v[i], pick) }).collect();
    let mut out = row.clone();
    for y in 0..h {
        for yy in y.saturating_sub(r)..=(y + r).min(h - 1) {
            for x in 0..w {
                out[y * w + x] = pick(out[y * w + x], row[yy * w + x]);
            }
        }
    }
    out
}

fn grow(m: &[bool], w: usize, h: usize) -> Vec<bool> {
    (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            m[i] || (x > 0 && m[i - 1]) || (x + 1 < w && m[i + 1]) || (y > 0 && m[i - w]) || (y + 1 < h && m[i + w])
        })
        .collect()
}

/// The values outside `holes` reaching into them, the nearest first.
fn spread<T: Copy>(v: &[T], holes: &[bool], w: usize, h: usize) -> Vec<T> {
    let mut out = v.to_vec();
    let mut open = holes.to_vec();
    let mut front: Vec<usize> = (0..w * h).filter(|&i| !holes[i]).filter(|&i| around(i, w, h).any(|j| holes[j])).collect();
    while !front.is_empty() {
        let mut next = Vec::new();
        for &i in &front {
            for j in around(i, w, h) {
                if open[j] {
                    open[j] = false;
                    out[j] = out[i];
                    next.push(j);
                }
            }
        }
        front = next;
    }
    out
}

fn around(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % w, i / w);
    [(x > 0).then(|| i.wrapping_sub(1)), (x + 1 < w).then_some(i + 1), (y > 0).then(|| i.wrapping_sub(w)), (y + 1 < h).then_some(i + w)].into_iter().flatten()
}

/// Texture smoothed, edges kept: a bilateral filter, first along the rows, then the columns.
fn smooth(img: &mut Img, r: usize, range: f32) {
    let (w, h) = (img.w, img.h);
    for along in [1usize, w] {
        let src = img.px.clone();
        for i in 0..w * h {
            let (at, len) = if along == 1 { (i % w, w) } else { (i / w, h) };
            let c = src[i];
            let (mut sum, mut n) = (c, 1.0f32);
            let first = i - at * along;
            for k in at.saturating_sub(r)..=(at + r).min(len - 1) {
                if k == at {
                    continue;
                }
                let o = src[first + k * along];
                let d = dist(o, c) / range;
                if d < 1.0 {
                    let f = (1.0 - d * d) * (1.0 - d * d);
                    (0..3).for_each(|j| sum[j] += o[j] * f);
                    n += f;
                }
            }
            img.px[i] = sum.map(|v| v / n);
        }
    }
}

/// Connected areas of one value: each pixel's area, and how many there are.
fn components(v: &[u32], w: usize, h: usize) -> (Vec<u32>, usize) {
    let mut id = vec![u32::MAX; w * h];
    let mut n = 0u32;
    let mut stack = Vec::new();
    for start in 0..w * h {
        if id[start] != u32::MAX {
            continue;
        }
        id[start] = n;
        stack.push(start);
        while let Some(i) = stack.pop() {
            for j in around(i, w, h) {
                if id[j] == u32::MAX && v[j] == v[start] {
                    id[j] = n;
                    stack.push(j);
                }
            }
        }
        n += 1;
    }
    (id, n as usize)
}

/// Areas smaller than `least` pixels taken by what is around them, and the edges evened.
fn without_specks(v: &[u32], w: usize, h: usize, least: usize) -> Vec<u32> {
    let (id, n) = components(v, w, h);
    let mut size = vec![0usize; n];
    id.iter().for_each(|&i| size[i as usize] += 1);
    let holes: Vec<bool> = id.iter().map(|&i| size[i as usize] < least).collect();
    let v = if holes.iter().all(|&b| b) { v.to_vec() } else { spread(v, &holes, w, h) };
    // a majority of the pixels around each one takes it: a frayed edge becomes a drawn one
    let r = if w.max(h) >= 700 { 2usize } else { 1 };
    let mut v = v;
    for _ in 0..3 {
        let mut out = v.clone();
        for y in r..h.saturating_sub(r) {
            for x in r..w.saturating_sub(r) {
                let i = y * w + x;
                // inside an area there is nothing to do
                if v[i - r] == v[i] && v[i + r] == v[i] && v[i - r * w] == v[i] && v[i + r * w] == v[i] {
                    continue;
                }
                let mut seen = [(0u32, 0u8); 6];
                for yy in y - r..=y + r {
                    for o in &v[yy * w + x - r..=yy * w + x + r] {
                        if let Some(e) = seen.iter_mut().find(|e| e.1 == 0 || e.0 == *o) {
                            *e = (*o, e.1 + 1);
                        }
                    }
                }
                let half = ((2 * r + 1) * (2 * r + 1) / 2) as u8;
                if let Some(e) = seen.iter().find(|e| e.1 > half) {
                    out[i] = e.0;
                }
            }
        }
        v = out;
    }
    v
}

/// Areas whose shared border is no real edge joined: each pixel's area, their number, and how
/// many parts each was made of (more than one: a gradient).
fn join_soft(tone: &mut [u32], img: &Img, s: f32) -> (Vec<u32>, usize, Vec<u32>) {
    let (w, h) = (img.w, img.h);
    let (id, n) = components(tone, w, h);
    let reach = (2.0 * s).round().max(1.0) as usize;
    let mut border: std::collections::HashMap<(u32, u32), (f32, u32)> = Default::default();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut meet = |j: usize, a: usize, b: usize| {
                if id[i] != id[j] {
                    let e = border.entry((id[i].min(id[j]), id[i].max(id[j]))).or_default();
                    e.0 += dist(img.px[a], img.px[b]);
                    e.1 += 1;
                }
            };
            if x + 1 < w {
                meet(i + 1, y * w + x.saturating_sub(reach), y * w + (x + 1 + reach).min(w - 1));
            }
            if y + 1 < h {
                meet(i + w, y.saturating_sub(reach) * w + x, (y + 1 + reach).min(h - 1) * w + x);
            }
        }
    }
    let mut up: Vec<u32> = (0..n as u32).collect();
    fn top(up: &mut [u32], mut i: u32) -> u32 {
        while up[i as usize] != i {
            up[i as usize] = up[up[i as usize] as usize];
            i = up[i as usize];
        }
        i
    }
    for (&(a, b), &(d, len)) in &border {
        if d / (len as f32) < 0.06 && len as f32 > 6.0 * s {
            let (a, b) = (top(&mut up, a), top(&mut up, b));
            up[a.max(b) as usize] = a.min(b);
        }
    }
    let mut new = vec![u32::MAX; n];
    let mut parts = Vec::new();
    for i in 0..n as u32 {
        let t = top(&mut up, i) as usize;
        if new[t] == u32::MAX {
            new[t] = parts.len() as u32;
            parts.push(0);
        }
        new[i as usize] = new[t];
        parts[new[t] as usize] += 1;
    }
    (id.iter().map(|&i| new[i as usize]).collect(), parts.len(), parts)
}

/// The distance to the nearest `true` pixel (Felzenszwalb and Huttenlocher 2012).
fn edt(seed: &[bool], w: usize, h: usize) -> Vec<f32> {
    let far = ((w + h) * (w + h)) as f32;
    let mut d: Vec<f32> = seed.iter().map(|&b| if b { 0.0 } else { far }).collect();
    let n = w.max(h);
    let (mut f, mut v, mut z) = (vec![0.0f32; n], vec![0usize; n], vec![0.0f32; n + 1]);
    for (lines, len, step, stride) in [(w, h, w, 1), (h, w, 1, w)] {
        for line in 0..lines {
            let first = line * stride;
            (0..len).for_each(|q| f[q] = d[first + q * step]);
            let mut k = 0;
            v[0] = 0;
            z[0] = f32::NEG_INFINITY;
            z[1] = f32::INFINITY;
            for q in 1..len {
                loop {
                    let p = v[k];
                    let at = ((f[q] + (q * q) as f32) - (f[p] + (p * p) as f32)) / (2.0 * (q as f32 - p as f32));
                    if at <= z[k] && k > 0 {
                        k -= 1;
                        continue;
                    }
                    k += 1;
                    v[k] = q;
                    z[k] = at;
                    z[k + 1] = f32::INFINITY;
                    break;
                }
            }
            k = 0;
            for q in 0..len {
                while z[k + 1] < q as f32 {
                    k += 1;
                }
                let e = q as f32 - v[k] as f32;
                d[first + q * step] = e * e + f[v[k]];
            }
        }
    }
    d.into_iter().map(f32::sqrt).collect()
}

/// How far each pixel is from the edge of its area (the picture's own edge is none).
fn room(id: &[u32], w: usize, h: usize) -> Vec<f32> {
    let edge: Vec<bool> = (0..w * h).map(|i| around(i, w, h).any(|j| id[j] != id[i])).collect();
    edt(&edge, w, h).into_iter().map(|d| d + 0.5).collect()
}

/// Fills areas as one does by hand: round along the edge from within, then inwards ring by ring,
/// the big brush first and smaller ones only where it did not reach. No stroke leaves its area
/// by more than `over`. `size`: an area's size (`None`: left alone); `colour`: at a pixel.
fn fill(
    id: &[u32],
    room: &[f32],
    w: usize,
    h: usize,
    radii: &[f32],
    over: f32,
    size: impl Fn(u32) -> Option<usize>,
    colour: impl Fn(u32, usize) -> [f32; 3],
) -> Vec<Vec<PlannedStroke>> {
    let mut done: Vec<bool> = id.iter().map(|&a| size(a).is_none()).collect();
    let mut out = Vec::new();
    for (n, &r) in radii.iter().enumerate() {
        let last = n + 1 == radii.len();
        let gap = if last { r.max(1.0) } else { r * 1.4 };
        let disc = |c: usize, r: f32, f: &mut dyn FnMut(usize)| {
            let (cx, cy) = ((c % w) as f32, (c / w) as f32);
            let y0 = (cy - r).ceil().max(0.0) as usize;
            for y in y0..=((cy + r) as usize).min(h - 1) {
                let half = (r * r - (y as f32 - cy).powi(2)).max(0.0).sqrt();
                for x in (cx - half).ceil().max(0.0) as usize..=((cx + half) as usize).min(w - 1) {
                    f(y * w + x);
                }
            }
        };
        let ring: Vec<bool> = (0..w * h)
            .map(|i| {
                let t = room[i] + over - r;
                // the smallest brush goes everywhere it is needed, also in the narrowest places
                size(id[i]).is_some() && (if t >= 0.0 { t % gap < 1.0 } else { last })
            })
            .collect();
        let need = if last { 1 } else { ((r * r * 3.14) * 0.07).max(2.0) as usize };
        let mut strokes: Vec<(usize, PlannedStroke)> = Vec::new();
        let every = (r * 0.4).max(1.0) as usize;
        let mut lay = |run: &mut Vec<usize>, done: &mut Vec<bool>, curve: bool| {
            if run.is_empty() {
                return;
            }
            let a = id[run[0]];
            let c = colour(a, run[run.len() / 2]);
            let mut points: Vec<InputPoint> = run.iter().map(|&i| InputPoint { x: (i % w) as f32 + 0.5, y: (i / w) as f32 + 0.5, pressure: 1.0 }).collect();
            // the hand draws a curve, not a pixel's steps (but goes right into the corners left)
            for _ in 0..if curve { 2 } else { 0 } {
                let p = points.clone();
                for k in 1..points.len().saturating_sub(1) {
                    points[k].x = (p[k - 1].x + p[k].x * 2.0 + p[k + 1].x) * 0.25;
                    points[k].y = (p[k - 1].y + p[k].y * 2.0 + p[k + 1].y) * 0.25;
                }
            }
            // the outermost half pixel is only half covered
            for p in &points {
                let i = (p.y as usize).min(h - 1) * w + (p.x as usize).min(w - 1);
                disc(i, (r - 0.45).max(0.5), &mut |j| done[j] |= id[j] == a);
            }
            // a brush covers as it moves: a mere dab is rubbed to and fro a little
            if points.len() == 1 {
                points.push(InputPoint { x: points[0].x + (r * 0.1).max(0.3), ..points[0] });
            }
            let way = points.windows(2).map(|p| (p[1].x - p[0].x).hypot(p[1].y - p[0].y)).sum::<f32>();
            let once = points.clone();
            for k in 0..((r * 0.6 + 1.0) / way.max(0.1)) as usize {
                if k % 2 == 0 { points.extend(once.iter().rev().skip(1)) } else { points.extend(once.iter().skip(1)) }
            }
            strokes.push((size(a).unwrap_or(0), PlannedStroke { points, rgb: to_rgb(c) }));
            run.clear();
        };
        for path in trace_in(&ring, Some(id), w, h) {
            let mut run: Vec<usize> = Vec::new();
            let mut from = [0.0f32; 3];
            let end = path.len() - 1;
            for (k, &i) in path.iter().enumerate() {
                if k % every != 0 && k != end {
                    continue;
                }
                let mut open = 0;
                disc(i, r, &mut |j| open += (!done[j] && id[j] == id[i]) as usize);
                let c = colour(id[i], i);
                if open < need {
                    lay(&mut run, &mut done, true);
                    continue;
                }
                // in a gradient the brush is dipped anew where the colour has changed
                if !run.is_empty() && dist(c, from) > 0.012 {
                    let at = run.last().copied();
                    lay(&mut run, &mut done, true);
                    run.extend(at);
                }
                if run.len() <= 1 {
                    from = c;
                }
                run.push(i);
            }
            lay(&mut run, &mut done, true);
        }
        // the largest areas first, each finished before the next
        if last {
            // what is still bare, in corners and slivers
            let bare: Vec<bool> = done.iter().map(|d| !d).collect();
            for path in trace_in(&bare, Some(id), w, h) {
                // (a lone pixel is left to the fine touches)
                for part in path.chunks(24).filter(|_| path.len() > 1) {
                    lay(&mut part.to_vec(), &mut done, false);
                }
            }
        }
        strokes.sort_by(|a, b| b.0.cmp(&a.0));
        out.push(strokes.into_iter().map(|s| s.1).collect());
    }
    out
}

/// Lines one pixel wide (Zhang and Suen 1984).
fn thin(m: &mut [bool], w: usize, h: usize) {
    let mut live: Vec<usize> = (0..w * h).filter(|&i| m[i] && i % w > 0 && i % w + 1 < w && i / w > 0 && i / w + 1 < h).collect();
    loop {
        let mut changed = false;
        for half in 0..2 {
            let gone: Vec<usize> = live
                .iter()
                .copied()
                .filter(|&i| {
                    let p = [i - w, i - w + 1, i + 1, i + w + 1, i + w, i + w - 1, i - 1, i - w - 1].map(|j| m[j]);
                    let b = p.iter().filter(|&&v| v).count();
                    let a = (0..8).filter(|&k| !p[k] && p[(k + 1) % 8]).count();
                    (2..=6).contains(&b) && a == 1 && if half == 0 { !(p[0] && p[2] && p[4]) && !(p[2] && p[4] && p[6]) } else { !(p[0] && p[2] && p[6]) && !(p[0] && p[4] && p[6]) }
                })
                .collect();
            changed |= !gone.is_empty();
            gone.iter().for_each(|&i| m[i] = false);
            live.retain(|&i| m[i]);
        }
        if !changed {
            break;
        }
    }
}

fn trace(m: &[bool], w: usize, h: usize) -> Vec<Vec<usize>> {
    trace_in(m, None, w, h)
}

/// Marked pixels followed into paths, from the ends of lines first, straight on at crossings;
/// with `id`, never from one area into another.
fn trace_in(m: &[bool], id: Option<&[u32]>, w: usize, h: usize) -> Vec<Vec<usize>> {
    let near = |i: usize| {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        [(1i32, 0i32), (0, 1), (-1, 0), (0, -1), (1, 1), (-1, 1), (-1, -1), (1, -1)]
            .into_iter()
            .filter(move |d| x + d.0 >= 0 && y + d.1 >= 0 && x + d.0 < w as i32 && y + d.1 < h as i32)
            .map(move |d| (d, ((y + d.1) as usize) * w + (x + d.0) as usize))
            .filter(move |&(_, j)| m[j] && id.is_none_or(|a| a[i] == a[j]))
    };
    let mut seen = vec![false; w * h];
    let mut paths = Vec::new();
    let ends: Vec<usize> = (0..w * h).filter(|&i| m[i] && near(i).count() == 1).collect();
    for start in ends.into_iter().chain((0..w * h).filter(|&i| m[i])) {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut path = vec![start];
        let mut dir = (0.0f32, 0.0f32);
        loop {
            let at = path[path.len() - 1];
            let next = near(at)
                .filter(|&(_, j)| !seen[j])
                .max_by(|a, b| {
                    let turn = |d: (i32, i32)| (d.0 as f32 * dir.0 + d.1 as f32 * dir.1) / ((d.0 * d.0 + d.1 * d.1) as f32).sqrt();
                    turn(a.0).total_cmp(&turn(b.0))
                });
            let Some((d, j)) = next else { break };
            // a ring can be two pixels thick: what lies beside the path belongs to it
            if id.is_some() {
                near(at).for_each(|(_, j)| seen[j] = true);
            }
            seen[j] = true;
            path.push(j);
            dir = (dir.0 * 0.6 + d.0 as f32, dir.1 * 0.6 + d.1 as f32);
        }
        paths.push(path);
    }
    paths
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flat areas are filled to the last pixel, and no stroke goes past its own.
    #[test]
    fn fills_to_the_edge_and_no_further() {
        let (w, h) = (120, 90);
        let id: Vec<u32> = (0..w * h).map(|i| { let (x, y) = ((i % w) as f32 - 50.0, (i / w) as f32 - 40.0); (x * x + y * y < 700.0) as u32 + 2 * (x > 48.0 && y.abs() < 2.0) as u32 }).collect();
        let room = room(&id, w, h);
        let radii = radii(w, h, 1.0);
        let strokes = fill(&id, &room, w, h, &radii, 0.0, |_| Some(1), |a, _| [a as f32 / 4.0; 3]);
        let mut done = vec![false; w * h];
        for (r, list) in radii.iter().zip(&strokes) {
            for s in list {
                let a = (0..4u32).find(|a| to_rgb([*a as f32 / 4.0; 3]) == s.rgb).unwrap();
                for p in &s.points {
                    let (cx, cy) = (p.x - 0.5, p.y - 0.5);
                    for i in 0..w * h {
                        let d = ((i % w) as f32 - cx).hypot((i / w) as f32 - cy);
                        if d <= *r {
                            done[i] |= id[i] == a;
                        }
                        assert!(id[i] == a || d + 1.3 > *r, "a stroke of radius {r} goes over");
                    }
                }
            }
        }
        assert!(done.iter().all(|&d| d));
    }

    #[test]
    fn distances() {
        let mut seed = vec![false; 20 * 10];
        seed[3 * 20 + 4] = true;
        let d = edt(&seed, 20, 10);
        assert!((d[7 * 20 + 7] - 5.0).abs() < 1e-3 && d[3 * 20 + 4] == 0.0);
    }

    /// An outline five pixels wide is a line all the way round, also where it runs level or upright.
    #[test]
    fn an_outline_has_no_gaps() {
        let (w, h) = (900usize, 640usize);
        let ring = |i: usize| (((i % w) as f32 - 450.0).hypot((i / w) as f32 - 320.0) - 200.0).abs();
        let px = (0..w * h).map(|i| if ring(i) < 2.6 { [0.05, 0.02, 0.03] } else if (i % w) < 450 { [0.8, 0.6, 0.5] } else { [0.7, 0.6, 0.6] }).collect();
        let opts = Options { style: crate::Style::Anime, ..Options::default() };
        let c = Cels::new(Img { w, h, px }, &opts);
        let missed = (0..w * h).filter(|&i| ring(i) < 1.5 && !c.line[i]).count();
        assert_eq!(missed, 0);
        // drawn round in one go, back to where it began
        let (strokes, _) = c.ink(&Img { w, h, px: c.clean.px.clone() }, &opts);
        let long = strokes.iter().max_by_key(|s| s.points.len()).unwrap();
        let (a, b) = (&long.points[0], &long.points[long.points.len() - 1]);
        assert!((a.x - b.x).hypot(a.y - b.y) < 3.0 && a.pressure > 0.3);
    }

    /// Small shapes beside bright ones keep their own colour: an eye with its shine.
    #[test]
    fn areas_have_the_colour_most_of_them_has() {
        let (w, h) = (1100usize, 1400usize);
        let within = |i: usize, x: f32, y: f32, a: f32, b: f32| (((i % w) as f32 - x) / a).powi(2) + (((i / w) as f32 - y) / b).powi(2) < 1.0;
        let eyes: Vec<(f32, f32)> = (0..12).map(|k| (150.0 + (k % 4) as f32 * 260.3, 200.0 + (k / 4) as f32 * 420.7)).collect();
        let at = |i: usize| {
            for (k, &(x, y)) in eyes.iter().enumerate() {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                if within(i, x + side * 18.6, y - 30.4, 16.3 + k as f32 * 0.4, 21.0) {
                    return [1.0; 3];
                }
                if within(i, x, y, 19.8 + k as f32 * 0.3, 31.5) {
                    return [0.11, 0.05, 0.19];
                }
                if within(i, x, y, 49.0, 67.7) {
                    let t = ((i / w) as f32 - y) / 135.0 + 0.5;
                    return [0.23 + 0.7 * t, 0.12 + 0.54 * t, 0.36 + 0.5 * t];
                }
            }
            [1.0, 0.89, 0.82]
        };
        // edges as a drawn picture has them: half and half
        let px: Vec<[f32; 3]> = (0..w * h).map(|i| { let (a, b) = (at(i), at(if i % w + 1 < w { i + 1 } else { i })); [0, 1, 2].map(|c| (a[c] + b[c]) * 0.5) }).collect();
        let c = Cels::new(Img { w, h, px }, &Options { style: crate::Style::Anime, ..Options::default() });
        for (x, y) in eyes {
            let i = (y + 12.0) as usize * w + x as usize;
            let flat = c.flat[c.area[i] as usize].expect("a pupil is no gradient");
            assert!(dist(flat, [0.11, 0.05, 0.19]) < 0.12, "{flat:?}");
        }
    }
}
