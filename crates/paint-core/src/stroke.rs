//! Штрих: цепочка отпечатков кисти вдоль траектории пера.
//!
//! Пока перо не поднято, штрих копит «покрытие» в отдельной маске. Отпечатки накладываются
//! друг на друга как полупрозрачные слои; непрозрачность каждого подобрана так, чтобы вдоль оси
//! мазка получалась заданная плотность (так устроено в образце). Сверх этой плотности маска не
//! растёт, поэтому повторный проход тем же штрихом краску не темнит. На слой штрих переносится
//! целиком — это же даёт одну запись отмены.

use crate::brush::BrushParams;
use crate::dab::{step_factor, Dab, DabInput};

/// Симметрия штриха: оси x = `x` (отражение слева направо) и/или y = `y` (сверху вниз).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mirror {
    pub x: Option<f32>,
    pub y: Option<f32>,
    /// Бесшовный режим: размер холста (ширина, высота). Отпечаток переносится внутрь холста, а у
    /// края повторяется с другой стороны.
    pub wrap: Option<(f32, f32)>,
    /// Симметрия по кругу (симметричная линейка SAI 2019+): вместо осей `x`/`y`.
    pub radial: Option<Radial>,
}

/// Симметрия по кругу: центр, угол первой оси (радианы, 0 — вертикальная, по часовой), число
/// частей `n` (1–20) и отражение. С отражением — `n` осей и `2n` копий, без — `n` копий поворотом.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radial {
    pub cx: f32,
    pub cy: f32,
    pub angle: f32,
    pub n: u8,
    pub mirror: bool,
}

impl Radial {
    /// Копии точки (сама точка — первой).
    pub fn copies(&self, x: f32, y: f32) -> Vec<(f32, f32)> {
        let n = self.n.clamp(1, 20) as usize;
        let (vx, vy) = (x - self.cx, y - self.cy);
        // отражение относительно первой оси (направление (sin a, −cos a) — вверх от центра)
        let (dx, dy) = (self.angle.sin(), -self.angle.cos());
        let dot = vx * dx + vy * dy;
        let (mxv, myv) = (2.0 * dot * dx - vx, 2.0 * dot * dy - vy);
        let mut out = Vec::with_capacity(n * 2);
        for k in 0..n {
            let t = std::f32::consts::TAU * k as f32 / n as f32;
            let (s, c) = t.sin_cos();
            out.push((self.cx + vx * c - vy * s, self.cy + vx * s + vy * c));
        }
        if self.mirror {
            for k in 0..n {
                let t = std::f32::consts::TAU * k as f32 / n as f32;
                let (s, c) = t.sin_cos();
                out.push((self.cx + mxv * c - myv * s, self.cy + mxv * s + myv * c));
            }
        }
        out
    }
}

impl Mirror {
    /// Точка и её отражения (сама точка — первой); в бесшовном режиме — ещё и копии со сдвигом на
    /// размер холста, которые достают до холста отпечатком радиуса `reach`.
    fn images(&self, p: InputPoint, reach: f32) -> Vec<InputPoint> {
        let mut out = self.reflections(p);
        if let Some((w, h)) = self.wrap.filter(|&(w, h)| w > 0.0 && h > 0.0) {
            let near = |v: f32, size: f32| v > -reach && v < size + reach;
            out = out
                .into_iter()
                .flat_map(|q| {
                    let base = InputPoint { x: q.x.rem_euclid(w), y: q.y.rem_euclid(h), ..q };
                    let shifts = [0.0, -1.0, 1.0];
                    shifts.into_iter().flat_map(move |kx| shifts.into_iter().map(move |ky| (kx, ky))).filter_map(move |(kx, ky)| {
                        let c = InputPoint { x: base.x + kx * w, y: base.y + ky * h, ..base };
                        (near(c.x, w) && near(c.y, h)).then_some(c)
                    })
                })
                .collect();
        }
        out
    }

    /// Точка и симметричные копии до переноса через границы холста.
    pub fn reflections(&self, p: InputPoint) -> Vec<InputPoint> {
        if let Some(r) = self.radial {
            return r.copies(p.x, p.y).into_iter().map(|(x, y)| InputPoint { x, y, ..p }).collect();
        }
        let mut out = vec![p];
        if let Some(ax) = self.x {
            out.push(InputPoint { x: 2.0 * ax - p.x, ..p });
        }
        if let Some(ay) = self.y {
            let n = out.len();
            for i in 0..n {
                out.push(InputPoint { y: 2.0 * ay - out[i].y, ..out[i] });
            }
        }
        out
    }
}

/// Отпечаток по модели образца.
#[derive(Clone)]
enum Shape {
    Sai(Dab, f32),
    /// Двоичное перо: круг радиуса `r` без сглаживания (точка закрашена, если её центр в круге),
    /// непрозрачность `o`.
    Binary(f32, f32),
    /// Отпечаток-картинка: картинка, радиус (половина большей стороны в пикселях холста), косинус и
    /// синус поворота, толщина (доля по второй оси, 1 — как есть).
    Stamp(Arc<Stamp>, f32, f32, f32, f32),
}

/// Отпечаток-картинка с его настройками.
#[derive(Clone, Debug)]
pub struct Tip {
    pub stamp: Arc<Stamp>,
    /// Поворот, радианы (по часовой при y вниз).
    pub angle: f32,
    /// Толщина: доля по второй оси (1 — как есть, 0.2 — сплюснут впятеро).
    pub ratio: f32,
    /// Поворот ещё и по направлению мазка.
    pub follow: bool,
    /// Следующие картинки набора (кисти GIMP `.gih`, наборы CSP): отпечатки меняются по ходу мазка.
    pub more: Vec<Arc<Stamp>>,
    /// Смена картинок набора вразнобой, а не по порядку.
    pub random: bool,
}

impl Tip {
    pub fn new(stamp: Arc<Stamp>) -> Self {
        Self { stamp, angle: 0.0, ratio: 1.0, follow: false, more: Vec::new(), random: false }
    }

    /// Картинка для отпечатка номер `n` штриха.
    fn pick(&self, n: u64) -> Arc<Stamp> {
        let count = self.more.len() as u64 + 1;
        let i = if self.random {
            // перемешивание номера (splitmix64): повторяется от штриха к штриху, без генератора
            let mut z = n.wrapping_add(0x9e37_79b9_7f4a_7c15);
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            (z ^ (z >> 31)) % count
        } else {
            n % count
        };
        if i == 0 { self.stamp.clone() } else { self.more[i as usize - 1].clone() }
    }
}

/// Отпечаток-картинка (кончик кисти CSP, Photoshop, GIMP, Krita): значения 0..=255, 255 — краска.
/// Большая сторона картинки вписывается в диаметр кисти.
#[derive(Clone, Debug)]
pub struct Stamp {
    pub width: usize,
    pub height: usize,
    pub alpha: Vec<u8>,
    /// Цветной отпечаток (ресурс «Картинка слоя (ARGB)», цветные кисти GIMP): свой цвет каждой
    /// точки, без предумножения; такой отпечаток кладёт свои цвета, а не основной.
    pub color: Option<Vec<[u8; 3]>>,
}

impl Stamp {
    /// Значение в точке (u, v) картинки (в её пикселях, центр пикселя — +0,5), билинейно; за
    /// краем — 0.
    fn sample(&self, u: f32, v: f32) -> f32 {
        let (x, y) = (u - 0.5, v - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let at = |xi: f32, yi: f32| -> f32 {
            if xi < 0.0 || yi < 0.0 || xi >= self.width as f32 || yi >= self.height as f32 {
                0.0
            } else {
                self.alpha[yi as usize * self.width + xi as usize] as f32
            }
        };
        let top = at(x0, y0) * (1.0 - fx) + at(x0 + 1.0, y0) * fx;
        let bottom = at(x0, y0 + 1.0) * (1.0 - fx) + at(x0 + 1.0, y0 + 1.0) * fx;
        (top * (1.0 - fy) + bottom * fy) / 255.0
    }

    /// Цвет в точке (u, v), 0..=1, билинейно с весом по прозрачности (тёмная кайма у края не
    /// появляется); белый, если отпечаток не цветной.
    fn sample_color(&self, u: f32, v: f32) -> [f32; 3] {
        let Some(col) = &self.color else { return [1.0; 3] };
        let (x, y) = (u - 0.5, v - 0.5);
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let mut acc = [0.0f32; 4];
        for (dx, dy, w) in [(0.0, 0.0, (1.0 - fx) * (1.0 - fy)), (1.0, 0.0, fx * (1.0 - fy)), (0.0, 1.0, (1.0 - fx) * fy), (1.0, 1.0, fx * fy)] {
            let (xi, yi) = ((x0 + dx).clamp(0.0, self.width as f32 - 1.0) as usize, (y0 + dy).clamp(0.0, self.height as f32 - 1.0) as usize);
            let i = yi * self.width + xi;
            let a = self.alpha[i] as f32 * w;
            for c in 0..3 {
                acc[c] += col[i][c] as f32 * a;
            }
            acc[3] += a;
        }
        if acc[3] <= 0.0 {
            let (xi, yi) = (x.round().clamp(0.0, self.width as f32 - 1.0) as usize, y.round().clamp(0.0, self.height as f32 - 1.0) as usize);
            return col[yi * self.width + xi].map(|c| c as f32 / 255.0);
        }
        [acc[0] / acc[3] / 255.0, acc[1] / acc[3] / 255.0, acc[2] / acc[3] / 255.0]
    }

    /// Круг 128×128 с краем по жёсткости (1 — резкий, 0 — мягкий от центра): для сплюснутой
    /// круглой кисти, у которой нет картинки.
    pub fn disc(hardness: f32) -> Self {
        let n = 128usize;
        let h = hardness.clamp(0.0, 1.0);
        let alpha = (0..n * n)
            .map(|i| {
                let (x, y) = ((i % n) as f32 + 0.5 - 64.0, (i / n) as f32 + 0.5 - 64.0);
                let d = (x * x + y * y).sqrt() / 64.0;
                // внутри h — полная краска, к краю — плавно (с запасом в 1 px на сглаживание)
                let edge = (1.0 - h).max(1.0 / 64.0);
                let t = ((1.0 - d) / edge).clamp(0.0, 1.0);
                (t * t * (3.0 - 2.0 * t) * 255.0 + 0.5) as u8
            })
            .collect();
        Self { width: n, height: n, alpha, color: None }
    }

    /// Отпечаток из RGBA: у картинки с прозрачностью краска — непрозрачное, у непрозрачной —
    /// тёмное (чёрное на белом, как у кистей GIMP и Photoshop).
    pub fn from_rgba(w: usize, h: usize, rgba: &[u8]) -> Self {
        let px = rgba.as_chunks::<4>().0;
        let opaque = px.iter().all(|p| p[3] == 255);
        let alpha = px
            .iter()
            .map(|p| if opaque { 255 - ((p[0] as u32 * 77 + p[1] as u32 * 150 + p[2] as u32 * 29) >> 8) as u8 } else { p[3] })
            .collect();
        Self { width: w, height: h, alpha, color: None }
    }

    /// Цветной отпечаток (ARGB) из RGBA: краска — прозрачность, цвет — свой у каждой точки.
    pub fn from_rgba_color(w: usize, h: usize, rgba: &[u8]) -> Self {
        let px = rgba.as_chunks::<4>().0;
        Self { width: w, height: h, alpha: px.iter().map(|p| p[3]).collect(), color: Some(px.iter().map(|p| [p[0], p[1], p[2]]).collect()) }
    }
}

impl Shape {
    fn opacity(&self) -> f32 {
        match self {
            Shape::Sai(_, o) | Shape::Binary(_, o) => *o,
            Shape::Stamp(..) => 1.0,
        }
    }
    fn outer(&self) -> f32 {
        match self {
            Shape::Sai(d, _) => d.outer(),
            Shape::Binary(r, _) => *r,
            // углы повёрнутого квадрата
            Shape::Stamp(_, r, ..) => r * std::f32::consts::SQRT_2,
        }
    }
    /// Форма для маски штриха у самой жёсткой ступени от 20 px.
    fn mask(&self) -> Option<(f32, f32, f32)> {
        match self {
            Shape::Sai(d, _) => d.mask,
            Shape::Binary(..) | Shape::Stamp(..) => None,
        }
    }
    fn coverage(&self, dist: f32) -> f32 {
        match self {
            Shape::Sai(d, _) => d.coverage(dist),
            Shape::Binary(r, _) => (dist <= *r) as u8 as f32,
            // у картинки покрытие зависит не от расстояния: обход — весь квадрат, без «плоской» середины
            Shape::Stamp(..) => 1.0,
        }
    }

    /// Покрытие точки со смещением (cx, cy) от центра отпечатка; `d2` — квадрат расстояния.
    fn coverage_at(&self, cx: f32, cy: f32, d2: f32) -> f32 {
        match self {
            Shape::Stamp(st, r, cos, sin, ratio) => {
                let k = st.width.max(st.height) as f32 / (2.0 * r.max(0.01));
                let u = (cx * cos + cy * sin) * k + st.width as f32 / 2.0;
                let v = (-cx * sin + cy * cos) * k / ratio.max(0.01) + st.height as f32 / 2.0;
                st.sample(u, v)
            }
            _ => self.coverage(d2.sqrt()),
        }
    }
    /// Цвет цветного отпечатка в точке со смещением (cx, cy) от центра; `None` — краска кисти.
    fn color_at(&self, cx: f32, cy: f32) -> Option<[f32; 3]> {
        match self {
            Shape::Stamp(st, r, cos, sin, ratio) if st.color.is_some() => {
                let k = st.width.max(st.height) as f32 / (2.0 * r.max(0.01));
                let u = (cx * cos + cy * sin) * k + st.width as f32 / 2.0;
                let v = (-cx * sin + cy * cos) * k / ratio.max(0.01) + st.height as f32 / 2.0;
                Some(st.sample_color(u, v))
            }
            _ => None,
        }
    }
    /// Квадрат радиуса, внутри которого покрытие постоянно (`coverage(0)`): там не нужны ни
    /// корень, ни степень — у большой кисти это почти весь отпечаток.
    fn flat_r2(&self) -> f32 {
        let r = match self {
            Shape::Sai(d, _) => d.inner_radius(),
            Shape::Binary(r, _) => *r,
            Shape::Stamp(..) => return -1.0,
        };
        // чуть меньше, чтобы округление квадрата не задело край
        let r = (r - 1e-3).max(0.0);
        r * r
    }
}
use crate::mix::{Mixer, Sample};

/// Real brushes' wetness is kept per block of this many pixels square (`Layer::wet`).
pub const WET_BLOCK: i32 = 4;
use crate::paper::PaperTexture;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
// web_time: std's Instant panics in the browser
use web_time::Instant;
use crate::pixel::{Px, ONE};
use crate::tile::{index_of, key_of, ColorMap, Key, MaskMap, Tile, TILE};
use std::collections::{HashMap, HashSet};

/// Форма «пятно» и текстура кисти, как в SAI (docs/29-brush-form-texture.md). Обе текстуры
/// привязаны к холсту, а не к отпечатку.
#[derive(Clone, Debug)]
pub struct Grain {
    /// Форма «пятно» (`blotmap`): текстура, сила 0..=1, масштаб %.
    pub blot: Option<(Arc<PaperTexture>, f32, u16)>,
    /// Текстура кисти (`brushtex` или бумага слоя): текстура, сила 0..=1, масштаб %.
    pub texture: Option<(Arc<PaperTexture>, f32, u16)>,
    /// Текстура — бумага слоя: значения берутся обратными (как в SAI).
    pub paper: bool,
    /// «Affect by MinDens»: сила текстуры зависит от размера и минимальной плотности.
    pub by_min_density: bool,
    /// Форма «щетина» (`bristle`); вместо «пятна».
    pub bristle: Option<Bristle>,
    /// Отпечаток-картинка; вместо круглого отпечатка.
    pub tip: Option<Tip>,
}

/// Щетина, как форма вида 3 в SAI 2017: каждый
/// волосок — свой ряд отпечатков. Волосок смещён от точки штриха на (−y, x)·радиус кисти,
/// повёрнутое по направлению штриха (сглаживание — среднее по 16 последним поворотам, как в
/// SAI); диаметр волоска — 0,4·Hair Size·размер (при 50 — 0,2 размера, так ширина
/// полосы совпала с живой SAI: 47 px при размере 50).
#[derive(Clone, Debug)]
pub struct Bristle {
    pub hairs: Arc<Vec<(f32, f32)>>,
    /// Hair Size, 0..=1 (в SAI 0–100, по умолчанию 50).
    pub hair_size: f32,
    /// Hair Min — доля размера волоска при нулевом нажиме.
    pub hair_min: f32,
    /// Randomize, 0..=1 — разброс волосков в начале штриха.
    pub randomize: f32,
    /// Direction: 0 — None, 1 — Auto (по ходу штриха), 2 — Pen Direction (наклона пера у нас нет — как None).
    pub direction: u8,
}

/// Разлёт волосков относительно радиуса кисти.
const HAIR_SPREAD: f32 = 1.13;

/// Диаметр волоска: 0,2·Hair Size·размер (0,1 размера при 50 — как у живой SAI), с Hair Min по нажиму.
fn hair_diameter(b: &Bristle, diameter: f32, pressure: f32) -> f32 {
    (diameter * 0.2 * b.hair_size).max(diameter * 0.002).max(0.3) * (b.hair_min + (1.0 - b.hair_min) * pressure.clamp(0.0, 1.0))
}

/// Волоски этого штриха: смещения с разбросом и сглаженное направление.
struct Hairs {
    /// The stroke's own number: each hair's paint and when it runs dry.
    seed: u32,
    offsets: Vec<(f32, f32)>,
    angle: Option<f32>,
    turns: std::collections::VecDeque<f32>,
    prev: Option<(f32, f32)>,
}

/// Коэффициенты порога «пятна» по ступени жёсткости 0..=4 (таблицы образца).
const BLOT_B: [f64; 5] = [1.263157894736842, 2.0, 2.5714285714285716, 4.0, 6.0];
const BLOT_C: [f64; 5] = [0.15789473684210525, 0.2727272727272727, 0.42857142857142855, 0.5, 0.5];
const BLOT_D: [f64; 5] = [0.6666666666666666, 0.7272727272727273, 0.8888888888888888, 1.0, 1.3333333333333333];

/// Номер ступени жёсткости (0 — самая мягкая).
fn hardness_index(h: f32) -> usize {
    let mut best = 0;
    for (i, v) in crate::brush::HARDNESS_STEPS.iter().enumerate() {
        if (h - v).abs() < (h - crate::brush::HARDNESS_STEPS[best]).abs() {
            best = i;
        }
    }
    best
}

/// Значения текстуры на плитках, которые задевает отпечаток.
struct GrainTiles {
    tx0: i32,
    ty0: i32,
    nx: i32,
    tiles: Vec<Arc<[u8]>>,
}

impl GrainTiles {
    fn at(&self, x: i32, y: i32) -> u32 {
        let (tx, ty) = (x.div_euclid(TILE) - self.tx0, y.div_euclid(TILE) - self.ty0);
        let t = &self.tiles[(ty * self.nx + tx) as usize];
        t[(y.rem_euclid(TILE) * TILE + x.rem_euclid(TILE)) as usize] as u32
    }
}

/// Форма и текстура одного отпечатка.
struct DabGrain {
    /// Пятно: текстура и коэффициенты `покрытие = край·B - t·A - C`.
    blot: Option<(GrainTiles, [f32; 3])>,
    /// Текстура: значения и сила в 1/256 (как `dab_make_node`: `(int)(сила·256)`).
    tex: Option<(GrainTiles, u32)>,
}

impl DabGrain {
    /// Покрытие точки (x, y) по покрытию края `cov` (у «пятна» — до порога).
    fn apply(&self, cov: f32, x: i32, y: i32) -> f32 {
        let mut cov = cov;
        if let Some((t, [a, b, c])) = &self.blot {
            cov = (cov * b - t.at(x, y) as f32 * a - c).clamp(0.0, 1.0);
        }
        if let Some((t, s)) = &self.tex {
            // 0x4000 - ((t·257/2 + 1)/2), умножить на силу, вычесть с насыщением
            let g = t.at(x, y);
            let v = 0x4000 - ((((g * 257) >> 1) + 1) >> 1);
            let sub = ((v * s) >> 8).min(0xffff);
            let q = ((cov * 16384.0) as u32).saturating_sub(sub);
            cov = q as f32 * (1.0 / 16384.0);
        }
        cov
    }
}

/// Отпечаток обычной кисти, ждущий наложения в покрытие штриха (`flush_dabs`).
struct Placed {
    p: InputPoint,
    shape: Shape,
    opacity: f32,
    cap: u32,
    reach: f32,
    x0: i32,
    x1: i32,
    y0: i32,
    y1: i32,
    round: bool,
    flat_cov: f32,
    flat_r2: f32,
    flat_a: u32,
    grain: Option<DabGrain>,
}

impl Placed {
    fn new(p: InputPoint, shape: Shape, density: f32, grain: Option<DabGrain>) -> Self {
        let opacity = shape.opacity();
        let cap = (density * ONE as f32 + 0.5) as u32;
        let reach = shape.outer() + 1.0;
        // За пределами круга `reach` покрытие нулевое — строки обходятся только внутри круга.
        let round = shape.coverage(reach - 1.0) <= 0.0;
        let flat_cov = shape.coverage(0.0);
        // с формой или текстурой покрытие меняется от точки к точке
        let flat_r2 = match (&grain, shape.mask()) {
            (Some(_), _) => -1.0,
            // внутри жёсткой формы маска полная — там покрытие постоянно
            (None, Some((inner, _, _))) => {
                let r = (inner - 1e-3).max(0.0).min(shape.flat_r2().sqrt());
                r * r
            }
            (None, None) => shape.flat_r2(),
        };
        Self {
            grain,
            p,
            opacity,
            cap,
            reach,
            x0: (p.x - reach).floor() as i32,
            x1: (p.x + reach).ceil() as i32,
            y0: (p.y - reach).floor() as i32,
            y1: (p.y + reach).ceil() as i32,
            round,
            flat_cov,
            flat_r2,
            flat_a: (flat_cov * opacity * ONE as f32 + 0.5) as u32,
            shape,
        }
    }

