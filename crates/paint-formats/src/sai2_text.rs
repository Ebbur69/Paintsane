//! Текстовые слои `.sai2` (блок `text`): разбор, запись и отрисовка (`docs/30-text-layers.md`).
//!
//! Блок (файл пользователя из SAI 2 сборки 2017-01-19 и код записи и чтения SAI):
//! - `text`, f64 x, f64 y (с 4-го байта) — точка привязки (левый верх строки) на холсте;
//! - два байта флагов слоя (поля 0x789, 0x78a; у образцов 0) и `01 64`;
//! - вложенный `tvec` (32 байта): матрица 2×2 из f64;
//! - вложенный `data`: u32 число шрифтов, на шрифт u16 длина и имя в UTF-16 с нулём на конце;
//!   затем вложенный `text` — поток u32: символ — его код; старший байт 1 — номер шрифта,
//!   2 — стиль, 3 — размер в px, 5 — размер в сотых px, 4 — цвет 0xRRGGBB; в конце u32 0;
//! - в конце блока u32 0.
//!
//! Атрибут меняется только там, где меняется (начальные значения — нули), поэтому чёрный цвет
//! и стиль 0 тегов не пишут. Стиль: 4 — жирный, 8 — курсив; флаг слоя 1 — вертикальный текст.

use ab_glyph::{Font, FontVec, PxScale, ScaleFont};
use paint_core::tile::ColorMap;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Отрезок текста с одними атрибутами.
#[derive(Clone, Debug, PartialEq)]
pub struct TextRun {
    pub font: String,
    /// Размер, px.
    pub size: f32,
    pub color: [u8; 3],
    /// Стиль из файла (биты не разобраны; новый текст — 0).
    pub style: u16,
    pub text: String,
}

/// Биты стиля отрезка и флаг слоя (по образцу пользователя из SAI 2017).
pub const STYLE_BOLD: u16 = 4;
pub const STYLE_ITALIC: u16 = 8;
/// `flags[0]`: вертикальный текст — строка повёрнута на 90° по часовой.
pub const FLAG_VERTICAL: u8 = 1;

#[derive(Clone, Debug, PartialEq)]
pub struct TextLayer {
    pub x: f64,
    pub y: f64,
    /// Флаги слоя из заголовка (поля 0x789, 0x78a образца).
    pub flags: [u8; 2],
    /// Матрица 2×2: (a, b, c, d) — точка (u, v) строки уходит в (x + a·u + c·v, y + b·u + d·v).
    pub matrix: [f64; 4],
    pub runs: Vec<TextRun>,
    /// Paintsane: the line bent along a circle, in degrees of the whole line (+ arches up,
    /// − sags down); 0 — straight. Stored in its own block only when not 0.
    pub arc: f32,
    /// Paintsane: spacing, alignment and kerning; in a block of their own only when changed.
    pub para: Para,
}

/// Line settings beyond SAI's own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Para {
    /// Extra space after each letter, percent of the font size.
    pub tracking: f32,
    /// Distance between lines, percent of the font's own.
    pub leading: f32,
    pub align: Align,
    /// Pairs like "AV" closer together, as the font says.
    pub kerning: bool,
}

impl Default for Para {
    fn default() -> Self {
        Self { tracking: 0.0, leading: 100.0, align: Align::Left, kerning: false }
    }
}

/// Where the lines stand to the text's own point.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

impl TextLayer {
    pub fn new(x: f64, y: f64, run: TextRun) -> Self {
        Self { x, y, flags: [0, 0], matrix: [1.0, 0.0, 0.0, 1.0], runs: vec![run], arc: 0.0, para: Para::default() }
    }

    /// Весь текст (для правки).
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }
}

fn u32_at(b: &[u8], o: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(o..o + 4)?.try_into().ok()?))
}

fn f64_at(b: &[u8], o: usize) -> Option<f64> {
    Some(f64::from_le_bytes(b.get(o..o + 8)?.try_into().ok()?))
}

