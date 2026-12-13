//! Procreate brushes: `.brushset` (several brushes) and `.brush` (one). Both are zip files; each
//! brush is a folder with `Brush.archive` (settings, a binary property list written by
//! NSKeyedArchiver) and `Shape.png` (the tip picture). Taken over: the tip, name, spacing,
//! scatter and the pressure on size and opacity; the grain and the other dynamics are not.

use crate::brush_tip::{shrink, ImportedBrush, MAX_SIDE};
use paint_core::Stamp;
use std::collections::BTreeMap;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// All brushes of a `.brushset` or `.brush` file.
pub fn load(d: &[u8]) -> Res<Vec<ImportedBrush>> {
    let files = crate::ora::unzip(d)?;
    // folder → (settings, tip)
    let mut dirs: BTreeMap<String, (Option<&[u8]>, Option<&[u8]>)> = BTreeMap::new();
    for (name, data) in &files {
        let (dir, file) = name.rsplit_once('/').unwrap_or(("", name.as_str()));
        let e = dirs.entry(dir.to_string()).or_default();
        match file.to_ascii_lowercase().as_str() {
            "brush.archive" => e.0 = Some(data),
            "shape.png" => e.1 = Some(data),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for (dir, (archive, shape)) in dirs {
        if archive.is_none() && shape.is_none() {
            continue;
        }
        let settings = archive.and_then(|a| keyed_root(a).ok()).unwrap_or_default();
        let fallback = dir.rsplit('/').next().filter(|s| !s.is_empty()).unwrap_or("Procreate");
        let name = settings.get("name").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).unwrap_or(fallback).to_string();
        let num = |k: &str| settings.get(k).and_then(Value::as_f64);
        let mut b = ImportedBrush::new(&name, 40.0);
        if let Some(png) = shape {
            let inverted = settings.get("shapeInverted").is_some_and(|v| v.as_f64().unwrap_or(0.0) != 0.0);
            if let Ok(st) = shape_stamp(png, inverted) {
                b.tip = Some(shrink(st, MAX_SIDE));
            }
        }
        if let Some(s) = num("plotSpacing") {
            // Procreate: 0 = dense, 1 = far apart (about two diameters)
            b.spacing = Some((s as f32 * 2.0).clamp(0.02, 2.0));
        } else {
            b.spacing = Some(0.1);
        }
        if let Some(r) = num("shapeRotation") {
            b.tip_angle = (r as f32 * 360.0) % 360.0;
        }
        b.tip_follow = settings.get("shapeOrientation").and_then(Value::as_f64).is_some_and(|v| v == 1.0);
        if let Some(p) = num("dynamicsPressureSize").filter(|p| *p > 0.0) {
            b.size_pressure = Some((1.0 - p as f32).clamp(0.0, 1.0));
        }
        if let Some(p) = num("dynamicsPressureOpacity").filter(|p| *p > 0.0) {
            b.density_pressure = Some((1.0 - p as f32).clamp(0.0, 1.0));
        }
        if let Some(o) = num("paintOpacity") {
            b.density = (o as f32).clamp(0.05, 1.0);
        }
        if let Some(j) = num("plotJitter").filter(|j| *j > 0.01) {
            b.scatter = Some(paint_core::scatter::ScatterParams { scattering: (j as f32).clamp(0.0, 1.0), ..Default::default() });
        }
        b.skipped.push("Procreate grain");
        out.push(b);
    }
    if out.is_empty() {
        return Err("no Procreate brushes in this file".into());
    }
    Ok(out)
}

/// Tip picture → amount of paint. Procreate paints the white of a shape on black; a picture
/// drawn the other way round (light edges) is flipped, and so is one marked inverted.
fn shape_stamp(png: &[u8], inverted: bool) -> Res<Stamp> {
    let (w, h, rgba) = paint_core::io::decode_png(png)?;
    let (w, h) = (w as usize, h as usize);
    let px = |i: usize| -> (u8, u8) {
        let p = &rgba[i * 4..i * 4 + 4];
        (((p[0] as u32 * 30 + p[1] as u32 * 59 + p[2] as u32 * 11) / 100) as u8, p[3])
    };
    let transparent = (0..w * h).any(|i| px(i).1 < 250);
    let mut alpha: Vec<u8> = if transparent {
        // drawn on transparency: the drawn part is the paint
        (0..w * h).map(|i| px(i).1).collect()
    } else {
        (0..w * h).map(|i| px(i).0).collect()
    };
    if !transparent {
        let edge: Vec<u8> = (0..w).flat_map(|x| [alpha[x], alpha[(h - 1) * w + x]]).chain((0..h).flat_map(|y| [alpha[y * w], alpha[y * w + w - 1]])).collect();
        let light = edge.iter().map(|&v| v as u64).sum::<u64>() / edge.len().max(1) as u64 > 127;
        if light != inverted {
            alpha.iter_mut().for_each(|v| *v = 255 - *v);
        }
    }
    Ok(Stamp { color: None, width: w, height: h, alpha })
}

// --- binary property lists (bplist00) ---

#[derive(Clone, Debug)]
enum Value {
    Bool(bool),
    Int(i64),
    Real(f64),
    Str(String),
    Data(Vec<u8>),
    Array(Vec<usize>),
    Dict(Vec<(usize, usize)>),
    Uid(usize),
    Null,
}

impl Value {
    fn as_f64(&self) -> Option<f64> {
        match self {
            Value::Int(i) => Some(*i as f64),
            Value::Real(r) => Some(*r),
            Value::Bool(b) => Some(*b as u8 as f64),
            _ => None,
        }
    }
    fn as_str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }
}