    /// Накладывает отпечаток на одну плитку покрытия (создаёт её при первом попадании).
    /// Возвращает, было ли попадание.
    fn paint_tile(&self, key: Key, tile: &mut Option<Tile<u16>>, mask: Option<&Tile<u16>>) -> bool {
        let masked = self.shape.mask().is_some();
        let p = self.p;
        let (tx, ty) = key;
        let (ya, yb) = ((ty * TILE).max(self.y0), (ty * TILE + TILE - 1).min(self.y1));
        let (xa, xb) = ((tx * TILE).max(self.x0), (tx * TILE + TILE - 1).min(self.x1));
        let mut hit = false;
        for y in ya..=yb {
            let cy = y as f32 + 0.5 - p.y;
            let (mut ra, mut rb) = (xa, xb);
            if self.round {
                let w2 = self.reach * self.reach - cy * cy;
                if w2 < 0.0 {
                    continue;
                }
                let w = w2.sqrt() + 1.0;
                ra = ra.max((p.x - 0.5 - w).floor() as i32);
                rb = rb.min((p.x - 0.5 + w).ceil() as i32);
            }
            let row = (y - ty * TILE) * TILE - tx * TILE;
            // the flat middle of the row (d² < flat_r2), all at `flat_a`: one tight loop the
            // compiler turns into vector code. The span is found with the same test as below,
            // so the pixels get exactly what they got one by one
            let (mut fa, mut fb) = (ra, ra - 1);
            if self.flat_r2 > 0.0 && self.flat_cov > 0.0 && rb >= ra {
                let flat = |x: i32| {
                    let cx = x as f32 + 0.5 - p.x;
                    cx * cx + cy * cy < self.flat_r2
                };
                let w2 = self.flat_r2 - cy * cy;
                if w2 > 0.0 {
                    let w = w2.sqrt();
                    fa = ((p.x - 0.5 - w).ceil() as i32).clamp(ra, rb + 1);
                    fb = ((p.x - 0.5 + w).floor() as i32).clamp(ra - 1, rb);
                    while fa <= fb && !flat(fa) {
                        fa += 1;
                    }
                    while fb >= fa && !flat(fb) {
                        fb -= 1;
                    }
                    if fa <= fb {
                        while fa > ra && flat(fa - 1) {
                            fa -= 1;
                        }
                        while fb < rb && flat(fb + 1) {
                            fb += 1;
                        }
                    }
                }
            }
            if fa <= fb && self.cap > 0 {
                let (a, cap) = (self.flat_a, self.cap);
                let t = tile.get_or_insert_with(|| Tile::filled(0));
                let span = &mut t.0[(row + fa) as usize..=(row + fb) as usize];
                let mut any = 0u32;
                for v in span.iter_mut() {
                    let old = *v as u32;
                    let sum = (old + ((ONE - old) * a + ONE / 2) / ONE).min(cap).max(old);
                    any |= (old < cap) as u32;
                    *v = if old < cap { sum as u16 } else { *v };
                }
                hit |= any != 0;
            }
            for x in (ra..fa).chain((fb + 1).max(fa)..=rb) {
                let i = (row + x) as usize;
                let old = tile.as_ref().map_or(0, |t| t.0[i] as u32);
                if old >= self.cap {
                    continue; // уже набрано до плотности этого отпечатка — не изменится
                }
                // Центр пикселя — в (x + 0.5, y + 0.5).
                let cx = x as f32 + 0.5 - p.x;
                let d2 = cx * cx + cy * cy;
                let a = if d2 < self.flat_r2 {
                    if self.flat_cov <= 0.0 {
                        continue;
                    }
                    self.flat_a
                } else {
                    let mut cov = self.shape.coverage_at(cx, cy, d2);
                    if masked {
                        // не больше маски штриха (в 1/16384)
                        let m = mask.map_or(0, |t| t.0[(row + x) as usize]) as f32 / 16384.0;
                        cov = cov.min(m);
                    }
                    if let Some(g) = &self.grain {
                        cov = g.apply(cov, x, y);
                    }
                    if cov <= 0.0 {
                        continue;
                    }
                    (cov * self.opacity * ONE as f32 + 0.5) as u32
                };
                hit = true;
                let t = tile.get_or_insert_with(|| Tile::filled(0));
                // Наложение «поверх», но не выше плотности этого отпечатка и не ниже уже набранного.
                let sum = old + ((ONE - old) * a + ONE / 2) / ONE;
                t.0[i] = sum.min(self.cap).max(old) as u16;
            }
        }
        hit
    }
}

/// Отпечаток смешивающей кисти, ждущий своей пачки.
struct Pending {
    x: f32,
    y: f32,
    pressure: f32,
    shape: Shape,
    grain: Option<DabGrain>,
    /// Своя краска отпечатка (кисть-разброс с цветом у каждой формы), с предумножением.
    color: Option<[f64; 4]>,
    /// Real brushes: this hair's paint, times the brush's (red, green, blue).
    tint: [f32; 3],
    /// Real brushes: the first dab of a stamp carries where the brush touches (x, y, radius,
    /// pressure): there the brush picks up wet paint and its reservoir changes.
    stamp: Option<[f32; 4]>,
    /// Real brushes: how much the dab skims over the valleys of the canvas and paint (0: it
    /// reaches everywhere): a light, dry brush only touches the peaks.
    skim: f32,
    /// How much of the dab is laid (1: all): a painting knife lays only its share of what is on
    /// the blade, an opaque colour over less of the canvas (not a thinner colour, which would
    /// thin out the paint it lays it on).
    amount: f32,
    /// Real brushes: which hair laid the dab (0: none, else the hair's index + 1).
    hair: u16,
}


#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InputPoint {
    pub x: f32,
    pub y: f32,
    /// Давление пера 0..=1.
    pub pressure: f32,
}

pub struct Stroke {
    pub params: BrushParams,
    pub mask: MaskMap,
    /// Симметрия: отпечатки повторяются отражёнными (по умолчанию выключена).
    pub mirror: Mirror,
    last: Option<InputPoint>,
    /// Двоичное перо: последняя поставленная точка (в координатах «−0,5»), как поле +0x1c0 SAI.
    bin_prev: Option<(f64, f64)>,
    /// Щетина: волоски штриха.
    hairs: Option<Hairs>,
    /// Путь, пройденный после последнего отпечатка.
    carry: f32,
    pub dab_count: usize,
    /// Impasto brushes: the points as they came, with their pressure (the paint's thickness is
    /// laid along them when the stroke ends, `effects::lay_relief`).
    pub trail: Vec<InputPoint>,
    /// Плитки, изменённые с прошлого вызова [`Stroke::take_touched`].
    touched: HashSet<Key>,
    /// Смешивающая кисть: отпечатки, ещё не нарисованные, и краска на кисти.
    pending: Vec<Pending>,
    /// Остаток большой смешивающей пачки, не поместившейся в бюджет кадра (см. `MixPartial`).
    mix_partial: Option<MixPartial>,
    /// Отпечатки обычной кисти, ещё не наложенные в покрытие.
    queued: Vec<Placed>,
    mixer: Option<Mixer>,
    /// Растушёвка: запас под отпечатком (сторона `2r+1`, с предумножением) и прошлая точка.
    smudge: Option<SmudgeState>,
    /// Форма «пятно» и текстура кисти.
    grain: Option<Grain>,
    /// Значения текстур по плиткам холста: пятно и текстура.
    grain_cache: [HashMap<Key, Arc<[u8]>>; 2],
    /// Акварель: уменьшенная копия слоя по плиткам ((уровень, плитка) → её точки уровня), пока
    /// плитка не изменилась. Уровень — в ключе: размер кисти меняется с нажимом, а с ним и уровень.
    level_cache: HashMap<(u32, Key), Box<[[f64; 4]]>>,
    /// Самая жёсткая ступень от 20 px: максимум «жёстких» форм отпечатков (0..=16384).
    hard_mask: MaskMap,
    /// Направление последнего отрезка штриха, радианы (для отпечатка «по направлению»).
    heading: Option<f32>,
    /// Динамика кисти (`dynamics.rs`): связи «вход → кривая → выход».
    pub dynamics: Vec<crate::dynamics::Dynamic>,
    /// Своя динамика из плагина (вызывается на каждый отпечаток).
    pub dyn_hook: Option<crate::dynamics::DynHook>,
    /// Положение пера для динамики: наклон 0..1, направление наклона (радианы), поворот (доля
    /// оборота). Ставит программа перед точками (`set_pen`).
    pub pen: [f32; 3],
    /// Путь от начала штриха до текущего отпечатка, px; скорость — путь за событие ввода.
    travel: f32,
    at: f32,
    /// Real brushes' soft end (`RealParams::taper`): where along the stroke the flick out
    /// starts, and how long it is.
    tail: Option<(f32, f32)>,
    /// Real brushes: the paint left on the brush (1 full … 0 dry), and the hair being laid's
    /// own paint.
    load_now: f32,
    hair_tint: [f32; 3],
    /// Real brushes: the paint in each hair (sRGB 0..1; slot 0 for a brush without hairs): it
    /// starts as the colour and gets dirty with the wet paint it picks up.
    hair_paint: Vec<[f64; 3]>,
    /// Real brushes not washed between strokes: each hair's paint from the stroke before, half
    /// of it still there when the brush takes up the new colour.
    carried: Vec<[f64; 3]>,
    hair_now: u16,
    moved_now: f64,
    next_stamp: Option<[f32; 4]>,
    last_stamp: Option<(f32, f32)>,
    last_at: f32,
    skim_now: f32,
    speed: f32,
    /// Зерно случайностей мазка (кисть-разброс): у каждого мазка своё.
    pub seed: u64,
    /// Кисть-разброс с цветом у каждой формы: основной и фоновый цвета.
    pub shape_colors: Option<([u8; 3], [u8; 3])>,
    /// Clone tool (Procreate Clone, Photoshop stamp): pixels come from this offset (source −
    /// destination, canvas px) of the layer as it was before the stroke.
    pub clone_from: Option<(i32, i32)>,
    /// Healing (with `clone_from`): 1 — the copy takes on the light and colour around the stroke
    /// when the pen is lifted, 2 — the stroke is filled from its surroundings, without a source.
    pub heal: u8,
    /// How much of each pixel a healing stroke has covered.
    pub heal_cover: MaskMap,
    /// Pixel perfect (as in Aseprite): a 1 px binary pen leaves no L-shaped corner pixels;
    /// the last pixels laid down, to find them.
    pub pixel_perfect: bool,
    pp: Vec<(i32, i32)>,
}

impl Stroke {
    pub fn new(params: BrushParams) -> Self {
        Self {
            params,
            mask: MaskMap::new(),
            last: None,
            bin_prev: None,
            hairs: None,
            // a bare painting knife starts empty: it carries only the paint it picks up
            load_now: params.real.filter(|r| r.push > 0.0).map_or(1.0, |r| r.fill.clamp(0.0, 1.0)),
            hair_tint: [1.0; 3],
            hair_paint: Vec::new(),
            carried: Vec::new(),
            hair_now: 0,
            moved_now: 0.1,
            next_stamp: None,
            last_stamp: None,
            last_at: 0.0,
            skim_now: 0.0,
            carry: 0.0,
            dab_count: 0,
            trail: Vec::new(),
            touched: HashSet::new(),
            pending: Vec::new(),
            mix_partial: None,
            queued: Vec::new(),
            mixer: None,
            smudge: None,
            clone_from: None,
            heal: 0,
            heal_cover: MaskMap::new(),
            pixel_perfect: false,
            pp: Vec::new(),
            grain: None,
            grain_cache: Default::default(),
            level_cache: HashMap::new(),
            hard_mask: MaskMap::new(),
            heading: None,
            dynamics: Vec::new(),
            dyn_hook: None,
            pen: [0.0; 3],
            travel: 0.0,
            at: 0.0,
            tail: None,
            speed: 0.0,
            mirror: Mirror::default(),
            seed: 0,
            shape_colors: None,
        }
    }

    /// Форма «пятно» и текстура кисти для этого штриха.
    pub fn set_grain(&mut self, grain: Option<Grain>) {
        self.grain = grain.filter(|g| g.blot.is_some() || g.texture.is_some() || g.bristle.is_some() || g.tip.is_some());
        self.hairs = None;
        self.grain_cache = Default::default();
    }

    fn blot_on(&self) -> bool {
        self.grain.as_ref().is_some_and(|g| g.blot.is_some())
    }