/// Вложенные блоки «метка, u32 длина, данные» начиная с `from`.
fn sub_blocks(b: &[u8], mut p: usize) -> Vec<([u8; 4], &[u8])> {
    let mut out = Vec::new();
    while p + 8 <= b.len() {
        let tag: [u8; 4] = b[p..p + 4].try_into().unwrap();
        let len = u32_at(b, p + 4).unwrap_or(0) as usize;
        let Some(body) = b.get(p + 8..p + 8 + len) else { break };
        out.push((tag, body));
        p += 8 + len;
    }
    out
}

pub fn parse(raw: &[u8]) -> Option<TextLayer> {
    if raw.get(0..4)? != b"text" {
        return None;
    }
    let (x, y) = (f64_at(raw, 4)?, f64_at(raw, 12)?);
    let mut layer = TextLayer { x, y, flags: [*raw.get(20)?, *raw.get(21)?], matrix: [1.0, 0.0, 0.0, 1.0], runs: Vec::new(), arc: 0.0, para: Para::default() };
    for (tag, body) in sub_blocks(raw, 24) {
        match &tag {
            b"tarc" if body.len() >= 4 => {
                layer.arc = f32::from_le_bytes(body[0..4].try_into().ok()?);
            }
            b"tpar" if body.len() >= 10 => {
                let f = |o: usize| body.get(o..o + 4).and_then(|v| v.try_into().ok()).map(f32::from_le_bytes).filter(|v| v.is_finite());
                layer.para = Para {
                    tracking: f(0)?.clamp(-100.0, 500.0),
                    leading: f(4)?.clamp(10.0, 1000.0),
                    align: match body[8] {
                        1 => Align::Center,
                        2 => Align::Right,
                        _ => Align::Left,
                    },
                    kerning: body[9] != 0,
                };
            }
            b"tvec" if body.len() >= 32 => {
                layer.matrix = [f64_at(body, 0)?, f64_at(body, 8)?, f64_at(body, 16)?, f64_at(body, 24)?];
            }
            b"data" if body.len() >= 4 => {
                let count = u32_at(body, 0)? as usize;
                let mut fonts = Vec::new();
                let mut q = 4;
                for _ in 0..count.min(1000) {
                    let n = u16::from_le_bytes(body.get(q..q + 2)?.try_into().ok()?) as usize;
                    let name: Vec<u16> = body.get(q + 2..q + 2 + 2 * n)?.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    fonts.push(String::from_utf16_lossy(&name));
                    q += 2 + 2 * n + 2;
                }
                let (_, stream) = sub_blocks(body, q).into_iter().find(|(tag, _)| tag == b"text")?;
                // атрибуты, как при чтении в SAI
                let (mut font, mut style, mut size, mut color) = (None::<usize>, 0u16, 0u32, 0u32);
                for c in stream.as_chunks::<4>().0 {
                    let v = u32::from_le_bytes(*c);
                    let (tag, val) = (v & 0xff00_0000, v & 0xff_ffff);
                    match tag {
                        0x0100_0000 => font = Some(val as usize),
                        0x0200_0000 => style = val as u16,
                        0x0300_0000 => size = val * 100,
                        0x0500_0000 => size = val,
                        0x0400_0000 => color = val,
                        0 if val != 0 => {
                            let Some(ch) = char::from_u32(val) else { continue };
                            let f = font.and_then(|i| fonts.get(i)).cloned().unwrap_or_default();
                            let rgb = [(color >> 16) as u8, (color >> 8) as u8, color as u8];
                            let sz = size as f32 / 100.0;
                            match layer.runs.last_mut() {
                                Some(r) if r.font == f && r.size == sz && r.color == rgb && r.style == style => r.text.push(ch),
                                _ => layer.runs.push(TextRun { font: f, size: sz, color: rgb, style, text: ch.to_string() }),
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    Some(layer)
}

/// Блок `text` для файла — в той же раскладке, что пишет образец.
pub fn to_bytes(layer: &TextLayer) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(b"text");
    out.extend(layer.x.to_le_bytes());
    out.extend(layer.y.to_le_bytes());
    out.extend([layer.flags[0], layer.flags[1], 0x01, 0x64]);
    out.extend(b"tvec");
    out.extend(32u32.to_le_bytes());
    for v in layer.matrix {
        out.extend(v.to_le_bytes());
    }
    if layer.arc != 0.0 {
        out.extend(b"tarc");
        out.extend(4u32.to_le_bytes());
        out.extend(layer.arc.to_le_bytes());
    }
    if layer.para != Para::default() {
        out.extend(b"tpar");
        out.extend(12u32.to_le_bytes());
        out.extend(layer.para.tracking.to_le_bytes());
        out.extend(layer.para.leading.to_le_bytes());
        out.extend([layer.para.align as u8, layer.para.kerning as u8, 0, 0]);
    }
    let mut data = Vec::new();
    if layer.runs.iter().any(|r| !r.text.is_empty()) {
        let mut fonts: Vec<&str> = Vec::new();
        for r in &layer.runs {
            if !fonts.contains(&r.font.as_str()) {
                fonts.push(&r.font);
            }
        }
        data.extend((fonts.len() as u32).to_le_bytes());
        for f in &fonts {
            let u: Vec<u16> = f.encode_utf16().collect();
            data.extend((u.len() as u16).to_le_bytes());
            for c in u.iter().chain(std::iter::once(&0)) {
                data.extend(c.to_le_bytes());
            }
        }
        // поток: атрибут пишется, только когда меняется
        let mut stream = Vec::new();
        let (mut font, mut style, mut size, mut color) = (None::<usize>, 0u32, 0u32, 0u32);
        for r in &layer.runs {
            let fi = fonts.iter().position(|f| *f == r.font).unwrap_or(0);
            let (st, sz) = (r.style as u32, (r.size * 100.0).round() as u32 & 0xff_ffff);
            let col = (r.color[0] as u32) << 16 | (r.color[1] as u32) << 8 | r.color[2] as u32;
            for ch in r.text.chars() {
                if font != Some(fi) {
                    stream.push(0x0100_0000 | fi as u32);
                    font = Some(fi);
                }
                if style != st {
                    stream.push(0x0200_0000 | st);
                    style = st;
                }
                if size != sz {
                    stream.push(0x0500_0000 | sz);
                    size = sz;
                }
                if color != col {
                    stream.push(0x0400_0000 | col);
                    color = col;
                }
                stream.push(ch as u32);
            }
        }
        data.extend(b"text");
        data.extend(((stream.len() * 4) as u32).to_le_bytes());
        for v in stream {
            data.extend(v.to_le_bytes());
        }
        data.extend(0u32.to_le_bytes());
    }
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out.extend(0u32.to_le_bytes());
    out
}

/// Сдвинуть точку привязки текста, не переписывая остальные поля исходного блока `.sai2`.
/// Это сохраняет неизвестные атрибуты импортированного текстового слоя.
pub fn translated(raw: &[u8], dx: i32, dy: i32) -> Option<Vec<u8>> {
    if raw.get(..4)? != b"text" {
        return None;
    }
    let (x, y) = (f64_at(raw, 4)?, f64_at(raw, 12)?);
    let (x, y) = (x + dx as f64, y + dy as f64);
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    let mut out = raw.to_vec();
    out[4..12].copy_from_slice(&x.to_le_bytes());
    out[12..20].copy_from_slice(&y.to_le_bytes());
    Some(out)
}

/// A font and its number in the file (collections hold several).
struct Loaded {
    font: FontVec,
    index: u32,
}

impl std::ops::Deref for Loaded {
    type Target = FontVec;
    fn deref(&self) -> &FontVec {
        &self.font
    }
}

impl Loaded {
    fn new(data: Vec<u8>, index: u32) -> Option<Self> {
        Some(Self { font: FontVec::try_from_vec_and_index(data, index).ok()?, index })
    }

    /// How much closer (negative) `b` stands after `a`, in the font's units: from the GPOS table,
    /// where today's fonts keep it, else from the old `kern` table.
    fn kerning(&self, face: &ttf_parser::Face, a: char, b: char) -> f32 {
        use ttf_parser::{gpos::{PairAdjustment, PositioningSubtable}, Tag};
        let (ga, gb) = (self.font.glyph_id(a), self.font.glyph_id(b));
        let (first, second) = (ttf_parser::GlyphId(ga.0), ttf_parser::GlyphId(gb.0));
        let script = match a {
            '\u{370}'..='\u{3ff}' => b"grek",
            '\u{400}'..='\u{52f}' => b"cyrl",
            _ => b"latn",
        };
        let kern = Tag::from_bytes(b"kern");
        let lookups = face.tables().gpos.and_then(|t| {
            [script, b"DFLT", b"latn"].iter().find_map(|s| {
                let lang = t.scripts.find(Tag::from_bytes(s))?.default_language?;
                lang.feature_indices.into_iter().filter_map(|i| t.features.get(i)).find(|f| f.tag == kern)
            }).map(|f| (t.lookups, f.lookup_indices))
        });
        let Some((list, indices)) = lookups else { return self.font.kern_unscaled(ga, gb) };
        let mut sum = 0.0;
        for lookup in indices.into_iter().filter_map(|i| list.get(i)) {
            for sub in lookup.subtables.into_iter::<PositioningSubtable>() {
                let PositioningSubtable::Pair(pair) = sub else { continue };
                let Some(at) = pair.coverage().get(first) else { continue };
                let found = match pair {
                    PairAdjustment::Format1 { sets, .. } => sets.get(at).and_then(|s| s.get(second)),
                    PairAdjustment::Format2 { classes, matrix, .. } => matrix.get((classes.0.get(first), classes.1.get(second))),
                };
                // the first subtable that knows the pair decides
                if let Some((v, _)) = found {
                    sum += v.x_advance as f32;
                    break;
                }
            }
        }
        sum
    }
}

/// Fonts added by the user or built into the app (the browser has no font files of its own).
fn added() -> &'static Mutex<Vec<(String, Arc<Loaded>)>> {
    static ADDED: OnceLock<Mutex<Vec<(String, Arc<Loaded>)>>> = OnceLock::new();
    ADDED.get_or_init(Default::default)
}

/// Adds a TrueType or OpenType font (every face of a collection); returns the names it got.
pub fn add_font(data: &[u8]) -> Vec<String> {
    let mut names = Vec::new();
    for i in 0..ttf_parser::fonts_in_collection(data).unwrap_or(1).min(64) {
        let Some(name) = ttf_parser::Face::parse(data, i).ok().and_then(|f| gdi_family(&f)) else { continue };
        let Some(f) = Loaded::new(data.to_vec(), i) else { continue };
        let mut list = added().lock().unwrap();
        list.retain(|(n, _)| *n != name);
        list.push((name.clone(), Arc::new(f)));
        names.push(name);
    }
    names
}

/// Шрифт по имени семейства (с начертанием, как в SAI: «Noto Sans Mono Black»).
fn font(name: &str) -> Option<Arc<Loaded>> {
    if let Some((_, f)) = added().lock().unwrap().iter().find(|(n, _)| n == name) {
        return Some(f.clone());
    }
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<Loaded>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(f) = cache.lock().unwrap().get(name) {
        return f.clone();
    }
    let found = find_font_file(name).and_then(|(path, index)| {
        let data = paint_core::fs::read(path).ok()?;
        Loaded::new(data, index).map(Arc::new)
    });
    cache.lock().unwrap().insert(name.to_string(), found.clone());
    found
}

/// Шрифты системы, как их видит SAI: старое имя семейства (nameID 1 таблицы имён, как у GDI и
/// Wine), не длиннее 31 знака UTF-16, только контурные TrueType/OpenType; имя → файл и номер
/// в коллекции. Сверено с перечислением Wine (`EnumFontFamiliesExW`, как в SAI): совпало 1628
/// имён из 1640, остальное — встроенные шрифты Wine.
fn font_index() -> &'static Vec<(String, std::path::PathBuf, u32)> {
    static INDEX: OnceLock<Vec<(String, std::path::PathBuf, u32)>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (path, index) in font_files() {
            if !seen.insert((path.clone(), index)) {
                continue;
            }
            let Ok(data) = paint_core::fs::read(&path) else { continue };
            let Ok(face) = ttf_parser::Face::parse(&data, index) else { continue };
            // только контурные: у цветных и растровых нет glyf/CFF
            let t = face.tables();
            if t.glyf.is_none() && t.cff.is_none() && t.cff2.is_none() {
                continue;
            }
            if let Some(name) = gdi_family(&face) {
                if !name.starts_with('@') {
                    out.push((name, path, index));
                }
            }
        }
        out
    })
}

/// Имя семейства для GDI: nameID 1 платформы Windows, лучше английское; обрезка до 31 знака.
fn gdi_family(face: &ttf_parser::Face) -> Option<String> {
    let mut best: Option<(u8, String)> = None;
    for rec in face.names() {
        if rec.name_id != 1 {
            continue;
        }
        let rank = match (rec.platform_id, rec.language_id) {
            (ttf_parser::PlatformId::Windows, 0x0409) => 0,
            (ttf_parser::PlatformId::Windows, _) => 1,
            _ => 2,
        };
        if let Some(n) = rec.to_string() {
            if best.as_ref().is_none_or(|(r, _)| rank < *r) {
                best = Some((rank, n));
            }
        }
    }
    let name = best?.1;
    let units: Vec<u16> = name.encode_utf16().take(31).collect();
    Some(String::from_utf16_lossy(&units))
}

/// Файлы шрифтов системы и номера в коллекциях.
#[cfg(not(windows))]
fn font_files() -> Vec<(std::path::PathBuf, u32)> {
    let Ok(o) = std::process::Command::new("fc-list").args(["-f", "%{file}|%{index}\n"]).output() else { return Vec::new() };
    String::from_utf8_lossy(&o.stdout)
        .lines()
        .filter_map(|l| {
            let (f, i) = l.rsplit_once('|')?;
            Some((std::path::PathBuf::from(f), i.trim().parse().unwrap_or(0)))
        })
        .collect()
}

#[cfg(windows)]
fn font_files() -> Vec<(std::path::PathBuf, u32)> {
    let mut dirs = vec![std::path::PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into())).join("Fonts")];
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(std::path::PathBuf::from(l).join(r"Microsoft\Windows\Fonts"));
    }
    let mut out = Vec::new();
    for d in dirs {
        let Ok(rd) = paint_core::fs::read_dir(d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if !matches!(ext.as_str(), "ttf" | "otf" | "ttc" | "otc") {
                continue;
            }
            let n = paint_core::fs::read(&p).ok().and_then(|d| ttf_parser::fonts_in_collection(&d)).unwrap_or(1);
            out.extend((0..n).map(|i| (p.clone(), i)));
        }
    }
    out
}

