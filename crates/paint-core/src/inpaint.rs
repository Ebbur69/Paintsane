//! Content-aware fill and healing.
//!
//! The fill follows Wexler et al. (space-time completion) and Barnes et al. (PatchMatch,
//! SIGGRAPH 2009): from a small copy of the picture up to full size, every patch over the hole
//! looks for its closest patch outside it, and the hole's pixels are voted from those patches.
//! Healing keeps a copied texture but takes light and colour from around it (Poisson blending).

use crate::pixel::{from_f32, to_f32, ONE};
use crate::tile::ColorMap;

type P = [f32; 4];

/// Patches are 7×7.
const R: usize = 3;
const NONE: u32 = u32::MAX;
/// Above this many pixels the hole is solved on a reduced picture, then copied at full size.
const MAX_SOLVE: usize = 3 << 20;

fn lerp(a: P, b: P, t: f32) -> P {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * t)
}

/// `f` for each index `0..n`, in order, on all threads.
fn par_map<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = crate::threads().max(1);
    if n < 512 || threads == 1 {
        return (0..n).map(f).collect();
    }
    let chunk = n.div_ceil(threads);
    let f = &f;
    crate::par::scope(|scope| {
        let parts: Vec<_> = (0..n).step_by(chunk).map(|a| scope.spawn(move || (a..(a + chunk).min(n)).map(f).collect::<Vec<T>>())).collect();
        parts.into_iter().flat_map(|h| h.join().unwrap()).collect()
    })
}

/// Half-size copy; a pixel is a hole (`any`) if one of its four is, or only if all are.
fn half(img: &[P], hole: &[bool], w: usize, h: usize, any: bool) -> (Vec<P>, Vec<bool>, usize, usize) {
    let (nw, nh) = (w.div_ceil(2), h.div_ceil(2));
    let mut out = vec![[0.0; 4]; nw * nh];
    let mut oh = vec![false; nw * nh];
    for y in 0..nh {
        for x in 0..nw {
            let (mut sum, mut known, mut holes) = ([0.0f32; 4], 0.0f32, 0);
            for yy in 2 * y..(2 * y + 2).min(h) {
                for xx in 2 * x..(2 * x + 2).min(w) {
                    let i = yy * w + xx;
                    if hole[i] {
                        holes += 1;
                    } else {
                        for c in 0..4 {
                            sum[c] += img[i][c];
                        }
                        known += 1.0;
                    }
                }
            }
            let i = y * nw + x;
            oh[i] = known == 0.0 || (any && holes > 0);
            if known > 0.0 {
                out[i] = sum.map(|v| v / known);
            }
        }
    }
    (out, oh, nw, nh)
}

/// Fills the `hole` pixels of `img` with the smoothest surface through the pixels around it
/// (Laplace's equation), coarse to fine.
pub fn membrane(img: &mut [P], hole: &[bool], w: usize, h: usize) {
    let cells: Vec<usize> = (0..w * h).filter(|&i| hole[i]).collect();
    if cells.is_empty() || cells.len() == w * h {
        return;
    }
    if w > 2 || h > 2 {
        let (mut small, sh, nw, nh) = half(img, hole, w, h, false);
        membrane(&mut small, &sh, nw, nh);
        for &i in &cells {
            // bilinear between the coarse pixels' centres
            let at = |v: usize, n: usize| {
                let c = ((v as f32 + 0.5) / 2.0 - 0.5).clamp(0.0, (n - 1) as f32);
                (c as usize, (c as usize + 1).min(n - 1), c.fract())
            };
            let ((x0, x1, fx), (y0, y1, fy)) = (at(i % w, nw), at(i / w, nh));
            let top = lerp(small[y0 * nw + x0], small[y0 * nw + x1], fx);
            let bottom = lerp(small[y1 * nw + x0], small[y1 * nw + x1], fx);
            img[i] = lerp(top, bottom, fy);
        }
    }
    for _ in 0..24 {
        for odd in 0..2 {
            for &i in &cells {
                let (x, y) = (i % w, i / w);
                if (x + y) % 2 != odd {
                    continue;
                }
                let (mut s, mut n) = ([0.0f32; 4], 0.0f32);
                let mut add = |j: usize| {
                    for c in 0..4 {
                        s[c] += img[j][c];
                    }
                    n += 1.0;
                };
                if x > 0 {
                    add(i - 1);
                }
                if x + 1 < w {
                    add(i + 1);
                }
                if y > 0 {
                    add(i - w);
                }
                if y + 1 < h {
                    add(i + w);
                }
                if n > 0.0 {
                    img[i] = lerp(img[i], s.map(|v| v / n), 1.5);
                }
            }
        }
    }
}

