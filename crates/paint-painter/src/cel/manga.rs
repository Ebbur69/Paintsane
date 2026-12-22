//! Manga as it is inked: solid blacks where the picture is darkest, screentone for the greys and
//! clean ink lines. The lines are found by looking across the picture's forms and gathering along
//! them (after Kang, Lee and Chui, "Coherent Line Drawing", 2007), so that an outline is one
//! whole line in a photo too, not a string of specks.

use super::*;

/// The black of the ink.
pub(crate) const INK: [f32; 3] = [0.05, 0.05, 0.06];
/// Lightness (0 the picture's darkest, 1 its lightest) from which there is no tone, only paper.
const PAPER: f32 = 0.8;

impl Cels {
    /// The picture as black and white areas, lines and tones.
    pub fn manga(reference: Img, opts: &Options) -> Cels {
        let (w, h) = (reference.w, reference.h);
        let s = w.max(h) as f32 / 1000.0;
        let detail = opts.detail.clamp(0.0, 1.0);
        let mut clean = reference.clone();
        for _ in 0..3 {
            smooth(&mut clean, (2.2 * s).round().clamp(1.0, 6.0) as usize, 0.13 + 0.05 * (1.0 - detail));
        }
        let line = outlines(&clean, s, detail);
        // the picture's own range of light spread from black to white
        let soft = clean.blur((0.9 * s).round() as usize);
        let light: Vec<f32> = soft.px.iter().map(|c| luma(*c)).collect();
        let mut order: Vec<f32> = light.iter().step_by(5).copied().collect();
        order.sort_by(f32::total_cmp);
        let at = |q: f32| order[((order.len() - 1) as f32 * q) as usize];
        let (lo, hi) = (at(0.01).min(0.25), at(0.99).max(0.7));
        let light: Vec<f32> = light.iter().map(|l| ((l - lo) / (hi - lo)).clamp(0.0, 1.0)).collect();
        // a dark picture is not drowned in ink: at most two fifths of it are black
        let black = 0.17f32.min(((at(0.4) - lo) / (hi - lo)).max(0.03));
        let least = (150.0 * s * s * (1.5 - detail)).max(4.0) as usize;
        let ink: Vec<u32> = light.iter().map(|l| (*l < black) as u32).collect();
        let ink = with_edges(without_specks(&ink, w, h, least), &light, w, h, (3.0 * s).round().max(1.0) as usize);
        let (area, count) = components(&ink, w, h);
        let mut size = vec![0usize; count];
        let mut flat = vec![None; count];
        for (&a, &k) in area.iter().zip(&ink) {
            size[a as usize] += 1;
            flat[a as usize] = Some(if k == 1 { INK } else { [1.0; 3] });
        }
        // how much of the paper the dots cover: more in steps than evenly, as sheets of tone are
        let cover = light
            .iter()
            .zip(&ink)
            .map(|(&l, &k)| if k == 1 || l >= PAPER { 0.0 } else { 0.56 * ((PAPER - l) / (PAPER - black)).clamp(0.0, 1.0).powf(0.9) })
            .collect();
        let room = room(&area, w, h);
        let shape = vec![0; w * h];
        Cels { w, h, reference, clean, line, area, flat, size, shape, shade: Vec::new(), shade_size: Vec::new(), room, radii: radii(w, h, opts.brush_scale), s, cover }
    }