/// Файл шрифта по имени, как его пишет SAI; иначе — подбор системы (только Linux).
fn find_font_file(name: &str) -> Option<(std::path::PathBuf, u32)> {
    let want = name.to_lowercase();
    if let Some((_, p, i)) = font_index().iter().find(|(n, _, _)| n.to_lowercase() == want) {
        return Some((p.clone(), *i));
    }
    fc_match(name)
}

#[cfg(not(windows))]
fn fc_match(name: &str) -> Option<(std::path::PathBuf, u32)> {
    let out = std::process::Command::new("fc-match").args(["-f", "%{file}\n%{index}", name]).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    let mut lines = text.lines();
    let file = lines.next()?.trim();
    let index = lines.next().and_then(|v| v.trim().parse().ok()).unwrap_or(0);
    (!file.is_empty()).then(|| (file.into(), index))
}

#[cfg(windows)]
fn fc_match(_name: &str) -> Option<(std::path::PathBuf, u32)> {
    None
}

/// Запасной шрифт для символов, которых нет в выбранном (как делает система у SAI).
fn fallback() -> Option<Arc<Loaded>> {
    let system = if cfg!(windows) { font("Segoe UI").or_else(|| font("Arial")) } else { font("sans-serif") };
    system.or_else(|| added().lock().unwrap().first().map(|(_, f)| f.clone()))
}