/// `src` (a texture laid over the hole) shifted so that it meets `dst` at the hole's edge; the
/// result is written into the hole pixels of `dst`. Alpha is blended like a colour.
pub fn heal(dst: &mut [P], src: &[P], hole: &[bool], w: usize, h: usize) {
    let mut diff: Vec<P> = (0..w * h).map(|i| if hole[i] { [0.0; 4] } else { std::array::from_fn(|c| dst[i][c] - src[i][c]) }).collect();
    membrane(&mut diff, hole, w, h);
    for i in (0..w * h).filter(|&i| hole[i]) {
        let a = (src[i][3] + diff[i][3]).clamp(0.0, 1.0);
        dst[i] = [0, 1, 2].map(|c| (src[i][c] + diff[i][c]).clamp(0.0, a)).into_iter().chain([a]).collect::<Vec<_>>().try_into().unwrap();
    }
}

/// Distance in steps from each hole pixel to the nearest pixel outside the hole.
fn depth(hole: &[bool], w: usize, h: usize) -> Vec<u32> {
    let mut d: Vec<u32> = hole.iter().map(|&v| if v { u32::MAX / 2 } else { 0 }).collect();
    for i in 0..w * h {
        if i % w > 0 {
            d[i] = d[i].min(d[i - 1] + 1);
        }
        if i >= w {
            d[i] = d[i].min(d[i - w] + 1);
        }
    }
    for i in (0..w * h).rev() {
        if i % w + 1 < w {
            d[i] = d[i].min(d[i + 1] + 1);
        }
        if i + w < w * h {
            d[i] = d[i].min(d[i + w] + 1);
        }
    }
    d
}

/// Pixels with a hole pixel no more than `R` away.
fn near_hole(hole: &[bool], w: usize, h: usize) -> Vec<bool> {
    let mut rows = vec![false; w * h];
    for i in (0..w * h).filter(|&i| hole[i]) {
        let (x, y) = (i % w, i / w);
        rows[y * w + x.saturating_sub(R)..=y * w + (x + R).min(w - 1)].fill(true);
    }
    let mut out = vec![false; w * h];
    for i in (0..w * h).filter(|&i| rows[i]) {
        let (x, y) = (i % w, i / w);
        for yy in y.saturating_sub(R)..=(y + R).min(h - 1) {
            out[yy * w + x] = true;
        }
    }
    out
}

struct Level {
    img: Vec<P>,
    hole: Vec<bool>,
    w: usize,
    h: usize,
    depth: Vec<u32>,
    /// Centres of patches over the hole.
    targets: Vec<u32>,
    /// Centres of whole patches without a hole pixel.
    valid: Vec<bool>,
    sources: Vec<u32>,
}

