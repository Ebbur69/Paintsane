//! Слои коррекции (Clip Studio Paint, Photoshop): параметры вместо пикселей; меняют цвет всего,
//! что ниже в своей папке (с обтравкой — только слой под собой). Цвет — прямой (не
//! предумноженный), альфа не меняется; маска, непрозрачность и режим — как у обычного слоя.

use crate::curve::PressureCurve;
use crate::filters::{BrightnessContrast, HueSaturation, Levels};
use crate::pixel::Px;

/// Узел карты градиента: место 0..=1 (от тёмного к светлому) и цвет.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub at: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub enum Adjust {
    /// Карта градиента: яркость → цвет по узлам.
    GradientMap(Vec<Stop>),
    Levels(Levels),
    HueSaturation(HueSaturation),
    BrightnessContrast(BrightnessContrast),
    /// Инверсия.
    Invert,
    /// Постеризация: уровней на канал (2–64).
    Posterize(u8),
    /// Порог (двоичный): яркость выше — белое, ниже — чёрное (1–255).
    Threshold(u8),
    /// Curve of all three channels.
    Curves(PressureCurve),
    /// Colour balance: cyan–red, magenta–green, yellow–blue (−100…100) in shadows, midtones, highlights.
    ColorBalance([[i32; 3]; 3]),
    /// Vibrance (−100…100): saturation, dull colours first.
    Vibrance(i32),
}

impl Adjust {
    /// Карта градиента по умолчанию — от чёрного к белому.
    pub fn gradient_default() -> Adjust {
        Adjust::GradientMap(vec![Stop { at: 0.0, color: [0, 0, 0] }, Stop { at: 1.0, color: [255, 255, 255] }])
    }

    /// Цвет точки градиента на месте `t` 0..=1.
    pub fn gradient_at(stops: &[Stop], t: f32) -> [f32; 3] {
        let f = |c: [u8; 3]| c.map(|v| v as f32 / 255.0);
        match stops {
            [] => [t; 3],
            [s] => f(s.color),
            _ => {
                let k = stops.iter().position(|s| s.at >= t).unwrap_or(stops.len());
                if k == 0 {
                    return f(stops[0].color);
                }
                if k == stops.len() {
                    return f(stops[k - 1].color);
                }
                let (a, b) = (stops[k - 1], stops[k]);
                let u = if b.at > a.at { (t - a.at) / (b.at - a.at) } else { 1.0 };
                let (ca, cb) = (f(a.color), f(b.color));
                [ca[0] + (cb[0] - ca[0]) * u, ca[1] + (cb[1] - ca[1]) * u, ca[2] + (cb[2] - ca[2]) * u]
            }
        }
    }