fn parse_bplist(d: &[u8]) -> Res<(Vec<Value>, usize)> {
    if !d.starts_with(b"bplist00") || d.len() < 40 {
        return Err("not a binary property list".into());
    }
    let t = &d[d.len() - 32..];
    let (off_size, ref_size) = (t[6] as usize, t[7] as usize);
    let be = |b: &[u8]| b.iter().fold(0usize, |a, &x| (a << 8) | x as usize);
    let (count, top, table) = (be(&t[8..16]), be(&t[16..24]), be(&t[24..32]));
    if count > 1_000_000 || off_size == 0 || ref_size == 0 || off_size > 8 || ref_size > 8 {
        return Err("bplist: bad trailer".into());
    }
    let get = |a: usize, n: usize| d.get(a..a.saturating_add(n)).ok_or("bplist: cut off");
    let mut objs = Vec::with_capacity(count);
    for i in 0..count {
        let at = be(get(table + i * off_size, off_size)?);
        let m = *d.get(at).ok_or("bplist: cut off")?;
        let (kind, info) = (m >> 4, (m & 15) as usize);
        // length: in the low bits, or an int object after the marker
        let len = |p: usize| -> Res<(usize, usize)> {
            if info != 15 {
                return Ok((info, p));
            }
            let im = *d.get(p).ok_or("bplist: cut off")?;
            let n = 1usize << (im & 15);
            Ok((be(get(p + 1, n)?), p + 1 + n))
        };
        let refs = |p: usize, n: usize| -> Res<Vec<usize>> { (0..n).map(|k| Ok(be(get(p + k * ref_size, ref_size)?))).collect() };
        objs.push(match kind {
            0 => match info {
                8 => Value::Bool(false),
                9 => Value::Bool(true),
                _ => Value::Null,
            },
            1 => {
                let n = 1usize << info;
                let v = be(get(at + 1, n)?) as u64;
                Value::Int(if n == 8 { v as i64 } else { v as i64 })
            }
            2 => {
                let b = get(at + 1, 1 << info)?;
                Value::Real(if b.len() == 4 { f32::from_be_bytes(b.try_into()?) as f64 } else if b.len() == 8 { f64::from_be_bytes(b.try_into()?) } else { 0.0 })
            }
            4 => {
                let (n, p) = len(at + 1)?;
                Value::Data(get(p, n)?.to_vec())
            }
            5 => {
                let (n, p) = len(at + 1)?;
                Value::Str(String::from_utf8_lossy(get(p, n)?).into_owned())
            }
            6 => {
                let (n, p) = len(at + 1)?;
                let u: Vec<u16> = get(p, n * 2)?.chunks(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
                Value::Str(String::from_utf16_lossy(&u))
            }
            8 => Value::Uid(be(get(at + 1, info + 1)?)),
            10 | 12 => {
                let (n, p) = len(at + 1)?;
                Value::Array(refs(p, n)?)
            }
            13 => {
                let (n, p) = len(at + 1)?;
                let (k, v) = (refs(p, n)?, refs(p + n * ref_size, n)?);
                Value::Dict(k.into_iter().zip(v).collect())
            }
            _ => Value::Null,
        });
    }
    Ok((objs, top))
}

/// The root object of an NSKeyedArchiver file as name → plain value (references followed once).
fn keyed_root(d: &[u8]) -> Res<BTreeMap<String, Value>> {
    let (objs, top) = parse_bplist(d)?;
    let obj = |i: usize| objs.get(i).cloned().unwrap_or(Value::Null);
    let dict = |v: &Value| -> BTreeMap<String, Value> {
        let Value::Dict(pairs) = v else { return BTreeMap::new() };
        pairs.iter().filter_map(|&(k, v)| Some((obj(k).as_str()?.to_string(), obj(v)))).collect()
    };
    let archive = dict(&obj(top));
    let objects = match archive.get("$objects") {
        Some(Value::Array(v)) => v.clone(),
        _ => return Err("not a keyed archive".into()),
    };
    let root_uid = match dict(archive.get("$top").unwrap_or(&Value::Null)).get("root") {
        Some(Value::Uid(u)) => *u,
        _ => 1,
    };
    let resolve = |v: Value| match v {
        Value::Uid(u) => objects.get(u).map(|&i| obj(i)).unwrap_or(Value::Null),
        other => other,
    };
    let root = objects.get(root_uid).map(|&i| obj(i)).ok_or("keyed archive: no root")?;
    Ok(dict(&root).into_iter().map(|(k, v)| (k, resolve(v))).collect())
}

// ---------------------------------------------------------------------------------------------
// Procreate pictures (.procreate): a zip with `Document.archive` (NSKeyedArchiver: size, tile
// size, layers) and for every layer a folder named by its UUID with tiles `col~row.chunk`,
// LZO1X-packed premultiplied RGBA8. Read: the layers with name, opacity, visibility, clipping
// and blend mode, the background colour, the canvas turned as it was drawn.

/// A keyed archive: objects by number, references followed on demand.
struct Archive {
    objs: Vec<Value>,
    objects: Vec<usize>,
}

impl Archive {
    fn open(d: &[u8]) -> Res<(Self, Value)> {
        let (objs, top) = parse_bplist(d)?;
        let me = Archive { objs, objects: Vec::new() };
        let archive = me.dict(&me.objs.get(top).cloned().unwrap_or(Value::Null));
        let objects = match archive.get("$objects") {
            Some(Value::Array(v)) => v.clone(),
            _ => return Err("not a keyed archive".into()),
        };
        let root = match me.dict(archive.get("$top").unwrap_or(&Value::Null)).get("root") {
            Some(Value::Uid(u)) => *u,
            _ => 1,
        };
        let me = Archive { objects, ..me };
        let root = me.uid(root);
        Ok((me, root))
    }

    fn uid(&self, u: usize) -> Value {
        self.objects.get(u).and_then(|&i| self.objs.get(i)).cloned().unwrap_or(Value::Null)
    }

    fn follow(&self, v: Value) -> Value {
        match v {
            Value::Uid(u) => self.uid(u),
            other => other,
        }
    }

    /// A dictionary of plain objects (keys by reference in the bplist).
    fn dict(&self, v: &Value) -> BTreeMap<String, Value> {
        let Value::Dict(pairs) = v else { return BTreeMap::new() };
        let obj = |i: usize| self.objs.get(i).cloned().unwrap_or(Value::Null);
        pairs.iter().filter_map(|&(k, v)| Some((obj(k).as_str()?.to_string(), obj(v)))).collect()
    }

    /// An archived object's fields, references followed once.
    fn fields(&self, v: &Value) -> BTreeMap<String, Value> {
        self.dict(v).into_iter().map(|(k, v)| (k, self.follow(v))).collect()
    }

    /// The items of an archived NSArray.
    fn list(&self, v: &Value) -> Vec<Value> {
        match self.dict(v).get("NS.objects") {
            Some(Value::Array(items)) => items.iter().map(|&i| self.follow(self.objs.get(i).cloned().unwrap_or(Value::Null))).collect(),
            _ => Vec::new(),
        }
    }
}

/// LZO1X decompression (the "safe" kind: bad data gives `None`, never a panic).
pub(crate) fn lzo1x(src: &[u8], out_len: usize) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(out_len);
    let mut ip = 0usize;
    let byte = |i: usize| src.get(i).copied().map(usize::from);
    let lits = |out: &mut Vec<u8>, ip: &mut usize, n: usize| -> Option<()> {
        out.extend_from_slice(src.get(*ip..*ip + n)?);
        *ip += n;
        Some(())
    };
    let copy = |out: &mut Vec<u8>, dist: usize, n: usize| -> Option<()> {
        let from = out.len().checked_sub(dist)?;
        for k in 0..n {
            let b = out[from + k];
            out.push(b);
        }
        Some(())
    };
    // a long length: zero bytes add 255 each
    let long = |ip: &mut usize, base: usize| -> Option<usize> {
        let mut n = 0usize;
        while byte(*ip)? == 0 {
            n += 255;
            *ip += 1;
        }
        n += base + byte(*ip)?;
        *ip += 1;
        Some(n)
    };
    let mut state = 0usize;
    if byte(0)? > 17 {
        let t = byte(0)? - 17;
        ip = 1;
        lits(&mut out, &mut ip, t)?;
        state = if t < 4 { t } else { 4 };
    }
    loop {
        if out.len() > out_len {
            return None;
        }
        let t = byte(ip)?;
        ip += 1;
        let (dist, len, next);
        if t < 16 {
            if state == 0 {
                let n = if t == 0 { long(&mut ip, 15)? } else { t };
                lits(&mut out, &mut ip, n + 3)?;
                state = 4;
                continue;
            }
            let b = byte(ip)?;
            ip += 1;
            next = t & 3;
            if state == 4 {
                dist = 1 + 0x800 + (t >> 2) + (b << 2);
                len = 3;
            } else {
                dist = 1 + (t >> 2) + (b << 2);
                len = 2;
            }
        } else if t >= 64 {
            let b = byte(ip)?;
            ip += 1;
            next = t & 3;
            dist = 1 + ((t >> 2) & 7) + (b << 3);
            len = (t >> 5) + 1;
        } else if t >= 32 {
            let n = if t & 31 == 0 { long(&mut ip, 31)? } else { t & 31 };
            let v = byte(ip)? | (byte(ip + 1)? << 8);
            ip += 2;
            next = v & 3;
            dist = 1 + (v >> 2);
            len = n + 2;
        } else {
            let n = if t & 7 == 0 { long(&mut ip, 7)? } else { t & 7 };
            let v = byte(ip)? | (byte(ip + 1)? << 8);
            ip += 2;
            let d = ((t & 8) << 11) + (v >> 2);
            if d == 0 {
                break;
            }
            next = v & 3;
            dist = d + 0x4000;
            len = n + 2;
        }
        copy(&mut out, dist, len)?;
        lits(&mut out, &mut ip, next)?;
        state = next;
    }
    (out.len() == out_len).then_some(out)
}