fn hash(a: u64) -> u64 {
    let mut z = a.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Level {
    fn new(img: Vec<P>, hole: Vec<bool>, w: usize, h: usize) -> Self {
        let near = near_hole(&hole, w, h);
        let inside = |i: usize| i % w >= R && i % w + R < w && i / w >= R && i / w + R < h;
        let valid: Vec<bool> = (0..w * h).map(|i| !near[i] && inside(i)).collect();
        let list = |v: &[bool]| (0..w * h).filter(|&i| v[i]).map(|i| i as u32).collect();
        Self { depth: depth(&hole, w, h), targets: list(&near), sources: list(&valid), valid, img, hole, w, h }
    }

    /// Mean squared difference of the patches at `t` and at source `s`; gives up above `best`.
    fn cost(&self, t: usize, s: usize, best: f32) -> f32 {
        let (w, h) = (self.w, self.h);
        let (tx, ty) = (t % w, t / w);
        let (l, r) = (tx.min(R), (w - 1 - tx).min(R));
        let (u, d) = (ty.min(R), (h - 1 - ty).min(R));
        let n = ((l + r + 1) * (u + d + 1)) as f32;
        let limit = best * n;
        let mut sum = 0.0;
        for row in 0..=u + d {
            let (a, b) = (t - u * w - l + row * w, s - u * w - l + row * w);
            for (p, q) in self.img[a..=a + l + r].iter().zip(&self.img[b..=b + l + r]) {
                for c in 0..4 {
                    sum += (p[c] - q[c]) * (p[c] - q[c]);
                }
            }
            if sum > limit {
                return f32::INFINITY;
            }
        }
        sum / n
    }

    fn random_source(&self, seed: u64) -> u32 {
        self.sources[(hash(seed) % self.sources.len() as u64) as usize]
    }

    /// One PatchMatch pass: the matches of the neighbours `step` away, then random places
    /// ever closer (from `reach`). Reads only the last pass, so threads do not matter.
    fn search(&self, nnf: &mut [u32], cost: &mut [f32], step: usize, reach: usize, seed: u64) {
        let (w, h) = (self.w, self.h);
        let old = &*nnf;
        let old_cost = &*cost;
        let found = par_map(self.targets.len(), |k| {
            let t = self.targets[k] as usize;
            let (x, y) = (t % w, t / w);
            let mut m = (old_cost[t], old[t]);
            let attempt = |m: &mut (f32, u32), sx: i64, sy: i64| {
                if sx < 0 || sy < 0 || sx >= w as i64 || sy >= h as i64 {
                    return;
                }
                let s = sy as usize * w + sx as usize;
                if s as u32 != m.1 && self.valid[s] {
                    let c = self.cost(t, s, m.0);
                    if c < m.0 {
                        *m = (c, s as u32);
                    }
                }
            };
            let st = step as i64;
            for (dx, dy) in [(-st, 0), (st, 0), (0, -st), (0, st)] {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx < 0 || ny < 0 || nx >= w as i64 || ny >= h as i64 {
                    continue;
                }
                let o = old[ny as usize * w + nx as usize];
                if o != NONE {
                    attempt(&mut m, o as i64 % w as i64 - dx, o as i64 / w as i64 - dy);
                }
            }
            let mut radius = reach as i64;
            let mut n = 0u64;
            while radius > 0 {
                let r = hash(seed ^ ((t as u64) << 20) ^ n);
                let span = 2 * radius as u64 + 1;
                let (cx, cy) = (m.1 as i64 % w as i64, m.1 as i64 / w as i64);
                attempt(&mut m, cx + ((r & 0xffff_ffff) % span) as i64 - radius, cy + ((r >> 32) % span) as i64 - radius);
                radius /= 2;
                n += 1;
            }
            (m.1, m.0)
        });
        for (&t, (at, c)) in self.targets.iter().zip(found) {
            nnf[t as usize] = at;
            cost[t as usize] = c;
        }
    }

    fn costs(&self, nnf: &[u32], cost: &mut [f32]) {
        let c = par_map(self.targets.len(), |k| self.cost(self.targets[k] as usize, nnf[self.targets[k] as usize] as usize, f32::INFINITY));
        for (&t, c) in self.targets.iter().zip(c) {
            cost[t as usize] = c;
        }
    }

    /// New hole pixels: the matched patches over each, close matches near the edge weighing most.
    fn vote(&mut self, nnf: &[u32], cost: &[f32]) {
        let mut sorted: Vec<f32> = self.targets.iter().map(|&t| cost[t as usize]).collect();
        let k = sorted.len() * 3 / 4;
        let sigma = sorted.select_nth_unstable_by(k, f32::total_cmp).1.max(1e-6);
        let (w, h) = (self.w, self.h);
        let weight: Vec<f32> = par_map(w * h, |i| if nnf[i] == NONE { 0.0 } else { (-cost[i] / (2.0 * sigma)).exp() * 1.3f32.powi(-(self.depth[i].min(60) as i32)) + 1e-12 });
        let cells: Vec<usize> = (0..w * h).filter(|&i| self.hole[i]).collect();
        let this = &*self;
        let new = par_map(cells.len(), |k| {
            let i = cells[k];
            let (x, y) = (i % w, i / w);
            let (mut sum, mut total) = ([0.0f32; 4], 0.0f32);
            for ty in y.saturating_sub(R)..=(y + R).min(h - 1) {
                for tx in x.saturating_sub(R)..=(x + R).min(w - 1) {
                    let t = ty * w + tx;
                    let g = weight[t];
                    let s = nnf[t] as usize + y * w + x - t;
                    for c in 0..4 {
                        sum[c] += this.img[s][c] * g;
                    }
                    total += g;
                }
            }
            sum.map(|v| v / total)
        });
        for (i, p) in cells.into_iter().zip(new) {
            self.img[i] = p;
        }
    }
}

/// Fills `hole` in `img` from the rest of it. Returns the source pixel of each patch over the
/// hole (`u32::MAX` elsewhere), or nothing if no whole patch is known (then the hole is smooth).
fn complete(img: &mut Vec<P>, hole: &[bool], w: usize, h: usize) -> Option<Vec<u32>> {
    let mut levels = vec![Level::new(std::mem::take(img), hole.to_vec(), w, h)];
    if levels[0].sources.is_empty() || levels[0].targets.is_empty() {
        *img = levels.remove(0).img;
        membrane(img, hole, w, h);
        return None;
    }
    // smaller copies until the hole is about one patch thick
    loop {
        let l = levels.last().unwrap();
        if l.depth.iter().max().is_none_or(|&d| d as usize <= R) {
            break;
        }
        let (i, o, nw, nh) = half(&l.img, &l.hole, l.w, l.h, true);
        let next = Level::new(i, o, nw, nh);
        if next.sources.len() < 64 {
            break;
        }
        levels.push(next);
    }
    let last = levels.len() - 1;
    let mut coarse: Option<(Level, Vec<u32>)> = None;
    while let Some(mut l) = levels.pop() {
        let n = levels.len();
        let seed = (n as u64 + 1) << 56;
        let (lw, lh) = (l.w, l.h);
        let mut nnf = vec![NONE; lw * lh];
        let mut cost = vec![f32::INFINITY; lw * lh];
        if let Some((c, m)) = &coarse {
            for i in (0..lw * lh).filter(|&i| l.hole[i]) {
                l.img[i] = c.img[i / lw / 2 * c.w + i % lw / 2];
            }
            for &t in &l.targets {
                let (x, y) = (t as usize % lw, t as usize / lw);
                let s = m[y / 2 * c.w + x / 2];
                let (sx, sy) = (s as usize % c.w * 2 + x % 2, s as usize / c.w * 2 + y % 2);
                nnf[t as usize] = if s != NONE && sx < lw && sy < lh && l.valid[sy * lw + sx] { (sy * lw + sx) as u32 } else { l.random_source(seed ^ t as u64) };
            }
            l.costs(&nnf, &mut cost);
            l.vote(&nnf, &cost);
        } else {
            let hole = std::mem::take(&mut l.hole);
            membrane(&mut l.img, &hole, lw, lh);
            l.hole = hole;
            for &t in &l.targets {
                nnf[t as usize] = l.random_source(seed ^ t as u64);
            }
        }
        let rounds = if n == last { 16 } else { [2usize, 3, 4, 6].get(n).copied().unwrap_or(8) };
        for round in 0..rounds {
            l.costs(&nnf, &mut cost);
            let whole = n == last || (n > 1 && round == 0);
            let reach = if whole { lw.max(lh) } else { 16 };
            for (k, step) in (if whole { &[4usize, 2, 1, 1][..] } else { &[1, 1] }).iter().enumerate() {
                l.search(&mut nnf, &mut cost, *step, reach, seed ^ ((round * 8 + k) as u64) << 48);
            }
            l.vote(&nnf, &cost);
        }
        coarse = Some((l, nnf));
    }
    let (l, nnf) = coarse?;
    *img = l.img;
    Some(nnf)
}

/// The part of the picture worth looking at for a hole `[x0, y0, x1, y1)`: the hole and as much
/// again around it.
fn window(b: [i32; 4], w: i32, h: i32) -> [i32; 4] {
    let m = (b[2] - b[0]).max(b[3] - b[1]).clamp(64, 512);
    [(b[0] - m).max(0), (b[1] - m).max(0), (b[2] + m).min(w), (b[3] + m).min(h)]
}

/// Fills the pixels with `amount` > 0 (0..=`ONE`) from what is around them, mixed in by `amount`.
/// Without a selection, or with everything selected, there is nothing to copy from: no change.
pub fn content_aware_fill(src: &ColorMap, w: u32, h: u32, amount: &(dyn Fn(i32, i32) -> u32 + Sync)) -> ColorMap {
    let (w, h) = (w as i32, h as i32);
    let spans = par_map(h as usize, |y| {
        let y = y as i32;
        let a = (0..w).find(|&x| amount(x, y) > 0)?;
        Some((a, (a..w).rev().find(|&x| amount(x, y) > 0)? + 1))
    });
    let Some(y0) = spans.iter().position(Option::is_some) else { return src.clone() };
    let y1 = spans.iter().rposition(Option::is_some).unwrap() + 1;
    let x0 = spans.iter().flatten().map(|s| s.0).min().unwrap();
    let x1 = spans.iter().flatten().map(|s| s.1).max().unwrap();
    let [wx, wy, ex, ey] = window([x0, y0 as i32, x1, y1 as i32], w, h);
    let (bw, bh) = ((ex - wx) as usize, (ey - wy) as usize);
    // a huge area is solved on a picture `k` times smaller
    let mut k = 1usize;
    while (bw / k) * (bh / k) > MAX_SOLVE {
        k *= 2;
    }
    let (sw, sh) = (bw.div_ceil(k), bh.div_ceil(k));
    let cell = |i: usize| {
        let (cx, cy) = (wx + (i % sw * k) as i32, wy + (i / sw * k) as i32);
        (cy..(cy + k as i32).min(ey)).flat_map(move |y| (cx..(cx + k as i32).min(ex)).map(move |x| (x, y)))
    };
    let hole = par_map(sw * sh, |i| cell(i).any(|(x, y)| amount(x, y) > 0));
    if hole.iter().all(|v| *v) {
        return src.clone();
    }
    let mut img = par_map(sw * sh, |i| {
        let (mut s, mut n) = ([0.0f32; 4], 0.0);
        for (x, y) in cell(i) {
            let p = to_f32(src.get(x, y));
            for c in 0..4 {
                s[c] += p[c];
            }
            n += 1.0;
        }
        s.map(|v| v / n)
    });
    let nnf = complete(&mut img, &hole, sw, sh);
    let mut out = src.clone();
    for y in y0 as i32..y1 as i32 {
        for x in x0..x1 {
            let a = amount(x, y);
            if a == 0 {
                continue;
            }
            let (px, py) = ((x - wx) as usize, (y - wy) as usize);
            let i = py / k * sw + px / k;
            let new = match &nnf {
                // full-size pixels from where the small copy found them
                Some(m) if k > 1 => {
                    let s = m[i] as usize;
                    to_f32(src.get((wx + (s % sw * k + px % k) as i32).min(ex - 1), (wy + (s / sw * k + py % k) as i32).min(ey - 1)))
                }
                _ => img[i],
            };
            out.set(x, y, from_f32(lerp(to_f32(src.get(x, y)), new, a as f32 / ONE as f32)));
        }
    }
    out
}

/// What a healing stroke leaves: `before` is the layer before the stroke, `cover` how much of
/// each pixel the brush covered (0..=1) inside `b` = `[x0, y0, x1, y1)`. With `off` the texture
/// comes from there (the healing brush), without it from around the stroke (spot healing).
/// Returns the pixels to write.
pub fn heal_stroke(before: &(dyn Fn(i32, i32) -> crate::pixel::Px + Sync), cover: &(dyn Fn(i32, i32) -> f32 + Sync), b: [i32; 4], off: Option<(i32, i32)>, w: u32, h: u32) -> Vec<(i32, i32, crate::pixel::Px)> {
    let (w, h) = (w as i32, h as i32);
    let b = [b[0].max(0), b[1].max(0), b[2].min(w), b[3].min(h)];
    if b[0] >= b[2] || b[1] >= b[3] {
        return Vec::new();
    }
    let [x0, y0, x1, y1] = match off {
        Some(_) => [(b[0] - 2).max(0), (b[1] - 2).max(0), (b[2] + 2).min(w), (b[3] + 2).min(h)],
        None => window(b, w, h),
    };
    let (bw, bh) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let at = |i: usize| (x0 + (i % bw) as i32, y0 + (i / bw) as i32);
    let cov = par_map(bw * bh, |i| cover(at(i).0, at(i).1));
    let hole: Vec<bool> = cov.iter().map(|v| *v > 0.0).collect();
    let old = par_map(bw * bh, |i| to_f32(before(at(i).0, at(i).1)));
    let mut new = old.clone();
    match off {
        Some((dx, dy)) => {
            let src = par_map(bw * bh, |i| to_f32(before(at(i).0 + dx, at(i).1 + dy)));
            heal(&mut new, &src, &hole, bw, bh);
        }
        None if hole.iter().all(|v| *v) => return Vec::new(),
        None => {
            complete(&mut new, &hole, bw, bh);
        }
    }
    (0..bw * bh).filter(|&i| hole[i]).map(|i| (at(i).0, at(i).1, from_f32(lerp(old[i], new[i], cov[i].min(1.0))))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::{from_rgba8, to_rgba8, Px};

    fn picture(w: i32, h: i32, f: impl Fn(i32, i32) -> [u8; 4]) -> ColorMap {
        let mut m = ColorMap::new();
        for y in 0..h {
            for x in 0..w {
                m.set(x, y, from_rgba8(f(x, y)));
            }
        }
        m
    }

    fn error(a: &ColorMap, b: &ColorMap, r: [i32; 4]) -> f64 {
        let (mut s, mut n) = (0.0, 0.0);
        for y in r[1]..r[3] {
            for x in r[0]..r[2] {
                let (p, q) = (to_rgba8(a.get(x, y)), to_rgba8(b.get(x, y)));
                s += (0..4).map(|c| (p[c] as f64 - q[c] as f64).abs()).sum::<f64>() / 4.0;
                n += 1.0;
            }
        }
        s / n
    }

    fn select(r: [i32; 4]) -> impl Fn(i32, i32) -> u32 + Sync {
        move |x, y| if x >= r[0] && x < r[2] && y >= r[1] && y < r[3] { ONE } else { 0 }
    }

    #[test]
    fn fill_continues_a_pattern_over_an_object() {
        let brick = |x: i32, y: i32| {
            let shift = if y / 12 % 2 == 0 { 0 } else { 10 };
            if y % 12 < 2 || (x + shift) % 20 < 2 { [230, 225, 210, 255] } else { [160, 70, 50, 255] }
        };
        let clean = picture(220, 200, brick);
        let r = [80, 70, 135, 120];
        let sel = select(r);
        let dirty = picture(220, 200, |x, y| if sel(x, y) > 0 { [0, 0, 255, 255] } else { brick(x, y) });
        let out = content_aware_fill(&dirty, 220, 200, &sel);
        let e = error(&out, &clean, r);
        assert!(e < 8.0, "mean error {e}");
        // nothing outside the selection changes
        assert_eq!(error(&out, &dirty, [0, 0, 220, 70]), 0.0);
    }

    #[test]
    fn half_transparent_colour_stays_as_it_is() {
        let pic = picture(120, 120, |_, _| [200, 100, 50, 128]);
        let out = content_aware_fill(&pic, 120, 120, &select([40, 40, 80, 80]));
        assert!(error(&out, &pic, [0, 0, 120, 120]) < 1.0);
    }

    #[test]
    fn nothing_or_everything_selected_changes_nothing() {
        let pic = picture(64, 64, |x, y| [x as u8, y as u8, 0, 255]);
        for a in [0, ONE] {
            let out = content_aware_fill(&pic, 64, 64, &|_, _| a);
            assert_eq!(error(&out, &pic, [0, 0, 64, 64]), 0.0);
        }
    }

    #[test]
    fn a_huge_hole_is_filled() {
        let stripes = |x: i32, _: i32| if x / 16 % 2 == 0 { [250, 250, 250, 255] } else { [20, 20, 20, 255] };
        let clean = picture(2600, 2000, stripes);
        let r = [600, 400, 2000, 1500];
        let sel = select(r);
        let dirty = picture(2600, 2000, |x, y| if sel(x, y) > 0 { [255, 0, 0, 255] } else { stripes(x, y) });
        let t = std::time::Instant::now();
        let out = content_aware_fill(&dirty, 2600, 2000, &sel);
        eprintln!("huge fill: {:?}", t.elapsed());
        let e = error(&out, &clean, r);
        assert!(e < 25.0, "mean error {e}");
    }

    #[test]
    fn healing_takes_texture_from_the_source_and_light_from_the_place() {
        // a fine texture, brighter to the right; the source lies in the dark part
        let tex = |x: i32, y: i32| if (x + y) % 4 < 2 { 12i32 } else { -12 };
        let clean = |x: i32, y: i32| {
            let v = (60 + x / 2 + tex(x, y)).clamp(0, 255) as u8;
            [v, v, v, 255]
        };
        let spot = |x: i32, y: i32| (x - 220).pow(2) + (y - 60).pow(2) < 100;
        let pic = picture(300, 120, |x, y| if spot(x, y) { [255, 0, 0, 255] } else { clean(x, y) });
        let before = |x: i32, y: i32| -> Px { pic.get(x, y) };
        let cover = |x: i32, y: i32| if (x - 220).pow(2) + (y - 60).pow(2) < 225 { 1.0 } else { 0.0 };
        for off in [Some((-160, 0)), None] {
            let mut out = pic.clone();
            for (x, y, p) in heal_stroke(&before, &cover, [205, 45, 236, 76], off, 300, 120) {
                out.set(x, y, p);
            }
            let e = error(&out, &picture(300, 120, clean), [205, 45, 236, 76]);
            assert!(e < 9.0, "{off:?}: mean error {e}");
        }
    }
}
