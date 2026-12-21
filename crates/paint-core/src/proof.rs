//! Soft proof: how the picture's colours come out in four-colour offset print on coated paper.
//!
//! Not an ICC profile: a Neugebauer model from the solid ink colours of ISO 12647-2 (Fogra 39,
//! approximate Lab values, D50), so it shows which colours print cannot reach and where they go.
//! Colours within the inks' reach stay as they are; the others go to the nearest printable one.

use std::sync::OnceLock;

type V3 = [f64; 3];
const WHITE: V3 = [0.96422, 1.0, 0.82521];
/// Lab of each ink combination: bit 0 cyan, 1 magenta, 2 yellow, 3 black.
const INKS: [V3; 16] = [
    [95.0, 0.0, -2.0], [55.0, -37.0, -50.0], [48.0, 74.0, -3.0], [24.0, 22.0, -46.0],
    [89.0, -5.0, 93.0], [50.0, -65.0, 27.0], [47.0, 68.0, 48.0], [23.0, 0.0, 0.0],
    [16.0, 0.0, 0.0], [13.0, -3.0, -5.0], [13.0, 6.0, -1.0], [10.0, 2.0, -5.0],
    [15.0, -1.0, 5.0], [12.0, -5.0, 2.0], [12.0, 5.0, 3.0], [9.0, 0.0, 0.0],
];
/// Yule–Nielsen factor: light spreads in the paper.
const YN: f64 = 2.0;
/// Colour table size per channel.
const N: usize = 25;
/// Colours that move further than this (ΔE) are marked as out of print's reach.
const WARN: f32 = 6.0;

fn lab_to_xyz([l, a, b]: V3) -> V3 {
    let fy = (l + 16.0) / 116.0;
    let f = |t: f64| if t > 6.0 / 29.0 { t * t * t } else { 3.0 * (6.0f64 / 29.0).powi(2) * (t - 4.0 / 29.0) };
    [WHITE[0] * f(fy + a / 500.0), f(fy), WHITE[2] * f(fy - b / 200.0)]
}