fn blend(n: i64) -> paint_core::blend::BlendMode {
    use paint_core::blend::BlendMode as B;
    match n {
        1 => B::Multiply,
        2 => B::Screen,
        3 => B::LinearDodge,
        4 => B::Lighten,
        5 => B::Exclusion,
        6 => B::Difference,
        7 => B::Subtract,
        8 => B::LinearBurn,
        9 => B::ColorDodge,
        10 => B::ColorBurn,
        11 => B::Overlay,
        12 => B::HardLight,
        17 => B::SoftLight,
        19 => B::Darken,
        20 => B::HardMix,
        21 => B::VividLight,
        22 => B::LinearLight,
        23 => B::PinLight,
        24 => B::LighterColor,
        25 => B::DarkerColor,
        26 => B::Divide,
        _ => B::Normal,
    }
}

/// "{2048, 1536}" → (2048, 1536).
fn size_of(s: &str) -> Option<(u32, u32)> {
    let mut it = s.trim_matches(|c| c == '{' || c == '}' || c == ' ').split(',').map(|v| v.trim().parse::<f64>().ok());
    Some((it.next()??.round() as u32, it.next()??.round() as u32))
}

/// A Procreate picture as a document, with notes on what could not be kept.
pub fn load_document(d: &[u8]) -> Res<(paint_core::Document, Vec<String>)> {
    use paint_core::pixel::ONE;
    let files = crate::ora::unzip(d)?;
    let archive = &files.iter().find(|(n, _)| n.eq_ignore_ascii_case("Document.archive")).ok_or("not a Procreate picture: no Document.archive")?.1;
    let (ar, root) = Archive::open(archive)?;
    let doc_f = ar.fields(&root);
    let num = |m: &BTreeMap<String, Value>, k: &str| m.get(k).and_then(Value::as_f64);
    let (w, h) = doc_f.get("size").and_then(Value::as_str).and_then(size_of).ok_or("Procreate: no canvas size")?;
    if w == 0 || h == 0 || w > 30_000 || h > 30_000 {
        return Err(format!("Procreate: unexpected canvas size {w}×{h}").into());
    }
    let ts = num(&doc_f, "tileSize").unwrap_or(256.0) as u32;
    if !(16..=4096).contains(&ts) {
        return Err("Procreate: unexpected tile size".into());
    }
    let (cols, rows) = (w.div_ceil(ts), h.div_ceil(ts));
    // folder (layer UUID) → its tiles
    let mut chunks: std::collections::HashMap<&str, Vec<(u32, u32, &[u8])>> = std::collections::HashMap::new();
    for (name, data) in &files {
        let Some((dir, file)) = name.rsplit_once('/') else { continue };
        let Some(stem) = file.strip_suffix(".chunk") else { continue };
        let Some((c, r)) = stem.split_once('~') else { continue };
        let (Ok(c), Ok(r)) = (c.parse::<u32>(), r.parse::<u32>()) else { continue };
        chunks.entry(dir.rsplit('/').next().unwrap_or(dir)).or_default().push((c, r, data));
    }
    let mut notes = Vec::new();
    let mut doc = paint_core::Document::new(w, h);
    doc.layers.clear();
    let mut bad = 0usize;
    let layers = ar.list(doc_f.get("layers").unwrap_or(&Value::Null));
    // Procreate lists the top layer first
    for lv in layers.iter().rev() {
        let f = ar.fields(lv);
        let uuid = f.get("UUID").and_then(Value::as_str).unwrap_or("").to_string();
        let name = f.get("name").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).unwrap_or("Layer").to_string();
        let mut l = paint_core::Layer::new(&name);
        l.opacity = num(&f, "opacity").unwrap_or(1.0).clamp(0.0, 1.0) as f32;
        l.visible = num(&f, "hidden").unwrap_or(0.0) == 0.0;
        l.clipping = num(&f, "clipped").unwrap_or(0.0) != 0.0;
        let mode = num(&f, "extendedBlend").filter(|&b| b != 0.0).or_else(|| num(&f, "blend")).unwrap_or(0.0) as i64;
        l.mode = blend(mode);
        if matches!(mode, 13..=16) {
            notes.push(format!("Layer \"{name}\": its blend mode (hue/saturation/colour/luminosity) is shown as Normal"));
        }
        for &(c, r, data) in chunks.get(uuid.as_str()).map(Vec::as_slice).unwrap_or(&[]) {
            if c >= cols || r >= rows {
                continue;
            }
            let tw = if c == cols - 1 { w - c * ts } else { ts };
            let th = if r == rows - 1 { h - r * ts } else { ts };
            let n = (tw * th * 4) as usize;
            let px = if data.len() == n { Some(data.to_vec()) } else { lzo1x(data, n) };
            let Some(px) = px else {
                bad += 1;
                continue;
            };
            for y in 0..th {
                for x in 0..tw {
                    let i = ((y * tw + x) * 4) as usize;
                    let p = &px[i..i + 4];
                    if p[3] == 0 {
                        continue;
                    }
                    let q = |v: u8| ((v as u32 * ONE + 127) / 255) as u16;
                    l.pixels.set((c * ts + x) as i32, (r * ts + y) as i32, [q(p[0]), q(p[1]), q(p[2]), q(p[3])]);
                }
            }
        }
        doc.layers.push(l);
    }
    if bad > 0 {
        notes.push(format!("{bad} tiles could not be unpacked and are left empty"));
    }
    // the background colour: 4 floats (RGBA), a layer of its own at the bottom
    let bg_hidden = num(&doc_f, "backgroundHidden").unwrap_or(0.0) != 0.0;
    let bg = match doc_f.get("backgroundColor") {
        Some(Value::Data(b)) if b.len() >= 12 => {
            let f = |i: usize| f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
            [f(0), f(4), f(8)].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
        }
        _ => [255, 255, 255],
    };
    let mut back = paint_core::Layer::new("Background");
    back.visible = !bg_hidden;
    let px = paint_core::pixel::from_rgba8([bg[0], bg[1], bg[2], 255]);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            back.pixels.set(x, y, px);
        }
    }
    doc.layers.insert(0, back);
    if doc.layers.len() == 1 {
        doc.layers.push(paint_core::Layer::new("Layer 1"));
    }
    // Procreate keeps the canvas in its own turn: put the picture as it was seen
    let turn = num(&doc_f, "orientation").unwrap_or(1.0) as i64;
    let (fh, fv) = (num(&doc_f, "flippedHorizontally").unwrap_or(0.0) != 0.0, num(&doc_f, "flippedVertically").unwrap_or(0.0) != 0.0);
    if turn != 1 || fh || fv {
        notes.push(format!("The canvas was turned or flipped in Procreate (orientation {turn}); check that it is the right way up"));
    }
    Ok((doc, notes))
}

