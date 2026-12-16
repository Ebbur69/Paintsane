//! Эффекты слоя SAI 2: «Кайма» (Water Fringe — краска густеет у края, как у акварели) и
//! «Двухцветный» (Binary Color — каждый канал либо полный, либо пустой). Устройство — по коду
//! SAI (`docs/25-layer-effects.md`). Накладываются на сам слой до бумаги.

use crate::layer::Layer;
use crate::paper::{dense_q14_fx, mult_q14, toward_q14, ver1_q14};
use crate::tile::{Key, TILE};

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    /// Кайма: метка вида из файла (`watr`), ширина 1–15 точек, сила 0–100.
    Fringe { kind: [u8; 4], width: u16, strength: u16 },
    /// Двухцветный: порог 0–100; `rest` — второе число блока, как в файле.
    Binary { threshold: u16, rest: u32 },
    /// Impasto (Paintsane's own, not SAI's): thick paint in relief, lit from one side — the
    /// height comes from how much paint covers a point and from its brush texture; `depth`
    /// 0–100, `light` the direction the light comes from, degrees (0 right, 90 top).
    Impasto { depth: u16, light: u16 },
}

impl Effect {
    /// Whether it changes anything: an Impasto of depth 0 is set aside (Paint from reference
    /// lights its relief only when it stops) and is drawn as a layer without an effect.
    pub fn active(&self) -> bool {
        !matches!(self, Effect::Impasto { depth: 0, .. })
    }

    /// Блок описания слоя в `.sai2`: метка и содержимое.
    pub fn to_block(&self) -> ([u8; 4], Vec<u8>) {
        match self {
            Effect::Fringe { kind, width, strength } => {
                let mut b = kind.to_vec();
                b.extend(width.to_le_bytes());
                b.extend(strength.to_le_bytes());
                (*b"frng", b)
            }
            Effect::Binary { threshold, rest } => {
                let mut b = b"cbin".to_vec();
                b.extend((*threshold as u32).to_le_bytes());
                b.extend(rest.to_le_bytes());
                (*b"ceff", b)
            }
            Effect::Impasto { depth, light } => {
                let mut b = depth.to_le_bytes().to_vec();
                b.extend(light.to_le_bytes());
                (*b"impa", b)
            }
        }
    }

    /// Из блока `.sai2` (`frng` или `ceff`); неизвестное — `None`.
    pub fn from_block(tag: &[u8; 4], b: &[u8]) -> Option<Effect> {
        let u16_at = |o: usize| Some(u16::from_le_bytes(b.get(o..o + 2)?.try_into().ok()?));
        let u32_at = |o: usize| Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?));
        match tag {
            b"frng" => {
                let kind: [u8; 4] = b.get(0..4)?.try_into().ok()?;
                if &kind != b"watr" && &kind != b"vivd" {
                    return None;
                }
                Some(Effect::Fringe { kind, width: u16_at(4)?.clamp(1, 15), strength: u16_at(6)?.min(100) })
            }
            b"impa" => Some(Effect::Impasto { depth: u16_at(0)?.min(100), light: u16_at(2)? % 360 }),
            b"ceff" if b.get(0..4)? == b"cbin" => {
                Some(Effect::Binary { threshold: u32_at(4)?.min(100) as u16, rest: u32_at(8).unwrap_or(0) })
            }
            _ => None,
        }
    }
}

/// Карта каймы для области `x0..x0+w`, `y0..y0+h`: насколько точка непрозрачнее окрестности
/// `(2r+1)²`. `alpha` — непрозрачность точки слоя, единица 16384.
pub fn fringe_map(alpha: impl Fn(i32, i32) -> i32, x0: i32, y0: i32, w: usize, h: usize, r: i32) -> Vec<i32> {
    let (gw, gh) = (w + 2 * r as usize, h + 2 * r as usize);
    // непрозрачность с прибавкой 1/8 у всех непустых точек
    let mut a = vec![0i32; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let v = alpha(x0 - r + x as i32, y0 - r + y as i32);
            a[y * gw + x] = if v > 0 { v + 0x800 } else { 0 };
        }
    }
    let n = (2 * r + 1) as f32;
    let k = 1.0 / n;
    // сначала по вертикали, потом по горизонтали; каждое среднее с отбрасыванием дробной части
    let mut v = vec![0i32; gw * h];
    for x in 0..gw {
        let mut sum: i32 = (0..2 * r as usize).map(|j| a[j * gw + x]).sum();
        for y in 0..h {
            sum += a[(y + 2 * r as usize) * gw + x];
            v[y * gw + x] = (sum as f32 * k) as i32;
            sum -= a[y * gw + x];
        }
    }
    let mut out = vec![0i32; w * h];
    for y in 0..h {
        let row = &v[y * gw..(y + 1) * gw];
        let mut sum: i32 = row[..2 * r as usize].iter().sum();
        for x in 0..w {
            sum += row[x + 2 * r as usize];
            let blur = (sum as f32 * k) as i32;
            sum -= row[x];
            let center = a[(y + r as usize) * gw + x + r as usize];
            out[y * w + x] = (8 * (center - blur - 32)).clamp(0, 0x7fff);
        }
    }
    out
}