    /// Плитки текстуры `which` (0 — пятно, 1 — текстура) под прямоугольником отпечатка.
    fn grain_tiles(&mut self, which: usize, x0: i32, y0: i32, x1: i32, y1: i32) -> Option<GrainTiles> {
        let g = self.grain.as_ref()?;
        let (tex, _, scale) = if which == 0 { g.blot.as_ref()? } else { g.texture.as_ref()? };
        let invert = which == 1 && g.paper;
        let (tx0, ty0, tx1, ty1) = (x0.div_euclid(TILE), y0.div_euclid(TILE), x1.div_euclid(TILE), y1.div_euclid(TILE));
        let mut tiles = Vec::new();
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                let t = self.grain_cache[which].entry((tx, ty)).or_insert_with(|| {
                    let mut v = crate::paper::sample(tex, *scale, tx * TILE, ty * TILE, TILE as usize, TILE as usize);
                    if invert {
                        // бумага слоя: каждые 4 байта как одно 32-битное число с обратным знаком
                        for c in v.as_chunks_mut::<4>().0 {
                            *c = u32::from_le_bytes(*c).wrapping_neg().to_le_bytes();
                        }
                    }
                    v.into()
                });
                tiles.push(t.clone());
            }
        }
        Some(GrainTiles { tx0, ty0, nx: tx1 - tx0 + 1, tiles })
    }

    /// Форма и текстура отпечатка в точке `p` диаметром `diameter`.
    fn dab_grain(&mut self, p: InputPoint, diameter: f32, reach: f32) -> Option<DabGrain> {
        let g = self.grain.clone()?;
        let (x0, x1) = ((p.x - reach).floor() as i32, (p.x + reach).ceil() as i32);
        let (y0, y1) = ((p.y - reach).floor() as i32, (p.y + reach).ceil() as i32);
        let blot = match &g.blot {
            Some((_, strength, _)) => {
                let h = hardness_index(self.params.hardness);
                let (b, c) = (BLOT_B[h], BLOT_C[h]);
                let a = b * BLOT_D[h] * *strength as f64 / 255.0;
                Some((self.grain_tiles(0, x0, y0, x1, y1)?, [a as f32, b as f32, c as f32]))
            }
            None => None,
        };
        let tex = match &g.texture {
            Some((_, strength, _)) => {
                // как в SAI
                let mut s = *strength as f64;
                if g.by_min_density {
                    let p = if self.params.density_by_pressure { p.pressure.clamp(0.0, 1.0) } else { 1.0 };
                    let q = 1.0 - p as f64;
                    s *= (self.params.min_density as f64 * 32.0 * q * q + 1.0) * (diameter as f64).clamp(1.0, 5.0) * 0.2;
                }
                let s = ((s.min(255.0) * 256.0) as i64 as u32) & 0xffff;
                Some((self.grain_tiles(1, x0, y0, x1, y1)?, s))
            }
            None => None,
        };
        Some(DabGrain { blot, tex })
    }

    /// Краска смешивается с холстом: штрих рисуется прямо в слой ([`Stroke::paint_mixed`]).
    /// Dabs placed but not yet laid on the layer (a mixing brush lays them in batches, a big
    /// batch over several frames): x, y, pressure. The app shows them at once as a preview,
    /// so the brush keeps up with the pen while the paint is worked out.
    pub fn unpainted(&self) -> Vec<(f32, f32, f32)> {
        let part = self.mix_partial.iter().flat_map(|p| p.batch.iter());
        part.chain(self.pending.iter()).map(|d| (d.x, d.y, d.pressure)).collect()
    }

    pub fn is_mixing(&self) -> bool {
        (self.params.mix.is_some() || self.colored_shapes() || self.clone_from.is_some()) && !self.params.erase
    }

    /// Кисть-разброс кладёт каждую форму своим цветом; цветной отпечаток — своими цветами.
    fn colored_shapes(&self) -> bool {
        self.jitter_shapes() || self.colored_tip()
    }

    /// Кисть-разброс с цветом у каждой формы.
    fn jitter_shapes(&self) -> bool {
        self.shape_colors.is_some() && self.params.scatter.is_some_and(|s| s.each_shape && s.has_color_jitter())
    }

    /// Отпечаток-картинка в цвете (без смешивания с холстом и не у ластика).
    fn colored_tip(&self) -> bool {
        self.params.mix.is_none()
            && !self.params.binary
            && self.grain.as_ref().and_then(|g| g.tip.as_ref()).is_some_and(|t| t.stamp.color.is_some() || t.more.iter().any(|s| s.color.is_some()))
    }

    /// Последняя принятая точка траектории.
    pub fn last_point(&self) -> Option<InputPoint> {
        self.last
    }

    /// Отдаёт и забывает список плиток, затронутых новыми отпечатками.
    pub fn take_touched(&mut self) -> HashSet<Key> {
        std::mem::take(&mut self.touched)
    }

    /// Отпечаток по модели образца (docs/13-thin-brushes.md).
    fn sai_dab(&self, pressure: f32) -> Dab {
        self.sai_dab_sized(pressure, self.params.diameter_at(pressure))
    }

    fn sai_dab_sized(&self, pressure: f32, diameter: f32) -> Dab {
        self.sai_dab_with(pressure, diameter, None)
    }

    /// Отпечаток диаметра `diameter`; `softness` — своя мягкость вместо мягкости кисти.
    fn sai_dab_with(&self, pressure: f32, diameter: f32, softness: Option<f32>) -> Dab {
        let density = self.params.density;
        let factor = if density > 0.0 { self.params.density_at(pressure) / density } else { 0.0 };
        let softness = softness.unwrap_or(1.0 - self.params.hardness.clamp(0.0, 1.0));
        Dab::new(DabInput {
            diameter,
            softness,
            density,
            density_factor: factor,
            density_scale: 1.0 - self.params.sharpness.clamp(0.0, 1.0),
            flat: !self.params.linework && softness <= 0.0,
            ver1: self.params.ver1_density,
            amplify: self.params.amplify,
            amplify_by_pressure: self.params.mix.is_some_and(|m| m.blur),
            blot: self.blot_on(),
            taper: match self.params.mix {
                Some(m) if m.blur && m.blend_by_pressure && m.blur_pressure > 0.0 => (1.0 - pressure / m.blur_pressure).max(0.0),
                _ => 0.0,
            },
        })
    }

    /// Шаг, по которому считается непрозрачность отпечатка.
    fn step_at(&self, pressure: f32) -> f32 {
        let d = self.params.diameter_at(pressure);
        if self.params.binary {
            // точки двоичного пера ставятся на пересечения с сеткой — путь проходится мелко
            return 0.25;
        }
        if let Some(b) = self.grain.as_ref().and_then(|g| g.bristle.as_ref()) {
            // щетина: шаг по толщине волоска
            return (hair_diameter(b, d, pressure) * 0.25).max(0.25);
        }
        if self.params.spacing > 0.0 {
            return (self.params.spacing * d.max(1.0)).max(0.05);
        }
        if self.grain.as_ref().is_some_and(|g| g.tip.is_some()) {
            // отпечаток-картинка без своего шага — десятая доля диаметра
            return (0.1 * d).max(0.5);
        }
        let dab = self.sai_dab(pressure);
        (step_factor(dab.step_diameter, 1.0 - self.params.hardness.clamp(0.0, 1.0)) * dab.step_size).max(0.05)
    }

    pub fn add_point(&mut self, p: InputPoint) {
        if self.params.thickness > 0.0 || self.params.erase {
            // the paint's thickness tapers with the stroke
            let d = self.last.map_or(0.0, |l| (p.x - l.x).hypot(p.y - l.y));
            let k = self.taper_at(self.travel + d);
            self.trail.push(InputPoint { pressure: p.pressure * k, ..p });
        }
        let Some(prev) = self.last else {
            self.dab(p);
            self.flush_dabs();
            self.last = Some(p);
            return;
        };
        let (dx, dy) = (p.x - prev.x, p.y - prev.y);
        let len = (dx * dx + dy * dy).sqrt();
        if len > 0.0 {
            self.heading = Some(dy.atan2(dx));
            // скорость сглаживается: события ввода приходят неровно
            self.speed = if self.speed == 0.0 { len } else { self.speed * 0.6 + len * 0.4 };
        }
        let base = self.travel;
        self.travel += len;
        if len <= 0.0 {
            // перо стоит на месте: отпечатков нет, но нажим новой точки запоминается
            self.last = Some(p);
            return;
        }
        // Двоичное перо, как SAI 2017 (сверено вживую): путь проходится до точки на 1 px раньше
        // текущей, остаток — вместе со следующим отрезком; так последний пиксель штриха (у точки
        // отрыва) не ставится, как у SAI.
        let end = if self.params.binary { len - 1.0 } else { len };
        if end <= 0.0 {
            return;
        }
        let mut pos = 0.0;
        let mut pressure = prev.pressure;
        loop {
            // шаг мог уменьшиться (нажим упал) — тогда следующий отпечаток сразу
            let need = (self.step_at(pressure) - self.carry).max(0.0);
            if pos + need > end {
                self.carry += end - pos;
                break;
            }
            pos += need;
            self.at = base + pos;
            let t = pos / len;
            pressure = prev.pressure + (p.pressure - prev.pressure) * t;
            self.dab(InputPoint { x: prev.x + dx * t, y: prev.y + dy * t, pressure });
            self.carry = 0.0;
        }
        self.flush_dabs();
        self.last = Some(if end < len {
            let t = end / len;
            InputPoint { x: prev.x + dx * t, y: prev.y + dy * t, pressure: prev.pressure + (p.pressure - prev.pressure) * t }
        } else {
            p
        });
    }

    /// Двоичное перо SAI 2017: от прошлой точки к текущей берутся пересечения
    /// с ближайшими линиями сетки x = round(x) и y = round(y); ставится то, что ближе к текущей
    /// точке (если пересечение одно — только не дальше 1 px). Отпечаток — в целом пикселе:
    /// размер округляется, у нечётного центр в середине пикселя.
    fn binary_point(&mut self, x: f64, y: f64, diameter: f32) -> Option<(f32, f32, f32)> {
        // cvtsd2si: к ближайшему, половины — к чётному
        let rnd = |v: f64| v.round_ties_even();
        let (x, y) = (x - 0.5, y - 0.5);
        let at = match self.bin_prev {
            None => (x, y),
            Some((px, py)) => {
                let (dx, dy) = (x - px, y - py);
                let a = (dx != 0.0).then(|| (rnd(x), dy / dx * (rnd(x) - px) + py));
                let b = (dy != 0.0).then(|| (dx / dy * (rnd(y) - py) + px, rnd(y)));
                let d = |q: (f64, f64)| (q.0 - x).hypot(q.1 - y);
                match (a, b) {
                    (Some(a), Some(b)) => {
                        if d(b) < d(a) {
                            b
                        } else {
                            a
                        }
                    }
                    (Some(q), None) | (None, Some(q)) if d(q) <= 1.000001 => q,
                    _ => return None,
                }
            }
        };
        self.bin_prev = Some(at);
        let size = (diameter as f64).round_ties_even().max(1.0);
        let half = if size as i64 % 2 == 1 { 0.5 } else { 0.0 };
        Some(((rnd(at.0) + half) as f32, (rnd(at.1) + half) as f32, (size / 2.0) as f32))
    }

    /// Отпечатки волосков щетины вместо одного круглого.
    fn bristle_dab(&mut self, p: InputPoint, b: &Bristle, diameter: f32, density: f32) {
        let hairs = self.hairs.get_or_insert_with(|| {
            // разброс — свой генератор (у SAI — rand(), повторить точно нельзя)
            let mut seed = 0x2545_f491u32 ^ (p.x.to_bits() ^ p.y.to_bits().rotate_left(7));
            let mut rnd = move || {
                seed = seed.wrapping_mul(214_013).wrapping_add(2_531_011);
                ((seed >> 16) & 0x7fff) as f32 / 32767.0 - 0.5
            };
            let k = b.randomize;
            let offsets = b
                .hairs
                .iter()
                .map(|&(x, y)| {
                    let (u, v) = (-y, x);
                    let ju = if u < 1.0 { rnd() * (1.0 - u).max(0.0).sqrt() } else { 0.0 };
                    let jv = if v < 1.0 { rnd() * (1.0 - v).max(0.0).sqrt() } else { 0.0 };
                    (u + ju * k, v + jv * k)
                })
                .collect();
            let seed = p.x.to_bits() ^ p.y.to_bits().rotate_left(11);
            Hairs { seed, offsets, angle: None, turns: Default::default(), prev: None }
        });
        if b.direction == 1 {
            let prev = hairs.prev.replace((p.x, p.y));
            let Some((px, py)) = prev else { return };
            let (dx, dy) = (p.x - px, p.y - py);
            if dx.hypot(dy) > 1e-3 {
                let raw = dy.atan2(dx);
                match hairs.angle {
                    None => hairs.angle = Some(raw),
                    Some(a) => {
                        let mut d = raw - a;
                        while d > std::f32::consts::PI {
                            d -= std::f32::consts::TAU;
                        }
                        while d < -std::f32::consts::PI {
                            d += std::f32::consts::TAU;
                        }
                        let n = hairs.turns.len().min(15);
                        let avg = (d + hairs.turns.iter().rev().take(n).sum::<f32>()) / (n + 1) as f32;
                        hairs.turns.push_back(avg);
                        if hairs.turns.len() > 16 {
                            hairs.turns.pop_front();
                        }
                        hairs.angle = Some(a + avg);
                    }
                }
            }
            if hairs.angle.is_none() {
                return;
            }
        }
        let angle = if b.direction == 1 { hairs.angle.unwrap_or(0.0) } else { 0.0 };
        let (sn, cs) = angle.sin_cos();
        // разлёт волосков: по ширине полосы живой SAI (47 px у размера 50 с Bristle.bmp)
        let mut radius = diameter / 2.0 * HAIR_SPREAD;
        if self.params.real.is_some() {
            // pressed down, the hairs splay out
            radius *= 0.8 + 0.4 * p.pressure;
        }
        let mut hair_d = hair_diameter(b, diameter, p.pressure);
        let mut offsets = hairs.offsets.clone();
        // light mode: every other hair of a real brush, each a little wider (the same cover)
        if self.params.real.is_some() && crate::lite::on() && offsets.len() > 8 {
            offsets = offsets.into_iter().step_by(2).collect();
            hair_d *= std::f32::consts::SQRT_2;
        }
        let seed = hairs.seed;
        let real = self.params.real;
        let load = self.load_now;
        // волоски у SAI рисуются своим жёстким отпечатком, мягкость кисти на них не влияет
        let hard = |s: &Self| s.sai_dab_with(p.pressure, hair_d, Some(0.0));
        let o = hard(self).opacity(self.step_at(p.pressure));
        for (i, (u, v)) in offsets.into_iter().enumerate() {
            let mut density = density;
            if let Some(r) = real {
                // as the paint runs out, the hairs drop out one by one (dry brush)
                let keep = load + (1.0 - r.dry.clamp(0.0, 1.0)) - crate::real::hash(i as u32, seed);
                if keep <= 0.0 {
                    continue;
                }
                density *= (keep * 6.0).min(1.0);
                // each hair's own paint: a little lighter or darker, warmer or cooler
                let a = r.tint * 0.2 * (crate::real::hash(i as u32 + 1000, seed) * 2.0 - 1.0);
                let b = r.tint * 0.08 * (crate::real::hash(i as u32 + 2000, seed) * 2.0 - 1.0);
                self.hair_tint = [1.0 + a + b, 1.0 + a, 1.0 + a - b];
            }
            // which hair of the stamp (a mixing brush takes up paint once for all of them)
            self.hair_now = (i + 1).min(u16::MAX as usize) as u16;
            let (ox, oy) = (u * radius, v * radius);
            let hp = InputPoint { x: p.x + ox * cs - oy * sn, y: p.y + ox * sn + oy * cs, ..p };
            let shape = Shape::Sai(hard(self), o);
            let with_grain = self.grain.as_ref().is_some_and(|g| g.texture.is_some());
            self.emit(hp, shape, density, hair_d, with_grain, None);
        }
        self.hair_tint = [1.0; 3];
        self.hair_now = 0;
    }

    /// Отпечаток — в маску штриха и в очередь; при симметрии — и его отражения (как один штрих,
    /// пересекающий сам себя: у оси покрытие не удваивается).
    fn emit(&mut self, p: InputPoint, shape: Shape, density: f32, diameter: f32, with_grain: bool, color: Option<[f64; 4]>) {
        // цветной отпечаток: плотность — в краске (у не цветных картинок набора — цвет мазка)
        let color = match color {
            None if self.colored_tip() => {
                let c = self.shape_colors.map_or([0; 3], |(fg, _)| fg);
                let k = density as f64;
                Some([c[0] as f64 / 255.0 * k, c[1] as f64 / 255.0 * k, c[2] as f64 / 255.0 * k, k])
            }
            c => c,
        };
        for q in self.mirror.images(p, shape.outer() + 1.0) {
            add_to_hard_mask(&mut self.hard_mask, q.x, q.y, &shape);
            self.dab_count += 1;
            let grain = if with_grain { self.dab_grain(q, diameter, shape.outer() + 1.0) } else { None };
            if self.is_mixing() {
                self.pending.push(Pending { x: q.x, y: q.y, pressure: q.pressure, shape: shape.clone(), grain, color, tint: self.hair_tint, stamp: self.next_stamp.take(), skim: self.skim_now, hair: self.hair_now, amount: 1.0 });
            } else {
                self.queued.push(Placed::new(q, shape.clone(), density, grain));
            }
        }
    }

    /// A real brush's hairs' paint as the stroke leaves them (dirty with what they picked up).
    pub fn dirt(&self) -> &[[f64; 3]] {
        &self.hair_paint
    }

    /// The paint left in the hairs from the stroke before (a brush not washed): it mixes into
    /// the new colour.
    pub fn set_dirt(&mut self, dirt: Vec<[f64; 3]>) {
        self.carried = dirt;
    }

    /// The soft start and end at `at` along the stroke (1: none).
    fn taper_at(&self, at: f32) -> f32 {
        let Some(r) = self.params.real.filter(|r| r.taper > 0.0 && r.push <= 0.0) else { return 1.0 };
        let smooth = |t: f32| {
            let t = t.clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        let len = r.taper * 1.5 * self.params.size.max(1.0);
        // a tap still leaves a mark
        let start = 0.3 + 0.7 * smooth(at / len);
        let end = self.tail.map_or(1.0, |(from, n)| 1.0 - 0.9 * smooth((at - from) / n.max(1.0)));
        start * end
    }

    /// A real brush with a soft end flicks out: the stroke goes on a little past where the pen
    /// lifted, the way it was going, thinning to a point. Called once, before the last dabs.
    pub fn taper_end(&mut self) {
        let Some(r) = self.params.real.filter(|r| r.taper > 0.0 && r.push <= 0.0) else { return };
        let (Some(last), Some(heading)) = (self.last, self.heading) else { return };
        if self.tail.is_some() {
            return;
        }
        let len = (r.taper * 1.3 * self.params.diameter_at(last.pressure)).min(self.travel * 0.4);
        if len < 2.0 {
            return;
        }
        self.tail = Some((self.travel, len));
        let (dx, dy) = (heading.cos(), heading.sin());
        let n = (len / 2.0).ceil() as usize;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            self.add_point(InputPoint { x: last.x + dx * len * t, y: last.y + dy * len * t, pressure: last.pressure });
        }
    }

    fn dab(&mut self, p: InputPoint) {
        let fx = if self.dynamics.is_empty() && self.dyn_hook.is_none() {
            crate::dynamics::DynEffect::default()
        } else {
            let n = self.dab_count as u64;
            let inputs = crate::dynamics::DynInputs {
                pressure: p.pressure,
                speed: self.speed,
                heading: self.heading.unwrap_or(0.0),
                distance: self.at,
                random: [crate::dynamics::hash01(n * 2), crate::dynamics::hash01(n * 2 + 1)],
                tilt: self.pen[0],
                tilt_heading: self.pen[1],
                rotation: self.pen[2],
            };
            let fx = crate::dynamics::apply(&self.dynamics, &inputs);
            match self.dyn_hook.as_mut() {
                Some(h) => crate::dynamics::combine(fx, h(&inputs)),
                None => fx,
            }
        };
        let mut diameter = self.params.diameter_at(p.pressure) * fx.size;
        if let Some(r) = self.params.real.filter(|r| r.wear > 0.0) {
            // the stick's tip wears flat: the line broadens along the stroke
            diameter *= 1.0 + r.wear * 0.6 * (self.at / (self.params.size.max(1.0) * 25.0)).min(1.0);
        }
        let mut density = (self.params.density_at(p.pressure) * fx.density).min(1.0);
        // soft start and end: narrower and lighter
        let k = self.taper_at(self.at);
        if k < 1.0 {
            diameter *= 0.15 + 0.85 * k;
            density *= 0.3 + 0.7 * k;
        }
        // a real brush's paint runs out along the stroke
        if let Some(r) = self.params.real.filter(|r| r.load > 0.0) {
            // the brush spends its paint: faster when pressed (picking wet paint up refills it,
            // `paint_real`)
            let step = (self.at - self.last_at).max(0.0);
            self.last_at = self.at;
            if r.push <= 0.0 {
                self.load_now *= (-step * (0.4 + 0.6 * p.pressure) / (r.load * self.params.size.max(1.0))).exp();
            }
            if r.push > 0.0 {
                // a knife lays only what it carries: `paint_real` scales each dab by what is on
                // the blade when it gets there
            } else {
                density *= 0.35 + 0.65 * self.load_now;
            }
            self.next_stamp = Some([p.x, p.y, diameter * 0.5, p.pressure]);
            // a light touch with little paint left skims the tops of the weave and the paint
            self.skim_now = (1.0 - p.pressure).powf(1.5) * (1.0 - self.load_now) * 0.9;
        }
        if density <= 0.0 || diameter <= 0.05 {
            return;
        }
        if let Some(sc) = self.params.scatter {
            return self.scatter_dab(p, &sc, diameter, density, fx.angle);
        }
        // разброс — поперёк мазка
        let p = if fx.scatter != 0.0 {
            let h = self.heading.unwrap_or(0.0);
            let off = fx.scatter * diameter;
            InputPoint { x: p.x - h.sin() * off, y: p.y + h.cos() * off, ..p }
        } else {
            p
        };
        if !self.params.binary {
            if let Some(b) = self.grain.as_ref().and_then(|g| g.bristle.clone()) {
                return self.bristle_dab(p, &b, diameter, density);
            }
        }
        let tip = if self.params.binary { None } else { self.grain.as_ref().and_then(|g| g.tip.clone()) };
        let (p, shape) = if self.params.binary {
            let Some((cx, cy, r)) = self.binary_point(p.x as f64, p.y as f64, diameter) else { return };
            if self.pixel_perfect && r <= 0.5 && !self.pixel_perfect_step(cx.floor() as i32, cy.floor() as i32) {
                return;
            }
            (InputPoint { x: cx, y: cy, ..p }, Shape::Binary(r, 1.0))
        } else if let Some(t) = tip {
            let angle = t.angle + fx.angle + if t.follow { self.heading.unwrap_or(0.0) } else { 0.0 };
            (p, Shape::Stamp(t.pick(self.dab_count as u64), (diameter / 2.0).max(0.5), angle.cos(), angle.sin(), (t.ratio * fx.ratio).clamp(0.01, 1.0)))
        } else {
            let d = self.sai_dab_sized(p.pressure, diameter);
            let o = d.opacity(self.step_at(p.pressure));
            (p, Shape::Sai(d, o))
        };
        // маска штриха — сразу: у образца её строят по окну отпечатков вокруг пачки, включая
        // следующие, так что все известные отпечатки уже в ней
        let with_grain = self.grain.is_some();
        self.emit(p, shape, density, diameter, with_grain, None);
    }

    /// Pixel perfect: note pixel (x, y); false — it is the last one again (nothing to lay).
    /// When the pixel before it is the corner of an L (its neighbours touch diagonally), that
    /// corner is taken out of the stroke.
    fn pixel_perfect_step(&mut self, x: i32, y: i32) -> bool {
        if self.pp.last() == Some(&(x, y)) {
            return false;
        }
        self.pp.push((x, y));
        let n = self.pp.len();
        if n >= 3 {
            let (a, b, c) = (self.pp[n - 3], self.pp[n - 2], self.pp[n - 1]);
            let next = |p: (i32, i32), q: (i32, i32)| (p.0 - q.0).abs() + (p.1 - q.1).abs() == 1;
            if next(a, b) && next(b, c) && (a.0 - c.0).abs() == 1 && (a.1 - c.1).abs() == 1 {
                // the corner may still be waiting in the queue: lay it, then clear it
                self.flush_dabs();
                self.mask.set(b.0, b.1, 0);
                self.touched.insert((b.0.div_euclid(TILE), b.1.div_euclid(TILE)));
                self.pp.remove(n - 2);
            }
        }
        if self.pp.len() > 8 {
            self.pp.drain(..self.pp.len() - 3);
        }
        true
    }

    /// Кисть-разброс: несколько форм на шаг со своими сдвигом, размером, углом, толщиной и
    /// (если надо) цветом (`scatter.rs`).
    fn scatter_dab(&mut self, p: InputPoint, sc: &crate::scatter::ScatterParams, diameter: f32, density: f32, turn: f32) {
        let heading = self.heading.unwrap_or(0.0);
        let base = if sc.absolute_size { self.params.size } else { diameter };
        let shapes = sc.shapes(self.seed, self.dab_count as u64, base, heading);
        let colors = if self.jitter_shapes() { self.shape_colors } else { None };
        let tip = self.grain.as_ref().and_then(|g| g.tip.clone());
        let with_grain = self.grain.as_ref().is_some_and(|g| g.texture.is_some() || g.blot.is_some());
        for f in shapes {
            let d = base * sc.scaling.clamp(0.01, 10.0) * f.size;
            if d <= 0.05 {
                continue;
            }
            let (mut x, mut y) = (p.x + f.dx, p.y + f.dy);
            if sc.int_position {
                (x, y) = (x.floor() + 0.5, y.floor() + 0.5);
            }
            let q = InputPoint { x, y, ..p };
            let shape = match &tip {
                Some(t) => {
                    let a = t.angle + f.angle + turn;
                    Shape::Stamp(t.pick(self.dab_count as u64), (d / 2.0).max(0.5), a.cos(), a.sin(), (t.ratio * f.ratio).clamp(0.01, 1.0))
                }
                None => {
                    let dab = self.sai_dab_sized(p.pressure, d);
                    let o = dab.opacity(self.step_at(p.pressure));
                    Shape::Sai(dab, o)
                }
            };
            let color = colors.map(|(fg, bg)| {
                let c = sc.color(fg, bg, f.color_seed);
                let k = density as f64;
                [c[0] as f64 / 255.0 * k, c[1] as f64 / 255.0 * k, c[2] as f64 / 255.0 * k, k]
            });
            self.emit(q, shape, density, d, with_grain, color);
        }
    }

    /// Кладёт отложенные отпечатки в покрытие штриха. Каждая плитка получает свои отпечатки в
    /// прежнем порядке, поэтому результат тот же, что при поштучном наложении; плитки
    /// независимы и считаются параллельно, если работы много.
    fn flush_dabs(&mut self) {
        let dabs = std::mem::take(&mut self.queued);
        if dabs.is_empty() {
            return;
        }

        // плитка → номера отпечатков, задевающих её, по порядку
        let mut per_tile: HashMap<Key, Vec<usize>> = HashMap::new();
        let mut work = 0usize;
        for (n, d) in dabs.iter().enumerate() {
            for ty in d.y0.div_euclid(TILE)..=d.y1.div_euclid(TILE) {
                for tx in d.x0.div_euclid(TILE)..=d.x1.div_euclid(TILE) {
                    per_tile.entry((tx, ty)).or_default().push(n);
                }
            }
            work += ((d.x1 - d.x0 + 1) * (d.y1 - d.y0 + 1)) as usize;
        }
        let mut jobs: Vec<(Key, Option<Tile<u16>>, Vec<usize>)> =
            per_tile.into_iter().map(|(k, list)| (k, self.mask.tiles.remove(&k), list)).collect();
        let hard_mask = &self.hard_mask;
        let run = |job: &mut (Key, Option<Tile<u16>>, Vec<usize>)| -> bool {
            let (key, tile, list) = job;
            let mut hit = false;
            for &n in list.iter() {
                hit |= dabs[n].paint_tile(*key, tile, hard_mask.tiles.get(key));
            }
            hit
        };
        let threads = crate::threads();
        let hits: Vec<bool> = if work < 200_000 || threads < 2 || jobs.len() < 2 {
            jobs.iter_mut().map(run).collect()
        } else {
            let chunk = jobs.len().div_ceil(threads);
            crate::par::scope(|scope| {
                let handles: Vec<_> = jobs.chunks_mut(chunk).map(|c| scope.spawn(move || c.iter_mut().map(run).collect::<Vec<bool>>())).collect();
                handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
            })
        };
        for ((key, tile, _), hit) in jobs.into_iter().zip(hits) {
            if let Some(t) = tile {
                self.mask.tiles.insert(key, t);
            }
            if hit {
                self.touched.insert(key);
            }
        }
    }

    /// A real brush with paint in it (`BrushParams::real`): painted by `paint_real`.
    pub fn is_real(&self) -> bool {
        self.params.real.is_some_and(|r| r.load > 0.0)
            && self.is_mixing()
            && self.clone_from.is_none()
            && self.params.mix.is_some_and(|m| !m.smudge)
    }

    /// Lays a real brush's dabs as paint, not as a colour: the brush holds a reservoir of paint
    /// that it spends (`dab`), and where it touches wet paint (`wet`, as stamps of the layer's
    /// stroke clock `clock`) it picks some up, so the brush gets dirty and the colours mix as
    /// pigments do (`pigment::mix`, Kubelka–Munk). Dry paint is not picked up: it is painted
    /// over, so glazes stay. The relief (`height`) decides where a light dry touch reaches.
    #[allow(clippy::too_many_arguments)]
    pub fn paint_real(
        &mut self,
        pixels: &mut ColorMap,
        wet: &MaskMap,
        height: &crate::tile::HeightMap,
        clock: u16,
        rgb: [u8; 3],
        preserve_opacity: bool,
        sel: &crate::selection::Selection,
        originals: &mut HashMap<Key, Option<Tile<Px>>>,
    ) -> Vec<Key> {
        let Some(real) = self.params.real else { return Vec::new() };
        // how much wet paint the brush takes: some always, more for a blending brush
        let pick = self.params.mix.map_or(0.5, |m| 0.4 + 0.6 * m.blending as f64).clamp(0.0, 1.0);
        let open = real.open_seconds();
        let own = rgb.map(|c| c as f64 / 255.0);
        // a painting knife moves any paint on the layer: dry or laid by other brushes it is
        // stiffer, but the blade still scrapes it along
        let knife = real.push > 0.0;
        let mut batch = std::mem::take(&mut self.pending);
        {
            // the canvas as it was before this stroke (Chu et al. 2010: a snapshot, so the brush
            // does not pick its own fresh paint up again and again)
            let px_at = |x: i32, y: i32| -> Option<Px> {
                let (k, i) = (key_of(x, y), index_of(x, y));
                match originals.get(&k) {
                    Some(o) => o.as_ref().map(|t| t.0[i]),
                    None => pixels.tiles.get(&k).map(|t| t.0[i]),
                }
            };
            // the wet paint around (cx, cy): its colour and how much of it there is (0..1)
            let sample = |cx: f32, cy: f32, rad: f32, n: usize| -> Option<([f64; 3], f64)> {
                let (mut sum, mut amount) = ([0.0f64; 3], 0.0f64);
                for k in 0..=n {
                    let (ox, oy) = if k == 0 {
                        (0.0, 0.0)
                    } else {
                        let a = k as f32 * std::f32::consts::TAU / n as f32;
                        (a.cos() * rad, a.sin() * rad)
                    };
                    let (x, y) = ((cx + ox).floor() as i32, (cy + oy).floor() as i32);
                    let (bx, by) = (x.div_euclid(WET_BLOCK), y.div_euclid(WET_BLOCK));
                    let stamp = wet.tiles.get(&key_of(bx, by)).map_or(0, |t| t.0[index_of(bx, by)]);
                    if stamp == 0 && !knife {
                        continue;
                    }
                    let mut w = if stamp == 0 { 0.0 } else { (1.0 - clock.wrapping_sub(stamp) as f32 / open).max(0.0) as f64 };
                    if knife {
                        w = w.max(0.5);
                    }
                    let Some(px) = px_at(x, y) else { continue };
                    let a = px[3] as f64 / ONE as f64;
                    if a <= 0.01 || w <= 0.0 {
                        continue;
                    }
                    for c in 0..3 {
                        sum[c] += px[c] as f64 / ONE as f64 * w;
                    }
                    amount += a * w;
                }
                (amount > 0.0).then(|| (sum.map(|v| (v / amount).clamp(0.0, 1.0)), amount / (n + 1) as f64))
            };
            let alpha = 1.0 - 0.75 * real.thin.clamp(0.0, 1.0) as f64;
            let mut stamp_under: Option<([f64; 3], f64)> = None;
            // the pigment mix at the current stamp, shared across all hairs
            let mut stamp_mix: Option<[f64; 3]> = None;
            // the knife's blade was empty before what it gathered at this stamp
            let mut blade_empty = self.load_now < 0.05;
            // a knife with nothing on its blade and no paint under it lays nothing at all
            let mut empty: Vec<bool> = Vec::with_capacity(batch.len());
            for d in batch.iter_mut() {
                if let Some([cx, cy, r, _]) = d.stamp {
                    // how far the brush moved since the last stamp, in its widths: what it picks
                    // up is per distance dragged, not per dab
                    let dist = self.last_stamp.map_or(0.0, |(x, y)| (cx - x).hypot(cy - y));
                    self.moved_now = self.last_stamp.map_or(0.1, |(x, y)| ((cx - x).hypot(cy - y) / (2.0 * r).max(1.0)).min(1.0)) as f64;
                    if knife {
                        // the blade spends what it carries as it goes (here, in order with what it
                        // picks up, not when the dabs were made)
                        self.load_now *= (-dist / (real.load * self.params.size.max(1.0))).exp();
                    }
                    self.last_stamp = Some((cx, cy));
                    stamp_mix = None;
                    stamp_under = sample(cx, cy, r * 0.6, 8);
                    blade_empty = self.load_now < 0.05;
                    if let Some((_, wet_here)) = stamp_under {
                        // dragging through wet paint loads the brush a little
                        // (a knife's blade gathers the paint it meets: it is what it spreads)
                        let gather = if knife { 0.9 } else { 0.1 };
                        self.load_now = (self.load_now + (wet_here * pick * gather * self.moved_now) as f32).min(1.0);
                    }
                }
                // each hair has its own paint (slot 0: a brush without hairs), so what it picks
                // up shows as streaks
                // (a knife has one blade, one paint)
                let slot = if knife { 0 } else { d.hair as usize };
                while self.hair_paint.len() <= slot {
                    let i = self.hair_paint.len();
                    let c = self.carried.get(i).map_or(own, |&dirt| crate::pigment::mix(own, dirt, 0.5));
                    self.hair_paint.push(c);
                }
                // use the stamp's center sample for all hairs (they are close together on the
                // canvas; sampling per hair was 46×4 extra pixel reads and 46 extra pigment
                // mixes per stamp — the main cause of the lag)
                let under = stamp_under;
                let mut lay_rgb = self.hair_paint[slot];
                empty.push(knife && self.load_now < 0.005);
                if let Some((under, wet_here)) = under {
                    let press = 0.7 + 0.3 * d.pressure.clamp(0.0, 1.0) as f64;
                    // only the first hair at each stamp does the expensive pigment mix;
                    // the others reuse its result with a small tint offset
                    if d.stamp.is_some() || stamp_mix.is_none() || knife {
                        let mixed = crate::pigment::mix(lay_rgb, under, wet_here * (0.45 + 0.35 * pick) * press * (0.85 + 0.15 * real.push as f64));
                        stamp_mix = Some(mixed);
                        lay_rgb = mixed;
                    } else if let Some(base) = stamp_mix {
                        // the shared mix, moved by what this hair has picked up (a difference,
                        // not a ratio: over a dark channel a ratio turned blue or magenta)
                        lay_rgb = [0, 1, 2].map(|c| (base[c] + 0.5 * (lay_rgb[c] - own[c])).clamp(0.0, 1.0));
                    }
                    let k = wet_here * pick * if knife { 0.9 } else { 0.25 } * self.moved_now;
                    if knife && blade_empty {
                        self.hair_paint[slot] = under;
                        lay_rgb = under;
                    } else if k > 1e-4 {
                        let h = &mut self.hair_paint[slot];
                        // a simple lerp for the pickup — not pigment::mix per hair
                        let t = (k / (k + self.load_now.max(0.1) as f64)).clamp(0.0, 1.0);
                        *h = [0, 1, 2].map(|c| h[c] * (1.0 - t) + under[c] * t);
                    }
                }
                let t = d.tint;
                // a knife's dabs overlap many times: per dab only its share, so what it covers
                // follows what is left on the blade (per distance, not per dab)
                let share = if knife {
                    let overlaps = (1.0 / (self.params.spacing.max(0.01) * 2.0)).max(1.0) as f64;
                    1.0 - (1.0 - (self.load_now as f64).clamp(0.0, 1.0)).powf(1.0 / overlaps)
                } else {
                    1.0
                };
                d.amount = share as f32;
                d.color = Some([0, 1, 2].map(|c| (lay_rgb[c] * t[c] as f64).clamp(0.0, 1.0) * alpha).into_iter().chain([alpha]).collect::<Vec<_>>().try_into().unwrap_or([0.0, 0.0, 0.0, 1.0]));
                d.tint = [1.0; 3];
            }
            if empty.iter().any(|&e| e) {
                let mut n = 0;
                batch.retain(|_| {
                    n += 1;
                    !empty[n - 1]
                });
            }
        }
        let mut changed = HashSet::new();
        lay_batch(pixels, &batch, &self.hard_mask, [0.0; 4], None, preserve_opacity, sel, originals, &mut changed, Some(height));
        let keys: Vec<Key> = changed.into_iter().collect();
        self.touched.extend(keys.iter().copied());
        keys
    }

    /// Рисует накопленные отпечатки смешивающей кисти прямо в пиксели слоя `pixels`, пачками
    /// (`mix.rs`). Пока перо не поднято (`finish == false`), неполная пачка ждёт. Перед первой
    /// правкой плитки её прежний вид кладётся в `originals` (для отмены). Возвращает плитки,
    /// которые изменились.
    pub fn paint_mixed(
        &mut self,
        pixels: &mut ColorMap,
        rgb: [u8; 3],
        preserve_opacity: bool,
        sel: &crate::selection::Selection,
        originals: &mut HashMap<Key, Option<Tile<Px>>>,
        finish: bool,
    ) -> Vec<Key> {
        if let Some(off) = self.clone_from {
            let _ = (rgb, finish);
            return self.paint_clone(pixels, off, preserve_opacity, sel, originals);
        }
        let Some(mix) = self.params.mix else {
            // кисть-разброс с цветом у каждой формы: формы кладутся по очереди своей краской
            let batch = std::mem::take(&mut self.pending);
            let mut changed = HashSet::new();
            lay_batch(pixels, &batch, &self.hard_mask, [0.0; 4], None, preserve_opacity, sel, originals, &mut changed, None);
            let keys: Vec<Key> = changed.into_iter().collect();
            self.touched.extend(keys.iter().copied());
            let _ = (rgb, finish);
            return keys;
        };
        if mix.smudge {
            return self.paint_smudge(pixels, rgb, preserve_opacity, sel, originals);
        }
        let softness = 1.0 - self.params.hardness.clamp(0.0, 1.0);
        let mixer = self.mixer.get_or_insert_with(|| Mixer::new(mix, rgb));
        let mut changed = HashSet::new();
        // Бюджет большой пачки: огромный отпечаток не помещается в кадр — остаток пачки
        // дорабатывается следующим вызовом `paint_mixed` (`MixPartial`), кадр не замирает.
        let deadline = if finish { None } else { Some(Instant::now() + MIX_CHUNK_BUDGET) };
        loop {
            // Остаток прошлой большой пачки: пример чанками строк, затем укладка плиток
            // порциями — обе стадии с бюджетом кадра; не закончились — остаток в следующий вызов.
            if let Some(mut part) = self.mix_partial.take() {
                // Стадии большой пачки с бюджетом кадра: пример (с весом для Акварели), затем
                // размытие, затем укладка. Не закончилась стадия — остаток в следующий вызов.
                if part.paint.is_none() {
                    let ok = if part.blur.is_some() {
                        step_sample_blur(&mut part, &self.hard_mask, pixels, deadline)
                    } else {
                        step_sample(&mut part, &self.hard_mask, pixels, deadline)
                    };
                    if !ok {
                        self.mix_partial = Some(part);
                        break;
                    }
                    let paint = mixer.paint(part.sample, part.batch.len(), part.batch[0].pressure);
                    part.paint = Some(paint);
                }
                // Акварель: размытие — подготовка (атомарно, дёшева) и запись порциями.
                if let Some(blur) = &mut part.blur {
                    if !blur.done {
                        if blur.prep.is_none() {
                            let tb0 = Instant::now();
                            let bounds = blur.fb;
                            blur.prep = water_blur_prep(pixels, bounds, blur.size, &mut self.level_cache);
                            if std::env::var_os("PAINT_BLUR_TIMING").is_some() { eprintln!("[blur] prep {:?} bounds {:?}", tb0.elapsed(), bounds); }
                        }
                        if let Some(prep) = blur.prep.as_ref() {
                            if blur.write.is_none() {
                                let (x0, y0, x1, y1) = blur.fb;
                                let mut jobs: Vec<(Key, Option<Tile<Px>>)> = Vec::new();
                                for ty in y0.div_euclid(TILE)..=y1.div_euclid(TILE) {
                                    for tx in x0.div_euclid(TILE)..=x1.div_euclid(TILE) {
                                        jobs.push(((tx, ty), pixels.tiles.remove(&(tx, ty))));
                                    }
                                }
                                blur.write = Some(BlurWrite { jobs, paused: false });
                            }
                            let mut write = blur.write.take().expect("запись создана");
                            let tw0 = Instant::now();
                            let ok = step_water_blur(&mut write, prep, &blur.weight, sel, pixels, originals, &mut changed, deadline);
                            if std::env::var_os("PAINT_BLUR_TIMING").is_some() { eprintln!("[blur] write {:?} ok={}", tw0.elapsed(), ok); }
                            blur.write = Some(write);
                            if !ok {
                                self.mix_partial = Some(part);
                                break;
                            }
                        }
                        blur.done = true;
                    }
                }
                // «Размытие» краску не кладёт — как в атомарном пути; у Акварели при низком
                // нажиме краску тоже не кладём (only_blur).
                let only_blur = mix.blur_only || (part.blur.is_some() && mix.blend_by_pressure && part.batch[0].pressure <= mix.blur_pressure + 1e-6);
                if !mix.blur_only && !only_blur {
                    if part.lay.is_none() {
                        let paint = part.paint.expect("пример закончен");
                        part.lay = Some(LayState::build(&part.batch, pixels, paint, part.marker, preserve_opacity));
                    }
                    let mut lay = part.lay.take().expect("укладка создана");
                    if !step_lay(&mut lay, &part.batch, pixels, &self.hard_mask, sel, originals, &mut changed, deadline) {
                        part.lay = Some(lay);
                        self.mix_partial = Some(part);
                        break;
                    }
                }
                if mix.blur {
                    // изменённые плитки пересчитаются в копии при следующей пачке
                    for key in &changed {
                        for level in 0..=3 {
                            self.level_cache.remove(&(level, *key));
                        }
                    }
                }
                continue;
            }
            let want = crate::mix::batch_dabs(softness).min(mixer.batch + 2);
            if self.pending.is_empty() || (!finish && self.pending.len() < want) {
                break;
            }
            let mut n = mixer.next_batch(softness).min(self.pending.len());
            if self.pending[0].hair > 0 {
                // a bristle brush: the hairs of one press of the brush are one batch, so it takes
                // up the paint under it once per press, not once for every few hairs (each batch
                // reads the paint under all of it: per few hairs that was most of the stroke's
                // time, many times over)
                let mut k = 1;
                while k < self.pending.len() && k < 512 && self.pending[k].hair > self.pending[k - 1].hair {
                    k += 1;
                }
                // a press not yet complete waits for its last hairs
                if !finish && k == self.pending.len() {
                    break;
                }
                n = k;
            }
            let batch: Vec<Pending> = self.pending.drain(..n).collect();
            let mask = &self.hard_mask;
            let (bx0, by0, bw, bh) = batch_bounds(&batch);
            if bw.saturating_mul(bh) > mix_chunk_area() {
                // Большая пачка (в том числе Акварель): пример чанками строк с бюджетом кадра,
                // затем размытие и укладка порциями.
                let blur_size = mix.blur.then(|| self.params.diameter_at(batch[0].pressure) * if mix.blur_only { (mix.blur_width / 0.5).clamp(0.02, 2.0) * 0.88 } else { 1.0 });
                self.mix_partial = Some(MixPartial {
                    batch,
                    x0: bx0,
                    x1: bx0 + bw as i32 - 1,
                    y1: by0 + bh as i32 - 1,
                    sample: Sample::default(),
                    row: by0,
                    paint: None,
                    marker: (mix.marker && !preserve_opacity).then(|| rgb.map(|c| c as f64 / 255.0)),
                    lay: None,
                    blur: blur_size.map(|size| BlurState {
                        size,
                        weight: Bands { x0: bx0, y0: by0, w: bw, per: 0, parts: Vec::new() },
                        fb: (i32::MAX, i32::MAX, i32::MIN, i32::MIN),
                        row: by0,
                        prep: None,
                        write: None,
                        done: false,
                    }),
                });
                continue;
            }
            // Средний цвет холста под пачкой — по всем пикселям, которых она касается.
            // Полосы строк — параллельно; сумма целая (точка — доли 2^-15), поэтому порядок
            // сложения не важен и итог тот же, что при обходе по очереди.
            let (sample, weight) = if mix.blur {
                let tb0 = Instant::now();
                let (weight, sample, bounds) = sample_batch::<f64, true>(&batch, mask, pixels, -1.0, |w, cov, opacity| {
                    let first = *w < 0.0;
                    if first { *w = 0.0; }
                    *w += (1.0 - *w) * (cov * opacity) as f64;
                    first
                });
                if std::env::var_os("PAINT_BLUR_TIMING").is_some() { eprintln!("[blur] sample {:?} bounds {:?}", tb0.elapsed(), bounds); }
                (sample, Some((weight, bounds)))
            } else {
                let (_, sample, _) = sample_batch::<bool, false>(&batch, mask, pixels, false, |seen, _, _| {
                    let first = !*seen;
                    *seen = true;
                    first
                });
                (sample, None)
            };
            let paint = mixer.paint(sample, n, batch[0].pressure);
            if let Some((weight, bounds)) = weight {
                // «Размытие»: ширина 50 % — 0,88 размера отпечатка (сверено с живой SAI 2026,
                // paint-brush/tests/blur_tool_live.rs); у Акварели — как было
                let k = if mix.blur_only { (mix.blur_width / 0.5).clamp(0.02, 2.0) * 0.88 } else { 1.0 };
                let size = self.params.diameter_at(batch[0].pressure) * k;
                let tw0 = Instant::now();
                water_blur(pixels, &weight, bounds, size, sel, originals, &mut changed, &mut self.level_cache);
                if std::env::var_os("PAINT_BLUR_TIMING").is_some() { eprintln!("[blur] water_blur {:?} size={}", tw0.elapsed(), size); }
            }
            let marker = (mix.marker && !preserve_opacity).then(|| rgb.map(|c| c as f64 / 255.0));
            // Акварель при нажиме не выше порога размытия только размывает — краску не кладёт
            // (по сверке с живой SAI: мазки 0,5 и 0,3 сошлись с 12,9 и 8,9 до 2,1 и 1,4 уровня).
            let only_blur = mix.blur_only || (mix.blur && mix.blend_by_pressure && batch[0].pressure <= mix.blur_pressure + 1e-6);
            if !only_blur {
                lay_batch(pixels, &batch, mask, paint, marker, preserve_opacity, sel, originals, &mut changed, None);
            }
            if mix.blur {
                // изменённые плитки пересчитаются в копии при следующей пачке
                for key in &changed {
                    for level in 0..=3 {
                        self.level_cache.remove(&(level, *key));
                    }
                }
            }
        }        let keys: Vec<Key> = changed.into_iter().collect();
        self.touched.extend(keys.iter().copied());
        keys
    }
}

