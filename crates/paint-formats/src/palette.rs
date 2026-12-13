//! Палитры других программ: GIMP (`.gpl`, текст) и Krita (`.kpl`, zip с `colorset.xml`).
//! Читаются цвета RGB с именами; остальное (группы, раскладка, другие цветовые пространства) —
//! пропускается.

use std::path::Path;

type Res<T> = Result<T, Box<dyn std::error::Error>>;

/// Палитра: имя и цвета (RGB 0..255, имя цвета).
#[derive(Debug, Default, PartialEq)]
pub struct Palette {
    pub name: String,
    pub colors: Vec<([u8; 3], String)>,
}

/// Открыть `.gpl` или `.kpl` по расширению.
pub fn load(path: &Path) -> Res<Palette> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let data = paint_core::fs::read(path)?;
    let mut p = match ext.as_str() {
        "gpl" => parse_gpl(&String::from_utf8_lossy(&data))?,
        "kpl" => parse_kpl(&data)?,
        "swatches" => parse_swatches(&data)?,
        "ase" => parse_ase(&data)?,
        _ => return Err("palette: a .gpl, .kpl, .swatches or .ase file is needed".into()),
    };
    if p.name.is_empty() {
        p.name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    }
    Ok(p)
}

/// GIMP: первая строка `GIMP Palette`, затем `Name:`/`Columns:`, комментарии `#`, строки
/// `R G B имя`.
pub fn parse_gpl(text: &str) -> Res<Palette> {
    let mut lines = text.lines();
    if !lines.next().is_some_and(|l| l.trim_start_matches('\u{feff}').trim() == "GIMP Palette") {
        return Err("GIMP palette: no «GIMP Palette» header".into());
    }
    let mut p = Palette::default();
    for l in lines {
        let t = l.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some(n) = t.strip_prefix("Name:") {
            p.name = n.trim().to_string();
            continue;
        }
        if t.starts_with("Columns:") {
            continue;
        }
        let mut it = t.split_whitespace();
        let mut rgb = [0u8; 3];
        let mut ok = true;
        for c in &mut rgb {
            match it.next().and_then(|v| v.parse::<u16>().ok()) {
                Some(v) => *c = v.min(255) as u8,
                None => ok = false,
            }
        }
        if ok {
            p.colors.push((rgb, it.collect::<Vec<_>>().join(" ")));
        }
    }
    Ok(p)
}

/// Значение атрибута `key="…"` внутри тега.
fn attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let i = tag.find(&format!(" {key}=\""))? + key.len() + 3;
    let rest = &tag[i..];
    Some(&rest[..rest.find('"')?])
}

/// Krita: zip, в нём `colorset.xml` — `<ColorSet name=…>` и `<ColorSetEntry name=…>` с вложенным
/// `<RGB r="0..1" g=… b=…/>`.
pub fn parse_kpl(data: &[u8]) -> Res<Palette> {
    let files = crate::ora::unzip(data)?;
    let xml = files.iter().find(|(n, _)| n == "colorset.xml").ok_or("Krita palette: no colorset.xml")?;
    let xml = String::from_utf8_lossy(&xml.1);
    let mut p = Palette::default();
    if let Some(i) = xml.find("<ColorSet") {
        let tag = &xml[i..i + xml[i..].find('>').unwrap_or(0)];
        p.name = attr(tag, "name").unwrap_or("").to_string();
    }
    let mut pos = 0;
    while let Some(i) = xml[pos..].find("<ColorSetEntry") {
        let start = pos + i;
        let end = xml[start..].find("</ColorSetEntry>").map_or(xml.len(), |e| start + e);
        let entry = &xml[start..end];
        let head = &entry[..entry.find('>').unwrap_or(entry.len())];
        let name = attr(head, "name").unwrap_or("").to_string();
        if let Some(j) = entry.find("<RGB") {
            let tag = &entry[j..j + entry[j..].find('>').unwrap_or(entry.len() - j)];
            let ch = |k| attr(tag, k).and_then(|v| v.parse::<f32>().ok()).map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
            if let (Some(r), Some(g), Some(b)) = (ch("r"), ch("g"), ch("b")) {
                p.colors.push(([r, g, b], name));
            }
        }
        pos = end;
    }
    Ok(p)
}