    /// The screentone: rows of dots at 45°, `step` apart, as big as the grey is dark. Each a
    /// place and a radius. A dot ends where its shape does, so the edges stay clean.
    pub fn dots(&self, step: f32) -> Vec<(f32, f32, f32)> {
        let (w, h) = (self.w as f32, self.h as f32);
        let at = |x: f32, y: f32| self.cover[(y.max(0.0) as usize).min(self.h - 1) * self.w + (x.max(0.0) as usize).min(self.w - 1)];
        let turn = std::f32::consts::FRAC_1_SQRT_2;
        let reach = ((w + h) / step * 0.75).ceil() as i32;
        let mut out = Vec::new();
        for v in -reach..=reach {
            for u in -reach..=reach {
                let (x, y) = ((u - v) as f32 * turn * step + w * 0.5, (u + v) as f32 * turn * step + h * 0.5);
                if x < 0.0 || y < 0.0 || x >= w || y >= h {
                    continue;
                }
                let c = at(x, y);
                // (a dot too small to print is left out)
                if c < 0.02 {
                    continue;
                }
                let mut r = step * (c / std::f32::consts::PI).sqrt();
                let full = r;
                for d in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0), (turn, turn), (-turn, turn), (-turn, -turn), (turn, -turn)] {
                    while r > full * 0.4 && at(x + d.0 * r, y + d.1 * r) < c * 0.35 {
                        r -= full * 0.15;
                    }
                }
                out.push((x, y, r));
            }
        }
        out
    }

    /// The ink lines: strokes whose pressure is the line's width, and the pen's size.
    pub fn outline(&self, opts: &Options) -> (Vec<PlannedStroke>, f32) {
        let (w, h, s) = (self.w, self.h, self.s);
        let detail = opts.detail.clamp(0.0, 1.0);
        let inside = room(&self.line.iter().map(|&b| b as u32).collect::<Vec<_>>(), w, h);
        let mut line = self.line.clone();
        thin(&mut line, w, h);
        let paths = trace(&line, w, h).into_iter().filter(|p| p.len() >= 3).map(|p| (p.iter().map(|&i| ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5)).collect(), [0.0; 3])).collect();
        let paths = crate::join_lines(paths, (6.0 * s).max(3.0));
        let shortest = (16.0 * s * (1.5 - detail)).max(4.0);
        let widest = 5.5 * s.max(0.4);
        let least = 1.5 * s.max(0.6);
        let reach = (7.0 * s).max(3.0) as usize;
        let mut strokes = Vec::new();
        for (mut path, _) in paths {
            if (path.len() as f32) < shortest {
                continue;
            }
            let (a, b) = (path[0], path[path.len() - 1]);
            let closed = path.len() as f32 > 12.0 * s.max(1.0) && (a.0 - b.0).hypot(a.1 - b.1) < (4.0 * s).max(3.0);
            if closed {
                path.push(a);
            }
            let wide: Vec<f32> = path.iter().map(|p| (inside[(p.1 as usize).min(h - 1) * w + (p.0 as usize).min(w - 1)] * 2.0 - 0.8).clamp(least, widest)).collect();
            let pts = curve(&path, 2.4 * s.max(0.7));
            let last = pts.len() - 1;
            let points: Vec<InputPoint> = (0..=last)
                .filter(|i| i % 2 == 0 || *i == last)
                .map(|i| {
                    let (a, b) = (i.saturating_sub(reach), (i + reach).min(last));
                    let wide = wide[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
                    // the nib comes down and lifts: a line thins toward its ends
                    let end = if closed { 1.0 } else { (i.min(last - i) as f32 / (reach as f32 * 2.0)).min(1.0) };
                    InputPoint { x: pts[i].0, y: pts[i].1, pressure: pressure(wide / widest * (0.4 + 0.6 * end)) }
                })
                .collect();
            strokes.push(PlannedStroke { points, rgb: to_rgb(INK) });
        }
        (strokes, widest * opts.line_width.clamp(0.1, 5.0))
    }
}