/// Курсор перед каждым знаком надписи и после последнего (`text().chars().count() + 1`
/// положений): верх и низ отрезка курсора в точках холста. Раскладка — та же, что у `render`.
pub fn caret_positions(layer: &TextLayer) -> Vec<[[f64; 2]; 2]> {
    let fb = fallback();
    let [a, b, c, d] = layer.matrix;
    let vertical = layer.flags[0] & FLAG_VERTICAL != 0;
    let map = |u: f32, v: f32| {
        let (u, v) = if vertical { (-(v as f64), u as f64) } else { (u as f64, v as f64) };
        [layer.x + a * u + c * v, layer.y + b * u + d * v]
    };
    let (chars, end) = layout(layer, &fb);
    chars.iter().map(|c| (c.x, c.top, c.line)).chain([end]).map(|(x, y, line)| [map(x, y), map(x, y + line)]).collect()
}

/// One letter in its place, before the layer's matrix and bend.
struct Placed {
    font: Arc<Loaded>,
    ch: char,
    run: usize,
    x: f32,
    /// Top of its line and the line's own height.
    top: f32,
    line: f32,
    ascent: f32,
    /// The pen after it.
    next: f32,
}

/// Every letter of the text (line breaks too), and the place after the last: x, top, line height.
fn layout(layer: &TextLayer, fb: &Option<Arc<Loaded>>) -> (Vec<Placed>, (f32, f32, f32)) {
    let para = layer.para;
    let mut out: Vec<Placed> = Vec::new();
    // each line: its first letter and its width without the space after the last letter
    let mut lines = vec![(0usize, 0.0f32)];
    let (mut pen, mut top, mut line) = (0.0f32, 0.0f32, 0.0f32);
    for (n, run) in layer.runs.iter().enumerate() {
        let Some(main) = font(&run.font).or_else(|| fb.clone()) else { continue };
        let scale = PxScale::from(run.size);
        line = main.as_scaled(scale).height() + main.as_scaled(scale).line_gap();
        let ascent = main.as_scaled(scale).ascent();
        let strength = if run.style & STYLE_BOLD != 0 { run.size / 12.0 } else { 0.0 };
        let face = para.kerning.then(|| ttf_parser::Face::parse(main.as_slice(), main.index).ok()).flatten();
        let gap = run.size * para.tracking / 100.0;
        for ch in run.text.chars() {
            if ch == '\n' {
                out.push(Placed { font: main.clone(), ch, run: n, x: pen, top, line, ascent, next: pen });
                pen = 0.0;
                top += line * para.leading / 100.0;
                lines.push((out.len(), 0.0));
                continue;
            }
            let f = if main.glyph_id(ch).0 == 0 { fb.as_ref().unwrap_or(&main) } else { &main };
            let sf = f.as_scaled(scale);
            if let Some(face) = face.as_ref().filter(|_| Arc::ptr_eq(f, &main) && out.len() > lines[lines.len() - 1].0) {
                if let Some(p) = out.last().filter(|p| Arc::ptr_eq(&p.font, f)) {
                    pen += f.kerning(face, p.ch, ch) * run.size / f.height_unscaled();
                }
            }
            let next = pen + sf.h_advance(f.glyph_id(ch)) + strength;
            lines.last_mut().unwrap().1 = next;
            out.push(Placed { font: f.clone(), ch, run: n, x: pen, top, line, ascent, next });
            pen = next + gap;
        }
    }
    if line == 0.0 {
        line = layer.runs.first().map_or(20.0, |r| r.size * 1.2);
    }
    let side = match para.align {
        Align::Left => 0.0,
        Align::Center => -0.5,
        Align::Right => -1.0,
    };
    if side != 0.0 {
        for (k, &(from, width)) in lines.iter().enumerate() {
            let to = lines.get(k + 1).map_or(out.len(), |l| l.0);
            for p in &mut out[from..to] {
                p.x += side * width;
                p.next += side * width;
            }
        }
        pen += side * lines[lines.len() - 1].1;
    }
    (out, (pen, top, line))
}