impl Stroke {
    /// Clone tool: each dab blends the layer toward the pixels `off` away, read from the layer
    /// as it was before this stroke (so the copy does not feed on itself).
    fn paint_clone(&mut self, pixels: &mut ColorMap, off: (i32, i32), preserve_opacity: bool, sel: &crate::selection::Selection, originals: &mut HashMap<Key, Option<Tile<Px>>>) -> Vec<Key> {
        let softness = 1.0 - self.params.hardness.clamp(0.0, 1.0);
        let dabs: Vec<Pending> = std::mem::take(&mut self.pending);
        let mut changed: HashSet<Key> = HashSet::new();
        let one = ONE as f32;
        for d in dabs {
            let diameter = self.params.diameter_at(d.pressure);
            let dab = Dab::new(DabInput { diameter, softness, density: 1.0, density_factor: 1.0, density_scale: 1.0, flat: false, ver1: false, blot: false, taper: 0.0, amplify: 0.0, amplify_by_pressure: false });
            let density = self.params.density_at(d.pressure);
            let r = dab.outer().ceil() as i32 + 1;
            let (cx, cy) = (d.x.floor() as i32, d.y.floor() as i32);
            let mut writes: Vec<(i32, i32, Px)> = Vec::new();
            for y in cy - r..=cy + r {
                for x in cx - r..=cx + r {
                    let dist = (((x as f32 + 0.5) - d.x).powi(2) + ((y as f32 + 0.5) - d.y).powi(2)).sqrt();
                    let cov = dab.coverage(dist);
                    if cov <= 0.0 {
                        continue;
                    }
                    let s = if sel.mask.tiles.is_empty() { 1.0 } else { sel.mask.get(x, y) as f32 / one };
                    let m = (cov * density).min(1.0) * s;
                    if m <= 0.0 {
                        continue;
                    }
                    let (sx, sy) = (x + off.0, y + off.1);
                    let sk = key_of(sx, sy);
                    let src: Px = match originals.get(&sk) {
                        Some(Some(t)) => t.0[index_of(sx, sy)],
                        Some(None) => [0; 4],
                        None => pixels.get(sx, sy),
                    };
                    let old = pixels.get(x, y);
                    let mut out: Px = std::array::from_fn(|c| (old[c] as f32 + (src[c] as f32 - old[c] as f32) * m).round().clamp(0.0, one) as u16);
                    if self.heal > 0 {
                        let c = self.heal_cover.get(x, y) as f32;
                        let c = c + (one - c) * m;
                        self.heal_cover.set(x, y, c.round() as u16);
                        if self.heal == 2 {
                            // until the pen is lifted the marked place is only darkened
                            let k = 1.0 - 0.45 * c / one;
                            out = [(src[0] as f32 * k) as u16, (src[1] as f32 * k) as u16, (src[2] as f32 * k) as u16, src[3]];
                        }
                    }
                    if preserve_opacity {
                        let a = old[3] as f32;
                        let na = (out[3] as f32).max(1.0);
                        for v in out.iter_mut().take(3) {
                            *v = (*v as f32 * a / na).round().clamp(0.0, a) as u16;
                        }
                        out[3] = old[3];
                    }
                    if out != old {
                        writes.push((x, y, out));
                    }
                }
            }
            writes.sort_unstable_by_key(|&(x, y, _)| key_of(x, y));
            for group in writes.chunk_by(|a, b| key_of(a.0, a.1) == key_of(b.0, b.1)) {
                let key = key_of(group[0].0, group[0].1);
                if changed.insert(key) {
                    originals.entry(key).or_insert_with(|| pixels.tiles.get(&key).cloned());
                }
                let tile = pixels.tile_mut(key);
                for &(x, y, out) in group {
                    tile.0[index_of(x, y)] = out;
                }
            }
        }
        let keys: Vec<Key> = changed.into_iter().collect();
        self.touched.extend(keys.iter().copied());
        keys
    }
}


