//! Paint mixed as pigments, not as light: blue and yellow make green, as on a palette.
//!
//! Each colour is given a reflectance spectrum (16 bands, 400–700 nm), made of smooth spectra of
//! the RGB primaries and secondaries the way a colour splits into white, one secondary and one
//! primary. Spectra mix by Kubelka–Munk: per band the ratio of absorption to scattering,
//! `K/S = (1 − R)² / 2R`, is averaged by the paints' amounts and turned back into a reflectance.
//! The result is seen through the CIE 1931 observer (Wyman, Sloan and Shirley's analytic fit)
//! under an even light, scaled so that a white spectrum is RGB white.
//!
//! The spectra of the primaries are not measured pigments: each is the smoothest spectrum (in
//! 0..1) that looks like its colour, found once on first use.

use std::sync::OnceLock;

const BANDS: usize = 16;

fn wavelength(i: usize) -> f64 {
    400.0 + 20.0 * i as f64
}

/// A piecewise Gaussian: width `a` below the centre, `b` above.
fn lobe(l: f64, mu: f64, a: f64, b: f64) -> f64 {
    let s = if l < mu { a } else { b };
    (-0.5 * ((l - mu) / s).powi(2)).exp()
}

/// The CIE 1931 colour matching functions at wavelength `l` (nm).
fn cmf(l: f64) -> [f64; 3] {
    let x = 1.056 * lobe(l, 599.8, 37.9, 31.0) + 0.362 * lobe(l, 442.0, 16.0, 26.7) - 0.065 * lobe(l, 501.1, 20.4, 26.2);
    let y = 0.821 * lobe(l, 568.8, 46.9, 40.5) + 0.286 * lobe(l, 530.9, 16.3, 31.1);
    let z = 1.217 * lobe(l, 437.0, 11.8, 36.0) + 0.681 * lobe(l, 459.0, 26.0, 13.8);
    [x, y, z]
}

struct Model {
    /// Spectrum → linear RGB, one row per channel (white spectrum → 1, 1, 1).
    to_rgb: [[f64; BANDS]; 3],
    /// Spectra of red, green, blue, cyan, magenta, yellow.
    basis: [[f64; BANDS]; 6],
}

fn model() -> &'static Model {
    static M: OnceLock<Model> = OnceLock::new();
    M.get_or_init(|| {
        // XYZ → linear sRGB
        const XYZ_RGB: [[f64; 3]; 3] = [[3.2406, -1.5372, -0.4986], [-0.9689, 1.8758, 0.0415], [0.0557, -0.2040, 1.0570]];
        let mut to_rgb = [[0.0; BANDS]; 3];
        for i in 0..BANDS {
            let c = cmf(wavelength(i));
            for ch in 0..3 {
                to_rgb[ch][i] = XYZ_RGB[ch][0] * c[0] + XYZ_RGB[ch][1] * c[1] + XYZ_RGB[ch][2] * c[2];
            }
        }
        // white (reflects everything) is white
        for row in &mut to_rgb {
            let s: f64 = row.iter().sum();
            for v in row.iter_mut() {
                *v /= s;
            }
        }
        let targets = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 0.0]];
        let basis = targets.map(|t| smoothest(&to_rgb, t));
        Model { to_rgb, basis }
    })
}

/// The smoothest spectrum in 0..1 whose colour is nearest `target` (linear RGB): least squares
/// on the colour with a penalty on the slope, by projected gradient steps.
fn smoothest(to_rgb: &[[f64; BANDS]; 3], target: [f64; 3]) -> [f64; BANDS] {
    let mut s = [0.5; BANDS];
    let rate = 0.6;
    for _ in 0..6000 {
        let mut grad = [0.0; BANDS];
        for ch in 0..3 {
            let got: f64 = (0..BANDS).map(|i| to_rgb[ch][i] * s[i]).sum();
            let e = got - target[ch];
            for i in 0..BANDS {
                grad[i] += 2.0 * e * to_rgb[ch][i] * BANDS as f64;
            }
        }
        for i in 0..BANDS {
            let left = if i > 0 { s[i] - s[i - 1] } else { 0.0 };
            let right = if i + 1 < BANDS { s[i] - s[i + 1] } else { 0.0 };
            grad[i] += 0.004 * (left + right);
        }
        for i in 0..BANDS {
            s[i] = (s[i] - rate * grad[i] / BANDS as f64).clamp(0.0, 1.0);
        }
    }
    s
}