/// Нарисовать текстовый слой в `pixels` (предумноженные, `pixel::ONE` = 1).
pub fn render(layer: &TextLayer, pixels: &mut ColorMap) {
    let fb = fallback();
    let [a, b, c, d] = layer.matrix;
    // вертикальный текст: строка повёрнута на 90° по часовой, верх букв смотрит вправо
    let vertical = layer.flags[0] & FLAG_VERTICAL != 0;
    let (chars, _) = layout(layer, &fb);
    // bent text: the widest line and the first baseline set the circle
    let bend = (layer.arc != 0.0).then(|| {
        let letters = || chars.iter().filter(|c| c.ch != '\n');
        let left = letters().map(|c| c.x).fold(f32::INFINITY, f32::min);
        let right = letters().map(|c| c.next).fold(f32::NEG_INFINITY, f32::max);
        let (left, w) = if right > left { (left, right - left) } else { (0.0, 0.0) };
        let radius = w.max(1.0) as f64 / (layer.arc.clamp(-359.0, 359.0) as f64).to_radians();
        (left as f64 + w as f64 / 2.0, chars.first().map_or(0.0, |c| c.ascent) as f64, radius)
    });
    // one glyph's coverage after bending, the strongest sample per pixel (no holes)
    let mut warped: std::collections::HashMap<(i32, i32), f32> = std::collections::HashMap::new();
    for p in chars.iter().filter(|p| p.ch != '\n') {
        let run = &layer.runs[p.run];
        // стиль: 4 — жирный, 8 — курсив (по образцу пользователя). Как у SAI под Wine: курсив —
        // наклон 0,209, жирный — буквы не толще, но шаг шире на размер/12 (подобрано по ширине
        // надписей образца: 98–356 px против 98–355)
        let italic = run.style & STYLE_ITALIC != 0;
        let rgb = run.color.map(|v| v as u32);
        let baseline = p.top + p.ascent;
        let g = p.font.glyph_id(p.ch).with_scale_and_position(PxScale::from(run.size), ab_glyph::point(p.x, baseline));
        let Some(outline) = p.font.outline_glyph(g) else { continue };
        let bb = outline.px_bounds();
        let (w, h) = (bb.width() as i32, bb.height() as i32);
        let mut buf = vec![0f32; (w * h).max(0) as usize];
        outline.draw(|gx, gy, cov| {
            if (gx as i32) < w && (gy as i32) < h {
                buf[(gy as i32 * w + gx as i32) as usize] = cov.min(1.0);
            }
        });
        let one = paint_core::pixel::ONE;
        let put = |ix: i32, iy: i32, cov: f32, pixels: &mut ColorMap| {
            let k = (cov * one as f32).round() as u32;
            let old = pixels.get(ix, iy);
            let add = [rgb[0] * k / 255, rgb[1] * k / 255, rgb[2] * k / 255, k];
            let px = std::array::from_fn(|i| (add[i] + old[i] as u32 * (one - k) / one).min(one) as u16);
            pixels.set(ix, iy, px);
        };
        if let Some((cx, base, radius)) = bend {
            // 3×3 samples per source pixel, so the outer side of the bend has no gaps
            warped.clear();
            for gy in 0..h {
                for gx in 0..w {
                    let cov = buf[(gy * w + gx) as usize];
                    if cov <= 0.0 {
                        continue;
                    }
                    for s in 0..9 {
                        let mut u = bb.min.x as f64 + gx as f64 + (s % 3) as f64 / 3.0 + 1.0 / 6.0;
                        let v = bb.min.y as f64 + gy as f64 + (s / 3) as f64 / 3.0 + 1.0 / 6.0;
                        if italic {
                            u += (baseline as f64 - v) * 0.209;
                        }
                        let th = (u - cx) / radius;
                        let r = radius + (base - v);
                        let (u, v) = (cx + r * th.sin(), base + radius - r * th.cos());
                        let (u, v) = if vertical { (-v, u) } else { (u, v) };
                        let (px, py) = (layer.x + a * u + c * v, layer.y + b * u + d * v);
                        let e = warped.entry((px.floor() as i32, py.floor() as i32)).or_insert(0.0);
                        *e = e.max(cov);
                    }
                }
            }
            for (&(ix, iy), &cov) in &warped {
                put(ix, iy, cov, pixels);
            }
            continue;
        }
        for gy in 0..h {
            for gx in 0..w {
                let cov = buf[(gy * w + gx) as usize];
                if cov <= 0.0 {
                    continue;
                }
                let mut u = bb.min.x as f64 + gx as f64 + 0.5;
                let v = bb.min.y as f64 + gy as f64 + 0.5;
                if italic {
                    u += (baseline as f64 - v) * 0.209;
                }
                let (u, v) = if vertical { (-v, u) } else { (u, v) };
                let (px, py) = (layer.x + a * u + c * v, layer.y + b * u + d * v);
                put(px.floor() as i32, py.floor() as i32, cov, pixels);
            }
        }
    }
}