/// Кайма на пиксель `p` (единица 16384): `e` — значение карты, `w` — доля по карте и силе, `s` —
/// сила в единицах 16384; у каждого цвета эффектов своя функция (по коду SAI).
fn fringe_px(p: [i32; 4], e: i32, w: i32, s: i32, fx: u8) -> [i32; 4] {
    let one = 0x4000;
    // плавная доля «глубокого» и «умножения»: 1 − (1 − w/2)², в единицах 16384
    let soft = || {
        let x = 2 * (one - (w >> 1));
        one - ((x * x) >> 16)
    };
    match fx {
        // глубокий: цвет уходит от самого яркого канала, непрозрачность растёт, избыток снимается
        2 => {
            let kk = (2 * soft()).min(0x7fff);
            let mx = p[0].max(p[1]).max(p[2]);
            let m3 = kk.min(p[3]);
            let alpha = p[3] + m3;
            let ex = (alpha - one).max(0);
            let col = |c: i32| (c - (((mx - c) * kk) >> 14) + (m3 - (m3 >> 1)) - ex).clamp(0, one);
            [col(p[0]), col(p[1]), col(p[2]), alpha.clamp(0, one)]
        }
        // умножение: к цели «цвет на белом в квадрате» с долей 4·(1 − (1 − w/2)²)
        3 => {
            let k = (4 * soft()).min(0x7fff);
            let t = mult_q14(p);
            let mut out = p;
            for c in 0..4 {
                out[c] = (p[c] + (((t[c].clamp(0, one) - p[c]) * k) >> 14)).clamp(0, one);
            }
            out
        }
        // как в версии 1: сила без удвоения, шаг с отбрасыванием младших разрядов
        4 => {
            let w1 = (e * s) >> 16;
            let t = ver1_q14(p);
            let mut out = p;
            for c in 0..4 {
                let d = t[c].clamp(0, one) - p[c];
                out[c] = (p[c] + (((d * w1) >> 16) << 2)).max(0);
            }
            out
        }
        _ => toward_q14(p, dense_q14_fx(p, fx == 0), w),
    }
}

/// Эффект слоя на его плитку (предумноженные пиксели в долях единицы).
/// `size` — размер холста: за его краем кайма берёт крайние точки (края холста каймы не дают).
/// `fx` — цвет эффектов слоя холста (`paper::fx_of`): у каждого своя функция каймы, по коду SAI.
pub fn apply(layer: &Layer, key: Key, buf: &mut [[f32; 4]], size: (i32, i32), fx: u8) {
    let Some(effect) = &layer.effect else { return };
    if layer.children.is_some() {
        return;
    }
    let q = |v: f32| (v * 16384.0).round() as i32;
    match effect {
        Effect::Fringe { width, strength, .. } => {
            let s2 = 2 * (*strength.min(&100) as i32 * 0x4000 / 100);
            if s2 == 0 {
                return;
            }
            let r = (*width).clamp(1, 15) as i32;
            let clamp = |v: i32, n: i32| v.clamp(0, (n - 1).max(0));
            let alpha = |x: i32, y: i32| (layer.pixels.get(clamp(x, size.0), clamp(y, size.1))[3] as i32 + 1) >> 1;
            let map = fringe_map(alpha, key.0 * TILE, key.1 * TILE, TILE as usize, TILE as usize, r);
            for (px, &e) in buf.iter_mut().zip(&map) {
                if e == 0 || px[3] <= 0.0 {
                    continue;
                }
                let w = (e * s2) >> 16;
                let p = px.map(q);
                *px = fringe_px(p, e, w, s2 / 2, fx).map(|v| v as f32 / 16384.0);
            }
        }
        Effect::Impasto { depth, light } => impasto(layer, key, buf, size, *depth, *light),
        Effect::Binary { threshold, .. } => {
            let t = *threshold.min(&100) as i32 * 0x4000 / 100;
            for px in buf.iter_mut() {
                *px = px.map(|v| if q(v) > t { 1.0 } else { 0.0 });
            }
        }
    }
}

/// The paint's thickness laid along a finished stroke into a layer's `height` (0..255):
/// each point a dab as wide as the brush there, raised by the pen's pressure and the brush's
/// thickness, a little higher at its rim (paint pushed aside piles up at the stroke's edges);
/// over paint already there it piles up, and an eraser scrapes it away. Returns the tiles as
/// they were (for undo) and the tiles changed.
///
/// `wet` (real brushes: the layer's wet stamps, the clock now, seconds the paint stays open)
/// tells wet paint from dry. The brush levels wet paint, and what it takes off is not lost: part
/// piles up at the stroke's edges, the rest is dragged along and left where the brush lifts.
/// Over dry paint the new paint lies on top. Without `wet` all paint counts as wet.
pub fn lay_relief(
    height: &mut crate::tile::HeightMap,
    trail: &[crate::stroke::InputPoint],
    params: &crate::brush::BrushParams,
    wet: Option<(&crate::tile::MaskMap, u16, f32)>,
) -> Vec<(Key, Option<crate::tile::Tile<u8>>)> {
    let mut backup = std::collections::HashMap::new();
    let erase = params.erase;
    let push = if erase { 0.0 } else { params.real.map_or(0.0, |r| r.push.clamp(0.0, 1.0)) };
    if push > 0.0 && !trail.is_empty() {
        push_paint(height, trail, params, relief_thickness(params), push, &mut backup);
    }
    let dragged = relief_part(height, trail, 0..trail.len(), usize::MAX, params, wet, &mut crate::tile::HeightMap::default(), &mut backup);
    relief_heap(height, trail, params, dragged, &mut backup);
    backup.into_iter().collect()
}

/// How thick the brush lays its paint (0: no relief); an eraser scrapes all of it.
pub fn relief_thickness(params: &crate::brush::BrushParams) -> f32 {
    // thinned paint lies flatter
    let thin = params.real.map_or(0.0, |r| r.thin.clamp(0.0, 1.0));
    if params.erase { 1.0 } else { params.thickness.clamp(0.0, 1.0) * (1.0 - 0.8 * thin) }
}