fn to_linear(c: f64) -> f64 {
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(c: f64) -> f64 {
    let c = c.clamp(0.0, 1.0);
    if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 }
}

/// The reflectance spectrum of an sRGB colour (0..1).
pub fn spectrum(rgb: [f64; 3]) -> [f64; BANDS] {
    let m = model();
    let mut c = rgb.map(to_linear);
    let w = c[0].min(c[1]).min(c[2]);
    for v in &mut c {
        *v -= w;
    }
    let mut s = [w; BANDS];
    let mut add = |k: usize, amount: f64| {
        if amount > 0.0 {
            for i in 0..BANDS {
                s[i] += m.basis[k][i] * amount;
            }
        }
    };
    // what is left is at most two channels: their common part is a secondary, the rest a primary
    let cyan = c[1].min(c[2]);
    let magenta = c[0].min(c[2]);
    let yellow = c[0].min(c[1]);
    add(3, cyan);
    add(4, magenta);
    add(5, yellow);
    add(0, c[0] - magenta - yellow);
    add(1, c[1] - cyan - yellow);
    add(2, c[2] - cyan - magenta);
    // no paint is perfectly black: a little light comes back, or black would swallow all
    s.map(|v| v.clamp(0.003, 1.0))
}

/// The sRGB colour (0..1) of a reflectance spectrum.
pub fn colour(s: &[f64; BANDS]) -> [f64; 3] {
    let m = model();
    [0, 1, 2].map(|ch| to_srgb((0..BANDS).map(|i| m.to_rgb[ch][i] * s[i]).sum()))
}

fn ks(r: f64) -> f64 {
    let r = r.clamp(1e-4, 1.0);
    (1.0 - r) * (1.0 - r) / (2.0 * r)
}

fn reflectance(ks: f64) -> f64 {
    1.0 + ks - (ks * ks + 2.0 * ks).sqrt()
}

/// Paints mixed by their amounts (sRGB 0..1, any positive weights).
///
/// The weighting by lightness follows spectral.js (Ronald van Wijnen, MIT), its idea, not its code.
pub fn mix_many(paints: &[([f64; 3], f64)]) -> [f64; 3] {
    // a dark paint's pigment is strong: by amount alone it swallows a light one. Light paints
    // scatter more (titanium white covers): each paint's share is weighted by its lightness
    let weight = |rgb: &[f64; 3], w: f64| {
        let y = 0.2126 * to_linear(rgb[0]) + 0.7152 * to_linear(rgb[1]) + 0.0722 * to_linear(rgb[2]);
        w.max(0.0) * w.max(0.0) * y.max(0.01)
    };
    let total: f64 = paints.iter().map(|p| weight(&p.0, p.1)).sum();
    if total <= 0.0 {
        return paints.first().map_or([0.0; 3], |p| p.0);
    }
    let mut k = [0.0; BANDS];
    for (rgb, w) in paints {
        let s = spectrum(*rgb);
        let c = weight(rgb, *w) / total;
        for i in 0..BANDS {
            k[i] += ks(s[i]) * c;
        }
    }
    colour(&k.map(reflectance))
}

/// `a` with a share `t` (0..1) of `b` mixed in, as paints.
pub fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    let t = t.clamp(0.0, 1.0);
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    mix_many(&[(a, 1.0 - t), (b, t)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_come_back() {
        for c in [[1.0, 1.0, 1.0], [0.8, 0.2, 0.1], [0.1, 0.3, 0.8], [0.9, 0.85, 0.1], [0.5, 0.5, 0.5]] {
            let back = colour(&spectrum(c));
            for i in 0..3 {
                assert!((back[i] - c[i]).abs() < 0.12, "{c:?} → {back:?}");
            }
        }
    }

    #[test]
    fn blue_and_yellow_make_green() {
        let g = mix([0.05, 0.15, 0.75], [0.95, 0.85, 0.05], 0.5);
        assert!(g[1] > g[0] && g[1] > g[2], "{g:?}");
    }

    #[test]
    fn white_lightens() {
        let p = mix([0.7, 0.1, 0.1], [1.0, 1.0, 1.0], 0.5);
        assert!(p[1] > 0.2 && p[0] > 0.7, "{p:?}");
    }
}