/// Шрифты системы — именами, как их показывает SAI, по алфавиту. Надпись со шрифтом, которого
/// нет в списке SAI, SAI открыть не может («Внутренняя ошибка»), поэтому список — тот же.
pub fn system_fonts() -> Vec<String> {
    static LIST: OnceLock<Vec<String>> = OnceLock::new();
    let system = LIST.get_or_init(|| {
        let mut out: Vec<String> = font_index().iter().map(|(n, _, _)| n.clone()).collect();
        out.sort_by_key(|n| n.to_lowercase());
        out.dedup();
        out
    });
    // added fonts first: the user has just chosen them
    let mut out: Vec<String> = added().lock().unwrap().iter().map(|(n, _)| n.clone()).collect();
    out.reverse();
    let own = out.len();
    out.extend(system.iter().filter(|n| !out[..own].contains(n)).cloned().collect::<Vec<_>>());
    out
}

#[cfg(test)]
mod para_tests {
    use super::*;

    fn layer(text: &str, para: Para) -> TextLayer {
        let run = TextRun { font: "Arial".into(), size: 40.0, color: [0, 0, 0], style: 0, text: text.into() };
        TextLayer { para, ..TextLayer::new(300.0, 50.0, run) }
    }

    #[test]
    fn settings_survive_the_file_and_plain_text_stays_as_in_sai() {
        let para = Para { tracking: 12.5, leading: 140.0, align: Align::Right, kerning: true };
        let l = layer("AV\nx", para);
        assert_eq!(parse(&to_bytes(&l)), Some(l));
        let plain = to_bytes(&layer("AV", Para::default()));
        assert!(!plain.windows(4).any(|w| w == b"tpar"));
    }