/// Пачка больше этого числа пикселей границ делится на чанки: огромная кисть не блокирует кадр,
/// остаток пачки дорабатывается следующим вызовом `paint_mixed` (`MixPartial`). Малые кисти идут
/// прежним путём — отпечатки MIXHASH/RENDERHASH не меняются. Двигается только из тестов.
static MIX_CHUNK_AREA: AtomicUsize = AtomicUsize::new(2_000_000);

fn mix_chunk_area() -> usize {
    // Переменная среды `PAINT_MIX_CHUNK_AREA` — для замеров: огромное значение отключает
    // дробление (пачки атомарны, как до вытесняемой укладки). Тестовый крюк важнее среды.
    static ENV: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    ENV.get_or_init(|| {
        if let Ok(v) = std::env::var("PAINT_MIX_CHUNK_AREA") {
            if let Ok(n) = v.parse() {
                MIX_CHUNK_AREA.store(n, Ordering::Relaxed);
            }
        }
    });
    MIX_CHUNK_AREA.load(Ordering::Relaxed)
}

/// Тестовый крюк: порог дробления большой пачки (`usize::MAX` — все пачки атомарны, как прежде).
#[doc(hidden)]
pub fn set_mix_chunk_area_for_tests(v: usize) {
    MIX_CHUNK_AREA.store(v, Ordering::Relaxed);
}

/// Бюджет одного вызова `paint_mixed` для большой пачки (между чанками строкового примера).
const MIX_CHUNK_BUDGET: std::time::Duration = std::time::Duration::from_millis(8);

/// Чанк строк примера холста — примерно столько пикселей на чанк.
const MIX_SAMPLE_CHUNK: usize = 500_000;

/// Плитка большой пачки, вынутая из слоя для укладки.
struct LayJob {
    key: Key,
    /// Прежний вид плитки (None — плитки не было); пока её кладут, она лежит вне слоя.
    tile: Option<Tile<Px>>,
    /// Индексы отпечатков, чей прямоугольник задевает плитку (в пачке).
    dabs: Vec<usize>,
}

/// Состояние укладки большой пачки: плитки кладутся порциями с бюджетом кадра, остаток ждёт
/// между вызовами `paint_mixed`. Арифметика на плитку та же, что в `lay_batch`, — меняется только
/// порядок плиток; на паузе не уложенные плитки возвращаются в слой, чтобы показ не видел дыр.
struct LayState {
    jobs: Vec<LayJob>,
    /// Индекс следующей не уложенной плитки.
    pos: usize,
    paint: [f64; 4],
    marker: Option<[f64; 3]>,
    preserve_opacity: bool,
    /// Плитки на паузе возвращены в слой — при возврате их нужно снова вынуть.
    paused: bool,
}

impl LayState {
    /// Плитки пачки, вынутые из слоя (первая половина `lay_batch`, без обрезки — как там).
    fn build(
        batch: &[Pending],
        pixels: &mut ColorMap,
        paint: [f64; 4],
        marker: Option<[f64; 3]>,
        preserve_opacity: bool,
    ) -> LayState {
        let mut per_tile: HashMap<Key, Vec<usize>> = HashMap::new();
        for (n, d) in batch.iter().enumerate() {
            let reach = d.shape.outer() + 1.0;
            let (x0, x1) = ((d.x - reach).floor() as i32, (d.x + reach).ceil() as i32);
            let (y0, y1) = ((d.y - reach).floor() as i32, (d.y + reach).ceil() as i32);
            for ty in y0.div_euclid(TILE)..=y1.div_euclid(TILE) {
                for tx in x0.div_euclid(TILE)..=x1.div_euclid(TILE) {
                    per_tile.entry((tx, ty)).or_default().push(n);
                }
            }
        }
        let jobs = per_tile
            .into_iter()
            .map(|(k, list)| LayJob { key: k, tile: pixels.tiles.remove(&k), dabs: list })
            .collect();
        LayState { jobs, pos: 0, paint, marker, preserve_opacity, paused: false }
    }
}

/// Кладёт следующую порцию плиток. Ложет false, если бюджет вышел: не уложенные плитки возвращены
/// в слой (показ не видит дыр), остаток продолжится следующим вызовом. На плитку — та же
/// арифметика, что в `lay_batch`.
#[allow(clippy::too_many_arguments, reason = "внутренняя функция горячего цикла: параметры раздельно")]
fn step_lay(
    st: &mut LayState,
    batch: &[Pending],
    pixels: &mut ColorMap,
    mask: &MaskMap,
    sel: &crate::selection::Selection,
    originals: &mut HashMap<Key, Option<Tile<Px>>>,
    changed: &mut HashSet<Key>,
    deadline: Option<Instant>,
) -> bool {
    if st.paused {
        // Возврат с паузы: плитки снова вынуть из слоя (на паузе они лежат в нём).
        for job in st.jobs.iter_mut().skip(st.pos) {
            job.tile = pixels.tiles.remove(&job.key);
        }
        st.paused = false;
    }
    let (paint, marker, preserve_opacity) = (st.paint, st.marker, st.preserve_opacity);
    let run = |job: &mut LayJob| -> bool {
        let (tx0, ty0) = (job.key.0 * TILE, job.key.1 * TILE);
        let mut hit = false;
        // выделение — плиткой (как `sel.amount`, без поиска на каждую точку)
        let sel_all = sel.mask.tiles.is_empty();
        let sel_tile = if sel_all { None } else { sel.mask.tiles.get(&job.key) };
        for &n in job.dabs.iter() {
            let d = &batch[n];
            let opacity = d.shape.opacity() * if marker.is_some() { marker_dab_scale() } else { 1.0 };
            // У обычной круглой кисти нет цвета в отдельных точках отпечатка. Не ищем его
            // у каждого пикселя большой Акварели; цветной stamp и свои цвета оставлены ниже.
            let plain = d.color.is_none() && !matches!(&d.shape, Shape::Stamp(st, ..) if st.color.is_some());
            for_rows(d, mask, ty0..ty0 + TILE, tx0..tx0 + TILE, |y, ra, rb, covs| {
                if y < ty0 || y >= ty0 + TILE {
                    return;
                }
                for x in ra.max(tx0)..=rb.min(tx0 + TILE - 1) {
                    let cov = covs[(x - ra) as usize];
                    if cov <= 0.0 {
                        continue;
                    }
                    let i = ((y - ty0) * TILE + x - tx0) as usize;
                    let s = if sel_all { ONE } else { sel_tile.map_or(0, |t| t.0[i] as u32) };
                    if s == 0 {
                        continue;
                    }
                    let cov = cov * s as f32 / ONE as f32;
                    hit = true;
                    let t = job.tile.get_or_insert_with(|| Tile::filled([0; 4]));
                    t.0[i] = match marker {
                        Some(brush) => lay_marker(t.0[i], paint, brush, (cov * opacity) as f64),
                        None if plain => lay(t.0[i], paint, (cov * opacity) as f64, preserve_opacity),
                        None => {
                            // цветной отпечаток: своя краска точки, плотность — в `d.color[3]`
                            let own = d.shape.color_at(x as f32 + 0.5 - d.x, y as f32 + 0.5 - d.y).map(|c| {
                                let k = d.color.map_or(1.0, |p| p[3]);
                                [c[0] as f64 * k, c[1] as f64 * k, c[2] as f64 * k, k]
                            });
                            lay(t.0[i], own.or(d.color).unwrap_or(paint), (cov * opacity) as f64, preserve_opacity)
                        }
                    };
                }
            });
        }
        hit
    };
    while st.pos < st.jobs.len() {
        // Порция: потоки делят остаток плиток поровну; бюджет проверяется между порциями.
        let threads = crate::threads().max(1);
        let round = (st.jobs.len() - st.pos).div_ceil(threads);
        let mut jobs: Vec<LayJob> = st.jobs.drain(st.pos..st.pos + round).collect();
        // прежний вид плиток — до правки (для отмены); снимок до `run`, как в `lay_batch`
        let befores: Vec<Option<Tile<Px>>> =
            jobs.iter().map(|j| if originals.contains_key(&j.key) { None } else { j.tile.clone() }).collect();
        let hits: Vec<bool> = if jobs.len() < 2 || threads < 2 {
            jobs.iter_mut().map(run).collect()
        } else {
            let chunk = jobs.len().div_ceil(threads);
            crate::par::scope(|scope| {
                let handles: Vec<_> = jobs.chunks_mut(chunk).map(|c| scope.spawn(move || c.iter_mut().map(run).collect::<Vec<bool>>())).collect();
                handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
            })
        };
        for ((job, hit), before) in jobs.into_iter().zip(hits).zip(befores) {
            if hit {
                originals.entry(job.key).or_insert(before);
                changed.insert(job.key);
            }
            if let Some(t) = job.tile {
                pixels.tiles.insert(job.key, t);
            }
        }
        if st.pos < st.jobs.len() && deadline.is_some_and(|d| Instant::now() >= d) {
            // Бюджет вышел: не уложенные плитки — в слой, иначе показ увидел бы дыры.
            for job in st.jobs.iter_mut() {
                if let Some(t) = job.tile.take() {
                    pixels.tiles.insert(job.key, t);
                }
            }
            st.paused = true;
            return false;
        }
    }
    true
}