/// Part of `lay_relief`, so that the relief can be laid while the stroke is drawn: the dabs
/// along `trail[window]` decide each pixel's place in the stroke; a pixel is laid once (`done`
/// marks those laid), and not while its nearest dab is at point `ahead` or later of the trail
/// (the brush may yet come nearer there). Returns the paint levelled off and not yet put down
/// (`relief_heap` leaves it at the end).
pub fn relief_part(
    height: &mut crate::tile::HeightMap,
    trail: &[crate::stroke::InputPoint],
    window: std::ops::Range<usize>,
    ahead: usize,
    params: &crate::brush::BrushParams,
    wet: Option<(&crate::tile::MaskMap, u16, f32)>,
    done: &mut crate::tile::HeightMap,
    backup: &mut std::collections::HashMap<Key, Option<crate::tile::Tile<u8>>>,
) -> f32 {
    let erase = params.erase;
    let thick = relief_thickness(params);
    let knife = !erase && params.real.is_some_and(|r| r.push > 0.0);
    let window = window.start.min(trail.len())..window.end.min(trail.len());
    if window.is_empty() || thick <= 0.0 {
        return 0.0;
    }
    // the distance along the stroke to the window (a real brush's paint runs out with it)
    let before: f32 = trail[..=window.start].windows(2).map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y)).sum();
    let trail = &trail[window.clone()];
    let base = window.start;
    // the whole stroke at once: no pixel can be laid twice, nothing to keep track of
    let track = !(ahead == usize::MAX && done.tiles.is_empty());
    // the stroke's own shape first: at each pixel its distance from the stroke's middle line
    // (the nearest dab, in radii), the pressure there and the offset across the stroke (for
    // the bristles' grooves); a dab's rim counts only at the stroke's outer edge, so a stroke
    // is one ridge-edged band, not a crust of dab rims
    // (a dense grid over the stroke's bounds, not a map: a pixel's entry is found by index)
    let rmax = trail.iter().map(|q| params.diameter_at(q.pressure) * 0.5).fold(0.5f32, f32::max) + 2.0;
    let gx0 = (trail.iter().map(|q| q.x).fold(f32::MAX, f32::min) - rmax).floor() as i32;
    let gy0 = (trail.iter().map(|q| q.y).fold(f32::MAX, f32::min) - rmax).floor() as i32;
    let gx1 = (trail.iter().map(|q| q.x).fold(f32::MIN, f32::max) + rmax).ceil() as i32;
    let gy1 = (trail.iter().map(|q| q.y).fold(f32::MIN, f32::max) + rmax).ceil() as i32;
    let gw = (gx1 - gx0 + 1).max(1) as usize;
    let gh = (gy1 - gy0 + 1).max(1) as usize;
    let mut own: Vec<(f32, f32, f32, f32, u32)> = vec![(f32::MAX, 0.0, 0.0, 0.0, 0); gw * gh];
    let mut dab = |x: f32, y: f32, pressure: f32, dir: (f32, f32), at: usize| {
        let r = (params.diameter_at(pressure) * 0.5).max(0.5);
        let p = if params.size_by_pressure { 0.35 + 0.65 * pressure } else { pressure };
        let (x0, x1, y0, y1) = ((x - r).floor() as i32, (x + r).ceil() as i32, (y - r).floor() as i32, (y + r).ceil() as i32);
        for py in y0..=y1 {
            for px in x0..=x1 {
                let (ox, oy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let d = (ox * ox + oy * oy).sqrt() / r;
                if d >= 1.0 {
                    continue;
                }
                let (ix, iy) = (px - gx0, py - gy0);
                if ix < 0 || iy < 0 || ix as usize >= gw || iy as usize >= gh {
                    continue;
                }
                let e = &mut own[iy as usize * gw + ix as usize];
                if d < e.0 {
                    *e = (d, p, (dir.0 * oy - dir.1 * ox) / r, r, at as u32);
                }
            }
        }
    };
    // dabs close together along the trail, so the relief is unbroken
    let heading = |a: crate::stroke::InputPoint, b: crate::stroke::InputPoint| {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let l = (dx * dx + dy * dy).sqrt();
        if l > 1e-4 { (dx / l, dy / l) } else { (1.0, 0.0) }
    };
    // a real brush's paint runs out: so does its thickness
    let fade = params.real.filter(|r| r.load > 0.0).map(|r| r.load * params.size.max(1.0));
    let mut went = before;
    let mut since_dab = 0.0f32;
    let first = if trail.len() > 1 { heading(trail[0], trail[1]) } else { (1.0, 0.0) };
    let left0 = fade.map_or(1.0, |f| (-went / f).exp());
    dab(trail[0].x, trail[0].y, trail[0].pressure * left0, first, base);
    for (wi, w) in trail.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let dir = heading(a, b);
        let r = (params.diameter_at(a.pressure.max(b.pressure)) * 0.5).max(0.5);
        let len = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
        // a dab every 0.3 radii along the way, however close the trail's points are (a pen
        // gives many: a dab at each was most of the time spent here)
        let step = (r * 0.3).max(0.5);
        let mut at = step - since_dab;
        let mut last = None;
        while at <= len {
            let t = (at / len.max(1e-6)).clamp(0.0, 1.0);
            let left = fade.map_or(1.0, |f| (-(went + len * t) / f).exp());
            dab(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t, (a.pressure + (b.pressure - a.pressure) * t) * left, dir, base + wi + 1);
            last = Some(at);
            at += step;
        }
        since_dab = match last { Some(l) => len - l, None => since_dab + len };
        went += len;
    }
    // the stroke's very end (of the window)
    if trail.len() > 1 {
        let (a, b) = (trail[trail.len() - 2], trail[trail.len() - 1]);
        let left = fade.map_or(1.0, |f| (-went / f).exp());
        dab(b.x, b.y, b.pressure * left, heading(a, b), base + trail.len() - 1);
    }
    let wetness = |x: i32, y: i32| -> f32 {
        let Some((map, clock, open)) = wet else { return 1.0 };
        let (bx, by) = (x.div_euclid(crate::stroke::WET_BLOCK), y.div_euclid(crate::stroke::WET_BLOCK));
        let stamp = map.tiles.get(&crate::tile::key_of(bx, by)).map_or(0, |t| t.0[crate::tile::index_of(bx, by)]);
        if stamp == 0 {
            return 0.0;
        }
        (1.0 - clock.wrapping_sub(stamp) as f32 / open.max(1.0)).clamp(0.0, 1.0)
    };
    // paint the brush took off wet paint and has not yet put down
    let mut dragged = 0.0f32;
    // the heights under the stroke read once, worked on here and written back by tiles (not a
    // tile lookup for each pixel's read and write: most of the time this took)
    let mut hv = height.read_rect(gx0, gy0, gw, gh);
    let (kx0, ky0) = (gx0.div_euclid(TILE), gy0.div_euclid(TILE));
    let (kw, kh) = ((gx1.div_euclid(TILE) - kx0 + 1) as usize, (gy1.div_euclid(TILE) - ky0 + 1) as usize);
    let mut touched = vec![false; kw * kh];
    for (i, &(d, p, off, r, at)) in own.iter().enumerate() {
        if d == f32::MAX || at as usize >= ahead {
            continue;
        }
        let (x, y) = (gx0 + (i % gw) as i32, gy0 + (i / gw) as i32);
        if x < 0 || y < 0 {
            continue;
        }
        if track {
            if done.get(x, y) != 0 {
                continue;
            }
            done.set(x, y, 1);
        }
        touched[(y.div_euclid(TILE) - ky0) as usize * kw + (x.div_euclid(TILE) - kx0) as usize] = true;
        let h = hv[i] as f32 / 255.0;
        // a knife's blade is straight: how far across it (not from the dab's middle) is where
        // the slab ends, so its sides are straight and sharp
        let d = if knife { off.abs().min(d.max(off.abs())).min(0.999) } else { d };
        // how much the stroke takes hold here: fully inside, easing to nothing at its edge
        // (a blade's edge is sharp)
        let t = ((1.0 - d) / if knife { 0.12 } else { 0.45 }).clamp(0.0, 1.0);
        let cover = t * t * (3.0 - 2.0 * t);
        let new = if erase {
            h * (1.0 - cover)
        } else {
            // wet paint is levelled to the stroke's own thickness (thin over thick smooths it,
            // thick over thin builds it), with the bristles' grooves along it; what it pushes
            // aside piles up in a soft ridge at its edge
            // (a knife's slab is smooth: no hairs, no grooves)
            let grooves = if knife { 0.0 } else { 0.12 };
            let body = p * thick * 0.6 * (1.0 + grooves * (off * std::f32::consts::PI * 5.0).sin());
            let w = wetness(x, y);
            // wet: levelled to the stroke's thickness; dry: the new paint lies on top
            let level = h + cover * (body - h);
            let stack = h + cover * body * 0.5;
            let base = w * level + (1.0 - w) * stack;
            // a small brush moves little paint: its ridge is low
            // (a knife's lip is a crisp ridge right at the blade's side)
            let gauss = if knife {
                (-((d - 0.88) / 0.06).powi(2)).exp() * 1.6 * (r / 14.0).clamp(0.3, 1.0)
            } else {
                (-((d - 0.8) / 0.13).powi(2)).exp() * (r / 14.0).clamp(0.15, 1.0)
            };
            let excess = w * (h - body).max(0.0);
            let ridge = gauss * (p * thick * 0.3 + excess * 0.4);
            // the wet paint taken off and not piled into the ridge goes with the brush
            dragged += (w * cover * (h - body).max(0.0) - gauss * excess * 0.4).max(0.0);
            (base + ridge).clamp(0.0, 1.0)
        };
        hv[i] = (new * 255.0).round() as u8;
    }
    for (ti, _) in touched.iter().enumerate().filter(|(_, t)| **t) {
        let key = (kx0 + (ti % kw) as i32, ky0 + (ti / kw) as i32);
        backup.entry(key).or_insert_with(|| height.tiles.get(&key).cloned());
        let tile = height.tile_mut(key);
        let (tx, ty) = (key.0 * TILE, key.1 * TILE);
        let (xs, xe) = (gx0.max(tx), (gx0 + gw as i32).min(tx + TILE));
        for y in gy0.max(ty)..(gy0 + gh as i32).min(ty + TILE) {
            let row = ((y - ty) * TILE) as usize;
            let o = (y - gy0) as usize * gw + (xs - gx0) as usize;
            tile.0[row + (xs - tx) as usize..row + (xe - tx) as usize].copy_from_slice(&hv[o..o + (xe - xs) as usize]);
        }
    }
    dragged
}