    #[test]
    fn kerning_brings_pairs_closer() {
        // Windows' own fonts; elsewhere the test has nothing to look at
        for name in ["Arial", "Segoe UI", "Calibri"] {
            let Some(_) = font(name) else { continue };
            let width = |text: &str, kerning: bool| {
                let mut l = layer(text, Para { kerning, ..Para::default() });
                l.runs[0].font = name.into();
                caret_positions(&l).last().unwrap()[0][0]
            };
            assert!(width("AV", true) < width("AV", false) - 0.5, "{name}");
            assert!((width("HH", true) - width("HH", false)).abs() < 0.01, "{name}");
        }
    }

    #[test]
    fn spacing_and_alignment_move_the_letters() {
        if fallback().is_none() {
            return;
        }
        let x = |l: &TextLayer| caret_positions(l).iter().map(|c| c[0]).collect::<Vec<_>>();
        let plain = x(&layer("abc\nabcdef", Para::default()));
        let wide = x(&layer("abc\nabcdef", Para { tracking: 50.0, ..Para::default() }));
        assert!((wide[1][0] - plain[1][0] - 20.0).abs() < 0.01);
        let tall = x(&layer("abc\nabcdef", Para { leading: 200.0, ..Para::default() }));
        assert!((tall[5][1] - 50.0 - 2.0 * (plain[5][1] - 50.0)).abs() < 0.01);
        let right = x(&layer("abc\nabcdef", Para { align: Align::Right, ..Para::default() }));
        assert!((right[3][0] - 300.0).abs() < 0.01 && (right[10][0] - 300.0).abs() < 0.01);
        let mid = x(&layer("abc\nabcdef", Para { align: Align::Center, ..Para::default() }));
        assert!((mid[0][0] + mid[3][0] - 600.0).abs() < 0.01);
        // an empty last line: the caret stands at the text's point
        assert!((x(&layer("ab\n", Para { align: Align::Center, ..Para::default() }))[3][0] - 300.0).abs() < 0.01);
    }
}