/// Большая не-блюр пачка, не поместившаяся в бюджет кадра: пример холста идёт чанками строк,
/// затем укладка плиток порциями — обе стадии с бюджетом, остаток живёт здесь между вызовами
/// `paint_mixed`. Арифметика та же, что в атомарном пути.
struct MixPartial {
    batch: Vec<Pending>,
    /// Границы пачки: x0, x1, y1 (включительно); строка примера — в `row`.
    x0: i32,
    x1: i32,
    y1: i32,
    /// Пример холста под пачкой: сумма переводится в f64 на чанк строк, чанки — по порядку строк.
    sample: Sample,
    /// Следующая строка примера.
    row: i32,
    /// Цвет краски — вычисляется, когда пример закончен.
    paint: Option<[f64; 4]>,
    /// Перекраска Маркера (null — у обычной кисти).
    marker: Option<[f64; 3]>,
    /// Укладка плиток — создаётся, когда пример закончен; идёт порциями с бюджетом.
    lay: Option<LayState>,
    /// Состояние Акварели (вес + размытие); None у Кисти.
    blur: Option<BlurState>,
}

/// Состояние Акварели большой пачки: плоская сетка весов (охват пачки, −1 = нетронутый пиксель),
/// границы первого касания (по ним идёт размытие), подготовка уровня и посимвольная запись.
struct BlurState {
    /// Размер размытия в пикселях.
    size: f32,
    /// Сетка весов из примерки (полосы строк) — как в атомарном `water_blur`.
    weight: Bands<f64>,
    /// Границы первого касания (x0, y0, x1, y1) — из примерки.
    fb: (i32, i32, i32, i32),
    /// Следующая строка примерки (чанками строк с бюджетом кадра).
    row: i32,
    /// Подготовка уровня (копия + размытие) — атомарна, делается один раз.
    prep: Option<WaterPrep>,
    /// Посимвольная запись: снятые плитки + флаг паузы.
    write: Option<BlurWrite>,
    done: bool,
}

/// Запись размытия порциями: плитки первого касания сняты с холста, пишутся с бюджетом кадра.
struct BlurWrite {
    jobs: Vec<(Key, Option<Tile<Px>>)>,
    paused: bool,
}

/// Результат одного чанка примерки Акварели: целые суммы, количество, границы первого касания
/// и полоса весов чанка.
type BlurChunk = (([u64; 4], u32, (i32, i32, i32, i32)), Vec<f64>);

/// Примерка Акварели большой пачки чанками строк с бюджетом кадра: у каждого чанка своя полоса
/// весов (пиксель принадлежит одной строке), примерка идёт по отпечаткам в порядке пачки (вес
/// накапливается так же, как в `sample_batch`), чанки группы — параллельно, сливаются по порядку
/// строк. Ложет false, если бюджет вышел — остаток продолжится следующим вызовом.
fn step_sample_blur(part: &mut MixPartial, mask: &MaskMap, pixels: &ColorMap, deadline: Option<Instant>) -> bool {
    let w = (part.x1 - part.x0 + 1).max(1) as usize;
    let rows = (MIX_SAMPLE_CHUNK / w).max(64) as i32;
    let threads = crate::threads().max(1);
    while part.blur.as_ref().expect("акварель").row <= part.y1 {
        let ya = part.blur.as_ref().expect("акварель").row;
        let yb = (ya + rows * threads as i32 - 1).min(part.y1);
        let mut chunks: Vec<(i32, i32)> = Vec::new();
        let mut a = ya;
        while a <= yb {
            let b = (a + rows - 1).min(yb);
            chunks.push((a, b));
            a = b + 1;
        }
        // Каждый чанк владеет своей полосой весов; группа чанков считается параллельно.
        let results: Vec<BlurChunk> = {
            let pr: &MixPartial = part;
            if chunks.len() < 2 || threads < 2 {
                chunks.iter().map(|&(a, b)| {
                    let mut buf = vec![-1.0f64; (b - a + 1) as usize * w];
                    let r = sample_rows_blur(a, b, w, pr, mask, pixels, &mut buf);
                    (r, buf)
                }).collect()
            } else {
                crate::par::scope(|scope| {
                    let handles: Vec<_> = chunks.iter().map(|&(a, b)| scope.spawn(move || {
                        let mut buf = vec![-1.0f64; (b - a + 1) as usize * w];
                        let r = sample_rows_blur(a, b, w, pr, mask, pixels, &mut buf);
                        (r, buf)
                    })).collect();
                    handles.into_iter().map(|h| h.join().expect("полоса весов")).collect()
                })
            }
        };
        let k = 1.0 / ONE as f64;
        for ((sum, count, bnd), buf) in results {
            for (acc, v) in part.sample.sum.iter_mut().zip(sum) {
                *acc += v as f64 * k;
            }
            part.sample.count += count;
            let blur = part.blur.as_mut().expect("акварель");
            blur.fb = (blur.fb.0.min(bnd.0), blur.fb.1.min(bnd.1), blur.fb.2.max(bnd.2), blur.fb.3.max(bnd.3));
            blur.weight.parts.push(buf);
        }
        let blur = part.blur.as_mut().expect("акварель");
        blur.weight.per = rows.max(1) as usize;
        blur.row = yb + 1;
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return false;
        }
    }
    true
}

/// Пример холста под чанком строк `ya..=yb` для Акварели: полоса весов `weight` (этих строк),
/// обновление веса по отпечаткам в порядке пачки (как в `sample_batch`), целые суммы по пикселям
/// первого касания и его границы.
fn sample_rows_blur(ya: i32, yb: i32, w: usize, part: &MixPartial, mask: &MaskMap, pixels: &ColorMap, weight: &mut [f64]) -> ([u64; 4], u32, (i32, i32, i32, i32)) {
    let mut sum = [0u64; 4];
    let mut count = 0u32;
    let mut bounds = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for d in &part.batch {
        let opacity = d.shape.opacity();
        for_rows(d, mask, ya..yb + 1, i32::MIN..i32::MAX, |y, ra, rb, covs| {
            let row = (y - ya) as usize * w;
            let mut cached: (Key, Option<&Tile<Px>>) = ((i32::MIN, 0), None);
            for x in ra..=rb {
                let cov = covs[(x - ra) as usize];
                if cov <= 0.0 {
                    continue;
                }
                let gi = row + (x - part.x0) as usize;
                let first = weight[gi] < 0.0;
                if first {
                    weight[gi] = 0.0;
                    bounds = (bounds.0.min(x), bounds.1.min(y), bounds.2.max(x), bounds.3.max(y));
                }
                weight[gi] += (1.0 - weight[gi]) * (cov * opacity) as f64;
                if !first {
                    continue;
                }
                let key = key_of(x, y);
                if cached.0 != key {
                    cached = (key, pixels.tiles.get(&key));
                }
                let px = cached.1.map_or([0; 4], |t| t.0[(y.rem_euclid(TILE) * TILE + x.rem_euclid(TILE)) as usize]);
                for c in 0..4 {
                    sum[c] += px[c] as u64;
                }
                count += 1;
            }
        });
    }
    (sum, count, bounds)
}

/// Запись размытия порциями: плитки первого касания сняты с холста, пишутся с бюджетом кадра.
/// На паузе оставшиеся плитки возвращаются на холст (визуальных дыр нет), на возобновлении —
/// снова снимаются. Арифметика та же, что в атомарном `water_blur` (тот же `run`-зазор).
#[allow(clippy::too_many_arguments, reason = "внутренняя функция горячего цикла: параметры раздельно")]
fn step_water_blur(
    write: &mut BlurWrite,
    prep: &WaterPrep,
    weight: &Bands<f64>,
    sel: &crate::selection::Selection,
    pixels: &mut ColorMap,
    originals: &mut HashMap<Key, Option<Tile<Px>>>,
    changed: &mut HashSet<Key>,
    deadline: Option<Instant>,
) -> bool {
    let (x0, y0, x1, y1) = (prep.x0, prep.y0, prep.x1, prep.y1);
    let threads = crate::threads();
    let run = |job: &mut (Key, Option<Tile<Px>>)| -> bool {
        let ((tx, ty), tile) = job;
        let (tx0, ty0) = (*tx * TILE, *ty * TILE);
        let mut hit = false;
        let sel_all = sel.mask.tiles.is_empty();
        let sel_tile = if sel_all { None } else { sel.mask.tiles.get(&(*tx, *ty)) };
        for y in y0.max(ty0)..=y1.min(ty0 + TILE - 1) {
            let weights = weight.row(y);
            for x in x0.max(tx0)..=x1.min(tx0 + TILE - 1) {
                let a = weights[(x - weight.x0) as usize];
                if a < 0.0 {
                    continue;
                }
                let i = ((y - ty0) * TILE + x - tx0) as usize;
                let s = if sel_all { ONE } else { sel_tile.map_or(0, |t| t.0[i] as u32) };
                let a = a * s as f64 / ONE as f64;
                if a <= 0.0 {
                    continue;
                }
                hit = true;
                let t = tile.get_or_insert_with(|| Tile::filled([0; 4]));
                t.0[i] = lay(t.0[i], prep.at(x, y), a, false);
            }
        }
        hit
    };
    // Порции плиток с бюджетом кадра.
    let portion = (write.jobs.len().div_ceil(threads.max(1))).max(1);
    let mut i = 0;
    while i < write.jobs.len() {
        if let Some(dl) = deadline {
            if Instant::now() >= dl {
                if !write.paused {
                    // на паузе —остальное  плитки обратно на холст
                    for job in write.jobs[i..].iter_mut() {
                        if let Some(t) = job.1.take() {
                            pixels.tiles.insert(job.0, t);
                        }
                    }
                    write.paused = true;
                }
                return false;
            }
        }
        if write.paused {
            // возобновление — снова снимаем оставшиеся плитки
            for job in write.jobs[i..].iter_mut() {
                job.1 = pixels.tiles.remove(&job.0);
            }
            write.paused = false;
        }
        let end = (i + portion).min(write.jobs.len());
        let jobs = &mut write.jobs[i..end];
        let before: Vec<Option<Tile<Px>>> = jobs.iter().map(|(k, t)| if originals.contains_key(k) { None } else { t.clone() }).collect();
        let area = ((x1 - x0 + 1) * (y1 - y0 + 1)) as usize;
        let hits: Vec<bool> = if area < 40_000 || threads < 2 || jobs.len() < 2 {
            jobs.iter_mut().map(run).collect()
        } else {
            let chunk = jobs.len().div_ceil(threads);
            crate::par::scope(|scope| {
                let hs: Vec<_> = jobs.chunks_mut(chunk).map(|c| scope.spawn(move || c.iter_mut().map(run).collect::<Vec<bool>>())).collect();
                hs.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
            })
        };
        for (((key, tile), hit), old) in jobs.iter_mut().zip(hits).zip(before) {
            if hit {
                originals.entry(*key).or_insert(old);
                changed.insert(*key);
            }
            if let Some(t) = tile.take() {
                pixels.tiles.insert(*key, t);
            }
        }
        i = end;
    }
    true
}

/// Пример холста под большой пачкой чанками строк: у каждого чанка своя сетка «виден» (пиксель
/// принадлежит одной строке), суммы целые, в f64 переводятся по чанкам в порядке строк. Чанки
/// считаются группами по `threads` штук (параллельно), сливаются по порядку строк — арифметика
/// та же, что в `sample_batch`, расходится только группировка (как от числа потоков; разница не
/// превышает округления итогового u16). Ложет false, если бюджет вышел — остаток продолжится
/// следующим вызовом.
fn step_sample(part: &mut MixPartial, mask: &MaskMap, pixels: &ColorMap, deadline: Option<Instant>) -> bool {
    let w = (part.x1 - part.x0 + 1).max(1) as usize;
    let rows = (MIX_SAMPLE_CHUNK / w).max(64) as i32;
    let threads = crate::threads().max(1);
    while part.row <= part.y1 {
        let ya = part.row;
        let yb = (ya + rows * threads as i32 - 1).min(part.y1);
        // Чанки группы: пары строк по `rows` штук.
        let mut chunks: Vec<(i32, i32)> = Vec::new();
        let mut a = ya;
        while a <= yb {
            let b = (a + rows - 1).min(yb);
            chunks.push((a, b));
            a = b + 1;
        }
        // Неизменяемый заимствованный доступ для параллельных чанков — строго внутри блока,
        // чтобы после слияния `part` снова был изменяем.
        let sums: Vec<([u64; 4], u32)> = {
            let pr: &MixPartial = part;
            if chunks.len() < 2 || threads < 2 {
                chunks.iter().map(|&(a, b)| sample_rows(a, b, w, pr, mask, pixels)).collect()
            } else {
                crate::par::scope(|scope| {
                    let handles: Vec<_> = chunks.iter().map(|&(a, b)| scope.spawn(move || sample_rows(a, b, w, pr, mask, pixels))).collect();
                    handles.into_iter().map(|h| h.join().unwrap_or(([0u64; 4], 0))).collect()
                })
            }
        };
        let k = 1.0 / ONE as f64;
        for (sum, count) in sums {
            for (acc, v) in part.sample.sum.iter_mut().zip(sum) {
                *acc += v as f64 * k;
            }
            part.sample.count += count;
        }
        part.row = yb + 1;
        if deadline.is_some_and(|d| Instant::now() >= d) {
            return false;
        }
    }
    true
}

/// Пример холста под чанком строк `ya..=yb`: своя сетка «виден», целые суммы по пикселям,
/// которых она касается.
fn sample_rows(ya: i32, yb: i32, w: usize, part: &MixPartial, mask: &MaskMap, pixels: &ColorMap) -> ([u64; 4], u32) {
    let mut grid = vec![false; (yb - ya + 1) as usize * w];
    let mut sum = [0u64; 4];
    let mut count = 0u32;
    for d in &part.batch {
        for_rows(d, mask, ya..yb + 1, i32::MIN..i32::MAX, |y, ra, rb, covs| {
            let row = (y - ya) as usize * w;
            let mut cached: (Key, Option<&Tile<Px>>) = ((i32::MIN, 0), None);
            for x in ra..=rb {
                let cov = covs[(x - ra) as usize];
                if cov <= 0.0 {
                    continue;
                }
                let gi = row + (x - part.x0) as usize;
                if grid[gi] {
                    continue;
                }
                grid[gi] = true;
                let key = key_of(x, y);
                if cached.0 != key {
                    cached = (key, pixels.tiles.get(&key));
                }
                let px = cached.1.map_or([0; 4], |t| t.0[(y.rem_euclid(TILE) * TILE + x.rem_euclid(TILE)) as usize]);
                for c in 0..4 {
                    sum[c] += px[c] as u64;
                }
                count += 1;
            }
        });
    }
    (sum, count)
}

/// Запас растушёвки: радиус, точки (с предумножением), прошлая точка кисти.
type SmudgeState = (i32, Vec<[f32; 4]>, (f32, f32));

/// Коэффициенты растушёвки, подобранные по живой SAI 2026 (`paint-brush/tests/smudge_live.rs`):
/// отпечаток 0,87 размера; сдвиг под отпечатком — 0,83·плотность·покрытие шага; запас смешивается
/// с холстом на 0,22·плотность·покрытие и подхватывает холст на 0,7.
const SMUDGE_DAB: f32 = 0.87;
const SMUDGE_MOVE: f32 = 0.833;
const SMUDGE_CARRY: f32 = 0.222;
const SMUDGE_PICKUP: f32 = 0.7;

impl Stroke {
    /// Растушёвка: каждый отпечаток сдвигает пиксели под собой вдоль хода кисти на долю шага и
    /// смешивает их с запасом, который едет вместе с кистью.
    fn paint_smudge(&mut self, pixels: &mut ColorMap, rgb: [u8; 3], preserve_opacity: bool, sel: &crate::selection::Selection, originals: &mut HashMap<Key, Option<Tile<Px>>>) -> Vec<Key> {
        let Some(mix) = self.params.mix else { return Vec::new() };
        let softness = 1.0 - self.params.hardness.clamp(0.0, 1.0);
        let dabs: Vec<Pending> = std::mem::take(&mut self.pending);
        let mut changed: HashSet<Key> = HashSet::new();
        let one = ONE as f32;
        let brush = [rgb[0] as f32 / 255.0 * one, rgb[1] as f32 / 255.0 * one, rgb[2] as f32 / 255.0 * one, one];
        for d in dabs {
            let diameter = self.params.diameter_at(d.pressure) * SMUDGE_DAB;
            let dab = Dab::new(DabInput { diameter, softness, density: 1.0, density_factor: 1.0, density_scale: 1.0, flat: false, ver1: false, blot: false, taper: 0.0, amplify: 0.0, amplify_by_pressure: false });
            let density = self.params.density_at(d.pressure);
            let r = dab.outer().ceil() as i32 + 1;
            let n = (2 * r + 1) as usize;
            let (cx, cy) = (d.x.floor() as i32, d.y.floor() as i32);
            // запас — заново, если кисть только началась или размер сменился
            let fresh = self.smudge.as_ref().is_none_or(|s| s.0 != r);
            if fresh {
                let carry = pixels.read_rect(cx - r, cy - r, n, n).into_iter().map(|p| p.map(|v| v as f32)).collect();
                self.smudge = Some((r, carry, (d.x, d.y)));
                continue;
            }
            let (_, carry, last) = self.smudge.as_mut().unwrap();
            let (mx, my) = (d.x - last.0, d.y - last.1);
            *last = (d.x, d.y);
            // снимок области под отпечатком (с запасом на сдвиг)
            let pad = r + (mx.abs().max(my.abs()).ceil() as i32) + 2;
            let (sx0, sy0, sn) = (cx - pad, cy - pad, (2 * pad + 1) as usize);
            // снимок и доля выделения — плотными буферами, прямоугольником плиток, а не поиском
            // плитки на каждую точку; прежнее значение точки — из того же снимка (каждая точка
            // отпечатка пишется один раз, до записи она равна снимку)
            let raw = pixels.read_rect(sx0, sy0, sn, sn);
            let snap: Vec<[f32; 4]> = raw.iter().map(|p| p.map(|v| v as f32)).collect();
            let sel_rect: Option<Vec<u16>> = (!sel.mask.tiles.is_empty()).then(|| sel.mask.read_rect(sx0, sy0, sn, sn));
            let mut writes: Vec<(i32, i32, Px)> = Vec::new();
            let sample = |x: f32, y: f32| -> [f32; 4] {
                let (fx, fy) = (x - 0.5, y - 0.5);
                let (x0, y0) = (fx.floor(), fy.floor());
                let (tx, ty) = (fx - x0, fy - y0);
                let at = |xx: i32, yy: i32| -> [f32; 4] {
                    let (u, v) = ((xx - sx0).clamp(0, sn as i32 - 1) as usize, (yy - sy0).clamp(0, sn as i32 - 1) as usize);
                    snap[v * sn + u]
                };
                let (a, b, c, e) = (at(x0 as i32, y0 as i32), at(x0 as i32 + 1, y0 as i32), at(x0 as i32, y0 as i32 + 1), at(x0 as i32 + 1, y0 as i32 + 1));
                std::array::from_fn(|k| (a[k] * (1.0 - tx) + b[k] * tx) * (1.0 - ty) + (c[k] * (1.0 - tx) + e[k] * tx) * ty)
            };
            let color = if mix.smudge_color > 0.0 && d.pressure > mix.smudge_uncolor { mix.smudge_color } else { 0.0 };
            for (j, kk) in carry.iter_mut().enumerate() {
                let (u, v) = (j as i32 % n as i32 - r, j as i32 / n as i32 - r);
                let (x, y) = (cx + u, cy + v);
                let dist = (((x as f32 + 0.5) - d.x).powi(2) + ((y as f32 + 0.5) - d.y).powi(2)).sqrt();
                let cov = dab.coverage(dist);
                if cov <= 0.0 {
                    continue;
                }
                let si = (y - sy0) as usize * sn + (x - sx0) as usize;
                let s = sel_rect.as_ref().map_or(one, |m| m[si] as f32) / one;
                if s <= 0.0 {
                    continue;
                }
                let m = (cov * density * SMUDGE_MOVE).min(1.0) * s;
                let mut px = sample(x as f32 + 0.5 - m * mx, y as f32 + 0.5 - m * my);
                let mb = (cov * density * SMUDGE_CARRY).min(1.0) * s;
                let before = px;
                for c in 0..4 {
                    px[c] += (kk[c] - px[c]) * mb;
                    kk[c] += (before[c] - kk[c]) * SMUDGE_PICKUP;
                }
                if color > 0.0 {
                    let mc = (cov * density * color).min(1.0) * s;
                    for c in 0..4 {
                        px[c] += (brush[c] - px[c]) * mc;
                    }
                }
                let old = raw[si];
                let mut out: Px = std::array::from_fn(|c| px[c].round().clamp(0.0, one) as u16);
                out[3] = out[3].max(out[0]).max(out[1]).max(out[2]);
                if preserve_opacity {
                    // непрозрачность прежняя, цвет — новый
                    let a = old[3] as f32;
                    let na = (out[3] as f32).max(1.0);
                    for v in out.iter_mut().take(3) {
                        *v = (*v as f32 * a / na).round().clamp(0.0, a) as u16;
                    }
                    out[3] = old[3];
                }
                if out == old {
                    continue;
                }
                writes.push((x, y, out));
            }
            // запись — после прохода (точки разные, порядок не важен); по плитке за раз
            writes.sort_unstable_by_key(|&(x, y, _)| key_of(x, y));
            for group in writes.chunk_by(|a, b| key_of(a.0, a.1) == key_of(b.0, b.1)) {
                let key = key_of(group[0].0, group[0].1);
                if changed.insert(key) {
                    originals.entry(key).or_insert_with(|| pixels.tiles.get(&key).cloned());
                }
                let tile = pixels.tile_mut(key);
                for &(x, y, out) in group {
                    tile.0[index_of(x, y)] = out;
                }
            }
        }
        let keys: Vec<Key> = changed.into_iter().collect();
        self.touched.extend(keys.iter().copied());
        keys
    }
}