#[cfg(test)]
mod lzo_tests {
    use super::lzo1x;

    #[test]
    fn literal_run_and_matches() {
        // first-byte literal run of 3 ("abc"), M2 match len 3 dist 3, end marker
        // M2: t = ((len-1) << 5) | ((dist-1) & 7) << 2 | next; b = (dist-1) >> 3
        let m2 = ((3 - 1) << 5) | (((3 - 1) & 7) << 2);
        let data = [17 + 3, b'a', b'b', b'c', m2 as u8, 0, 0x11, 0, 0];
        assert_eq!(lzo1x(&data, 6).as_deref(), Some(&b"abcabc"[..]));
        // a long literal run (state 0, t = 0 extension)
        let mut d = vec![0u8, 0, 10];
        d.extend(std::iter::repeat(b'x').take(255 + 15 + 10 + 3));
        // M3: len 2 + n, dist 1 (copies the last byte)
        d.extend([32 | 5, 0, 0]);
        d.extend([0x11, 0, 0]);
        let out = lzo1x(&d, 283 + 7).unwrap();
        assert!(out.iter().all(|&b| b == b'x'));
        assert!(lzo1x(&d[..20], 290).is_none());
    }
}

#[cfg(test)]
mod document_tests {
    /// PROCREATE_TEST=<file.procreate>: the file opens; prints what was read.
    #[test]
    fn opens_given_file() {
        let Ok(p) = std::env::var("PROCREATE_TEST") else { return };
        let (doc, notes) = super::load_document(&std::fs::read(p).unwrap()).unwrap();
        let flat = doc.flatten();
        let at = |x: u32, y: u32| &flat[((y * doc.width + x) * 4) as usize..][..4];
        eprintln!("{}×{} layers {:?} notes {notes:?}", doc.width, doc.height, doc.layers.iter().map(|l| (&l.name, l.opacity, l.mode)).collect::<Vec<_>>());
        eprintln!("bg {:?} red {:?} edge-tile {:?}", at(5, 5), at(50, 50), at(270, 170));
    }
}