/// The blacks that end at an edge; one that only shades off, as a sky does, is left to the tone.
fn with_edges(mut ink: Vec<u32>, light: &[f32], w: usize, h: usize, reach: usize) -> Vec<u32> {
    let (id, n) = components(&ink, w, h);
    let mut edge = vec![(0.0f32, 0u32); n];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let across = [(x + 1 < w).then(|| (i + 1, y * w + x.saturating_sub(reach), y * w + (x + 1 + reach).min(w - 1))), (y + 1 < h).then(|| (i + w, y.saturating_sub(reach) * w + x, (y + 1 + reach).min(h - 1) * w + x))];
            for (j, a, b) in across.into_iter().flatten().filter(|t| ink[t.0] != ink[i]) {
                let e = &mut edge[id[if ink[i] == 1 { i } else { j }] as usize];
                e.0 += (light[a] - light[b]).abs();
                e.1 += 1;
            }
        }
    }
    for (k, &i) in ink.iter_mut().zip(&id) {
        let (sum, len) = edge[i as usize];
        if *k == 1 && len > 0 && sum / (len as f32) < 0.09 {
            *k = 0;
        }
    }
    ink
}

/// The picture's outlines: where it is darker than beside it, looked at across the form's own
/// direction and added up along it.
fn outlines(img: &Img, s: f32, detail: f32) -> Vec<bool> {
    let (w, h) = (img.w, img.h);
    let s = s.max(0.45);
    // the direction of the forms, evened with what is around
    let grad = img.blur((0.7 * s).round().max(1.0) as usize).gradient();
    let tensor = Img { w, h, px: grad.iter().map(|g| [g[0] * g[0], g[0] * g[1], g[1] * g[1]]).collect() }.blur((3.0 * s).round().max(1.0) as usize);
    let across: Vec<(f32, f32)> = tensor
        .px
        .iter()
        .map(|t| {
            let a = 0.5 * (2.0 * t[1]).atan2(t[0] - t[2]);
            (a.cos(), a.sin())
        })
        .collect();
    // lightness and the three colours: a green thing on a grey floor has an outline too
    let look: Vec<[f32; 4]> = img.px.iter().map(|c| [luma(*c), c[0], c[1], c[2]]).collect();
    let place = |x: f32, y: f32| ((y.max(0.0) + 0.5) as usize).min(h - 1) * w + ((x.max(0.0) + 0.5) as usize).min(w - 1);
    let at = |x: f32, y: f32| -> [f32; 4] {
        let (x, y) = (x.clamp(0.0, w as f32 - 1.0), y.clamp(0.0, h as f32 - 1.0));
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1, fx, fy) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1), x.fract(), y.fract());
        let (a, b, c, d) = (&look[y0 * w + x0], &look[y0 * w + x1], &look[y1 * w + x0], &look[y1 * w + x1]);
        [0, 1, 2, 3].map(|k| (a[k] * (1.0 - fx) + b[k] * fx) * (1.0 - fy) + (c[k] * (1.0 - fx) + d[k] * fx) * fy)
    };
    let (near, wide) = (1.3 * s, 2.08 * s);
    let n = (2.5 * wide).ceil() as i32;
    let bell = |k: i32, q: f32| (-((k * k) as f32) / (2.0 * q * q)).exp();
    let (sum_near, sum_wide) = (-n..=n).fold((0.0, 0.0), |t, k| (t.0 + bell(k, near), t.1 + bell(k, wide)));
    let weight: Vec<(i32, f32)> = (-n..=n).map(|k| (k, bell(k, near) / sum_near - bell(k, wide) / sum_wide)).collect();
    let step: Vec<f32> = (0..w * h)
        .map(|i| {
            let ((nx, ny), x, y) = (across[i], (i % w) as f32, (i / w) as f32);
            let mut d = [0.0f32; 4];
            for &(k, f) in &weight {
                let c = at(x + nx * k as f32, y + ny * k as f32);
                (0..4).for_each(|j| d[j] += c[j] * f);
            }
            d[0].min(d[1].min(d[2]).min(d[3]) * 0.8)
        })
        .collect();
    let along = 4.0 * s;
    let far = (2.0 * along).ceil() as i32;
    let bells: Vec<f32> = (0..=far).map(|k| bell(k, along)).collect();
    let whole = bells[0] + 2.0 * bells[1..].iter().sum::<f32>();
    let found: Vec<f32> = (0..w * h)
        .map(|i| {
            let mut sum = step[i];
            for way in [1.0f32, -1.0] {
                let (mut x, mut y) = ((i % w) as f32, (i / w) as f32);
                let mut dir = (-across[i].1 * way, across[i].0 * way);
                for f in &bells[1..] {
                    x += dir.0;
                    y += dir.1;
                    let j = place(x, y);
                    sum += step[j] * f;
                    let t = (-across[j].1, across[j].0);
                    dir = if t.0 * dir.0 + t.1 * dir.1 < 0.0 { (-t.0, -t.1) } else { t };
                }
            }
            sum / whole
        })
        .collect();
    // a faint line counts where it runs on from a clear one
    let ease = 1.4 - 0.8 * detail;
    let faint: Vec<bool> = found.iter().map(|d| *d < -0.006 * ease).collect();
    let (id, n) = components(&faint.iter().map(|&b| b as u32).collect::<Vec<_>>(), w, h);
    let mut seen = vec![(0usize, 0usize); n];
    for (i, &k) in id.iter().enumerate() {
        seen[k as usize].0 += 1;
        seen[k as usize].1 += (found[i] < -0.016 * ease) as usize;
    }
    let keep = |k: u32| seen[k as usize].1 as f32 > 25.0 * s * s * ease && seen[k as usize].0 as f32 > 60.0 * s * s * ease;
    faint.iter().zip(&id).map(|(&m, &k)| m && keep(k)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A green disc on a grey ground just as light: its outline is one whole line all round, and
    /// the grey is dots, not black.
    #[test]
    fn a_disc_has_a_whole_outline() {
        let (w, h) = (400usize, 300usize);
        let inside = |x: usize, y: usize| (x as f32 - 200.0).hypot(y as f32 - 150.0) < 80.0;
        let px = (0..w * h).map(|i| if inside(i % w, i / w) { [0.1, 0.75, 0.1] } else if i % w < 20 { [1.0; 3] } else if i / w < 20 { [0.0; 3] } else { [0.482; 3] }).collect();
        let c = Cels::manga(Img { w, h, px }, &Options::default());
        for k in 0..72 {
            let a = (k as f32 * 5.0).to_radians();
            let hit = (-4..=4).any(|d| { let r = 80.0 + d as f32; c.line[(150.0 + a.sin() * r) as usize * w + (200.0 + a.cos() * r) as usize] });
            assert!(hit, "no line at {}°", k * 5);
        }
        let (strokes, pen) = c.outline(&Options::default());
        assert!(!strokes.is_empty() && pen > 0.0);
        let dots = c.dots(5.0);
        assert!(dots.iter().any(|d| inside(d.0 as usize, d.1 as usize)));
        assert!(dots.iter().all(|d| d.1 > 18.0 && d.0 > 18.0), "dots in the black or on the paper");
        assert_eq!(c.flat[c.area[5 * w + 200] as usize], Some(INK));
    }

    /// A sky that darkens little by little gets denser dots, not a black bar.
    #[test]
    fn a_gradient_is_all_tone() {
        let (w, h) = (300usize, 400usize);
        let c = Cels::manga(Img { w, h, px: (0..w * h).map(|i| [(i / w) as f32 / h as f32; 3]).collect() }, &Options::default());
        assert!(c.flat.iter().all(|f| *f != Some(INK)));
        assert!(c.cover[10 * w] > c.cover[200 * w] && c.cover[200 * w] > c.cover[390 * w]);
    }

    /// The smallest pictures don't stop it.
    #[test]
    fn tiny_pictures() {
        for (w, h) in [(1, 1), (3, 2), (16, 9)] {
            let c = Cels::manga(Img { w, h, px: (0..w * h).map(|i| [(i % 5) as f32 / 4.0; 3]).collect() }, &Options::default());
            c.dots(3.0);
            c.outline(&Options::default());
        }
    }
}