/// Пачка отпечатков кладёт краску `paint`. Плитки независимы: каждая получает свои отпечатки в
/// прежнем порядке, поэтому результат тот же, что при поштучном счёте; много работы — параллельно.
#[allow(clippy::too_many_arguments, reason = "inner hot-loop function: separate parameters")]
fn lay_batch(
    pixels: &mut ColorMap,
    batch: &[Pending],
    mask: &MaskMap,
    paint: [f64; 4],
    marker: Option<[f64; 3]>,
    preserve_opacity: bool,
    sel: &crate::selection::Selection,
    originals: &mut HashMap<Key, Option<Tile<Px>>>,
    changed: &mut HashSet<Key>,
    height: Option<&crate::tile::HeightMap>,
) {
    // плитка → отпечатки, чей прямоугольник её задевает. За холстом плитки НЕ обрезаем: пример
    // следующей пачки читает их обратно (отпечаток у края холста «заглядывает» за край) —
    // обрезка меняла бы цвет у границ холста (MIXHASH).
    let mut per_tile: HashMap<Key, Vec<usize>> = HashMap::new();
    let mut work = 0usize;
    for (n, d) in batch.iter().enumerate() {
        let reach = d.shape.outer() + 1.0;
        let (x0, x1) = ((d.x - reach).floor() as i32, (d.x + reach).ceil() as i32);
        let (y0, y1) = ((d.y - reach).floor() as i32, (d.y + reach).ceil() as i32);
        for ty in y0.div_euclid(TILE)..=y1.div_euclid(TILE) {
            for tx in x0.div_euclid(TILE)..=x1.div_euclid(TILE) {
                per_tile.entry((tx, ty)).or_default().push(n);
            }
        }
        work += ((x1 - x0 + 1) * (y1 - y0 + 1)) as usize;
    }
    let mut jobs: Vec<(Key, Option<Tile<Px>>, Vec<usize>)> =
        per_tile.into_iter().map(|(k, list)| (k, pixels.tiles.remove(&k), list)).collect();
    // одна плитка: отпечатки по очереди, точки — как в `for_rows`, только в пределах плитки
    let run = |job: &mut (Key, Option<Tile<Px>>, Vec<usize>)| -> bool {
        let ((tx, ty), tile, list) = job;
        let (tx0, ty0) = (*tx * TILE, *ty * TILE);
        let mut hit = false;
        // выделение — плиткой (как `sel.amount`, без поиска на каждую точку)
        let sel_all = sel.mask.tiles.is_empty();
        let sel_tile = if sel_all { None } else { sel.mask.tiles.get(&(*tx, *ty)) };
        let hgt = height.and_then(|h| h.tiles.get(&(*tx, *ty)));
        for &n in list.iter() {
            let d = &batch[n];
            let opacity = d.shape.opacity() * if marker.is_some() { marker_dab_scale() } else { 1.0 };
            // У обычной круглой кисти нет цвета в отдельных точках отпечатка. Не ищем его
            // у каждого пикселя большой Акварели; цветной stamp и свои цвета оставлены ниже.
            let plain = d.color.is_none() && !matches!(&d.shape, Shape::Stamp(st, ..) if st.color.is_some());
            // a real brush's hair: its own paint
            let paint = if d.tint == [1.0; 3] {
                paint
            } else {
                let t = d.tint;
                [0, 1, 2, 3].map(|c| if c == 3 { paint[3] } else { (paint[c] * t[c] as f64).clamp(0.0, paint[3]) })
            };
            for_rows(d, mask, ty0..ty0 + TILE, tx0..tx0 + TILE, |y, ra, rb, covs| {
                if y < ty0 || y >= ty0 + TILE {
                    return;
                }
                for x in ra.max(tx0)..=rb.min(tx0 + TILE - 1) {
                    let cov = covs[(x - ra) as usize];
                    if cov <= 0.0 {
                        continue;
                    }
                    let i = ((y - ty0) * TILE + x - tx0) as usize;
                    let s = if sel_all { ONE } else { sel_tile.map_or(0, |t| t.0[i] as u32) };
                    if s == 0 {
                        continue;
                    }
                    let mut cov = cov * s as f32 / ONE as f32 * d.amount;
                    if d.skim > 0.0 {
                        // the valleys (no paint, thin paint) are reached only when pressed
                        let h = hgt.map_or(0.0, |t| (t.0[i] as f32 / 255.0 / 0.6).min(1.0));
                        cov *= 1.0 - d.skim * (1.0 - h);
                    }
                    hit = true;
                    let t = tile.get_or_insert_with(|| Tile::filled([0; 4]));
                    t.0[i] = match marker {
                        Some(brush) => lay_marker(t.0[i], paint, brush, (cov * opacity) as f64),
                        None if plain => lay(t.0[i], paint, (cov * opacity) as f64, preserve_opacity),
                        None => {
                            // цветной отпечаток: своя краска точки, плотность — в `d.color[3]`
                            let own = d.shape.color_at(x as f32 + 0.5 - d.x, y as f32 + 0.5 - d.y).map(|c| {
                                let k = d.color.map_or(1.0, |p| p[3]);
                                [c[0] as f64 * k, c[1] as f64 * k, c[2] as f64 * k, k]
                            });
                            lay(t.0[i], own.or(d.color).unwrap_or(paint), (cov * opacity) as f64, preserve_opacity)
                        }
                    };
                }
            });
        }
        hit
    };
    let threads = crate::threads();
    // прежний вид плиток — до правки (для отмены)
    let before: Vec<Option<Tile<Px>>> = jobs.iter().map(|(k, t, _)| if originals.contains_key(k) { None } else { t.clone() }).collect();
    let hits: Vec<bool> = if work < 150_000 || threads < 2 || jobs.len() < 2 {
        jobs.iter_mut().map(run).collect()
    } else {
        let chunk = jobs.len().div_ceil(threads);
        crate::par::scope(|scope| {
            let handles: Vec<_> = jobs.chunks_mut(chunk).map(|c| scope.spawn(move || c.iter_mut().map(run).collect::<Vec<bool>>())).collect();
            handles.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        })
    };
    for (((key, tile, _), hit), old) in jobs.into_iter().zip(hits).zip(before) {
        if hit {
            originals.entry(key).or_insert(old);
            changed.insert(key);
        }
        if let Some(t) = tile {
            pixels.tiles.insert(key, t);
        }
    }
}

/// Средний цвет под пачкой. Для Акварели та же сетка одновременно накапливает вес размытия:
/// покрытие каждой точки не приходится пересчитывать второй раз.
fn sample_batch<T: Copy + Send + Sync, const BOUNDS: bool>(
    batch: &[Pending],
    mask: &MaskMap,
    pixels: &ColorMap,
    fill: T,
    update: impl Fn(&mut T, f32, f32) -> bool + Sync,
) -> (Bands<T>, Sample, (i32, i32, i32, i32)) {
    let gx0 = batch_bounds(batch).0;
    let (weight, parts) = Bands::run(batch, fill, |ya, yb, part: &mut [T]| {
        let gw = part.len() / (yb - ya).max(1) as usize;
        let (mut sum, mut count) = ([0u64; 4], 0u32);
        let mut bounds = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for d in batch {
            let opacity = d.shape.opacity();
            for_rows(d, mask, ya..yb, i32::MIN..i32::MAX, |y, ra, rb, covs| {
                let row = (y - ya) as usize * gw;
                let mut cached: (Key, Option<&Tile<Px>>) = ((i32::MIN, 0), None);
                for x in ra..=rb {
                    let cov = covs[(x - ra) as usize];
                    if cov <= 0.0 { continue; }
                    let first = update(&mut part[row + (x - gx0) as usize], cov, opacity);
                    if !first { continue; }
                    if BOUNDS {
                        bounds = (bounds.0.min(x), bounds.1.min(y), bounds.2.max(x), bounds.3.max(y));
                    }
                    let key = key_of(x, y);
                    if cached.0 != key {
                        cached = (key, pixels.tiles.get(&key));
                    }
                    let px = cached.1.map_or([0; 4], |t| t.0[(y.rem_euclid(TILE) * TILE + x.rem_euclid(TILE)) as usize]);
                    for c in 0..4 {
                        sum[c] += px[c] as u64;
                    }
                    count += 1;
                }
            });
        }
        (sum, count, bounds)
    });
    let k = 1.0 / ONE as f64;
    let mut sample = Sample::default();
    let mut bounds = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for (sum, count, b) in parts {
        for (acc, v) in sample.sum.iter_mut().zip(sum) {
            *acc += v as f64 * k;
        }
        sample.count += count;
        if BOUNDS {
            bounds = (bounds.0.min(b.0), bounds.1.min(b.1), bounds.2.max(b.2), bounds.3.max(b.3));
        }
    }
    (weight, sample, bounds)
}