/// Procreate `.swatches`: a zip with `Swatches.json` — a name and colours as hue, saturation
/// and brightness 0..1 (empty places are `null`).
pub fn parse_swatches(data: &[u8]) -> Res<Palette> {
    let files = crate::ora::unzip(data)?;
    let json = files.iter().find(|(n, _)| n.eq_ignore_ascii_case("Swatches.json")).ok_or("Procreate palette: no Swatches.json")?;
    let text = String::from_utf8_lossy(&json.1);
    let mut p = Palette::default();
    if let Some(i) = text.find("\"name\"") {
        let rest = &text[i + 6..];
        if let Some(q) = rest.find('"') {
            let rest = &rest[q + 1..];
            p.name = rest[..rest.find('"').unwrap_or(0)].to_string();
        }
    }
    let num = |obj: &str, key: &str| -> Option<f32> {
        let i = obj.find(&format!("\"{key}\""))? + key.len() + 2;
        let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
        let end = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | 'e' | 'E' | '+'))).unwrap_or(rest.len());
        rest[..end].parse().ok()
    };
    // each colour is an object with "hue", "saturation" and "brightness"
    let mut pos = 0;
    while let Some(i) = text[pos..].find("\"hue\"") {
        let start = text[..pos + i].rfind('{').unwrap_or(pos + i);
        let end = text[pos + i..].find('}').map_or(text.len(), |e| pos + i + e);
        let obj = &text[start..end];
        if let (Some(h), Some(s), Some(v)) = (num(obj, "hue"), num(obj, "saturation"), num(obj, "brightness")) {
            p.colors.push((hsv_to_rgb(h, s, v), String::new()));
        }
        pos = end;
    }
    if p.colors.is_empty() {
        return Err("Procreate palette: no colours".into());
    }
    Ok(p)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let i = h6.floor();
    let f = h6 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    let (r, g, b) = match i as i32 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    [r, g, b].map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Adobe Swatch Exchange (`.ase`): `ASEF`, version, block count; colour blocks carry a UTF-16