    /// Точка (предумноженная, единица `ONE`) после коррекции.
    pub fn apply(&self, p: Px) -> Px {
        if p[3] == 0 {
            return p;
        }
        let straight = |p: Px| {
            let a = p[3] as f32;
            ([p[0] as f32 / a, p[1] as f32 / a, p[2] as f32 / a], a)
        };
        let pack = |c: [f32; 3], a: f32| -> Px {
            let q = |v: f32| (v.clamp(0.0, 1.0) * a + 0.5) as u16;
            [q(c[0]), q(c[1]), q(c[2]), a as u16]
        };
        match self {
            Adjust::Levels(l) => l.apply(p),
            Adjust::HueSaturation(h) => h.apply(p),
            Adjust::BrightnessContrast(b) => b.apply(p),
            Adjust::GradientMap(stops) => {
                let (c, a) = straight(p);
                let luma = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
                pack(Self::gradient_at(stops, luma.clamp(0.0, 1.0)), a)
            }
            Adjust::Invert => {
                let (c, a) = straight(p);
                pack(c.map(|v| 1.0 - v), a)
            }
            Adjust::Posterize(n) => {
                let n = (*n).clamp(2, 64) as f32 - 1.0;
                let (c, a) = straight(p);
                pack(c.map(|v| (v * n).round() / n), a)
            }
            Adjust::Threshold(t) => {
                let (c, a) = straight(p);
                let luma = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
                let v = if luma * 255.0 >= *t as f32 { 1.0 } else { 0.0 };
                pack([v; 3], a)
            }
            Adjust::Curves(c) => crate::filters::curves(c, p),
            Adjust::ColorBalance(b) => {
                let (c, a) = straight(p);
                let luma = |c: [f32; 3]| c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
                let l = luma(c).clamp(0.0, 1.0);
                let w = [(1.0 - l) * (1.0 - l), 2.0 * l * (1.0 - l), l * l];
                let moved: [f32; 3] = std::array::from_fn(|i| c[i] + (0..3).map(|k| b[k][i] as f32 / 100.0 * w[k]).sum::<f32>() * 0.5);
                // the colour changes, the lightness does not
                let d = luma(c) - luma(moved);
                pack(moved.map(|v| v + d), a)
            }
            Adjust::Vibrance(v) => {
                let (c, a) = straight(p);
                let l = c[0] * 0.299 + c[1] * 0.587 + c[2] * 0.114;
                let sat = c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
                let k = 1.0 + *v as f32 / 100.0 * if *v > 0 { 1.5 * (1.0 - sat) } else { 1.0 };
                pack(c.map(|v| l + (v - l) * k), a)
            }
        }
    }