fn xyz_to_lab(p: V3) -> V3 {
    let f = |t: f64| if t > (6.0f64 / 29.0).powi(3) { t.cbrt() } else { t / (3.0 * (6.0f64 / 29.0).powi(2)) + 4.0 / 29.0 };
    let [x, y, z] = [0, 1, 2].map(|i| f(p[i] / WHITE[i]));
    [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
}

fn rgb_to_xyz(c: V3) -> V3 {
    let [r, g, b] = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    [0.4360747 * r + 0.3850649 * g + 0.1430804 * b, 0.2225045 * r + 0.7168786 * g + 0.0606169 * b, 0.0139322 * r + 0.0971045 * g + 0.7141733 * b]
}

fn xyz_to_rgb([x, y, z]: V3) -> V3 {
    [3.1338561 * x - 1.6168667 * y - 0.4906146 * z, -0.9787684 * x + 1.9161415 * y + 0.0334540 * z, 0.0719453 * x - 0.2289914 * y + 1.4052427 * z]
        .map(|v| {
            let v = v.clamp(0.0, 1.0);
            if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
        })
}

struct Press {
    /// The ink combinations in XYZ, to the power 1/`YN`.
    inks: [V3; 16],
    paper: V3,
    black: V3,
}

impl Press {
    fn new() -> Self {
        Self { inks: INKS.map(|l| lab_to_xyz(l).map(|v| v.powf(1.0 / YN))), paper: lab_to_xyz(INKS[0]), black: lab_to_xyz(INKS[15]) }
    }

    /// Printed colour of the ink amounts, XYZ.
    fn print(&self, ink: [f64; 4]) -> V3 {
        let mut s = [0.0; 3];
        for (k, p) in self.inks.iter().enumerate() {
            let w: f64 = (0..4).map(|i| if k >> i & 1 == 1 { ink[i] } else { 1.0 - ink[i] }).product();
            for c in 0..3 {
                s[c] += p[c] * w;
            }
        }
        s.map(|v| v.powf(YN))
    }

    /// The same with paper as white and the darkest print as black, as the eye adapts.
    fn relative(&self, xyz: V3) -> V3 {
        std::array::from_fn(|c| (xyz[c] - self.black[c]) / (self.paper[c] - self.black[c]) * WHITE[c])
    }

    /// Ink amounts whose print is closest to `want` (Lab): damped least squares within 0..=1.
    fn closest(&self, want: V3, start: [f64; 4]) -> ([f64; 4], f64) {
        // lightness and hue are kept before saturation
        let chroma = want[1].hypot(want[2]);
        let (hc, hs) = if chroma > 1e-6 { (want[1] / chroma, want[2] / chroma) } else { (1.0, 0.0) };
        let miss = |ink: [f64; 4]| {
            let l = xyz_to_lab(self.relative(self.print(ink)));
            let (da, db) = (l[1] - want[1], l[2] - want[2]);
            [l[0] - want[0], 0.7 * (da * hc + db * hs), 1.3 * (db * hc - da * hs)]
        };
        let norm = |e: V3| e.iter().map(|v| v * v).sum::<f64>();
        let mut ink = start;
        let mut e = miss(ink);
        let mut damp = 1.0;
        for _ in 0..40 {
            if norm(e) < 1e-3 {
                break;
            }
            let mut j = [[0.0; 4]; 3];
            for i in 0..4 {
                let d = if ink[i] > 0.5 { -1e-4 } else { 1e-4 };
                let mut q = ink;
                q[i] += d;
                let f = miss(q);
                for r in 0..3 {
                    j[r][i] = (f[r] - e[r]) / d;
                }
            }
            let grad: [f64; 4] = std::array::from_fn(|i| (0..3).map(|r| j[r][i] * e[r]).sum());
            // an ink at its limit that should go past it stays there
            let free: [bool; 4] = std::array::from_fn(|i| !(ink[i] <= 0.0 && grad[i] > 0.0 || ink[i] >= 1.0 && grad[i] < 0.0));
            let mut m = [[0.0; 5]; 4];
            for a in 0..4 {
                for b in 0..4 {
                    if free[a] && free[b] {
                        m[a][b] = (0..3).map(|r| j[r][a] * j[r][b]).sum();
                    }
                }
                m[a][a] += if free[a] { damp } else { 1.0 };
                m[a][4] = if free[a] { -grad[a] } else { 0.0 };
            }
            for a in 0..4 {
                let p = m[a][a];
                for b in a + 1..4 {
                    let k = m[b][a] / p;
                    for c in a..5 {
                        m[b][c] -= k * m[a][c];
                    }
                }
            }
            let mut step = [0.0; 4];
            for a in (0..4).rev() {
                step[a] = (m[a][4] - (a + 1..4).map(|b| m[a][b] * step[b]).sum::<f64>()) / m[a][a];
            }
            let next: [f64; 4] = std::array::from_fn(|i| (ink[i] + step[i]).clamp(0.0, 1.0));
            let f = miss(next);
            if norm(f) < norm(e) {
                (ink, e) = (next, f);
                damp = (damp * 0.3).max(1e-3);
            } else {
                damp *= 6.0;
                if damp > 1e9 {
                    break;
                }
            }
        }
        (ink, norm(e).sqrt())
    }
}

/// Per colour: as seen with eyes used to the paper, with paper and ink as they are, distance ΔE.
type Entry = [f32; 7];

fn table() -> &'static Vec<Entry> {
    static T: OnceLock<Vec<Entry>> = OnceLock::new();
    T.get_or_init(|| {
        let press = Press::new();
        let press = &press;
        let row = move |r: usize| {
            let mut out = Vec::with_capacity(N * N);
            for g in 0..N {
                for b in 0..N {
                    let rgb = [r, g, b].map(|v| v as f64 / (N - 1) as f64);
                    let want = xyz_to_lab(rgb_to_xyz(rgb));
                    let k = 1.0 - rgb.iter().cloned().fold(0.0, f64::max);
                    let (ink, de) = [[1.0 - rgb[0], 1.0 - rgb[1], 1.0 - rgb[2], 0.0], [1.0 - rgb[0] - k, 1.0 - rgb[1] - k, 1.0 - rgb[2] - k, k * 0.8]]
                        .into_iter()
                        .map(|s| press.closest(want, s.map(|v| v.clamp(0.02, 0.98))))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap();
                    let xyz = press.print(ink);
                    // reachable colours stay exactly as they are
                    let rel = if de < 0.5 { rgb } else { xyz_to_rgb(press.relative(xyz)) };
                    let abs = xyz_to_rgb(xyz);
                    out.push([rel[0], rel[1], rel[2], abs[0], abs[1], abs[2], de].map(|v| v as f32));
                }
            }
            out
        };
        let threads = crate::threads().clamp(1, N);
        crate::par::scope(|scope| {
            let parts: Vec<_> = (0..N).step_by(N.div_ceil(threads)).map(|a| scope.spawn(move || (a..(a + N.div_ceil(threads)).min(N)).flat_map(row).collect::<Vec<_>>())).collect();
            parts.into_iter().flat_map(|h| h.join().unwrap()).collect()
        })
    })
}