/// Where the brush lifts: the paint it levelled off and dragged along (`dragged`, from
/// `relief_part`) is left along the stroke's last stretch.
pub fn relief_heap(
    height: &mut crate::tile::HeightMap,
    trail: &[crate::stroke::InputPoint],
    params: &crate::brush::BrushParams,
    dragged: f32,
    backup: &mut std::collections::HashMap<Key, Option<crate::tile::Tile<u8>>>,
) {
    use std::collections::HashMap;
    let erase = params.erase;
    let thick = relief_thickness(params);
    // where the brush lifts, the dragged paint is left along the stroke's last stretch, thicker
    // toward the end (a brush unloads as it slows and lifts, it does not drop a ball). What
    // would stand higher than a thick stroke stays in the bristles: heaping it all in one
    // brush-wide spot gave round lumps at every stroke's end.
    if dragged > 0.0 && !erase && trail.len() > 1 {
        let end = trail[trail.len() - 1];
        let r = (params.diameter_at(end.pressure) * 0.5).max(1.0);
        // the tail: points along the trail from the end back over a few brush widths
        let reach = 6.0 * r;
        let mut tail: Vec<(f32, f32, f32)> = Vec::new(); // x, y, how near the end (0..1)
        let mut back = 0.0f32;
        for w in trail.windows(2).rev() {
            let (a, b) = (w[0], w[1]);
            let len = ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
            let n = (len / (r * 0.5).max(0.5)).ceil().max(1.0) as usize;
            for k in 0..n {
                let t = k as f32 / n as f32;
                let d = back + len * t;
                if d > reach {
                    break;
                }
                tail.push((b.x + (a.x - b.x) * t, b.y + (a.y - b.y) * t, 1.0 - d / reach));
            }
            back += len;
            if back > reach {
                break;
            }
        }
        let mut add: HashMap<(i32, i32), f32> = HashMap::new();
        for &(cx, cy, near) in &tail {
            let rr = r * 0.8;
            for py in (cy - rr).floor() as i32..=(cy + rr).ceil() as i32 {
                for px in (cx - rr).floor() as i32..=(cx + rr).ceil() as i32 {
                    let (ox, oy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                    let d2 = (ox * ox + oy * oy) / (rr * rr);
                    if d2 < 1.0 {
                        let v = (1.0 - d2).powi(2) * near;
                        let e = add.entry((px, py)).or_insert(0.0);
                        *e = e.max(v);
                    }
                }
            }
        }
        let total: f32 = add.values().sum();
        if total > 0.0 {
            let amount = dragged * 0.5 / total;
            // no higher than a thick stroke's ridge
            let cap = thick * 0.25;
            for ((px, py), w) in add {
                let v = (w * amount).min(cap * w);
                if v <= 0.0 || px < 0 || py < 0 {
                    continue;
                }
                let key = (px.div_euclid(TILE), py.div_euclid(TILE));
                backup.entry(key).or_insert_with(|| height.tiles.get(&key).cloned());
                let h = height.get(px, py) as f32 / 255.0;
                height.set(px, py, ((h + v).min(1.0) * 255.0).round() as u8);
            }
        }
    }
}

/// Watercolour as it dries (Curtis et al. 1997, the look; Lei & Chang 2004, done per pixel):
/// the pigment is carried to the stroke's edge, which dries last, and darkens there (`edge`);
/// pigment settles into the paper's valleys (`granulation`, from the real brushes' `~paper`).
/// Only the pixels the stroke changed (`originals` holds them before) are touched.
pub fn water_marks(pixels: &mut crate::tile::ColorMap, originals: &std::collections::HashMap<Key, Option<crate::tile::Tile<crate::pixel::Px>>>, edge: f32, granulation: f32) {
    use crate::pixel::ONE;
    let paper = crate::paper::texture_of("papertex", "~paper");
    let one = ONE as f32;
    let mut out = Vec::new();
    for (key, old) in originals {
        let Some(now) = pixels.tiles.get(key) else { continue };
        for i in 0..crate::tile::TILE_LEN {
            let before = old.as_ref().map_or([0; 4], |t| t.0[i]);
            let px = now.0[i];
            if px == before || px[3] == 0 {
                continue;
            }
            let (x, y) = (key.0 * TILE + (i as i32 % TILE), key.1 * TILE + (i as i32 / TILE));
            let a = px[3] as f32 / one;
            // the edge: how much the cover falls off within two pixels
            let mut low = a;
            for (dx, dy) in [(2, 0), (-2, 0), (0, 2), (0, -2), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
                low = low.min(pixels.get(x + dx, y + dy)[3] as f32 / one);
            }
            let e = ((a - low) * 2.0).clamp(0.0, 1.0) * edge;
            // the paper: 0 in a valley, 1 on a peak
            let g = paper.as_ref().map_or(0.5, |t| t.gray[(y.rem_euclid(t.height as i32) as usize) * t.width + x.rem_euclid(t.width as i32) as usize] as f32 / 255.0);
            let settle = granulation * (0.5 - g) * 1.2;
            // more pigment: more cover and a deeper colour (the same hue)
            let more = (e * 0.8 + settle).clamp(-0.6, 1.0);
            let na = (a * (1.0 + more * 0.6)).clamp(0.0, 1.0);
            let deepen = 1.0 + more.max(0.0) * 1.5;
            let mut q = [0u16; 4];
            for c in 0..3 {
                let v = (px[c] as f32 / one / a).clamp(0.0, 1.0);
                q[c] = (v.powf(deepen) * na * one).round() as u16;
            }
            q[3] = (na * one).round() as u16;
            out.push((x, y, q));
        }
    }
    for (x, y, q) in out {
        pixels.set(x, y, q);
    }
}

/// Watercolour flowing (Curtis et al. 1997, much simplified, and only once, as the stroke is
/// finished): the pigment, carried by the water, evens out across the wet stroke, creeps a
/// little into the paper around it (more along the paper's valleys) and runs into watercolour
/// that is still wet (`wet` stamps against `clock`, `open` seconds), mixing with it. Pigment is
/// only moved, not made: neighbours trade it in proportion to the water both hold. Works on the
/// stroke's area alone; tiles it changes beyond the stroke are kept in `originals` for undo.
pub fn water_flow(
    pixels: &mut crate::tile::ColorMap,
    originals: &mut std::collections::HashMap<Key, Option<crate::tile::Tile<crate::pixel::Px>>>,
    wet: &crate::tile::MaskMap,
    clock: u16,
    open: f32,
    flow: f32,
) {
    use std::collections::HashSet;
    let flow = flow.clamp(0.0, 1.0);
    // the margin the water can reach
    let reach = 4 + (8.0 * flow) as i32;
    // in chunks of 4×4 tiles with a margin, so a stroke across the canvas never needs a
    // canvas-sized buffer; the writes wait until every chunk has read the paint
    const CHUNK: i32 = 4 * TILE;
    let chunks: HashSet<(i32, i32)> = originals.keys().map(|k| (k.0.div_euclid(4), k.1.div_euclid(4))).collect();
    let halo = reach + 8;
    let mut writes: Vec<(i32, i32, crate::pixel::Px)> = Vec::new();
    for &(cx, cy) in &chunks {
        let (x0, y0) = (cx * CHUNK - halo, cy * CHUNK - halo);
        let (x1, y1) = ((cx + 1) * CHUNK + halo, (cy + 1) * CHUNK + halo);
        let keep = |gx: i32, gy: i32| {
            let c = (gx.div_euclid(CHUNK), gy.div_euclid(CHUNK));
            c == (cx, cy) || !chunks.contains(&c)
        };
        flow_region(pixels, originals, wet, clock, open, flow, reach, (x0, y0, x1, y1), &keep, &mut writes);
    }
    for (gx, gy, q) in writes {
        let key = crate::tile::key_of(gx, gy);
        if !originals.contains_key(&key) {
            originals.insert(key, pixels.tiles.get(&key).cloned());
        }
        pixels.set(gx, gy, q);
    }
}

#[allow(clippy::too_many_arguments)]
fn flow_region(
    pixels: &crate::tile::ColorMap,
    originals: &std::collections::HashMap<Key, Option<crate::tile::Tile<crate::pixel::Px>>>,
    wet: &crate::tile::MaskMap,
    clock: u16,
    open: f32,
    flow: f32,
    reach: i32,
    (x0, y0, x1, y1): (i32, i32, i32, i32),
    keep: &dyn Fn(i32, i32) -> bool,
    writes: &mut Vec<(i32, i32, crate::pixel::Px)>,
) {
    use crate::pixel::ONE;
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let one = ONE as f32;
    let paper = crate::paper::texture_of("papertex", "~paper");
    let mut col = vec![[0.0f32; 4]; w * h];
    let mut water = vec![0.0f32; w * h];
    let mut fresh = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let (gx, gy) = (x0 + x as i32, y0 + y as i32);
            let i = y * w + x;
            let px = pixels.get(gx, gy);
            col[i] = px.map(|v| v as f32 / one);
            let key = crate::tile::key_of(gx, gy);
            let before = originals.get(&key).map(|t| t.as_ref().map_or([0; 4], |t| t.0[crate::tile::index_of(gx, gy)]));
            // the new stroke's water
            if before.is_some_and(|b| b != px) {
                water[i] = 1.0;
                fresh[i] = true;
                continue;
            }
            // watercolour laid before that is still wet
            let (bx, by) = (gx.div_euclid(crate::stroke::WET_BLOCK), gy.div_euclid(crate::stroke::WET_BLOCK));
            let stamp = wet.tiles.get(&crate::tile::key_of(bx, by)).map_or(0, |t| t.0[crate::tile::index_of(bx, by)]);
            if stamp != 0 && px[3] > 0 {
                water[i] = (1.0 - clock.wrapping_sub(stamp) as f32 / open.max(1.0)).max(0.0) * 0.8;
            }
        }
    }
    // old wet paint takes part only near the new stroke, its water fading with the distance:
    // a box blur (rows, then columns, by running sums) of where the new stroke is
    let mut near: Vec<f32> = fresh.iter().map(|&f| f as u8 as f32).collect();
    let r = reach as usize;
    let blur = |v: &mut Vec<f32>, len: usize, count: usize, at: &dyn Fn(usize, usize) -> usize| {
        let mut out = vec![0.0f32; v.len()];
        for line in 0..count {
            let mut sum = vec![0.0f32; len + 1];
            for i in 0..len {
                sum[i + 1] = sum[i] + v[at(line, i)];
            }
            for i in 0..len {
                let (lo, hi) = (i.saturating_sub(r), (i + r + 1).min(len));
                out[at(line, i)] = (sum[hi] - sum[lo]) / (2 * r + 1) as f32;
            }
        }
        *v = out;
    };
    blur(&mut near, w, h, &|y, x| y * w + x);
    blur(&mut near, h, w, &|x, y| y * w + x);
    for i in 0..w * h {
        if !fresh[i] {
            water[i] *= (near[i] * 2.5).min(1.0) * 0.6;
        }
    }
    // dry paper next to the stroke takes a little water: the stroke's edge feathers, more along
    // the paper's valleys
    let valley = |gx: i32, gy: i32| paper.as_ref().map_or(0.5, |t| 1.0 - t.gray[(gy.rem_euclid(t.height as i32) as usize) * t.width + gx.rem_euclid(t.width as i32) as usize] as f32 / 255.0);
    for _ in 0..2 {
        let prev = water.clone();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                if prev[i] > 0.0 {
                    continue;
                }
                let near = prev[i - 1].max(prev[i + 1]).max(prev[i - w]).max(prev[i + w]);
                if near > 0.5 {
                    water[i] = 0.35 * flow * valley(x0 + x as i32, y0 + y as i32) * 2.0;
                }
            }
        }
    }
    // the water evens the pigment out: neighbours trade it by the water both hold
    let steps = 6 + (50.0 * flow) as usize;
    let rate = 0.2;
    for _ in 0..steps {
        let prev = col.clone();
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                let wi = water[i];
                if wi <= 0.0 {
                    continue;
                }
                let mut d = [0.0f32; 4];
                for j in [i - 1, i + 1, i - w, i + w] {
                    let k = rate * wi.min(water[j]);
                    if k <= 0.0 {
                        continue;
                    }
                    for c in 0..4 {
                        d[c] += k * (prev[j][c] - prev[i][c]);
                    }
                }
                for c in 0..4 {
                    col[i][c] = (prev[i][c] + d[c]).clamp(0.0, 1.0);
                }
                col[i][3] = col[i][3].max(col[i][0]).max(col[i][1]).max(col[i][2]);
            }
        }
    }
    // what moved, for the caller to write
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if water[i] <= 0.0 {
                continue;
            }
            let (gx, gy) = (x0 + x as i32, y0 + y as i32);
            if !keep(gx, gy) {
                continue;
            }
            let q = col[i].map(|v| (v * one).round() as u16);
            if q != pixels.get(gx, gy) {
                writes.push((gx, gy, q));
            }
        }
    }
}