/// Акварель: пиксели под пачкой сдвигаются к размытому слою на долю, набранную отпечатками.
/// Результат подготовки: буфер копии уровня (размытый), оси координат и границы первого
/// касания. Чанковый write-loop читает его между вызовами; атомарный путь — сразу.
struct WaterPrep {
    buf: Vec<[f64; 4]>,
    w: usize,
    lx0: i32,
    ly0: i32,
    xs: Vec<(usize, f64)>,
    ys: Vec<(usize, f64)>,
    k: i32,
    /// Границы первого касания — по плиткам они обходятся в write-loop.
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

impl WaterPrep {
    /// Размытое в точке слоя: на уровне 0 — сама точка копии, выше — двулинейно между центрами.
    fn at(&self, x: i32, y: i32) -> [f64; 4] {
        if self.k == 1 {
            return self.buf[(y - self.ly0) as usize * self.w + (x - self.lx0) as usize];
        }
        let (i, fu) = self.xs[(x - self.x0) as usize];
        let (j, fv) = self.ys[(y - self.y0) as usize];
        let p = |i: usize, j: usize| self.buf[j * self.w + i];
        let (a, b, c, d) = (p(i, j), p(i + 1, j), p(i, j + 1), p(i + 1, j + 1));
        std::array::from_fn(|n| {
            let top = a[n] + (b[n] - a[n]) * fu;
            let bot = c[n] + (d[n] - c[n]) * fu;
            top + (bot - top) * fv
        })
    }
}

// Буфер копии уровня переиспользуется между пачками: выделять и обнулять десятки мегабайт
// на каждую пачку дороже самого счёта. Общая точка для подготовки и write-loop.
thread_local!(static WATER_BUF: std::cell::RefCell<Vec<[f64; 4]>> = const { std::cell::RefCell::new(Vec::new()) });

/// Подготовка воды: копия уровня (недостающие плитки — среднее квадратов k×k, параллельно),
/// заполнение буфера, размытие и оси координат. Атомарна и дёшева (уровень — с запасом k×k).
fn water_blur_prep(
    pixels: &ColorMap,
    bounds: (i32, i32, i32, i32),
    size: f32,
    cache: &mut HashMap<(u32, Key), Box<[[f64; 4]]>>,
) -> Option<WaterPrep> {
    let (level, r1, r2) = crate::mix::water_blur_level(size);
    let k = 1i32 << level;
    let threads = crate::threads();
    // Отрицательный вес означает точку вне всех отпечатков.
    let (x0, y0, x1, y1) = bounds;
    if x0 > x1 {
        return None;
    }
    // Копия в точках уровня (точка копии — квадрат k×k слоя, сетка от начала холста) с запасом
    // на радиус размытия и на двулинейный возврат.
    let m = (r1 + r2) as i32 + 2;
    let (lx0, ly0) = (x0.div_euclid(k) - m, y0.div_euclid(k) - m);
    let (lx1, ly1) = (x1.div_euclid(k) + m, y1.div_euclid(k) + m);
    let (w, h) = ((lx1 - lx0 + 1) as usize, (ly1 - ly0 + 1) as usize);
    let scale = 1.0 / (ONE as f64 * (k * k) as f64);
    let side = (TILE / k) as usize; // точек уровня на сторону плитки
    // недостающие плитки копии: среднее квадратов k×k, плитки — параллельно
    let (fx0, fy0, fx1, fy1) = (lx0 * k, ly0 * k, (lx1 + 1) * k - 1, (ly1 + 1) * k - 1);
    let mut missing = Vec::new();
    for ty in fy0.div_euclid(TILE)..=fy1.div_euclid(TILE) {
        for tx in fx0.div_euclid(TILE)..=fx1.div_euclid(TILE) {
            if !cache.contains_key(&(level, (tx, ty))) {
                missing.push((tx, ty));
            }
        }
    }
    let shrink = |key: &Key| -> Box<[[f64; 4]]> {
        let mut out = vec![[0.0f64; 4]; side * side];
        if let Some(t) = pixels.tiles.get(key) {
            for (i, px) in t.0.iter().enumerate() {
                let (x, y) = (i % TILE as usize, i / TILE as usize);
                let v = &mut out[(y / k as usize) * side + x / k as usize];
                for c in 0..4 {
                    v[c] += px[c] as f64;
                }
            }
            for v in out.iter_mut() {
                *v = v.map(|c| c * scale);
            }
        }
        out.into_boxed_slice()
    };
    let blocks: Vec<Box<[[f64; 4]]>> = if missing.len() < 4 || threads < 2 {
        missing.iter().map(shrink).collect()
    } else {
        let per = missing.len().div_ceil(threads);
        crate::par::scope(|scope| {
            let hs: Vec<_> = missing.chunks(per).map(|c| scope.spawn(move || c.iter().map(shrink).collect::<Vec<_>>())).collect();
            hs.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        })
    };
    cache.extend(missing.into_iter().map(|key| (level, key)).zip(blocks));
    let mut buf = WATER_BUF.with(|b| std::mem::take(&mut *b.borrow_mut()));
    buf.resize(w * h, [0.0; 4]);
    buf.truncate(w * h);
    // строки копии — отрезками по плиткам (плитка из таблицы — раз на отрезок), строки параллельно
    let fill = |j0: usize, lines: &mut [[f64; 4]]| {
        for (dj, line) in lines.chunks_mut(w).enumerate() {
            let fy = (ly0 + (j0 + dj) as i32) * k;
            let row = (fy.rem_euclid(TILE) / k) as usize * side;
            let mut i = 0;
            while i < w {
                let fx = (lx0 + i as i32) * k;
                let cx = (fx.rem_euclid(TILE) / k) as usize;
                let n = (side - cx).min(w - i);
                let block = &cache[&(level, key_of(fx, fy))];
                line[i..i + n].copy_from_slice(&block[row + cx..row + cx + n]);
                i += n;
            }
        }
    };
    if w * h < 40_000 || threads < 2 {
        fill(0, &mut buf);
    } else {
        let per = h.div_ceil(threads);
        crate::par::scope(|scope| {
            for (n, part) in buf.chunks_mut(per * w).enumerate() {
                let fill = &fill;
                scope.spawn(move || fill(n * per, part));
            }
        });
    }
    for r in [r1, r2] {
        crate::mix::box_blur(&mut buf, w, h, r, false);
        crate::mix::box_blur(&mut buf, w, h, r, true);
    }
    // В каждой строке дробная координата Y одинакова, а в каждом столбце — X.
    // Сохраняем те же операции f64 и порядок интерполяции, только не повторяем деление и floor
    // для каждого пикселя большого отпечатка.
    let axis = |start: i32, end: i32, origin: i32| -> Vec<(usize, f64)> {
        (start..=end).map(|p| {
            let q = (p as f64 + 0.5) / k as f64 - 0.5 - origin as f64;
            let floor = q.floor();
            (floor as usize, q - floor)
        }).collect()
    };
    let xs = if k == 1 { Vec::new() } else { axis(x0, x1, lx0) };
    let ys = if k == 1 { Vec::new() } else { axis(y0, y1, ly0) };
    Some(WaterPrep { buf, w, lx0, ly0, xs, ys, k, x0, y0, x1, y1 })
}

/// Атомарный путь Акварели: подготовка + полный write-loop одним вызовом (как до дробления).
#[allow(clippy::too_many_arguments, reason = "внутренняя функция горячего цикла: параметры раздельно")]
fn water_blur(
    pixels: &mut ColorMap,
    weight: &Bands<f64>,
    bounds: (i32, i32, i32, i32),
    size: f32,
    sel: &crate::selection::Selection,
    originals: &mut HashMap<Key, Option<Tile<Px>>>,
    changed: &mut HashSet<Key>,
    cache: &mut HashMap<(u32, Key), Box<[[f64; 4]]>>,
) {
    let Some(mut prep) = water_blur_prep(pixels, bounds, size, cache) else { return; };
    let (x0, y0, x1, y1) = (prep.x0, prep.y0, prep.x1, prep.y1);
    let threads = crate::threads();
    // Пиксели сдвигаются к размытому на свою долю — по плиткам, плитки параллельно.
    let mut jobs: Vec<(Key, Option<Tile<Px>>)> = Vec::new();
    for ty in y0.div_euclid(TILE)..=y1.div_euclid(TILE) {
        for tx in x0.div_euclid(TILE)..=x1.div_euclid(TILE) {
            jobs.push(((tx, ty), pixels.tiles.remove(&(tx, ty))));
        }
    }
    let (weight, prep_ref) = (&weight, &prep);
    let run = |job: &mut (Key, Option<Tile<Px>>)| -> bool {
        let ((tx, ty), tile) = job;
        let (tx0, ty0) = (*tx * TILE, *ty * TILE);
        let mut hit = false;
        // выделение — плиткой (как `sel.amount`, без поиска на точку)
        let sel_all = sel.mask.tiles.is_empty();
        let sel_tile = if sel_all { None } else { sel.mask.tiles.get(&(*tx, *ty)) };
        for y in y0.max(ty0)..=y1.min(ty0 + TILE - 1) {
            let weights = weight.row(y);
            for x in x0.max(tx0)..=x1.min(tx0 + TILE - 1) {
                let a = weights[(x - weight.x0) as usize];
                if a < 0.0 {
                    continue;
                }
                let i = ((y - ty0) * TILE + x - tx0) as usize;
                let s = if sel_all { ONE } else { sel_tile.map_or(0, |t| t.0[i] as u32) };
                let a = a * s as f64 / ONE as f64;
                if a <= 0.0 {
                    continue;
                }
                hit = true;
                let t = tile.get_or_insert_with(|| Tile::filled([0; 4]));
                t.0[i] = lay(t.0[i], prep_ref.at(x, y), a, false);
            }
        }
        hit
    };
    let before: Vec<Option<Tile<Px>>> = jobs.iter().map(|(k, t)| if originals.contains_key(k) { None } else { t.clone() }).collect();
    let area = ((x1 - x0 + 1) * (y1 - y0 + 1)) as usize;
    let hits: Vec<bool> = if area < 40_000 || threads < 2 || jobs.len() < 2 {
        jobs.iter_mut().map(run).collect()
    } else {
        let chunk = jobs.len().div_ceil(threads);
        crate::par::scope(|scope| {
            let hs: Vec<_> = jobs.chunks_mut(chunk).map(|c| scope.spawn(move || c.iter_mut().map(run).collect::<Vec<bool>>())).collect();
            hs.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
        })
    };
    for (((key, tile), hit), old) in jobs.into_iter().zip(hits).zip(before) {
        if hit {
            originals.entry(key).or_insert(old);
            changed.insert(key);
        }
        if let Some(t) = tile {
            pixels.tiles.insert(key, t);
        }
    }
    WATER_BUF.with(|b| *b.borrow_mut() = std::mem::take(&mut prep.buf));
}

/// Самая жёсткая ступень от 20 px: форма отпечатка в маску штриха — максимумом.
fn add_to_hard_mask(mask: &mut MaskMap, px: f32, py: f32, shape: &Shape) {
    let Some((inner, edge, a)) = shape.mask() else { return };
    let reach = inner + edge + 1.0;
    // В середине большого отпечатка покрытие точно равно максимуму. Небольшой запас у
    // границы сохраняет прежний результат округления при вычислении корня.
    let flat = (inner - 0.01).max(0.0);
    let flat2 = flat * flat;
    let (x0, x1) = ((px - reach).floor() as i32, (px + reach).ceil() as i32);
    let (y0, y1) = ((py - reach).floor() as i32, (py + reach).ceil() as i32);
    // по плиткам: плитка берётся из таблицы один раз, строка — только в пределах круга (с
    // запасом); значения те же, что при обходе по точкам
    let paint = |key: Key, t: &mut Tile<u16>| -> bool {
        let (bx, by) = (key.0 * TILE, key.1 * TILE);
        let mut hit = false;
        for y in y0.max(by)..=y1.min(by + TILE - 1) {
            let cy = y as f32 + 0.5 - py;
            let w2 = (reach + 1.0) * (reach + 1.0) - cy * cy;
            if w2 < 0.0 {
                continue;
            }
            let w = w2.sqrt() + 1.0;
            let (ra, rb) = (x0.max(bx).max((px - w).floor() as i32), x1.min(bx + TILE - 1).min((px + w).ceil() as i32));
            let row = ((y - by) * TILE) as usize;
            for x in ra..=rb {
                let i = row + (x - bx) as usize;
                if t.0[i] == 16384 {
                    hit = true;
                    continue;
                }
                let cx = x as f32 + 0.5 - px;
                let d2 = cx * cx + cy * cy;
                let v = if d2 <= flat2 {
                    16384
                } else {
                    let e = (d2.sqrt() - inner).max(0.0);
                    let f = (1.0 - e / edge).max(0.0);
                    (((f * f * f - f) * a + f) * 16384.0) as i32
                };
                if v > 0 {
                    t.0[i] = t.0[i].max(v as u16);
                    hit = true;
                }
            }
        }
        hit
    };
    let keys: Vec<Key> = (y0.div_euclid(TILE)..=y1.div_euclid(TILE)).flat_map(|ty| (x0.div_euclid(TILE)..=x1.div_euclid(TILE)).map(move |tx| (tx, ty))).collect();
    let threads = crate::threads();
    if keys.len() < 64 || threads < 2 {
        for key in keys {
            match mask.tiles.get_mut(&key) {
                Some(t) => {
                    paint(key, t);
                }
                None => {
                    let mut t = Tile::filled(0);
                    if paint(key, &mut t) {
                        mask.tiles.insert(key, t);
                    }
                }
            }
        }
        return;
    }
    // большой отпечаток: плитки — параллельно
    let mut jobs: Vec<(Key, Option<Tile<u16>>, bool)> = keys.into_iter().map(|k| { let t = mask.tiles.remove(&k); let had = t.is_some(); (k, t, had) }).collect();
    let chunk = jobs.len().div_ceil(threads);
    crate::par::scope(|scope| {
        for part in jobs.chunks_mut(chunk) {
            let paint = &paint;
            scope.spawn(move || {
                for (key, tile, keep) in part.iter_mut() {
                    let t = tile.get_or_insert_with(|| Tile::filled(0));
                    // оставить плитку: была раньше или отпечаток её задел
                    *keep |= paint(*key, t);
                }
            });
        }
    });
    for (key, tile, keep) in jobs {
        // новая плитка, которую отпечаток не задел, не нужна (как раньше)
        if let Some(t) = tile.filter(|_| keep) {
            mask.tiles.insert(key, t);
        }
    }
}

/// Строки отпечатка в пределах `rows` и столбцов `cols`: `f(y, x_from, x_to, покрытия)`,
/// покрытие точки x — `покрытия[x - x_from]`. `mask` — маска штриха самой жёсткой
/// ступени от 20 px: покрытие не больше её.
fn for_rows(d: &Pending, mask: &MaskMap, rows: std::ops::Range<i32>, cols: std::ops::Range<i32>, mut f: impl FnMut(i32, i32, i32, &[f32])) {
    let masked = d.shape.mask().is_some();
    let reach = d.shape.outer() + 1.0;
    let (x0, x1) = ((d.x - reach).floor() as i32, (d.x + reach).ceil() as i32);
    let (y0, y1) = ((d.y - reach).floor() as i32, (d.y + reach).ceil() as i32);
    // только строки из `rows`: полосы потоков и плитки не перебирают чужие строки
    let (y0, y1) = (y0.max(rows.start), y1.min(rows.end - 1));
    let round = d.shape.coverage(reach - 1.0) <= 0.0;
    let flat_cov = d.shape.coverage(0.0);
    // внутри этого круга покрытие постоянно — без корня; маска и текстура — всё равно после
    let flat_r2 = d.shape.flat_r2();
    // покрытие строки — одним плотным циклом в буфер (без вызова на каждую точку)
    let mut covs: Vec<f32> = Vec::new();
    let mut mrow: Vec<u16> = Vec::new();
    for y in y0..=y1 {
        let cy = y as f32 + 0.5 - d.y;
        let (mut ra, mut rb) = (x0, x1);
        if round {
            let w2 = reach * reach - cy * cy;
            if w2 < 0.0 {
                continue;
            }
            let w = w2.sqrt() + 1.0;
            ra = ra.max((d.x - 0.5 - w).floor() as i32);
            rb = rb.min((d.x - 0.5 + w).ceil() as i32);
        }
        let (ra, rb) = (ra.max(cols.start), rb.min(cols.end - 1));
        if ra > rb {
            continue;
        }
        if masked {
            // строка маски: плитка из таблицы — раз на TILE точек, а не на каждую
            mrow.clear();
            let mut x = ra;
            while x <= rb {
                let end = rb.min((x.div_euclid(TILE) + 1) * TILE - 1);
                match mask.tiles.get(&key_of(x, y)) {
                    Some(t) => {
                        let i = crate::tile::index_of(x, y);
                        mrow.extend_from_slice(&t.0[i..i + (end - x + 1) as usize]);
                    }
                    None => mrow.resize(mrow.len() + (end - x + 1) as usize, 0),
                }
                x = end + 1;
            }
        }
        covs.clear();
        if let Shape::Sai(dab, _) = &d.shape {
            // a round dab: first every pixel's distance, in plain loops the compiler makes
            // vector code of (several square roots at once), then the profile; the same
            // arithmetic as one pixel at a time below, so the same values
            let n = (rb - ra + 1) as usize;
            covs.resize(n, 0.0);
            for (k, c) in covs.iter_mut().enumerate() {
                let cx = (ra + k as i32) as f32 + 0.5 - d.x;
                let d2 = cx * cx + cy * cy;
                *c = if d2 < flat_r2 { -1.0 } else { d2.sqrt() };
            }
            for c in covs.iter_mut() {
                *c = if *c < 0.0 { flat_cov } else { dab.coverage(*c) };
            }
            if masked {
                for (c, m) in covs.iter_mut().zip(&mrow) {
                    *c = c.min(*m as f32 / 16384.0);
                }
            }
            if let Some(g) = &d.grain {
                for (k, c) in covs.iter_mut().enumerate() {
                    *c = g.apply(*c, ra + k as i32, y);
                }
            }
        } else {
            covs.extend((ra..=rb).map(|x| {
                let cx = x as f32 + 0.5 - d.x;
                let d2 = cx * cx + cy * cy;
                let mut cov = if d2 < flat_r2 { flat_cov } else { d.shape.coverage_at(cx, cy, d2) };
                if masked {
                    cov = cov.min(mrow[(x - ra) as usize] as f32 / 16384.0);
                }
                match &d.grain {
                    Some(g) => g.apply(cov, x, y),
                    None => cov,
                }
            }));
        }
        f(y, ra, rb, &covs);
    }
}

/// Сетка над пачкой по полосам строк: каждая полоса выделяется, заполняется и считается в своём
/// потоке (у огромных кистей сетка — сотни мегабайт, выделять её одним куском в одном потоке
/// дороже самого счёта). Полосы — по `per` строк, последняя короче.
struct Bands<T> {
    x0: i32,
    y0: i32,
    w: usize,
    per: usize,
    parts: Vec<Vec<T>>,
}

impl<T: Copy + Send + Sync> Bands<T> {
    /// `f(ya, yb, полоса)` для строк `ya..yb`; полоса — `(yb - ya) × w`, начало — `x0`.
    fn run<R: Send>(batch: &[Pending], fill: T, f: impl Fn(i32, i32, &mut [T]) -> R + Sync) -> (Self, Vec<R>) {
        let (x0, y0, w, h) = batch_bounds(batch);
        let threads = crate::threads();
        let bands = if w * h < 40_000 || threads < 2 { 1 } else { threads };
        let per = h.div_ceil(bands).max(1);
        let count = if w == 0 { 0 } else { h.div_ceil(per) };
        let job = |n: usize| {
            let rows = per.min(h - n * per);
            let ya = y0 + (n * per) as i32;
            let mut v = vec![fill; rows * w];
            let r = f(ya, ya + rows as i32, &mut v);
            (v, r)
        };
        let out: Vec<(Vec<T>, R)> = if count <= 1 {
            (0..count).map(job).collect()
        } else {
            crate::par::scope(|scope| {
                let job = &job;
                let hs: Vec<_> = (0..count).map(|n| scope.spawn(move || job(n))).collect();
                hs.into_iter().map(|h| h.join().expect("mesh strip")).collect()
            })
        };
        let (parts, res) = out.into_iter().unzip();
        (Bands { x0, y0, w, per, parts }, res)
    }
    fn row(&self, y: i32) -> &[T] {
        let row = (y - self.y0) as usize;
        let b = row / self.per;
        let start = (row - b * self.per) * self.w;
        &self.parts[b][start..start + self.w]
    }
}

/// Прямоугольник пачки отпечатков: x0, y0, ширина, высота.
fn batch_bounds(batch: &[Pending]) -> (i32, i32, usize, usize) {
    let mut b = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for d in batch {
        let reach = d.shape.outer() + 1.0;
        b.0 = b.0.min((d.x - reach).floor() as i32);
        b.1 = b.1.min((d.y - reach).floor() as i32);
        b.2 = b.2.max((d.x + reach).ceil() as i32);
        b.3 = b.3.max((d.y + reach).ceil() as i32);
    }
    (b.0, b.1, (b.2 - b.0 + 1).max(0) as usize, (b.3 - b.1 + 1).max(0) as usize)
}

/// Пиксель сдвигается к краске `paint` (предумноженной, 0..=1) на долю `a`.
/// Маркер кладёт отпечатки слабее остальных кистей «Ver1»: множитель подобран по живой SAI 2017
/// (перекраска непрозрачного при нажиме 0,3 / 0,5 / 0,75 — 0,66 / 0,84 / 0,954;
/// docs/16-mixing.md); 0,41 — после перехода жёсткой ступени на код образца (0.8.11). По коду образца не объяснён.
const MARKER_DAB_SCALE: f32 = 0.41;

fn marker_dab_scale() -> f32 {
    MARKER_DAB_SCALE
}

/// Маркер, как в образце: из двух результатов — «перекрасить цветом кисти, сохранив
/// непрозрачность пикселя» и обычного «сдвинуть к краске пачки» — берётся тот, что
/// непрозрачнее; при равенстве — перекраска. Поэтому на непрозрачном Маркер кладёт чистый цвет и
/// не тянет подхваченное дальше, а краска с примесью ложится только туда, где было прозрачнее.
fn lay_marker(px: Px, paint: [f64; 4], brush: [f64; 3], a: f64) -> Px {
    let k = ONE as f64;
    let v = px.map(|c| c as f64 / k);
    let mut normal = [0.0f64; 4];
    let mut recolour = [0.0f64; 4];
    for i in 0..4 {
        normal[i] = v[i] + (paint[i] - v[i]) * a;
        let target = if i < 3 { brush[i] * v[3] } else { v[3] };
        recolour[i] = v[i] + (target - v[i]) * a;
    }
    // сравнение — в шкале образца (0x4000 = 1): разница меньше его шага не считается
    let q14 = |v: f64| (v * 16384.0).round() as i32;
    let out = if q14(recolour[3]) < q14(normal[3]) { normal } else { recolour };
    let q = |v: f64| (v.clamp(0.0, 1.0) * k + 0.5) as u16;
    let al = q(out[3]);
    [q(out[0]).min(al), q(out[1]).min(al), q(out[2]).min(al), al]
}

fn lay(px: Px, paint: [f64; 4], a: f64, preserve_opacity: bool) -> Px {
    let k = ONE as f64;
    let mut out = [0.0f64; 4];
    for i in 0..4 {
        let v = px[i] as f64 / k;
        out[i] = v + (paint[i] - v) * a;
    }
    if preserve_opacity {
        // непрозрачность остаётся прежней, меняется только цвет
        let old = px[3] as f64 / k;
        let s = if out[3] > 1e-9 { old / out[3] } else { 0.0 };
        for v in out.iter_mut().take(3) {
            *v *= s;
        }
        out[3] = old;
    }
    let q = |v: f64| (v.clamp(0.0, 1.0) * k + 0.5) as u16;
    let a = q(out[3]);
    [q(out[0]).min(a), q(out[1]).min(a), q(out[2]).min(a), a]
}

#[cfg(test)]
mod radial_tests {
    use super::*;

    /// Симметрия по кругу: 3 части с отражением — 6 копий на одном расстоянии от центра, первая —
    /// сама точка, отражение первой оси — вертикаль.
    #[test]
    fn radial_symmetry_copies() {
        let r = Radial { cx: 100.0, cy: 100.0, angle: 0.0, n: 3, mirror: true };
        let c = r.copies(130.0, 60.0);
        assert_eq!(c.len(), 6);
        for (x, y) in &c {
            assert!((((x - 100.0).powi(2) + (y - 100.0).powi(2)).sqrt() - 50.0).abs() < 1e-3);
        }
        assert!((c[0].0 - 130.0).abs() < 1e-4 && (c[0].1 - 60.0).abs() < 1e-4);
        // отражение через вертикальную ось: (70, 60)
        assert!((c[3].0 - 70.0).abs() < 1e-3 && (c[3].1 - 60.0).abs() < 1e-3);
        // без отражения — только повороты; 1 часть без отражения — сама точка
        assert_eq!(Radial { mirror: false, ..r }.copies(130.0, 60.0).len(), 3);
        assert_eq!(Radial { n: 1, mirror: false, ..r }.copies(130.0, 60.0), vec![(130.0, 60.0)]);
    }
}

#[cfg(test)]
mod pixel_perfect_tests {
    use super::*;

    fn line(pp: bool) -> MaskMap {
        let params = BrushParams { size: 1.0, min_size: 1.0, binary: true, size_by_pressure: false, spacing: 0.1, ..BrushParams::default() };
        let mut s = Stroke::new(params);
        s.pixel_perfect = pp;
        // a hand-drawn arc with a little wobble: L corners without pixel perfect
        for i in 0..=3000 {
            let t = i as f32 / 3000.0 * 3.0;
            let wob = (i as f32 * 0.37).sin() * 0.8;
            s.add_point(InputPoint { x: 30.0 + 15.0 * t.cos() + wob, y: 20.0 + 15.0 * t.sin() - wob, pressure: 1.0 });
        }
        s.flush_dabs();
        s.mask
    }

    fn corners(m: &MaskMap) -> (usize, usize) {
        let on = |x: i32, y: i32| m.get(x, y) > 0;
        let (mut pixels, mut l) = (0, 0);
        for y in 0..40 {
            for x in 0..60 {
                if !on(x, y) {
                    continue;
                }
                pixels += 1;
                // (x, y) is the corner of an L when one side and one up/down neighbour are set
                // and those two touch only diagonally
                for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
                    if on(x + dx, y) && on(x, y + dy) && !on(x + dx, y + dy) {
                        l += 1;
                    }
                }
            }
        }
        (pixels, l)
    }

    #[test]
    fn no_l_corners() {
        let (n0, l0) = corners(&line(false));
        let (n1, l1) = corners(&line(true));
        assert!(l0 > 0, "the plain line should have corners to remove ({n0} px)");
        assert_eq!(l1, 0, "pixel perfect left {l1} corners");
        assert!(n1 < n0 && n1 >= 30, "pixels: {n0} → {n1}");
    }
}