/// How the proof is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Proof {
    /// Paper and ink as they are: the white is the paper's, black is not fully black.
    pub paper: bool,
    /// Colours that print cannot reach are shown grey.
    pub warn: bool,
}

impl Proof {
    pub fn apply(&self, c: [u8; 3]) -> [u8; 3] {
        let t = table();
        let at = c.map(|v| v as f32 * (N - 1) as f32 / 255.0);
        let i = at.map(|v| (v as usize).min(N - 2));
        let f: [f32; 3] = std::array::from_fn(|k| at[k] - i[k] as f32);
        let mut s = [0.0f32; 7];
        for k in 0..8 {
            let b = [k >> 2 & 1, k >> 1 & 1, k & 1];
            let w: f32 = (0..3).map(|n| if b[n] == 1 { f[n] } else { 1.0 - f[n] }).product();
            let e = &t[((i[0] + b[0]) * N + i[1] + b[1]) * N + i[2] + b[2]];
            for (v, q) in s.iter_mut().zip(e) {
                *v += q * w;
            }
        }
        if self.warn && s[6] > WARN {
            return [128; 3];
        }
        let o = if self.paper { 3 } else { 0 };
        [s[o], s[o + 1], s[o + 2]].map(|v| (v * 255.0 + 0.5) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn printable_colours_stay_and_vivid_ones_move() {
        let p = Proof::default();
        for c in [[255, 255, 255], [0, 0, 0], [128, 128, 128], [200, 150, 120], [90, 110, 80]] {
            let q = p.apply(c);
            assert!((0..3).all(|i| q[i].abs_diff(c[i]) <= 4), "{c:?} → {q:?}");
        }
        for c in [[0, 0, 255], [0, 255, 0], [0, 255, 255], [255, 0, 255]] {
            let q = p.apply(c);
            assert!((0..3).any(|i| q[i].abs_diff(c[i]) > 30), "{c:?} → {q:?}");
            assert_eq!(Proof { warn: true, ..p }.apply(c), [128; 3]);
        }
        assert_ne!(Proof { warn: true, ..p }.apply([200, 150, 120]), [128; 3]);
    }

    #[test]
    fn paper_is_not_white_and_ink_not_black() {
        let p = Proof { paper: true, warn: false };
        let (w, k) = (p.apply([255; 3]), p.apply([0; 3]));
        assert!(w[0] < 250 && w[0] > 225, "{w:?}");
        assert!(k[0] > 15 && k[0] < 60, "{k:?}");
    }

    #[test]
    fn neighbouring_colours_stay_neighbours() {
        let p = Proof::default();
        for (a, b) in [([0u8, 0, 255], [255u8, 0, 255]), ([0, 255, 0], [255, 255, 0]), ([0, 0, 0], [0, 0, 255])] {
            let mut last = p.apply(a);
            for i in 1..=255u32 {
                let c = std::array::from_fn(|k| ((a[k] as u32 * (255 - i) + b[k] as u32 * i) / 255) as u8);
                let q = p.apply(c);
                assert!((0..3).all(|k| q[k].abs_diff(last[k]) < 12), "{c:?}: {last:?} → {q:?}");
                last = q;
            }
        }
    }
}