/// A painting knife moves the paint (Okaichi et al. 2008, the idea): the paint above the new
/// layer under the blade is carried along, a little of it spilling over the blade's ends into
/// ridges at the stroke's sides, the rest heaped up where the blade lifts off. Height is paint:
/// what is taken here is put down there, none lost.
fn push_paint(
    height: &mut crate::tile::HeightMap,
    trail: &[crate::stroke::InputPoint],
    params: &crate::brush::BrushParams,
    thick: f32,
    push: f32,
    backup: &mut std::collections::HashMap<Key, Option<crate::tile::Tile<u8>>>,
) {
    const BINS: usize = 16;
    let mut carried = [0.0f32; BINS];
    let mut seen = std::collections::HashSet::new();
    let mut add = |height: &mut crate::tile::HeightMap, x: i32, y: i32, v: f32| {
        if x < 0 || y < 0 {
            return;
        }
        let key = (x.div_euclid(TILE), y.div_euclid(TILE));
        backup.entry(key).or_insert_with(|| height.tiles.get(&key).cloned());
        let h = height.get(x, y) as f32 / 255.0;
        height.set(x, y, ((h + v).clamp(0.0, 1.0) * 255.0).round() as u8);
    };
    let mut last = (trail[0].x, trail[0].y, 1.0f32, 0.0f32, 1.0f32);
    for w in trail.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = dx.hypot(dy);
        if len < 1e-3 {
            continue;
        }
        let (fx, fy) = (dx / len, dy / len);
        let r = (params.diameter_at(a.pressure.max(b.pressure)) * 0.5).max(1.0);
        let n = (len / (r * 0.25).max(0.5)).ceil().max(1.0) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let (cx, cy) = (a.x + dx * t, a.y + dy * t);
            let p = a.pressure + (b.pressure - a.pressure) * t;
            let body = p * thick * 0.6;
            // under the blade: across it (-r..r) and a sliver along it
            let reach = r.ceil() as i32 + 1;
            for py in (cy as i32 - reach)..=(cy as i32 + reach) {
                for px in (cx as i32 - reach)..=(cx as i32 + reach) {
                    let (ox, oy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                    let along = ox * fx + oy * fy;
                    let across = -ox * fy + oy * fx;
                    if along.abs() > 0.3 * r || across.abs() >= r || !seen.insert((px, py)) || px < 0 || py < 0 {
                        continue;
                    }
                    let h = height.get(px, py) as f32 / 255.0;
                    let take = (h - body).max(0.0) * push;
                    if take > 0.0 {
                        let bin = (((across / r + 1.0) * 0.5 * BINS as f32) as usize).min(BINS - 1);
                        carried[bin] += take;
                        add(height, px, py, -take);
                    }
                }
            }
            // the blade's ends spill a little to the sides
            for (bin, side) in [(0usize, -1.0f32), (BINS - 1, 1.0)] {
                for j in [bin, if side < 0.0 { 1 } else { BINS - 2 }] {
                    let out = carried[j] * 0.08;
                    if out <= 0.0 {
                        continue;
                    }
                    carried[j] -= out;
                    // a soft ridge just outside the blade's end (spread over a few pixels across
                    // and along, so it is a lip, not a line of dots)
                    let spots = (r * 0.3).max(2.0) as i32;
                    let mut total = 0.0;
                    let mut cells = Vec::new();
                    for s in 0..spots {
                        let u = s as f32 / (spots - 1).max(1) as f32;
                        let off = side * r * (0.92 + 0.3 * u);
                        let w = (std::f32::consts::PI * (0.15 + 0.7 * u)).sin();
                        for along in [-1.0f32, 0.0, 1.0] {
                            let (x, y) = (cx - fy * off + fx * along, cy + fx * off + fy * along);
                            let w = w * if along == 0.0 { 1.0 } else { 0.5 };
                            cells.push((x as i32, y as i32, w));
                            total += w;
                        }
                    }
                    for (x, y, w) in cells {
                        add(height, x, y, out * w / total.max(1e-6) * 3.0);
                    }
                }
            }
            last = (cx, cy, fx, fy, r);
        }
    }
    // where the blade lifts off: the carried paint heaps up in a soft crescent at the
    // stroke's end, joined to it (what each part of the blade carried lies across from it)
    let (cx, cy, fx, fy, r) = last;
    let total: f32 = carried.iter().sum();
    if total > 0.0 {
        let reach = (r * 1.8).ceil() as i32;
        let mut cells = Vec::new();
        let mut wsum = 0.0f32;
        for py in (cy as i32 - reach)..=(cy as i32 + reach) {
            for px in (cx as i32 - reach)..=(cx as i32 + reach) {
                let (ox, oy) = (px as f32 + 0.5 - cx, py as f32 + 0.5 - cy);
                let along = ox * fx + oy * fy;
                let across = -ox * fy + oy * fx;
                if across.abs() >= r {
                    continue;
                }
                let bin = (((across / r + 1.0) * 0.5 * BINS as f32) as usize).min(BINS - 1);
                // highest just past the blade, falling away ahead of it
                let t = (along - r * 0.85) / (r * 0.35);
                let w = (-t * t).exp() * (1.0 - (across / r).powi(4)) * (carried[bin] / total * BINS as f32).sqrt();
                if w > 0.01 {
                    cells.push((px, py, w));
                    wsum += w;
                }
            }
        }
        for (x, y, w) in cells {
            add(height, x, y, (total * 1.2 * w / wsum.max(1e-6)).min(0.2));
        }
    }
}