/// name and RGB, CMYK, grey or Lab values as big-endian floats.
pub fn parse_ase(d: &[u8]) -> Res<Palette> {
    if d.len() < 12 || &d[..4] != b"ASEF" {
        return Err("not an Adobe swatch file (.ase)".into());
    }
    let u16_at = |i: usize| d.get(i..i + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    let u32_at = |i: usize| d.get(i..i + 4).map(|b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let f32_at = |i: usize| d.get(i..i + 4).map(|b| f32::from_be_bytes([b[0], b[1], b[2], b[3]]));
    let blocks = u32_at(8).ok_or("ase: short")? as usize;
    let mut p = Palette::default();
    let mut at = 12;
    for _ in 0..blocks {
        let (Some(kind), Some(len)) = (u16_at(at), u32_at(at + 2)) else { break };
        let body = at + 6;
        let next = body + len as usize;
        match kind {
            // group start: its name names the palette if none yet
            0xC001 | 0x0001 => {
                let n = u16_at(body).unwrap_or(0) as usize;
                let name: Vec<u16> = (0..n).filter_map(|k| u16_at(body + 2 + k * 2)).take_while(|&c| c != 0).collect();
                let name = String::from_utf16_lossy(&name);
                if kind == 0xC001 {
                    if p.name.is_empty() {
                        p.name = name;
                    }
                } else {
                    let m = body + 2 + n * 2;
                    let model = d.get(m..m + 4).unwrap_or(b"    ");
                    let v = |k: usize| f32_at(m + 4 + k * 4).unwrap_or(0.0);
                    let to8 = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
                    let rgb = match model {
                        b"RGB " => Some([to8(v(0)), to8(v(1)), to8(v(2))]),
                        b"CMYK" => {
                            let k = v(3);
                            Some([to8((1.0 - v(0)) * (1.0 - k)), to8((1.0 - v(1)) * (1.0 - k)), to8((1.0 - v(2)) * (1.0 - k))])
                        }
                        b"Gray" => Some([to8(v(0)); 3]),
                        b"LAB " => {
                            let l = if v(0) <= 1.0 { v(0) * 100.0 } else { v(0) };
                            Some(lab_to_rgb(l, v(1), v(2)))
                        }
                        _ => None,
                    };
                    if let Some(c) = rgb {
                        p.colors.push((c, name));
                    }
                }
            }
            _ => {}
        }
        at = next;
    }
    if p.colors.is_empty() {
        return Err("ase: no colours".into());
    }
    Ok(p)
}

/// CIE Lab (D65) to sRGB.
fn lab_to_rgb(l: f32, a: f32, b: f32) -> [u8; 3] {
    let fy = (l + 16.0) / 116.0;
    let (fx, fz) = (fy + a / 500.0, fy - b / 200.0);
    let inv = |t: f32| if t > 6.0 / 29.0 { t * t * t } else { 3.0 * (6.0f32 / 29.0).powi(2) * (t - 4.0 / 29.0) };
    let (x, y, z) = (0.95047 * inv(fx), inv(fy), 1.08883 * inv(fz));
    let lin = [3.2406 * x - 1.5372 * y - 0.4986 * z, -0.9689 * x + 1.8758 * y + 0.0415 * z, 0.0557 * x - 0.2040 * y + 1.0570 * z];
    lin.map(|c| {
        let c = c.clamp(0.0, 1.0);
        let s = if c <= 0.0031308 { 12.92 * c } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 };
        (s * 255.0).round() as u8
    })
}

/// The main colours of a picture (RGBA, `w`×`h`), at most `n`, by median cut; most used first.
pub fn from_image(rgba: &[u8], w: usize, h: usize, n: usize) -> Palette {
    // a sample of up to ~60 000 opaque points
    let step = ((w * h) as f64 / 60_000.0).sqrt().max(1.0) as usize;
    let mut pts: Vec<[u8; 3]> = Vec::new();
    for y in (0..h).step_by(step) {
        for x in (0..w).step_by(step) {
            let i = (y * w + x) * 4;
            if rgba.get(i + 3).is_some_and(|&a| a > 127) {
                pts.push([rgba[i], rgba[i + 1], rgba[i + 2]]);
            }
        }
    }
    let mut boxes: Vec<Vec<[u8; 3]>> = vec![pts];
    while boxes.len() < n.max(1) {
        // split the box with the widest channel range
        let Some((bi, ch, _)) = boxes
            .iter()
            .enumerate()
            .filter(|(_, b)| b.len() > 1)
            .map(|(i, b)| {
                let r = (0..3).map(|c| (c, b.iter().map(|p| p[c]).max().unwrap() - b.iter().map(|p| p[c]).min().unwrap())).max_by_key(|x| x.1).unwrap();
                (i, r.0, r.1 as usize * b.len())
            })
            .max_by_key(|x| x.2)
        else {
            break;
        };
        let mut b = boxes.swap_remove(bi);
        b.sort_unstable_by_key(|p| p[ch]);
        let rest = b.split_off(b.len() / 2);
        boxes.push(b);
        boxes.push(rest);
    }
    boxes.retain(|b| !b.is_empty());
    boxes.sort_by_key(|b| std::cmp::Reverse(b.len()));
    let colors = boxes
        .iter()
        .map(|b| {
            let s = b.iter().fold([0u64; 3], |a, p| [a[0] + p[0] as u64, a[1] + p[1] as u64, a[2] + p[2] as u64]);
            let k = b.len() as u64;
            ([(s[0] / k) as u8, (s[1] / k) as u8, (s[2] / k) as u8], String::new())
        })
        .collect();
    Palette { name: String::from("From picture"), colors }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adobe_ase() {
        // one group "Set", one RGB colour "R" (1, 0, 0) and one CMYK colour (0, 1, 1, 0) = red
        let mut d = b"ASEF".to_vec();
        d.extend([0, 1, 0, 0, 0, 0, 0, 3]);
        let name = |s: &str| {
            let u: Vec<u16> = s.encode_utf16().chain([0]).collect();
            let mut v = (u.len() as u16).to_be_bytes().to_vec();
            for c in u {
                v.extend(c.to_be_bytes());
            }
            v
        };
        let mut g = name("Set");
        d.extend(0xC001u16.to_be_bytes());
        d.extend((g.len() as u32).to_be_bytes());
        d.append(&mut g);
        for (model, vals) in [(b"RGB ", vec![1.0f32, 0.0, 0.0]), (b"CMYK", vec![0.0, 1.0, 1.0, 0.0])] {
            let mut b = name("R");
            b.extend(model);
            for v in vals {
                b.extend(v.to_be_bytes());
            }
            b.extend([0, 2]);
            d.extend(1u16.to_be_bytes());
            d.extend((b.len() as u32).to_be_bytes());
            d.extend(b);
        }
        let p = parse_ase(&d).unwrap();
        assert_eq!(p.name, "Set");
        assert_eq!(p.colors.iter().map(|c| c.0).collect::<Vec<_>>(), vec![[255, 0, 0], [255, 0, 0]]);
    }

    #[test]
    fn picture_colours() {
        // left half red, right half blue
        let (w, h) = (20usize, 10usize);
        let mut rgba = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 4;
                rgba[i..i + 4].copy_from_slice(if x < 10 { &[250, 0, 0, 255] } else { &[0, 0, 250, 255] });
            }
        }
        let p = from_image(&rgba, w, h, 4);
        assert!(p.colors.iter().any(|c| c.0 == [250, 0, 0]) && p.colors.iter().any(|c| c.0 == [0, 0, 250]));
    }

    #[test]
    fn gimp_palette() {
        let p = parse_gpl("GIMP Palette\nName: Тест\nColumns: 4\n# комментарий\n255   0   0\tКрасный\n  0 128 255 Синий цвет\n\n1 2\n").unwrap();
        assert_eq!(p.name, "Тест");
        assert_eq!(p.colors, vec![([255, 0, 0], "Красный".to_string()), ([0, 128, 255], "Синий цвет".to_string())]);
        assert!(parse_gpl("не палитра").is_err());
    }

    #[test]
    fn krita_palette() {
        let xml = r#"<?xml version="1.0"?><ColorSet name="Набор" columns="8" version="1.0"><ColorSetEntry name="Красный" spot="false" bitdepth="U8"><RGB r="1" g="0" b="0" space="sRGB-elle-V2-srgbtrc.icc"/><Position row="0" column="0"/></ColorSetEntry><ColorSetEntry name="Серый" bitdepth="U8"><RGB r="0.5" g="0.5" b="0.5"/></ColorSetEntry><ColorSetEntry name="CMYK"><CMYK c="1" m="0" y="0" k="0"/></ColorSetEntry></ColorSet>"#;
        // zip из одного несжатого файла
        let mut z = Vec::new();
        let name = b"colorset.xml";
        let crc = {
            let mut c = !0u32;
            for &b in xml.as_bytes() {
                c ^= b as u32;
                for _ in 0..8 {
                    c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 };
                }
            }
            !c
        };
        let n = xml.len() as u32;
        z.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0");
        z.extend(crc.to_le_bytes());
        z.extend(n.to_le_bytes());
        z.extend(n.to_le_bytes());
        z.extend((name.len() as u16).to_le_bytes());
        z.extend(0u16.to_le_bytes());
        z.extend(name);
        z.extend(xml.as_bytes());
        let cd = z.len() as u32;
        z.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0");
        z.extend(crc.to_le_bytes());
        z.extend(n.to_le_bytes());
        z.extend(n.to_le_bytes());
        z.extend((name.len() as u16).to_le_bytes());
        z.extend([0u8; 12]);
        z.extend(0u32.to_le_bytes());
        z.extend(name);
        let cd_len = z.len() as u32 - cd;
        z.extend(b"PK\x05\x06\0\0\0\0\x01\0\x01\0");
        z.extend(cd_len.to_le_bytes());
        z.extend(cd.to_le_bytes());
        z.extend(0u16.to_le_bytes());
        let p = parse_kpl(&z).unwrap();
        assert_eq!(p.name, "Набор");
        assert_eq!(p.colors, vec![([255, 0, 0], "Красный".to_string()), ([128, 128, 128], "Серый".to_string())]);
    }
}