    /// Текст для блока файла: вид и числа через пробел.
    pub fn to_text(&self) -> String {
        match self {
            Adjust::GradientMap(stops) => {
                let mut s = String::from("gradient");
                for st in stops {
                    s += &format!(" {} {} {} {}", st.at, st.color[0], st.color[1], st.color[2]);
                }
                s
            }
            Adjust::Levels(l) => format!("levels {} {} {} {} {}", l.in_black, l.in_white, l.gamma, l.out_black, l.out_white),
            Adjust::HueSaturation(h) => format!("hue {} {} {} {}", h.hue, h.saturation, h.luminance, h.colorize as u8),
            Adjust::BrightnessContrast(b) => format!("bright {} {} {}", b.brightness, b.contrast, b.depth),
            Adjust::Invert => "invert".into(),
            Adjust::Posterize(n) => format!("posterize {n}"),
            Adjust::Threshold(t) => format!("threshold {t}"),
            Adjust::Curves(c) => format!("curves {} {} {} {}", c.points[0][0], c.points[0][1], c.points[1][0], c.points[1][1]),
            Adjust::ColorBalance(b) => format!("balance {}", b.iter().flatten().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")),
            Adjust::Vibrance(v) => format!("vibrance {v}"),
        }
    }

    pub fn from_text(s: &str) -> Option<Adjust> {
        let mut it = s.split_ascii_whitespace();
        let kind = it.next()?;
        let nums: Vec<f64> = it.map(|v| v.parse::<f64>().ok().filter(|x| x.is_finite())).collect::<Option<_>>()?;
        let u8_at = |i: usize| nums.get(i).map(|v| v.clamp(0.0, 255.0) as u8);
        let i32_at = |i: usize, lim: i32| nums.get(i).map(|v| (*v as i32).clamp(-lim, lim));
        Some(match kind {
            "gradient" => {
                let mut stops: Vec<Stop> = nums
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .take(64)
                    .map(|c| Stop { at: (c[0] as f32).clamp(0.0, 1.0), color: [c[1], c[2], c[3]].map(|v| v.clamp(0.0, 255.0) as u8) })
                    .collect();
                stops.sort_by(|a, b| a.at.total_cmp(&b.at));
                Adjust::GradientMap(stops)
            }
            "levels" => Adjust::Levels(Levels { in_black: u8_at(0)?, in_white: u8_at(1)?, gamma: nums.get(2)?.clamp(0.1, 10.0), out_black: u8_at(3)?, out_white: u8_at(4)? }),
            "hue" => Adjust::HueSaturation(HueSaturation { hue: i32_at(0, 180)?, saturation: i32_at(1, 100)?, luminance: i32_at(2, 100)?, colorize: nums.get(3).is_some_and(|v| *v != 0.0) }),
            "bright" => Adjust::BrightnessContrast(BrightnessContrast { brightness: i32_at(0, 100)?, contrast: i32_at(1, 100)?, depth: i32_at(2, 100)? }),
            "invert" => Adjust::Invert,
            "posterize" => Adjust::Posterize(u8_at(0)?.clamp(2, 64)),
            "threshold" => Adjust::Threshold(u8_at(0)?.max(1)),
            "curves" => {
                let at = |i: usize| nums.get(i).map(|v| v.clamp(0.0, 1.0) as f32);
                Adjust::Curves(PressureCurve { points: [[at(0)?, at(1)?], [at(2)?, at(3)?]] })
            }
            "balance" => {
                let mut b = [[0; 3]; 3];
                for (i, v) in b.iter_mut().flatten().enumerate() {
                    *v = i32_at(i, 100)?;
                }
                Adjust::ColorBalance(b)
            }
            "vibrance" => Adjust::Vibrance(i32_at(0, 100)?),
            _ => return None,
        })
    }
}

/// Коррекция плитки (предумноженные точки в долях единицы).
pub fn apply_buf(a: &Adjust, buf: &mut [[f32; 4]]) {
    for px in buf.iter_mut() {
        if px[3] > 0.0 {
            *px = crate::pixel::to_f32(a.apply(crate::pixel::from_f32(*px)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixel::ONE;

    #[test]
    fn gradient_map_and_text_round_trip() {
        let g = Adjust::GradientMap(vec![Stop { at: 0.0, color: [0, 0, 255] }, Stop { at: 1.0, color: [255, 255, 0] }]);
        // белое → жёлтое, чёрное → синее, половина прозрачности сохраняется
        let half = ONE / 2;
        let w = g.apply([half as u16; 4]);
        assert_eq!((w[0], w[1], w[2], w[3]), (half as u16, half as u16, 0, half as u16));
        let k = g.apply([0, 0, 0, ONE as u16]);
        assert_eq!((k[0], k[2]), (0, ONE as u16));
        for a in [Adjust::Curves(PressureCurve { points: [[0.25, 0.1], [0.75, 0.9]] }), Adjust::ColorBalance([[1, -2, 3], [40, 0, -100], [7, 8, 9]]), Adjust::Vibrance(-35), g, Adjust::Levels(Levels { in_black: 10, in_white: 200, gamma: 1.5, out_black: 5, out_white: 250 }), Adjust::Invert, Adjust::Posterize(4), Adjust::Threshold(128), Adjust::HueSaturation(HueSaturation { hue: 30, saturation: -20, luminance: 5, colorize: true }), Adjust::BrightnessContrast(BrightnessContrast { brightness: 10, contrast: -5, depth: 0 })] {
            assert_eq!(Adjust::from_text(&a.to_text()), Some(a));
        }
        assert_eq!(Adjust::from_text("levels 1 2"), None);
        // balance: neutral settings change nothing; red in the midtones warms grey, half alpha stays
        let grey = [half as u16 / 2, half as u16 / 2, half as u16 / 2, half as u16];
        assert_eq!(Adjust::ColorBalance([[0; 3]; 3]).apply(grey), grey);
        assert_eq!(Adjust::Vibrance(80).apply(grey), grey);
        let warm = Adjust::ColorBalance([[0; 3], [100, 0, 0], [0; 3]]).apply(grey);
        assert!(warm[0] > grey[0] + 1000 && warm[2] < grey[2] && warm[3] == grey[3]);
        assert_eq!(Adjust::from_text("что-то"), None);
    }
}