/// Impasto on one tile: a height from the paint (its cover, and a little of its lightness, so
/// the brush's own texture and the edges of strokes stand up), smoothed, its slope lighting
/// the paint (Lambert, from `light_deg`, 45° up) with a soft gloss on the lit ridges.
fn impasto(layer: &Layer, key: Key, buf: &mut [[f32; 4]], size: (i32, i32), depth: u16, light_deg: u16) {
    if depth == 0 {
        return;
    }
    const B: i32 = 2;
    let n = TILE + 2 * B;
    let (x0, y0) = (key.0 * TILE - B, key.1 * TILE - B);
    let clamp = |v: i32, m: i32| v.clamp(0, (m - 1).max(0));
    // height around the tile, with a border of two for the smoothing and the slope: the
    // paint's own thickness where brushes laid one (pen pressure), else guessed from the
    // paint's cover and lightness
    let laid = !layer.height.tiles.is_empty();
    // the paint and its thickness around the tile read once, by tile rows (a map lookup for
    // each pixel of each layer was most of what drawing the screen cost); outside the canvas
    // the nearest edge pixel stands in
    let (rx0, ry0) = (clamp(x0, size.0), clamp(y0, size.1));
    let (rx1, ry1) = (clamp(x0 + n - 1, size.0), clamp(y0 + n - 1, size.1));
    let (rw, rh) = ((rx1 - rx0 + 1).max(1) as usize, (ry1 - ry0 + 1).max(1) as usize);
    thread_local! {
        // the buffers, kept per thread: drawing the screen calls this for every tile and layer
        static SCRATCH: std::cell::RefCell<(Vec<crate::pixel::Px>, Vec<u8>, Vec<f32>, Vec<f32>, Vec<f32>)> = Default::default();
    }
    SCRATCH.with(|cell| {
    let (pix, hts, hgt, rows, soft) = &mut *cell.borrow_mut();
    pix.resize(rw * rh, [0; 4]);
    layer.pixels.read_rect_into(rx0, ry0, rw, rh, pix);
    if laid {
        hts.resize(rw * rh, 0);
        layer.height.read_rect_into(rx0, ry0, rw, rh, hts);
    }
    hgt.clear();
    hgt.resize((n * n) as usize, 0.0);
    let mut any = false;
    for y in 0..n {
        let ry = (clamp(y0 + y, size.1) - ry0).clamp(0, rh as i32 - 1) as usize;
        for x in 0..n {
            let rx = (clamp(x0 + x, size.0) - rx0).clamp(0, rw as i32 - 1) as usize;
            let p = pix[ry * rw + rx];
            let a = p[3] as f32 / 255.0;
            if a > 0.0 {
                any = true;
                let l = (p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) / 32768.0 / a.max(1e-3);
                hgt[(y * n + x) as usize] = if laid {
                    // the laid thickness, with a touch of the paint's own grain on it
                    hts[ry * rw + rx] as f32 / 255.0 * 0.55 + a * l * 0.05
                } else {
                    a * (0.45 + 0.55 * l)
                };
            }
        }
    }
    if !any {
        return;
    }
    // a 3×3 mean (in two passes, rows then columns): the slope of single pixels would only be
    // noise
    rows.clear();
    rows.resize((n * n) as usize, 0.0);
    for y in 0..n {
        for x in 1..n - 1 {
            let i = (y * n + x) as usize;
            rows[i] = hgt[i - 1] + hgt[i] + hgt[i + 1];
        }
    }
    soft.clear();
    soft.resize((n * n) as usize, 0.0);
    for y in 1..n - 1 {
        for x in 1..n - 1 {
            let i = (y * n + x) as usize;
            soft[i] = (rows[i - n as usize] + rows[i] + rows[i + n as usize]) / 9.0;
        }
    }
    let k = depth.min(100) as f32 / 100.0 * 14.0;
    let a = (light_deg as f32).to_radians();
    let (lx, ly, lz) = (a.cos() * std::f32::consts::FRAC_1_SQRT_2, -a.sin() * std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);
    for ty in 0..TILE {
        for tx in 0..TILE {
            let i = (ty * TILE + tx) as usize;
            let px = &mut buf[i];
            if px[3] <= 0.0 {
                continue;
            }
            let (x, y) = (tx + B, ty + B);
            let at = |dx: i32, dy: i32| soft[((y + dy) * n + x + dx) as usize];
            let gx = (at(1, 0) - at(-1, 0)) * 0.5 * k;
            let gy = (at(0, 1) - at(0, -1)) * 0.5 * k;
            let len = (gx * gx + gy * gy + 1.0).sqrt();
            let (nx, ny, nz) = (-gx / len, -gy / len, 1.0 / len);
            let lambert = (nx * lx + ny * ly + nz * lz).max(0.0);
            // lit as a flat surface is: 1; facing the light more, brighter; away, darker
            let shade = lambert / lz;
            // gloss: the light's reflection toward the viewer (0,0,1)
            let r = 2.0 * lambert * nz - lz;
            let gloss = r.max(0.0).powi(24) * 0.3 * (k / 7.0).min(1.0);
            let al = px[3];
            for c in 0..3 {
                px[c] = (px[c] * shade + gloss * al).clamp(0.0, al);
            }
        }
    }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_round_trip() {
        for e in [
            Effect::Fringe { kind: *b"watr", width: 7, strength: 40 },
            Effect::Binary { threshold: 55, rest: 3 },
        ] {
            let (tag, body) = e.to_block();
            assert_eq!(Effect::from_block(&tag, &body), Some(e));
        }
    }

    #[test]
    fn fringe_is_a_band_inside_the_edge() {
        // непрозрачный квадрат 40×40 в точках 20..60
        let alpha = |x: i32, y: i32| if (20..60).contains(&x) && (20..60).contains(&y) { 0x4000 } else { 0 };
        let m = fringe_map(alpha, 0, 0, 80, 80, 5);
        let at = |x: usize, y: usize| m[y * 80 + x];
        assert_eq!(at(10, 40), 0, "снаружи");
        assert_eq!(at(40, 40), 0, "в глубине");
        assert!(at(20, 40) > at(23, 40) && at(23, 40) > 0, "у края сильнее: {} {}", at(20, 40), at(23, 40));
        assert!(at(24, 24) > at(24, 40), "в углу сильнее: {} {}", at(24, 24), at(24, 40));
    }

    #[test]
    fn binary_thresholds_each_channel() {
        let mut l = Layer::new("x");
        l.effect = Some(Effect::Binary { threshold: 50, rest: 0 });
        let mut buf = vec![[0.3, 0.6, 0.0, 0.8], [0.0, 0.0, 0.0, 0.0]];
        apply(&l, (0, 0), &mut buf, (64, 64), 0);
        assert_eq!(buf[0], [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(buf[1], [0.0; 4]);
    }
}
