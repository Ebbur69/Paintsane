//! Real brushes: the brush shapes, canvas and papers the "Real brushes" use, all made here in
//! code (no pictures from other programs). Their names start with `~`, so `paper::bristle_of`,
//! `paper::texture_of` and `paper::stamp_of` find them before any file.
//!
//! The ideas follow what makes painting programs' natural brushes look real (a brush is a
//! bundle of hairs, each leaving its own trace and its own slightly different paint; the paint
//! runs out along the stroke and the hairs drop out one by one into dry-brush streaks; the
//! canvas weave and paper grain catch the paint), done in our own way.

use crate::paper::PaperTexture;
use crate::stroke::Stamp;

/// The real brushes' own names (for the pickers).
pub const BRISTLES: [&str; 6] = ["~round", "~flat", "~filbert", "~rake", "~fan", "~dry"];
pub const TEXTURES: [&str; 5] = ["~canvas", "~linen", "~paper", "~rough", "~smooth"];
pub const STAMPS: [&str; 2] = ["~knife", "~blade"];

/// A small repeatable random number generator (each brush the same every time).
struct Rng(u64);

impl Rng {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

/// The hairs of a brush (positions in the brush's unit circle; x across the stroke, y along it).
pub fn hairs(name: &str) -> Option<Vec<(f32, f32)>> {
    let mut r = Rng(0x9e37_79b9_7f4a_7c15 ^ name.len() as u64 * 0x1234_5678);
    let out = match name {
        // a round brush: hairs packed in a disc, thicker at the middle
        "~round" => (0..46)
            .map(|i| {
                let a = i as f32 * 2.399_963; // golden angle: evenly packed
                let d = ((i as f32 + 0.5) / 46.0).sqrt() * 0.92;
                (a.cos() * d + r.s() * 0.03, a.sin() * d * 0.9 + r.s() * 0.03)
            })
            .collect(),
        // a flat: a wide band two or three hairs deep
        "~flat" => (0..40)
            .map(|i| {
                let x = (i % 20) as f32 / 19.0 * 1.9 - 0.95;
                let row = (i / 20) as f32;
                (x + r.s() * 0.025, (row - 0.5) * 0.18 + r.s() * 0.05)
            })
            .collect(),
        // a filbert: a flat with a rounded end, the outer hairs shorter (an ellipse)
        "~filbert" => (0..42)
            .map(|i| {
                let x = (i % 21) as f32 / 20.0 * 1.8 - 0.9;
                let depth = (1.0 - x * x).max(0.0).sqrt() * 0.35;
                (x + r.s() * 0.02, r.s() * depth)
            })
            .collect(),
        // a rake: few hairs, spaced, as a split brush or a worn one
        "~rake" => (0..9).map(|i| ((i as f32 / 8.0) * 1.9 - 0.95 + r.s() * 0.03, r.s() * 0.06)).collect(),
        // a fan: a thin arc of hairs
        "~fan" => (0..26)
            .map(|i| {
                let a = (i as f32 / 25.0 - 0.5) * 2.2;
                (a.sin() * 0.95, (1.0 - a.cos()) * 0.4 - 0.2 + r.s() * 0.02)
            })
            .collect(),
        // a dry, splayed brush: clumps of hairs with gaps between
        "~dry" => {
            let mut v = Vec::new();
            for c in 0..7 {
                let cx = (c as f32 / 6.0) * 1.8 - 0.9 + r.s() * 0.08;
                for _ in 0..(2 + (r.f() * 4.0) as usize) {
                    v.push((cx + r.s() * 0.07, r.s() * 0.2));
                }
            }
            v
        }
        _ => return None,
    };
    Some(out)
}

/// The canvas or paper (grey; light is the raised thread or grain that takes paint).
pub fn texture(name: &str) -> Option<PaperTexture> {
    let n = 128usize;
    let mut r = Rng(0x51ed_270b_a5a5_0f0f ^ name.len() as u64);
    let noise: Vec<f32> = (0..n * n).map(|_| r.s()).collect();
    let at = |x: usize, y: usize| noise[(y % n) * n + (x % n)];
    // a soft noise: a little blur of the white noise
    let soft = |x: usize, y: usize| (at(x, y) + at(x + 1, y) + at(x, y + 1) + at(x + n - 1, y) + at(x, y + n - 1)) / 5.0;
    let gray: Vec<u8> = match name {
        // canvas: threads over and under, a coarse weave with a little irregularity
        "~canvas" | "~linen" => {
            let pitch = if name == "~canvas" { 8.0 } else { 5.0 };
            (0..n * n)
                .map(|i| {
                    let (x, y) = ((i % n) as f32, (i / n) as f32);
                    let (cx, cy) = ((x / pitch).floor() as i32, (y / pitch).floor() as i32);
                    let (fx, fy) = ((x / pitch).fract(), (y / pitch).fract());
                    // the thread on top here: warp or weft, alternating like a checkerboard
                    let warp_on_top = (cx + cy) % 2 == 0;
                    let bump = |f: f32| (f * std::f32::consts::PI).sin();
                    let warp = bump(fx);
                    let weft = bump(fy);
                    let top = if warp_on_top { warp * (0.75 + 0.25 * weft) } else { weft * (0.75 + 0.25 * warp) };
                    let v = 0.25 + 0.7 * top + 0.08 * soft(i % n, i / n);
                    (v.clamp(0.0, 1.0) * 255.0) as u8
                })
                .collect()
        }
        // cold-pressed paper: soft bumps at two sizes; rough paper: bigger, deeper ones;
        // smooth (hot-pressed) paper or a primed panel: hardly any
        "~paper" | "~rough" | "~smooth" => {
            let mut v = vec![0.0f32; n * n];
            let octaves: &[(usize, f32)] = match name {
                "~rough" => &[(32, 0.75), (8, 0.35), (2, 0.1)],
                "~smooth" => &[(16, 0.12), (4, 0.06)],
                _ => &[(16, 0.6), (6, 0.3), (2, 0.15)],
            };
            let base = if name == "~smooth" { 0.82 } else { 0.0 };
            for x in v.iter_mut() {
                *x = base;
            }
            for &(scale, amp) in octaves {
                let g = n / scale;
                let grid: Vec<f32> = (0..g * g).map(|_| r.f()).collect();
                for y in 0..n {
                    for x in 0..n {
                        let (gx, gy) = (x as f32 / scale as f32, y as f32 / scale as f32);
                        let (x0, y0) = (gx.floor() as usize % g, gy.floor() as usize % g);
                        let (x1, y1) = ((x0 + 1) % g, (y0 + 1) % g);
                        let (tx, ty) = (gx.fract(), gy.fract());
                        let (tx, ty) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
                        let a = grid[y0 * g + x0] * (1.0 - tx) + grid[y0 * g + x1] * tx;
                        let b = grid[y1 * g + x0] * (1.0 - tx) + grid[y1 * g + x1] * tx;
                        v[y * n + x] += amp * (a * (1.0 - ty) + b * ty);
                    }
                }
            }
            v.iter().map(|&x| ((x / 1.05).clamp(0.0, 1.0) * 255.0) as u8).collect()
        }
        _ => return None,
    };
    Some(PaperTexture { width: n, height: n, gray })
}

/// A brush tip picture.
pub fn stamp(name: &str) -> Option<Stamp> {
    match name {
        // a clean blade: straight edges, soft ends
        "~blade" => {
            let (w, h) = (128usize, 128usize);
            let alpha = (0..w * h)
                .map(|i| {
                    let u = (i % w) as f32 / (w - 1) as f32 * 2.0 - 1.0;
                    let v = (i / w) as f32 / (h - 1) as f32 * 2.0 - 1.0;
                    let ends = ((0.98 - u.abs()) / 0.08).clamp(0.0, 1.0);
                    let edge = ((0.18 - v.abs()) / 0.04).clamp(0.0, 1.0);
                    (ends * edge * 255.0) as u8
                })
                .collect();
            Some(Stamp { width: w, height: h, alpha, color: None })
        }
        // a painting knife: a flat blade, its edge a little ragged where the paint breaks
        "~knife" => {
            let (w, h) = (128usize, 128usize);
            let mut r = Rng(0x6b6e_6966_6521);
            let edge: Vec<f32> = (0..w).map(|_| r.f()).collect();
            let alpha = (0..w * h)
                .map(|i| {
                    let (x, y) = (i % w, i / w);
                    let u = x as f32 / (w - 1) as f32 * 2.0 - 1.0;
                    let v = y as f32 / (h - 1) as f32 * 2.0 - 1.0;
                    // a blade: wide, thin, its trailing edge broken
                    let rag = (edge[x] + edge[(x + 1) % w] + edge[(x + w - 1) % w]) / 3.0;
                    let inside = u.abs() < 0.97 && v > -0.35 && v < 0.2 + rag * 0.15;
                    if !inside {
                        return 0;
                    }
                    let fade = ((0.97 - u.abs()) / 0.06).clamp(0.0, 1.0);
                    (fade * 255.0) as u8
                })
                .collect();
            Some(Stamp { width: w, height: h, alpha, color: None })
        }
        _ => None,
    }
}

/// A number 0..1 for hair `i` of a stroke whose own number is `seed`.
pub fn hash(i: u32, seed: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9e37_79b1) ^ seed.rotate_left(13);
    x ^= x >> 16;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_made() {
        for n in BRISTLES {
            assert!(hairs(n).is_some_and(|h| h.len() >= 5), "{n}");
        }
        for n in TEXTURES {
            let t = texture(n).unwrap();
            assert_eq!(t.gray.len(), t.width * t.height);
        }
        for n in STAMPS {
            assert!(stamp(n).is_some_and(|s| s.alpha.iter().any(|&a| a > 0)), "{n}");
        }
    }
}
