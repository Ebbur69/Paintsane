//! Filter → Paint from a reference: the painter (crate `paint-painter`) paints a reference
//! picture onto a new layer with the program's brush engine, stroke by stroke, so it can be
//! watched (and recorded with Process recording). Ground, block-in, smaller and smaller brushes,
//! accents; see the crate for how it plans.

use super::*;
use paint_painter::{ColorMode, Ground, Harmony, Options, Painter, Palette, Pass, Step, Style};

/// The picture to paint.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Source {
    /// The picture on the canvas as it is (a photo opened as a layer, say).
    Canvas,
    /// The tracing image (Window → tracing image, as in ArtRage).
    Trace,
    /// A reference image window, by id.
    Ref(u64),
    /// One's own sketch on the canvas: its lines kept, its shapes filled with the colours
    /// scribbled into them, then painted.
    Sketch,
}

/// The window's choices, kept while the program runs.
pub(crate) struct Dialog {
    pub open: bool,
    source: Source,
    /// Reference images seen: one opened since becomes the picture to paint.
    known_refs: usize,
    /// A tracing image was there already.
    trace_seen: bool,
    /// A second picture (a reference image's id) whose colours and stroke character are
    /// borrowed.
    style_pic: Option<u64>,
    /// How much of the style picture's colours (0: none, 1: all).
    style_strength: f32,
    /// The next reference opened is the style picture, not the one to paint.
    picking_style: bool,
    /// Oil and impressionism: the paint layers in relief (the Impasto layer effect).
    impasto: bool,
    opts: Options,
    /// Milliseconds of painting a frame: how fast it is watched.
    speed: u32,
    /// The brush of each step, from the brush grid (its index), or the style's own (`None`).
    brushes: [Option<usize>; STEPS],
    /// Each step on a layer of its own, in a folder (else all on one layer).
    layered: bool,
    /// The next tap on the canvas sets the centre of interest.
    pub picking_focus: bool,
    /// The centre of interest chosen (canvas pixels); `None`: found in the picture.
    focus_pick: Option<(f32, f32)>,
    /// A small painting with the settings, to see the style before starting.
    preview: Option<Preview>,
    /// Oil and impressionism: each step with a real brush of its own (wet into wet).
    real: bool,
    /// A painting left unfinished when the program closed (`None` once read and dealt with).
    resume: Option<Resume>,
    resume_read: bool,
}

/// The preview: the painter at a small size, painting in the background while the window is
/// open (a few milliseconds a frame), shown as it goes.
pub(crate) struct Preview {
    painter: Painter,
    style: Style,
    impasto: bool,
    pass: Option<Pass>,
    stroke: usize,
    doc: paint_core::Document,
    done: bool,
    texture: Option<egui::TextureHandle>,
    shown: Option<Instant>,
    /// The settings it was painted with: changed since, it is out of date.
    key: String,
    brushes: [Option<paint_brush::Brush>; STEPS],
}

/// The preview's width in pixels.
const PREVIEW_W: usize = 160;

/// The stroke for planned stroke `s` of `pass`: with the step's own brush (at the step's size
/// and density) if it has one, else the style's.
fn stroke_of(pass: &Pass, s: &paint_painter::PlannedStroke, style: Style, impasto: bool, brushes: &[Option<paint_brush::Brush>; STEPS]) -> paint_core::Stroke {
    match step_slot(pass.step).filter(|_| pass.step != Step::Pixels).and_then(|k| brushes[k].as_ref()) {
        Some(b) => {
            let mut b = b.clone();
            b.params.size = pass.size;
            b.params.density = pass.density;
            // no relief when it is not wanted (a real brush lays its own)
            if !impasto {
                b.params.thickness = 0.0;
            }
            b.stroke(None)
        }
        None => pass.stroke_for(style, s, impasto),
    }
}

/// The layers of a painting: the steps that belong together share one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sheet {
    Ground,
    Sketch,
    Values,
    Under,
    Paint,
    Accents,
    Pixels,
    Flat,
    Lines,
    Tones,
    Shade,
    Glow,
}

fn sheet_of(s: Step) -> Sheet {
    match s {
        Step::Ground => Sheet::Ground,
        Step::BlockIn => Sheet::Under,
        // blending works in the paint it blends: on the painting's own layer
        Step::Refine | Step::Soften => Sheet::Paint,
        Step::Accents => Sheet::Accents,
        Step::Pixels => Sheet::Pixels,
        Step::Flat => Sheet::Flat,
        Step::Lines => Sheet::Lines,
        Step::Tones => Sheet::Tones,
        Step::Shade => Sheet::Shade,
        Step::Glow => Sheet::Glow,
        Step::Sketch => Sheet::Sketch,
        Step::Values => Sheet::Values,
    }
}

/// What the painter is doing in this step, and why: as a painter would say it.
fn explain(s: Step) -> &'static str {
    match s {
        Step::Ground => tr("Грунт: тон под всей картиной, чтобы белая бумага не светилась между мазками."),
        Step::BlockIn => tr("Крупные формы: сначала большие пятна света и тени, тёмное раньше светлого. Детали подождут."),
        Step::Refine => tr("Уточнение: кисть всё меньше и только там, где картина ещё отличается от образца, больше всего у центра внимания."),
        Step::Accents => tr("Акценты: несколько чётких мазков по главным краям, чтобы глаз знал, куда смотреть."),
        Step::Soften => tr("Смешивание: края вдали от центра внимания теряются, у центра остаются резкими."),
        Step::Flat => tr("Заливка: ровные пятна немногих цветов, от больших к маленьким, как в аниме."),
        Step::Lines => tr("Контуры: линии по рисунку образца и по настоящим краям, тонкие на концах, как тушью."),
        Step::Pixels => tr("Пиксели: картина по сетке, немногими цветами, с тёмными краями, чтобы читалась."),
        Step::Shade => tr("Тени и блики: свои фигуры с резким краем поверх ровного цвета, как в аниме."),
        Step::Glow => tr("Мягкий свет: немного аэрографа там, где образец меняется плавно — щёки, волосы, небо. Края остаются чёткими."),
        Step::Tones => tr("Растр: серые тона точками разного размера, как скринтон в манге."),
        Step::Sketch => tr("Набросок: сначала крупные формы и контуры фигур, тонкими светлыми линиями. Краска потом ложится по нему, и местами он просвечивает."),
        Step::Values => tr("Тональный этюд: картина четырьмя тонами одной коричневой краски, чтобы свет и тень встали на место до цвета. В тенях он потом просвечивает."),
    }
}

fn sheet_name(s: Sheet) -> &'static str {
    match s {
        Sheet::Ground => tr("Грунт"),
        Sheet::Sketch => tr("Набросок"),
        Sheet::Values => tr("Тональный этюд"),
        Sheet::Under => tr("Подмалёвок"),
        Sheet::Paint => tr("Живопись"),
        Sheet::Accents => tr("Акценты"),
        Sheet::Pixels => tr("Пиксели"),
        Sheet::Flat => tr("Заливка цветом"),
        Sheet::Lines => tr("Контуры"),
        Sheet::Tones => tr("Растр"),
        Sheet::Shade => tr("Тени и блики"),
        Sheet::Glow => tr("Мягкий свет"),
    }
}

/// The path of the layer with this uid.
fn find_uid(layers: &[paint_core::Layer], uid: u64, path: &mut Vec<usize>) -> bool {
    for (i, l) in layers.iter().enumerate() {
        path.push(i);
        if l.uid == uid {
            return true;
        }
        if let Some(c) = &l.children {
            if find_uid(c, uid, path) {
                return true;
            }
        }
        path.pop();
    }
    false
}

/// The steps whose brush can be chosen (for `Step::Pixels` the brush's pattern is the dithering).
const STEPS: usize = 13;

const SLOT_STEPS: [Step; STEPS] =
    [Step::Ground, Step::Sketch, Step::Values, Step::BlockIn, Step::Refine, Step::Soften, Step::Flat, Step::Tones, Step::Lines, Step::Accents, Step::Pixels, Step::Shade, Step::Glow];

fn step_slot(s: Step) -> Option<usize> {
    SLOT_STEPS.iter().position(|k| *k == s)
}

/// The steps a painting with these settings goes through, as the painter plans them (the ground
/// also when the picture may turn out not to need one).
fn steps_with(o: &Options) -> Vec<Step> {
    let mut v = match o.style {
        Style::Pixel => return vec![Step::Pixels],
        Style::LineArt => return vec![Step::Lines],
        Style::Pencil => vec![Step::BlockIn, Step::Refine],
        Style::Manga => vec![Step::Flat, Step::Tones],
        Style::Anime => vec![Step::Flat, Step::Shade, Step::Glow],
        Style::Oekaki | Style::Retro => vec![Step::Flat, Step::Refine],
        _ => {
            let mut v = Vec::new();
            if o.ground != Ground::None {
                v.push(Step::Ground);
            }
            if o.style != Style::Charcoal {
                if o.sketch && o.style != Style::Pointillism {
                    v.push(Step::Sketch);
                }
                if o.values && o.style == Style::Oil {
                    v.push(Step::Values);
                }
            }
            v.extend([Step::BlockIn, Step::Refine]);
            if o.style != Style::Charcoal && (o.soften || o.style == Style::Oil) {
                v.push(Step::Soften);
            }
            v
        }
    };
    match o.style {
        Style::Watercolor => v.push(Step::Lines),
        Style::Pencil | Style::Manga | Style::Anime | Style::Oekaki | Style::Retro if o.edges => v.push(Step::Lines),
        Style::Oil | Style::Impressionism | Style::Charcoal if o.edges => v.push(Step::Accents),
        _ => {}
    }
    if o.style == Style::Anime {
        // eyes, strands and folds: always, and last of all
        v.push(Step::Accents);
    }
    v
}

/// Brushes that put down or move paint (not erasers, selections or fills).
fn paints(k: paint_brush::ToolKind) -> bool {
    use paint_brush::ToolKind::*;
    matches!(k, Pencil | AirBrush | Brush | Water | Marker | Binary | Blur | Smudge | Scatter | EffectPen | PixelPen)
}

/// The real brush (`paint_brush::real_brushes`) that suits a step of the style; `None`: the
/// style's own brush does it better.
fn real_name(style: Style, step: Step, real: bool) -> Option<&'static str> {
    // oil and impressionism only when asked for; the pencils are always the better ones
    if !real && style != Style::Pencil {
        return None;
    }
    Some(match (style, step) {
        (Style::Oil | Style::Impressionism, Step::BlockIn) => "Масло: плоская",
        (Style::Oil | Style::Impressionism, Step::Refine) => "Масло: филберт",
        (Style::Oil | Style::Impressionism, Step::Accents) => "Масло: круглая",
        (Style::Oil | Style::Impressionism, Step::Soften) => "Растушёвщик",
        (Style::Pencil, Step::BlockIn) => "Карандаш: 4B",
        (Style::Pencil, Step::Refine) => "Карандаш: 2B",
        (Style::Pencil, Step::Lines) => "Карандаш: HB",
        _ => return None,
    })
}

/// Brushes a step can be painted with: the clone and healing brushes copy the picture instead.
fn usable(b: &paint_brush::Brush) -> bool {
    paints(b.kind) && !b.clone
}

/// The dithering for pixel art: the pattern of the brush chosen for its pixels (none: flat
/// colours), else ordered dithering.
fn dither_of(brush: Option<&paint_brush::Brush>) -> paint_painter::Dither {
    use paint_painter::Dither;
    let Some(b) = brush else { return Dither::Bayer };
    let paint_brush::TexChoice::File(name) = &b.grain.tex else { return Dither::None };
    let Some(t) = paint_core::paper::texture_of("brushtex", name) else { return Dither::None };
    // the files are black on white: the dark is where the brush paints
    Dither::Pattern { w: t.width, on: t.gray.iter().map(|&g| g < 128).collect() }
}

/// What the style paints a step with when no brush is chosen for it.
fn style_brush(style: Style, step: Step, real: bool) -> &'static str {
    use paint_brush::ToolKind::*;
    if let Some(n) = real_name(style, step, real) {
        return n;
    }
    let kind = match (style, step) {
        (_, Step::Pixels) => return "Дизеринг",
        (_, Step::Ground | Step::Values | Step::Glow) => AirBrush,
        (_, Step::Soften) => Smudge,
        (Style::Oekaki, _) => Binary,
        (Style::Retro, Step::Refine | Step::Lines) => return "Перо оэкаки",
        (Style::Watercolor, Step::BlockIn | Step::Refine) => Water,
        (Style::Oil | Style::Impressionism, Step::BlockIn | Step::Refine | Step::Accents) => Brush,
        _ => Pencil,
    };
    kind.label()
}

/// The brush of each step of the chosen style.
fn step_brush_rows(ui: &mut egui::Ui, d: &mut Dialog, names: &[(usize, String)], retro: &[usize]) {
    egui::Grid::new("autopaint_brushes").num_columns(2).spacing([8.0, 4.0]).show(ui, |ui| {
        for step in steps_with(&d.opts) {
            let Some(slot) = step_slot(step) else { continue };
            ui.label(step_name(step));
            let own = trf("{0} (стиль)", &[&tr(style_brush(d.opts.style, step, d.real))]);
            let now = d.brushes[slot].and_then(|i| names.iter().find(|(k, _)| *k == i)).map_or_else(|| own.clone(), |(_, n)| n.clone());
            egui::ComboBox::from_id_salt(("autopaint_brush", slot)).selected_text(now).width(130.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut d.brushes[slot], None, &own);
                // pixel art: only the retro brushes, whose patterns it dithers with
                for (i, n) in names.iter().filter(|(i, _)| step != Step::Pixels || retro.contains(i)) {
                    ui.selectable_value(&mut d.brushes[slot], Some(*i), n);
                }
            });
            ui.end_row();
        }
    });
}

/// The painter's options as the window starts them.
fn default_opts() -> Options {
    Options { detail: 0.55, ..Options::default() }
}

impl Default for Dialog {
    fn default() -> Self {
        Self { open: false, source: Source::Canvas, known_refs: 0, trace_seen: false, style_pic: None, style_strength: 0.85, picking_style: false, impasto: true, opts: default_opts(), speed: 14, brushes: [None; STEPS], layered: true, picking_focus: false, focus_pick: None, preview: None, real: false, resume: None, resume_read: false }
    }
}

/// A painting under way.
pub(crate) struct Run {
    painter: Painter,
    style: Style,
    pass: Option<Pass>,
    stroke: usize,
    /// The layers it paints on (by uid, so that they are found wherever they move).
    sheets: Vec<(Sheet, u64)>,
    /// The layer one paints on oneself, meanwhile (by uid): the painter leaves alone what is
    /// painted there.
    mine: Option<u64>,
    paused: bool,
    /// When the last frame's painting ended: the time since is what drawing the screen took.
    last: Option<Instant>,
    /// The chosen brush of each step (copies, taken at the start).
    brushes: [Option<paint_brush::Brush>; STEPS],
    strokes_done: usize,
    /// Thick paint in relief (the Impasto choice).
    impasto: bool,
    /// Taken up again after a restart: passes to plan and pass over (they were painted), then
    /// strokes of the next one.
    skip: usize,
    skip_strokes: usize,
    /// The resume file last written.
    saved: Option<Instant>,
    /// How it was set, for the resume file.
    opts: Options,
    layered: bool,
    real: bool,
}

/// A painting from a reference that was under way when the program closed: offered to go on
/// with when its layers are there again (the recovery copy restored).
pub(crate) struct Resume {
    opts: Options,
    layered: bool,
    impasto: bool,
    real: bool,
    size: (u32, u32),
    passes: usize,
    stroke: usize,
    strokes_done: usize,
}

const STYLES: [Style; 12] = [Style::Oil, Style::Watercolor, Style::Pencil, Style::Pixel, Style::Anime, Style::Impressionism, Style::Pointillism, Style::Oekaki, Style::Manga, Style::LineArt, Style::Charcoal, Style::Retro];
const COLORS: [ColorMode; 3] = [ColorMode::Full, ColorMode::Gray, ColorMode::Sepia];
const GROUNDS: [Ground; 5] = [Ground::Auto, Ground::None, Ground::White, Ground::Toned, Ground::Dark];
const HARMONIES: [Harmony; 4] = [Harmony::Original, Harmony::Warm, Harmony::Cool, Harmony::Vivid];
const PALETTES: [Palette; 9] = [Palette::Free, Palette::Zorn, Palette::Primaries, Palette::Earth, Palette::Impressionist, Palette::CGA, Palette::C64, Palette::GameBoy, Palette::EGA];

fn resume_dir() -> Option<std::path::PathBuf> {
    settings::dir().map(|d| d.join("autopaint"))
}

/// The painter's settings as text (for the resume file).
fn opts_to_kv(o: &Options, kv: &mut paint_brush::Kv) {
    let idx = |i: Option<usize>| i.unwrap_or(0);
    kv.set("style", idx(STYLES.iter().position(|s| *s == o.style)));
    kv.set("colors", idx(COLORS.iter().position(|s| *s == o.colors)));
    kv.set("ground", idx(GROUNDS.iter().position(|s| *s == o.ground)));
    kv.set("harmony", idx(HARMONIES.iter().position(|s| *s == o.harmony)));
    kv.set("paints", idx(PALETTES.iter().position(|s| *s == o.palette_paints)));
    kv.set("seed", o.seed);
    for (k, v) in [("detail", o.detail), ("brush_scale", o.brush_scale), ("stroke_length", o.stroke_length), ("color_jitter", o.color_jitter), ("saturation", o.saturation), ("contrast", o.contrast), ("line_width", o.line_width), ("focus", o.focus), ("simplify", o.simplify), ("blend", o.blend), ("freedom", o.freedom)] {
        kv.set(k, v);
    }
    kv.set("palette", o.palette);
    for (k, v) in [("edges", o.edges), ("soften", o.soften), ("search", o.search), ("by_region", o.by_region), ("sketch", o.sketch), ("values", o.values), ("planes", o.planes)] {
        kv.set(k, v);
    }
    if let Some((x, y)) = o.focus_point {
        kv.set("focus_x", x);
        kv.set("focus_y", y);
    }
}

fn opts_from_kv(kv: &paint_brush::Kv) -> Options {
    let mut o = Options::default();
    let i = |k: &str| kv.f32(k).map(|v| v as usize);
    o.style = i("style").and_then(|i| STYLES.get(i).copied()).unwrap_or(o.style);
    o.colors = i("colors").and_then(|i| COLORS.get(i).copied()).unwrap_or(o.colors);
    o.ground = i("ground").and_then(|i| GROUNDS.get(i).copied()).unwrap_or(o.ground);
    o.harmony = i("harmony").and_then(|i| HARMONIES.get(i).copied()).unwrap_or(o.harmony);
    o.palette_paints = i("paints").and_then(|i| PALETTES.get(i).copied()).unwrap_or(o.palette_paints);
    o.seed = kv.str("seed").and_then(|v| v.parse().ok()).unwrap_or(o.seed);
    for (k, v) in [("detail", &mut o.detail), ("brush_scale", &mut o.brush_scale), ("stroke_length", &mut o.stroke_length), ("color_jitter", &mut o.color_jitter), ("saturation", &mut o.saturation), ("contrast", &mut o.contrast), ("line_width", &mut o.line_width), ("focus", &mut o.focus), ("simplify", &mut o.simplify), ("blend", &mut o.blend), ("freedom", &mut o.freedom)] {
        if let Some(x) = kv.f32(k) {
            *v = x;
        }
    }
    o.palette = i("palette").unwrap_or(o.palette);
    for (k, v) in [("edges", &mut o.edges), ("soften", &mut o.soften), ("search", &mut o.search), ("by_region", &mut o.by_region), ("sketch", &mut o.sketch), ("values", &mut o.values), ("planes", &mut o.planes)] {
        if let Some(x) = kv.bool(k) {
            *v = x;
        }
    }
    o.focus_point = kv.f32("focus_x").zip(kv.f32("focus_y"));
    o
}

fn style_name(s: Style) -> &'static str {
    match s {
        Style::Oil => tr("Масло"),
        Style::Watercolor => tr("Акварелью"),
        Style::Pencil => tr("Карандаш"),
        Style::Anime => tr("Аниме"),
        Style::Oekaki => tr("Оэкаки"),
        Style::Manga => tr("Манга"),
        Style::Pixel => tr("Пиксель-арт"),
        Style::Impressionism => tr("Импрессионизм"),
        Style::Pointillism => tr("Пуантилизм"),
        Style::LineArt => tr("Контурная графика"),
        Style::Charcoal => tr("Уголь"),
        Style::Retro => tr("Ретро"),
    }
}

fn palette_name(p: Palette) -> &'static str {
    match p {
        Palette::Free => tr("Любые цвета"),
        Palette::Zorn => tr("Палитра Цорна"),
        Palette::Primaries => tr("Основные цвета"),
        Palette::Earth => tr("Земли"),
        Palette::Impressionist => tr("Импрессионисты"),
        Palette::CGA => tr("CGA (4 цвета)"),
        Palette::C64 => tr("C64 (16 цветов)"),
        Palette::GameBoy => tr("Game Boy (4 тона)"),
        Palette::EGA => tr("EGA (16 цветов)"),
    }
}

fn harmony_name(h: Harmony) -> &'static str {
    match h {
        Harmony::Original => tr("Как в образце"),
        Harmony::Warm => tr("Тёплая"),
        Harmony::Cool => tr("Холодная"),
        Harmony::Vivid => tr("Яркая"),
    }
}

fn ground_name(g: Ground) -> &'static str {
    match g {
        Ground::Auto => tr("Авто"),
        Ground::None => tr("Без грунта"),
        Ground::White => tr("Белый"),
        Ground::Toned => tr("Тонированный"),
        Ground::Dark => tr("Тёмный"),
    }
}

fn colors_name(c: ColorMode) -> &'static str {
    match c {
        ColorMode::Full => tr("В цвете"),
        ColorMode::Gray => tr("Оттенки серого"),
        ColorMode::Sepia => tr("Сепия"),
    }
}

fn speed_name(ms: u32) -> &'static str {
    match ms {
        0..=5 => tr("Медленно"),
        6..=20 => tr("Обычно"),
        21..=60 => tr("Быстро"),
        _ => tr("Сразу"),
    }
}

/// The finer choices, under "More settings"; which ones show depends on the style.
fn more_settings(ui: &mut egui::Ui, d: &mut Dialog) {
    let o = &mut d.opts;
    let painterly = !matches!(o.style, Style::Pixel | Style::Anime | Style::Oekaki | Style::Manga | Style::LineArt | Style::Retro);
    egui::Grid::new("autopaint_more").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(if o.style == Style::Pixel { tr("Размер пикселя") } else { tr("Размер кисти") });
        ui.add(egui::Slider::new(&mut o.brush_scale, 0.3..=3.0).logarithmic(true).fixed_decimals(1).suffix("×"));
        ui.end_row();
        // (anime's areas are filled right to their edges: no stroke length to choose)
        if painterly || matches!(o.style, Style::Oekaki | Style::Manga | Style::Retro) {
            ui.label(tr("Длина мазков"));
            ui.add(egui::Slider::new(&mut o.stroke_length, 0.2..=3.0).fixed_decimals(1).suffix("×"));
            ui.end_row();
        }
        if painterly {
            ui.label(tr("Центр внимания"))
                .on_hover_text(tr("Как художник: детали и чёткие края там, куда смотрит глаз, остальное крупными мазками. 0 — везде одинаково (как фильтр)."));
            ui.add(egui::Slider::new(&mut o.focus, 0.0..=1.0).fixed_decimals(2));
            ui.end_row();
            ui.label(tr("Упрощение"))
                .on_hover_text(tr("Тона собраны в несколько ступеней, цвета — ближе к небольшой палитре, как при прищуре."));
            ui.add(egui::Slider::new(&mut o.simplify, 0.0..=1.0).fixed_decimals(2));
            ui.end_row();
        }
        if painterly && !matches!(o.style, Style::Pointillism | Style::Pencil) {
            ui.label("");
            ui.checkbox(&mut o.sketch, tr("Сначала набросок"))
                .on_hover_text(tr("Сначала тонкими линиями крупные формы и контуры фигур, потом краска. Кисть по ширине формы, готовые места не переписываются, а местами просвечивают прежние шаги."));
            ui.end_row();
            ui.label("");
            ui.checkbox(&mut o.planes, tr("Свет, полутон, тень"))
                .on_hover_text(tr("Каждый мазок заранее выбирает свет, полутон или тень своей области, а не точный цвет пикселя: чище плоскости, меньше шума."));
            ui.end_row();
        }
        if o.style == Style::Oil {
            ui.label("");
            ui.checkbox(&mut o.values, tr("Тональный этюд"))
                .on_hover_text(tr("Перед цветом картина четырьмя тонами коричневой краски, чтобы свет и тень встали на место."));
            ui.end_row();
        }
        if matches!(o.style, Style::Oil | Style::Impressionism) {
            ui.label("");
            ui.checkbox(&mut d.impasto, tr("Импасто"))
                .on_hover_text(tr("Густая краска рельефом: мазки отбрасывают тень и блестят, как масло. Эффект слоя, его можно изменить потом."));
            ui.end_row();
            if REAL_BRUSHES {
                ui.label("");
                ui.checkbox(&mut d.real, tr("Настоящие кисти"))
                    .on_hover_text(tr("Каждый шаг своей настоящей кистью: плоская для крупных форм, филберт для уточнения, круглая для акцентов. Краска смешивается по-мокрому."));
                ui.end_row();
            }
        }
        if painterly && o.style != Style::Pointillism {
            ui.label("");
            ui.checkbox(&mut o.search, tr("Обдумывать каждый мазок"))
                .on_hover_text(tr("Каждый мазок пробуется в нескольких вариантах (короче, повёрнутый, другим цветом), и остаётся тот, что ближе всего к образцу. Точнее и обычно быстрее."));
            ui.end_row();
        }
        if painterly {
            ui.label(tr("Разброс цвета"));
            ui.add(egui::Slider::new(&mut o.color_jitter, 0.0..=3.0).fixed_decimals(1).suffix("×"));
            ui.end_row();
            ui.label(tr("Грунт"));
            egui::ComboBox::from_id_salt("autopaint_ground").selected_text(ground_name(o.ground)).show_ui(ui, |ui| {
                for g in [Ground::Auto, Ground::None, Ground::White, Ground::Toned, Ground::Dark] {
                    ui.selectable_value(&mut o.ground, g, ground_name(g));
                }
            });
            ui.end_row();
        }
        ui.label(tr("Насыщенность"));
        ui.add(egui::Slider::new(&mut o.saturation, 0.0..=2.0).fixed_decimals(2));
        ui.end_row();
        ui.label(tr("Контраст"));
        ui.add(egui::Slider::new(&mut o.contrast, 0.5..=1.8).fixed_decimals(2));
        ui.end_row();
        ui.label(tr("Цвета"));
        egui::ComboBox::from_id_salt("autopaint_colors").selected_text(colors_name(o.colors)).show_ui(ui, |ui| {
            for c in [ColorMode::Full, ColorMode::Gray, ColorMode::Sepia] {
                ui.selectable_value(&mut o.colors, c, colors_name(c));
            }
        });
        ui.end_row();
        if !painterly {
            ui.label(tr("Число цветов"));
            let mut n = o.palette as u32;
            ui.add(egui::Slider::new(&mut n, 0..=32).custom_formatter(|v, _| if v < 1.0 { tr("Авто").to_string() } else { format!("{v:.0}") }));
            o.palette = n as usize;
            ui.end_row();
        }
        if matches!(o.style, Style::Anime | Style::Oekaki | Style::Manga | Style::LineArt | Style::Retro) {
            ui.label(tr("Толщина линий"));
            ui.add(egui::Slider::new(&mut o.line_width, 0.3..=3.0).fixed_decimals(1).suffix("×"));
            ui.end_row();
        }
        if o.style != Style::Pointillism {
            ui.label("");
            ui.checkbox(&mut o.edges, if painterly { tr("Акценты по краям") } else { tr("Контуры") });
            ui.end_row();
        }
        if painterly {
            ui.label(tr("Смешивание красок"))
                .on_hover_text(tr("Сколько смешивающие кисти забирают краски с холста: 0 — чистый цвет, больше — мягче переходы."));
            ui.add(egui::Slider::new(&mut o.blend, 0.0..=4.0).fixed_decimals(1).suffix("×"));
            ui.end_row();
            ui.label("");
            ui.checkbox(&mut o.soften, tr("Смешать края вдали от центра"));
            ui.end_row();
        }
        ui.label(tr("Скорость"));
        egui::ComboBox::from_id_salt("autopaint_speed").selected_text(speed_name(d.speed)).show_ui(ui, |ui| {
            for ms in [4, 14, 40, 250] {
                ui.selectable_value(&mut d.speed, ms, speed_name(ms));
            }
        });
        ui.end_row();
    });
    if ui.button(tr("Сбросить")).clicked() {
        let keep = (d.opts.style, d.opts.detail, d.opts.seed);
        d.opts = default_opts();
        (d.opts.style, d.opts.detail, d.opts.seed) = keep;
        d.speed = 14;
        d.brushes = [None; STEPS];
    }
}

fn step_name(s: Step) -> &'static str {
    match s {
        Step::Ground => tr("Грунт"),
        Step::BlockIn => tr("Крупные формы"),
        Step::Refine => tr("Уточнение"),
        Step::Accents => tr("Акценты"),
        Step::Pixels => tr("Пиксели"),
        Step::Flat => tr("Заливка цветом"),
        Step::Lines => tr("Контуры"),
        Step::Soften => tr("Смешивание"),
        Step::Tones => tr("Растр"),
        Step::Shade => tr("Тени и блики"),
        Step::Glow => tr("Мягкий свет"),
        Step::Sketch => tr("Набросок"),
        Step::Values => tr("Тональный этюд"),
    }
}

impl PaintApp {
    /// The window, and the painting's next strokes (a few milliseconds' worth a frame).
    pub(crate) fn autopaint_frame(&mut self, ctx: &egui::Context) {
        if !self.autopaint_ui.resume_read {
            self.autopaint_ui.resume_read = true;
            self.autopaint_load_resume();
        }
        self.resume_offer(ctx);
        self.autopaint_strokes(ctx);
        if !self.autopaint_ui.open {
            // closed: its preview is not needed (it is memory)
            self.autopaint_ui.preview = None;
            return;
        }
        if self.autopaint.is_none() {
            self.preview_step(ctx, Duration::from_millis(10));
        }
        let mut open = true;
        let mut start = false;
        let mut stop = false;
        let mut pick = false;
        let mut style_chosen = false;
        let mut preview = false;
        let mut fit_canvas: Option<(usize, usize)> = None;
        let preview_key = self.preview_key();
        egui::Window::new(tr("Нарисовать по образцу"))
            .id(egui::Id::new("autopaint_dialog"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(320.0)
            // near the top, and never taller than the screen: a long dialog scrolls instead of
            // being pushed up and down as its sections open and close
            .default_pos(ctx.screen_rect().left_top() + egui::vec2(ctx.screen_rect().width() * 0.5 - 170.0, 60.0))
            .max_height(ctx.screen_rect().height() - 100.0)
            .vscroll(true)
            .show(ctx, |ui| {
            ui.label(tr("Рисует на новом слое кистями программы, как художник: грунт, крупные формы, всё более мелкие кисти, акценты."));
            ui.add_space(6.0);
            let running = self.autopaint.is_some();
            ui.add_enabled_ui(!running, |ui| {
                let names: Vec<(usize, String)> = self.brushes.iter().enumerate().filter(|(_, b)| b.enabled && usable(b)).map(|(i, b)| (i, b.title())).collect();
                let retro: Vec<usize> = names.iter().map(|n| n.0).filter(|&i| {
                    // those with a pattern to dither with, and the pixel pen (flat colours)
                    let b = &self.brushes[i].brush;
                    b.extra == "Retro" && (matches!(b.grain.tex, paint_brush::TexChoice::File(_)) || b.kind == paint_brush::ToolKind::PixelPen)
                }).collect();
                egui::Grid::new("autopaint_grid").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                    ui.label(tr("Образец"));
                    ui.vertical(|ui| {
                        let d = &mut self.autopaint_ui;
                        let name = match d.source {
                            Source::Ref(id) => self.refs.iter().find(|r| r.id == id).map_or_else(|| tr("Холст как сейчас").to_string(), |r| r.name.clone()),
                            Source::Trace => self.trace.as_ref().map_or_else(|| tr("Холст как сейчас").to_string(), |t| t.name.clone()),
                            Source::Canvas => tr("Холст как сейчас").to_string(),
                            Source::Sketch => tr("Мой набросок (раскрасить)").to_string(),
                        };
                        egui::ComboBox::from_id_salt("autopaint_source").selected_text(name).width(200.0).show_ui(ui, |ui| {
                            ui.selectable_value(&mut d.source, Source::Canvas, tr("Холст как сейчас"));
                            ui.selectable_value(&mut d.source, Source::Sketch, tr("Мой набросок (раскрасить)"))
                                .on_hover_text(tr("Линии вашего наброска остаются, а каждая замкнутая область заливается цветом, который вы в ней начеркали. Цвета рисуйте на слое под линиями."));
                            if let Some(t) = &self.trace {
                                ui.selectable_value(&mut d.source, Source::Trace, &t.name);
                            }
                            for r in &self.refs {
                                ui.selectable_value(&mut d.source, Source::Ref(r.id), &r.name);
                            }
                        });
                        if ui.button(tr("Открыть картинку…")).clicked() {
                            pick = true;
                        }
                        // show "fit canvas" when the reference has a different aspect ratio
                        let ref_size = match d.source {
                            Source::Ref(id) => self.refs.iter().find(|r| r.id == id).map(|r| (r.size[0], r.size[1])),
                            Source::Trace => self.trace.as_ref().map(|t| (t.size[0], t.size[1])),
                            _ => None,
                        };
                        if let Some((rw, rh)) = ref_size {
                            let (cw, ch) = (self.doc.width as usize, self.doc.height as usize);
                            let aspect_ref = rw as f64 / rh.max(1) as f64;
                            let aspect_can = cw as f64 / ch.max(1) as f64;
                            if (aspect_ref - aspect_can).abs() > 0.05 {
                                if ui.button(tr("Подогнать холст"))
                                    .on_hover_text(tr("Изменить размер холста, чтобы пропорции совпали с образцом."))
                                    .clicked()
                                {
                                    fit_canvas = Some((rw, rh));
                                }
                            }
                        }
                    });
                    ui.end_row();
                    ui.label(tr("Стиль с картинки")).on_hover_text(tr("Вторая картинка, чьи цвета и мазки перенимаются: её палитра переносится на образец, а длина мазков, детали и разброс цвета подбираются по ней."));
                    ui.vertical(|ui| {
                        let d = &mut self.autopaint_ui;
                        let before = d.style_pic;
                        let name = d.style_pic.and_then(|id| self.refs.iter().find(|r| r.id == id)).map_or_else(|| tr("Нет").to_string(), |r| r.name.clone());
                        egui::ComboBox::from_id_salt("autopaint_style_pic").selected_text(name).width(200.0).show_ui(ui, |ui| {
                            ui.selectable_value(&mut d.style_pic, None, tr("Нет"));
                            for r in &self.refs {
                                ui.selectable_value(&mut d.style_pic, Some(r.id), &r.name);
                            }
                        });
                        if ui.button(tr("Открыть картинку стиля…")).clicked() {
                            d.picking_style = true;
                            pick = true;
                        }
                        if d.style_pic.is_some() {
                            ui.horizontal(|ui| {
                                ui.label(tr("Цвета"));
                                ui.add(egui::Slider::new(&mut d.style_strength, 0.0..=1.0).fixed_decimals(2));
                            });
                        }
                        if d.style_pic != before {
                            style_chosen = true;
                        }
                    });
                    ui.end_row();
                    ui.label(tr("Стиль"));
                    // rows of three: a wrapping row in a grid cell overlaps the next row
                    ui.vertical(|ui| {
                        for row in Style::ALL.chunks(3) {
                            ui.horizontal(|ui| {
                                for s in row {
                                    ui.radio_value(&mut self.autopaint_ui.opts.style, *s, style_name(*s));
                                }
                            });
                        }
                    });
                    ui.end_row();
                    {
                        ui.label(tr("Кисти по шагам")).on_hover_text(tr("Своя кисть берёт размер и плотность шага, остальное — из её настроек."));
                        step_brush_rows(ui, &mut self.autopaint_ui, &names, &retro);
                        ui.end_row();
                    }
                    ui.label(tr("Детали"));
                    ui.add(egui::Slider::new(&mut self.autopaint_ui.opts.detail, 0.0..=1.0).show_value(false));
                    ui.end_row();
                    ui.label(tr("Свобода"))
                        .on_hover_text(tr("0 — верно образцу; больше — формы плывут, цвета придуманы заново, мазки крупнее и свободнее (абстракция)."));
                    ui.add(egui::Slider::new(&mut self.autopaint_ui.opts.freedom, 0.0..=1.0).fixed_decimals(2));
                    ui.end_row();
                    ui.label(tr("Гармония цвета"));
                    let o = &mut self.autopaint_ui.opts;
                    egui::ComboBox::from_id_salt("autopaint_harmony").selected_text(harmony_name(o.harmony)).show_ui(ui, |ui| {
                        for h in [Harmony::Original, Harmony::Warm, Harmony::Cool, Harmony::Vivid] {
                            ui.selectable_value(&mut o.harmony, h, harmony_name(h));
                        }
                    });
                    ui.end_row();
                    if !matches!(o.style, Style::Pixel | Style::Anime | Style::Oekaki | Style::Manga | Style::LineArt | Style::Retro) {
                        ui.label(tr("Палитра")).on_hover_text(tr("Каждый цвет мазка смешан из красок палитры, как пигменты."));
                        egui::ComboBox::from_id_salt("autopaint_palette").selected_text(palette_name(o.palette_paints)).show_ui(ui, |ui| {
                            for p in Palette::ALL {
                                ui.selectable_value(&mut o.palette_paints, p, palette_name(p));
                            }
                        });
                        ui.end_row();
                    }
                });
                egui::CollapsingHeader::new(tr("Ещё настройки")).id_salt("autopaint_more_h").show(ui, |ui| more_settings(ui, &mut self.autopaint_ui));
            });
            ui.add_space(4.0);
            // the centre of interest: chosen by a tap, also while it paints (a cel is even all over)
            let even = matches!(self.autopaint_ui.opts.style, Style::Anime | Style::Manga | Style::LineArt);
            ui.add_enabled_ui(!even, |ui| ui.horizontal_wrapped(|ui| {
                ui.label(tr("Центр внимания"));
                let d = &mut self.autopaint_ui;
                let now = if d.picking_focus { tr("Нажмите на холст…").to_string() } else if d.focus_pick.is_some() { tr("Выбран").to_string() } else { tr("Авто").to_string() };
                ui.label(egui::RichText::new(now).weak());
                if ui.selectable_label(d.picking_focus, tr("Указать на холсте")).clicked() {
                    d.picking_focus = !d.picking_focus;
                }
                if d.focus_pick.is_some() && ui.button(tr("Авто")).clicked() {
                    d.focus_pick = None;
                }
            }));
            if !self.doc.selection.is_empty() {
                ui.label(egui::RichText::new(tr("Есть выделение: картина пишется только внутри него.")).small());
            }
            ui.add_enabled_ui(self.autopaint.is_none(), |ui| {
                ui.checkbox(&mut self.autopaint_ui.layered, tr("Каждый шаг на своём слое"))
                    .on_hover_text(tr("Грунт, подмалёвок, живопись и акценты — отдельные слои в папке. Сверху слой «Мои мазки»: рисуйте на нём, пока идёт картина, — программа обходит ваши мазки."));
            });
            ui.add_space(6.0);
            let mut pause = false;
            if let Some(run) = &self.autopaint {
                let total = run.painter.passes();
                let n = run.painter.done().max(1);
                let (what, frac) = match &run.pass {
                    Some(p) => (step_name(p.step), if p.strokes.is_empty() { 1.0 } else { run.stroke as f32 / p.strokes.len() as f32 }),
                    None => (tr("Уточнение"), 0.0),
                };
                ui.label(trf("Шаг {0} из {1}: {2}", &[&n, &total, &what]));
                ui.add(egui::ProgressBar::new(((n - 1) as f32 + frac) / total as f32).show_percentage());
                if let Some(p) = &run.pass {
                    ui.add(egui::Label::new(egui::RichText::new(explain(p.step)).italics()).wrap());
                }
                ui.horizontal(|ui| {
                    if ui.button(if run.paused { tr("Продолжить") } else { tr("Пауза") }).clicked() {
                        pause = true;
                    }
                    if ui.button(tr("Остановить")).clicked() {
                        stop = true;
                    }
                });
                if !run.paused {
                    ui.label(egui::RichText::new(tr("Можно рисовать вместе с ней: на слое «Мои мазки».")).small().weak());
                }
            } else {
                ui.horizontal(|ui| {
                    if ui.button(tr("Начать")).clicked() {
                        start = true;
                    }
                    if ui.button(tr("Предпросмотр")).on_hover_text(tr("Маленькая картина с этими настройками: стиль виден до начала.")).clicked() {
                        preview = true;
                    }
                });
                if let Some(pv) = &self.autopaint_ui.preview {
                    if let Some(t) = &pv.texture {
                        let w = ui.available_width().min(300.0);
                        let size = egui::vec2(w, w * pv.doc.height as f32 / pv.doc.width.max(1) as f32);
                        ui.image((t.id(), size));
                    }
                    if !pv.done {
                        ui.label(egui::RichText::new(tr("Пишется предпросмотр…")).small().weak());
                    } else if pv.key != preview_key {
                        ui.label(egui::RichText::new(tr("Настройки изменились: нажмите «Предпросмотр» ещё раз.")).small().weak());
                    }
                }
            }
            if pause {
                if let Some(mut run) = self.autopaint.take() {
                    run.paused = !run.paused;
                    if run.paused {
                        self.show_relief(&run);
                    } else {
                        self.hide_relief(&run);
                    }
                    self.autopaint = Some(run);
                }
            }
        });
        if pick {
            let dir = self.file.clone().unwrap_or_else(|| paint_core::fs::current_dir().unwrap_or_default().join("x"));
            if !self.native_dialog(files::Ask::Reference, &dir) {
                self.status = String::from(tr("Перетащите картинку в окно с Ctrl"));
            }
        }
        // a reference just opened becomes the picture to paint (or the style picture, when that
        // was asked for); with only a tracing image, that
        if self.refs.len() > self.autopaint_ui.known_refs {
            if let Some(r) = self.refs.last() {
                if self.autopaint_ui.picking_style {
                    self.autopaint_ui.style_pic = Some(r.id);
                    style_chosen = true;
                } else {
                    self.autopaint_ui.source = Source::Ref(r.id);
                    // auto-fit canvas to match reference aspect ratio
                    let rw = r.size[0];
                    let rh = r.size[1];
                    let cw = self.doc.width as usize;
                    let ch = self.doc.height as usize;
                    let aspect_ref = rw as f64 / rh.max(1) as f64;
                    let aspect_can = cw as f64 / ch.max(1) as f64;
                    // only an empty canvas: a picture already begun must not be cropped
                    let empty = self.doc.layers.iter().all(|l| l.children.is_none() && l.pixels.tiles.is_empty());
                    if empty && (aspect_ref - aspect_can).abs() > 0.05 {
                        fit_canvas = Some((rw, rh));
                    }
                }
            }
            self.autopaint_ui.picking_style = false;
        }
        if style_chosen {
            // the style picture's stroke character, as settings to start from
            if let Some(r) = self.autopaint_ui.style_pic.and_then(|id| self.refs.iter().find(|r| r.id == id)) {
                let h = paint_painter::style_hints(&r.rgba, r.size[0], r.size[1]);
                let o = &mut self.autopaint_ui.opts;
                o.detail = h.detail;
                o.stroke_length = h.stroke_length;
                o.color_jitter = h.color_jitter;
                // a style is borrowed, the motif is not: freedom would bend its shapes, faces too
                o.freedom = 0.0;
            }
        }
        if let Some((rw, rh)) = fit_canvas {
            let cw = self.doc.width;
            let new_h = (cw as f64 * rh as f64 / rw.max(1) as f64).round() as u32;
            let new_h = new_h.max(1).min(16384);
            if new_h != self.doc.height {
                self.canvas_op(|d| d.resize_canvas(cw, new_h, (1, 1)));
            }
        }
        self.autopaint_ui.known_refs = self.refs.len();
        if self.trace.is_some() && !self.autopaint_ui.trace_seen {
            self.autopaint_ui.trace_seen = true;
            if self.autopaint_ui.source == Source::Canvas {
                self.autopaint_ui.source = Source::Trace;
            }
        }
        if self.trace.is_none() {
            self.autopaint_ui.trace_seen = false;
        }
        if stop {
            self.autopaint_stop();
        }
        if start {
            self.autopaint_ui.preview = None;
            self.autopaint_start();
        }
        if preview {
            self.preview_start();
        }
        self.autopaint_ui.open = open;
    }

    /// The picture to paint as the window is set (its colours from the style picture, if one is
    /// chosen): RGBA, width, height.
    fn autopaint_reference(&self) -> Option<(Vec<u8>, usize, usize)> {
        let (w, h) = (self.doc.width as usize, self.doc.height as usize);
        let (rgba, rw, rh) = match self.autopaint_ui.source {
            Source::Ref(id) => match self.refs.iter().find(|r| r.id == id) {
                Some(r) => (r.rgba.clone(), r.size[0], r.size[1]),
                None => (self.doc.flatten(), w, h),
            },
            Source::Trace => match &self.trace {
                Some(t) => (t.rgba.clone(), t.size[0], t.size[1]),
                None => (self.doc.flatten(), w, h),
            },
            Source::Canvas => (self.doc.flatten(), w, h),
            Source::Sketch => (paint_painter::colour_sketch(&self.doc.flatten(), w, h), w, h),
        };
        if rw == 0 || rh == 0 {
            return None;
        }
        // a style picture's colours on the reference
        let rgba = match self.autopaint_ui.style_pic.and_then(|id| self.refs.iter().find(|r| r.id == id)) {
            Some(s) if self.autopaint_ui.style_strength > 0.0 => paint_painter::borrow_colours(&rgba, rw, rh, &s.rgba, s.size[0], s.size[1], self.autopaint_ui.style_strength),
            _ => rgba,
        };
        Some((rgba, rw, rh))
    }

    /// The settings that decide the painting (not its seed, which moves on with each start).
    fn preview_key(&self) -> String {
        let d = &self.autopaint_ui;
        let mut o = d.opts;
        o.seed = 0;
        format!("{o:?}|{:?}|{:?}|{}|{}|{}|{:?}|{:?}|{}x{}", d.source, d.style_pic, d.style_strength, d.impasto, d.real, d.focus_pick, d.brushes, self.doc.width, self.doc.height)
    }

    /// The brush of each step: the one chosen for it, else (oil and impressionism with real brushes
    /// on; pencil always; retro) a brush of the list that suits it, else the style's own (`None`).
    fn step_brushes(&self) -> [Option<paint_brush::Brush>; STEPS] {
        let d = &self.autopaint_ui;
        let presets = if (d.real || d.opts.style == Style::Pencil) && REAL_BRUSHES { paint_brush::real_brushes() } else { Vec::new() };
        let preset = |name: &str| presets.iter().find(|(n, _)| *n == name).map(|(_, b)| b.clone());
        let retro_brush = |custom_name: &str| -> Option<paint_brush::Brush> {
            self.brushes.iter().find(|b| b.brush.extra == "Retro" && b.brush.custom.as_deref() == Some(custom_name)).map(|b| b.brush.clone())
        };
        std::array::from_fn(|k| {
            let own = d.brushes[k].and_then(|i| self.brushes.get(i)).filter(|b| usable(b)).map(|b| b.brush.clone());
            own.or_else(|| {
                if d.opts.style == Style::Retro && matches!(SLOT_STEPS[k], Step::Refine | Step::Lines) {
                    return retro_brush(tr("Перо оэкаки"));
                }
                real_name(d.opts.style, SLOT_STEPS[k], d.real).and_then(preset)
            })
        })
    }

    /// Starts the preview with the window's settings.
    fn preview_start(&mut self) {
        let Some((rgba, rw, rh)) = self.autopaint_reference() else { return };
        let (w, h) = (self.doc.width as usize, self.doc.height as usize);
        // (thin line art would vanish in the smallest one)
        let wide = if matches!(self.autopaint_ui.opts.style, Style::Anime | Style::Manga | Style::LineArt) { PREVIEW_W * 2 } else { PREVIEW_W };
        let pw = wide.min(w).max(8);
        let ph = (pw * h / w.max(1)).max(8);
        let scale = pw as f32 / w.max(1) as f32;
        let key = self.preview_key();
        let d = &mut self.autopaint_ui;
        let mut opts = d.opts;
        opts.focus_point = d.focus_pick.map(|(x, y)| (x * scale, y * scale));
        let style = opts.style;
        let impasto = d.impasto && matches!(style, Style::Oil | Style::Impressionism);
        let painter = Painter::new(&rgba, rw, rh, pw, ph, opts);
        let mut doc = paint_core::Document::new(pw as u32, ph as u32);
        if impasto {
            doc.layers[0].effect = Some(paint_core::effects::Effect::Impasto { depth: 45, light: 135 });
        }
        d.preview = Some(Preview { painter, style, impasto, pass: None, stroke: 0, doc, done: false, texture: None, shown: None, key, brushes: Default::default() });
        let brushes = self.step_brushes();
        if let Some(pv) = self.autopaint_ui.preview.as_mut() {
            pv.painter.set_dither(dither_of(step_slot(Step::Pixels).and_then(|k| brushes[k].as_ref())));
            pv.brushes = brushes;
        }
    }

    /// Paints the preview for `budget`, and shows it every quarter of a second.
    fn preview_step(&mut self, ctx: &egui::Context, budget: Duration) {
        let Some(pv) = self.autopaint_ui.preview.as_mut() else { return };
        if pv.done {
            return;
        }
        let started = Instant::now();
        while started.elapsed() < budget {
            if pv.pass.as_ref().is_none_or(|p| pv.stroke >= p.strokes.len()) {
                let canvas = pv.doc.flatten();
                match pv.painter.next_pass(&canvas) {
                    Some(p) => {
                        pv.pass = Some(p);
                        pv.stroke = 0;
                    }
                    None => {
                        pv.done = true;
                        break;
                    }
                }
                continue;
            }
            let Some(pass) = pv.pass.as_ref() else { break };
            let s = &pass.strokes[pv.stroke];
            let mut st = stroke_of(pass, s, pv.style, pv.impasto, &pv.brushes);
            for q in &s.points {
                st.add_point(*q);
            }
            pv.doc.live_finish(paint_core::LiveStroke::new(vec![0], st, s.rgb));
            pv.stroke += 1;
        }
        // the history of a preview is never undone
        pv.doc.clear_history();
        if pv.done || pv.shown.is_none_or(|t| t.elapsed() > Duration::from_millis(250)) {
            let rgba = pv.doc.flatten();
            let img = egui::ColorImage::from_rgba_unmultiplied([pv.doc.width as usize, pv.doc.height as usize], &rgba);
            match &mut pv.texture {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                None => pv.texture = Some(ctx.load_texture("autopaint_preview", img, egui::TextureOptions::LINEAR)),
            }
            pv.shown = Some(Instant::now());
        }
        ctx.request_repaint();
    }

    fn autopaint_start(&mut self) {
        let (w, h) = (self.doc.width as usize, self.doc.height as usize);
        let Some((rgba, rw, rh)) = self.autopaint_reference() else { return };
        let d = &mut self.autopaint_ui;
        let mut opts = d.opts;
        opts.focus_point = d.focus_pick;
        // each painting a new variant
        d.opts.seed = d.opts.seed.wrapping_add(1);
        let painter_style = opts.style;
        let mut painter = Painter::new(&rgba, rw, rh, w, h, opts);
        // the steps' layers, in order from below; steps that share a layer share it
        let mut kinds: Vec<Sheet> = Vec::new();
        for s in painter.steps() {
            let k = if self.autopaint_ui.layered { sheet_of(s) } else { Sheet::Paint };
            if !kinds.contains(&k) {
                kinds.push(k);
            }
        }
        // above the selected layer, out of an animation folder (there it would show in no frame)
        let path = self.new_layer_path();
        let mut sheets = Vec::new();
        let mut mine = None;
        if self.autopaint_ui.layered {
            // a folder with a layer for each step, and above it a layer for one's own strokes
            let children: Vec<paint_core::Layer> = kinds.iter().map(|k| paint_core::Layer::new(sheet_name(*k))).collect();
            let keys = self.doc.insert_layer(&path, paint_core::Layer::folder(tr("Картина"), children));
            self.invalidate(keys);
            for (i, k) in kinds.iter().enumerate() {
                let mut p = path.clone();
                p.push(i);
                if let Some(l) = self.doc.layer(&p) {
                    sheets.push((*k, l.uid));
                }
            }
            let mut up = path.clone();
            if let Some(last) = up.last_mut() {
                *last += 1;
            }
            let keys = self.doc.insert_layer(&up, paint_core::Layer::new(tr("Мои мазки")));
            self.invalidate(keys);
            mine = self.doc.layer(&up).map(|l| l.uid);
            self.selected = up;
        } else {
            let keys = self.doc.insert_layer(&path, paint_core::Layer::new(tr("Картина")));
            self.invalidate(keys);
            if let Some(l) = self.doc.layer(&path) {
                sheets.push((Sheet::Paint, l.uid));
            }
            self.selected = path;
        }
        // thick paint in relief on the paint layers
        // (lit only once the painting stops: lighting the relief of every layer each time a tile
        // is drawn made the screen fall far behind while it painted. Depth 0 keeps the effect
        // in place but costs nothing, and keeps a stroke's relief from switching it on.)
        if self.autopaint_ui.impasto && matches!(painter_style, Style::Oil | Style::Impressionism) {
            for (_, uid) in &sheets {
                let mut p = Vec::new();
                if find_uid(&self.doc.layers, *uid, &mut p) {
                    if let Some(l) = self.doc.layer_mut(&p) {
                        if l.effect.is_none() {
                            l.effect = Some(paint_core::effects::Effect::Impasto { depth: 0, light: 135 });
                        }
                    }
                }
            }
        }
        self.after_structure(Vec::new());
        self.thumbs.clear();
        let brushes = self.step_brushes();
        painter.set_dither(dither_of(step_slot(Step::Pixels).and_then(|k| brushes[k].as_ref())));
        let d = &self.autopaint_ui;
        let run = Run { painter, style: opts.style, pass: None, stroke: 0, sheets, mine, paused: false, last: None, strokes_done: 0, brushes, impasto: d.impasto, skip: 0, skip_strokes: 0, saved: None, opts, layered: d.layered, real: d.real };
        // the picture to paint kept, so that the painting can go on after a restart
        if let Some(dir) = resume_dir() {
            let _ = paint_core::fs::create_dir_all(&dir);
            match paint_core::io::encode_png(rw as u32, rh as u32, &rgba) {
                Ok(png) => {
                    let _ = paint_core::fs::write(dir.join("reference.png"), png);
                }
                Err(_) => {
                    let _ = paint_core::fs::remove_file(dir.join("reference.png"));
                }
            }
        }
        self.autopaint_ui.resume = None;
        self.autopaint_save(&run);
        self.autopaint = Some(Run { saved: Some(Instant::now()), ..run });
    }

    /// Where the painting is, for going on after a restart.
    fn autopaint_save(&self, run: &Run) {
        let Some(dir) = resume_dir() else { return };
        let mut kv = paint_brush::Kv::default();
        opts_to_kv(&run.opts, &mut kv);
        kv.set("layered", run.layered);
        kv.set("impasto", run.impasto);
        kv.set("real", run.real);
        kv.set("width", self.doc.width);
        kv.set("height", self.doc.height);
        // passes fully painted, and strokes of the one under way
        let passes = run.painter.done().saturating_sub(run.pass.is_some() as usize) + run.skip;
        kv.set("passes", passes);
        kv.set("stroke", if run.skip > 0 { run.skip_strokes } else { run.stroke });
        kv.set("strokes_done", run.strokes_done);
        let _ = paint_core::fs::write(dir.join("resume.txt"), kv.to_text());
    }

    /// The painting ended (finished or stopped): nothing to go on with.
    fn autopaint_forget() {
        if let Some(dir) = resume_dir() {
            let _ = paint_core::fs::remove_file(dir.join("resume.txt"));
            let _ = paint_core::fs::remove_file(dir.join("reference.png"));
        }
    }

    /// A painting left unfinished when the program closed, read once at the start.
    pub(crate) fn autopaint_load_resume(&mut self) {
        let Some(dir) = resume_dir() else { return };
        let Ok(text) = paint_core::fs::read_to_string(dir.join("resume.txt")) else { return };
        let kv = paint_brush::Kv::from_text(&text);
        let n = |k: &str| kv.f32(k).map_or(0, |v| v as usize);
        self.autopaint_ui.resume = Some(Resume {
            opts: opts_from_kv(&kv),
            layered: kv.bool("layered").unwrap_or(true),
            impasto: kv.bool("impasto").unwrap_or(true),
            real: kv.bool("real").unwrap_or(false),
            size: (n("width") as u32, n("height") as u32),
            passes: n("passes"),
            stroke: n("stroke"),
            strokes_done: n("strokes_done"),
        });
    }

    /// The layers of the unfinished painting in the document as it is now (by their names):
    /// each step's layer, and the layer for one's own strokes.
    fn resume_layers(&self, r: &Resume, kinds: &[Sheet]) -> Option<(Vec<(Sheet, u64)>, Option<u64>)> {
        if (self.doc.width, self.doc.height) != r.size {
            return None;
        }
        fn find<'a>(layers: &'a [paint_core::Layer], f: &dyn Fn(&paint_core::Layer) -> bool) -> Option<&'a paint_core::Layer> {
            layers.iter().find_map(|l| if f(l) { Some(l) } else { l.children.as_deref().and_then(|c| find(c, f)) })
        }
        let name = tr("Картина");
        if r.layered {
            let folder = find(&self.doc.layers, &|l: &paint_core::Layer| {
                l.name == name && l.children.as_ref().is_some_and(|c| c.len() == kinds.len() && c.iter().zip(kinds).all(|(l, k)| l.name == sheet_name(*k)))
            })?;
            let sheets = folder.children.as_ref()?.iter().zip(kinds).map(|(l, k)| (*k, l.uid)).collect();
            let mine = find(&self.doc.layers, &|l: &paint_core::Layer| l.name == tr("Мои мазки") && l.children.is_none()).map(|l| l.uid);
            Some((sheets, mine))
        } else {
            let l = find(&self.doc.layers, &|l: &paint_core::Layer| l.name == name && l.children.is_none())?;
            Some((vec![(Sheet::Paint, l.uid)], None))
        }
    }

    /// Goes on with the unfinished painting: the painter set as it was, the passes already
    /// painted planned and passed over (one a frame), then on.
    fn autopaint_resume(&mut self) {
        let Some(r) = self.autopaint_ui.resume.take() else { return };
        let Some(dir) = resume_dir() else { return };
        let Some((rgba, rw, rh)) = paint_core::fs::read(dir.join("reference.png")).ok().and_then(|png| paint_core::io::decode_png(&png).ok()).map(|(w, h, v)| (v, w as usize, h as usize)) else {
            self.status = tr("Не удалось продолжить: образца больше нет").to_string();
            Self::autopaint_forget();
            return;
        };
        let (w, h) = (self.doc.width as usize, self.doc.height as usize);
        let mut painter = Painter::new(&rgba, rw, rh, w, h, r.opts);
        let mut kinds: Vec<Sheet> = Vec::new();
        for s in painter.steps() {
            let k = if r.layered { sheet_of(s) } else { Sheet::Paint };
            if !kinds.contains(&k) {
                kinds.push(k);
            }
        }
        let Some((sheets, mine)) = self.resume_layers(&r, &kinds) else {
            self.status = tr("Не удалось продолжить: слоёв картины нет").to_string();
            return;
        };
        // the settings as they were, also in the window
        let d = &mut self.autopaint_ui;
        d.opts = Options { seed: r.opts.seed.wrapping_add(1), ..r.opts };
        d.focus_pick = r.opts.focus_point;
        d.layered = r.layered;
        d.impasto = r.impasto;
        d.real = r.real;
        let brushes = self.step_brushes();
        painter.set_dither(dither_of(step_slot(Step::Pixels).and_then(|k| brushes[k].as_ref())));
        let run = Run { painter, style: r.opts.style, pass: None, stroke: 0, sheets, mine, paused: false, last: None, strokes_done: r.strokes_done, brushes, impasto: r.impasto, skip: r.passes, skip_strokes: r.stroke, saved: Some(Instant::now()), opts: r.opts, layered: r.layered, real: r.real };
        self.hide_relief(&run);
        self.autopaint = Some(run);
        self.status = tr("Картина продолжается").to_string();
    }

    /// The offer to go on with an unfinished painting, once its layers are in the document.
    fn resume_offer(&mut self, ctx: &egui::Context) {
        if self.autopaint.is_some() {
            return;
        }
        let Some(r) = self.autopaint_ui.resume.as_ref() else { return };
        // its layers are there (the steps' layers are matched when it goes on)
        if (self.doc.width, self.doc.height) != r.size {
            return;
        }
        let name = tr("Картина");
        fn any(layers: &[paint_core::Layer], f: &dyn Fn(&paint_core::Layer) -> bool) -> bool {
            layers.iter().any(|l| f(l) || l.children.as_deref().is_some_and(|c| any(c, f)))
        }
        let layered = r.layered;
        if !any(&self.doc.layers, &|l: &paint_core::Layer| l.name == name && l.children.is_some() == layered) {
            return;
        }
        let (mut go, mut drop) = (false, false);
        egui::Window::new(tr("Незаконченная картина"))
            .id(egui::Id::new("autopaint_resume"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 80.0))
            .show(ctx, |ui| {
                ui.label(trf("«Нарисовать по образцу» не закончила картину: {0} мазков. Продолжить с того же места?", &[&r.strokes_done]));
                ui.horizontal(|ui| {
                    go = ui.button(tr("Продолжить")).clicked();
                    drop = ui.button(tr("Не продолжать")).clicked();
                });
            });
        if go {
            self.autopaint_resume();
        } else if drop {
            self.autopaint_ui.resume = None;
            Self::autopaint_forget();
        }
    }

    /// A tap on the canvas while choosing the centre of interest.
    pub(crate) fn autopaint_pick_focus(&mut self, x: f32, y: f32) {
        self.autopaint_ui.picking_focus = false;
        self.autopaint_ui.focus_pick = Some((x, y));
        if let Some(run) = self.autopaint.as_mut() {
            run.painter.set_focus(x, y);
        }
        self.status = String::from(tr("Центр внимания выбран"));
    }

    fn autopaint_stop(&mut self) {
        Self::autopaint_forget();
        if let Some(run) = self.autopaint.take() {
            self.show_relief(&run);
            self.status = trf("Нарисовано мазков: {0}", &[&run.strokes_done]);
        }
    }

    /// The painting stopped (done, stopped or paused): the relief of its layers is lit, the
    /// paint layers' with the painter's depth, the others' a little less.
    fn show_relief(&mut self, run: &Run) {
        let mut keys = Vec::new();
        for (k, uid) in &run.sheets {
            let mut p = Vec::new();
            if !find_uid(&self.doc.layers, *uid, &mut p) {
                continue;
            }
            if let Some(l) = self.doc.layer_mut(&p) {
                if let Some(paint_core::effects::Effect::Impasto { depth: 0, light }) = l.effect {
                    let depth = if matches!(k, Sheet::Under | Sheet::Paint | Sheet::Accents) { 45 } else { 30 };
                    l.effect = Some(paint_core::effects::Effect::Impasto { depth, light });
                    keys.extend(l.pixels.tiles.keys().copied());
                }
            }
        }
        if !keys.is_empty() {
            self.invalidate(keys);
            self.dirty = true;
        }
    }

    /// Paused: the relief shows; going on: it is set aside again while painting.
    fn hide_relief(&mut self, run: &Run) {
        if !run.impasto {
            return;
        }
        for (_, uid) in &run.sheets {
            let mut p = Vec::new();
            if !find_uid(&self.doc.layers, *uid, &mut p) {
                continue;
            }
            if let Some(l) = self.doc.layer_mut(&p) {
                if let Some(paint_core::effects::Effect::Impasto { light, .. }) = l.effect {
                    l.effect = Some(paint_core::effects::Effect::Impasto { depth: 0, light });
                }
            }
        }
    }

    /// Paints for a few milliseconds: the next strokes of the pass, or plans the next pass.
    fn autopaint_strokes(&mut self, ctx: &egui::Context) {
        let Some(mut run) = self.autopaint.take() else { return };
        // its layers, wherever they are now; one gone (deleted, another file): stop
        let mut paths: Vec<(Sheet, Vec<usize>)> = Vec::new();
        for (k, uid) in &run.sheets {
            let mut p = Vec::new();
            if !find_uid(&self.doc.layers, *uid, &mut p) || self.doc.layer(&p).is_none_or(|l| l.children.is_some()) {
                self.status = String::from(tr("Остановлено: слоя картины больше нет"));
                return;
            }
            paths.push((*k, p));
        }
        let mine: Option<Vec<usize>> = run.mine.and_then(|uid| {
            let mut p = Vec::new();
            find_uid(&self.doc.layers, uid, &mut p).then_some(p)
        });
        // paused, or one is painting a stroke oneself, or the screen has not yet drawn the last
        // big strokes (a ground over the whole canvas): wait, rather than pile up more
        let drawing = self.queue.len() > 256 && self.visible_pending();
        if run.paused || self.live.is_some() || drawing {
            self.autopaint = Some(run);
            ctx.request_repaint_after(Duration::from_millis(60));
            return;
        }
        let speed = Duration::from_millis(self.autopaint_ui.speed.max(1) as u64);
        // painting takes a share of the time, not a fixed slice of each frame: where drawing the
        // screen is slow (a browser, a big canvas) each frame paints longer, so it is not slow too
        let gap = run.last.map(|l| l.elapsed()).unwrap_or_default().min(Duration::from_millis(200));
        // while many tiles wait to be drawn, no more than the set speed: a longer frame would
        // only paint more, pile up more tiles and make the next frame longer still (the canvas
        // then shows the old picture in squares). It keeps painting, just not faster.
        let behind = self.queue.len() > 1024;
        let budget = if behind { speed } else { match self.autopaint_ui.speed {
            0..=5 => speed,
            6..=20 => speed.max(gap),
            21..=100 => speed.max(gap * 3),
            _ => speed.max(gap * 6),
        } };
        let started = Instant::now();
        // with a selection, only inside it: the strokes outside are not painted at all
        let selected = !self.doc.selection.is_empty();
        let mut batch_keys: Vec<paint_core::tile::Key> = Vec::new();
        self.doc.gather(true);
        while started.elapsed() < budget {
            if run.pass.as_ref().is_none_or(|p| run.stroke >= p.strokes.len()) {
                // the next pass, planned against the picture as it is now
                let canvas = self.doc.flatten();
                match run.painter.next_pass(&canvas) {
                    // taken up after a restart: a pass already painted, passed over
                    Some(_) if run.skip > 0 => {
                        run.skip -= 1;
                        run.pass = None;
                        break;
                    }
                    Some(p) => {
                        run.stroke = run.skip_strokes.min(p.strokes.len());
                        run.skip_strokes = 0;
                        run.pass = Some(p);
                    }
                    None => {
                        self.doc.gather(false);
                        self.invalidate(batch_keys);
                        Self::autopaint_forget();
                        self.show_relief(&run);
                        self.status = trf("Картина готова: {0} мазков", &[&run.strokes_done]);
                        self.thumbs.clear();
                        self.dirty = true;
                        return;
                    }
                }
                // planning took this frame's time
                break;
            }
            let Some(pass) = run.pass.as_ref() else { break };
            let s = &pass.strokes[run.stroke];
            // one's own strokes stay as they are: the painter does not start a stroke under them
            if let Some(l) = mine.as_ref().and_then(|p| self.doc.layer(p)) {
                let covered = s.points.iter().step_by(3).any(|p| l.pixels.get(p.x as i32, p.y as i32)[3] as u32 > paint_core::pixel::ONE / 2);
                if covered {
                    run.stroke += 1;
                    continue;
                }
            }
            if selected && s.points.iter().step_by(2).all(|p| self.doc.selection.amount(p.x as i32, p.y as i32) == 0) {
                run.stroke += 1;
                continue;
            }
            let sheet = if self.autopaint_ui.layered || run.sheets.len() > 1 { sheet_of(pass.step) } else { Sheet::Paint };
            let Some(target) = paths.iter().find(|(k, _)| *k == sheet).or(paths.first()).map(|(_, p)| p.clone()) else { break };
            let mut st = stroke_of(pass, s, run.style, run.impasto, &run.brushes);
            for p in &s.points {
                st.add_point(*p);
            }
            batch_keys.extend(self.doc.live_finish(paint_core::LiveStroke::new(target, st, s.rgb)));
            run.stroke += 1;
            run.strokes_done += 1;
        }
        self.doc.gather(false);
        self.invalidate(batch_keys);
        self.dirty = true;
        self.thumbs_later();
        // where it is, now and then, for going on after a restart
        if run.saved.is_none_or(|t| t.elapsed() > Duration::from_secs(10)) {
            self.autopaint_save(&run);
            run.saved = Some(Instant::now());
        }
        run.last = Some(Instant::now());
        // progress: pass N/total, strokes done
        let total_passes = run.painter.passes();
        let done_passes = run.painter.done();
        let _pass_strokes = run.pass.as_ref().map_or(0, |p| p.strokes.len());
        let pct = if total_passes > 0 { done_passes * 100 / total_passes } else { 0 };
        self.status = format!("{}% · {}/{} · {} ✦", pct, done_passes, total_passes, run.strokes_done);
        self.autopaint = Some(run);
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The resume file brings back every setting of the painting.
    #[test]
    fn options_round_trip() {
        let o = Options { style: Style::Impressionism, detail: 0.71, seed: 123_456_789_012, colors: ColorMode::Sepia, ground: Ground::Dark, harmony: Harmony::Cool, palette_paints: Palette::Zorn, focus_point: Some((12.5, 300.0)), edges: !Options::default().edges, palette: 7, ..Options::default() };
        let mut kv = paint_brush::Kv::default();
        opts_to_kv(&o, &mut kv);
        let back = opts_from_kv(&paint_brush::Kv::from_text(&kv.to_text()));
        assert_eq!(format!("{o:?}"), format!("{back:?}"));
    }

    /// The brush list shows the steps the painter really plans, for every style.
    #[test]
    fn brush_steps_match_the_plan() {
        let pic = bench_reference(64);
        for style in STYLES {
            let mut kinds = Painter::new(&pic, 64, 64, 256, 256, Options { style, soften: true, sketch: true, values: true, ..Options::default() });
            while let Some(p) = kinds.next_pass(&vec![255; 256 * 256 * 4]) {
                let named = style_brush(style, p.step, true);
                assert!(real_name(style, p.step, true).is_some() || p.step == Step::Pixels || style == Style::Retro || named == p.kind.label() || p.strokes.is_empty(), "{style:?} {:?}: {named}, painted with {:?}", p.step, p.kind);
            }
            // each setting off alone, and all on
            for bits in [15, 14, 13, 11, 7, 0] {
                let on = |b: i32| bits >> b & 1 == 1;
                let o = Options { style, edges: on(0), soften: on(1), sketch: on(2), values: on(3), ..Options::default() };
                let plan = Painter::new(&pic, 64, 64, 256, 256, o).steps();
                let list = steps_with(&o);
                for s in &plan {
                    assert!(list.contains(s), "{style:?} {bits}: {s:?} missing");
                }
                for s in list.iter().filter(|s| **s != Step::Ground) {
                    assert!(plan.contains(s), "{style:?} {bits}: {s:?} not planned");
                }
            }
        }
    }

    /// Every style with a real brush, painted without and with it, side by side:
    /// `AP_OUT=<folder> cargo test --release look_real -- --ignored`
    #[test]
    #[ignore = "pictures to look at"]
    fn look_real() {
        let out = std::path::PathBuf::from(std::env::var("AP_OUT").unwrap_or_else(|_| ".".into()));
        let n = 480;
        let pic = bench_reference(n);
        let presets = paint_brush::real_brushes();
        let paint = |style: Style, real: bool| {
            let o = Options { style, ..default_opts() };
            let brushes: [Option<paint_brush::Brush>; STEPS] = std::array::from_fn(|k| {
                real_name(style, SLOT_STEPS[k], real).map(|name| presets.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("{name}")).1.clone())
            });
            let mut painter = Painter::new(&pic, n, n, n, n, o);
            // pixel art: ordered dithering against a checkerboard pattern
            if real {
                painter.set_dither(paint_painter::Dither::Pattern { w: 2, on: vec![true, false, false, true] });
            }
            let mut doc = paint_core::Document::new(n as u32, n as u32);
            while let Some(pass) = painter.next_pass(&doc.flatten()) {
                for s in &pass.strokes {
                    let mut st = stroke_of(&pass, s, style, false, &brushes);
                    s.points.iter().for_each(|p| st.add_point(*p));
                    doc.live_finish(paint_core::LiveStroke::new(vec![0], st, s.rgb));
                }
                doc.clear_history();
            }
            doc.flatten()
        };
        std::thread::scope(|sc| {
            for style in [Style::Oil, Style::Impressionism, Style::Pencil, Style::Pixel] {
                let (paint, out) = (&paint, &out);
                sc.spawn(move || {
                    for real in [false, true] {
                        paint_core::io::save_png(&out.join(format!("look-{style:?}-{real}.png")), n as u32, n as u32, &paint(style, real)).unwrap();
                    }
                });
            }
        });
    }

    /// Paints pictures of one's own, with the picture after every step:
    /// `AP_PICS=<a.png;b.png> AP_STYLE=Anime AP_OUT=<folder> cargo test --release look_picture -- --ignored`
    #[test]
    #[ignore = "pictures to look at"]
    fn look_picture() {
        let out = std::path::PathBuf::from(std::env::var("AP_OUT").unwrap_or_else(|_| ".".into()));
        let name = std::env::var("AP_STYLE").unwrap_or_else(|_| "Anime".into());
        let style = STYLES.into_iter().find(|s| format!("{s:?}") == name).expect("AP_STYLE");
        let Ok(pics) = std::env::var("AP_PICS") else { return };
        std::thread::scope(|sc| {
            for file in pics.split(';').map(std::path::PathBuf::from) {
                let out = &out;
                sc.spawn(move || {
                    let (w, h, pic) = paint_core::io::load_image(&file).unwrap();
                    let stem = file.file_stem().unwrap().to_string_lossy().into_owned();
                    // AP_W: the canvas width, else the picture's (160 is the preview)
                    let (rw, rh) = (w as usize, h as usize);
                    let w = std::env::var("AP_W").ok().and_then(|v| v.parse().ok()).unwrap_or(w);
                    let h = (rh * w as usize / rw).max(1) as u32;
                    let mut painter = Painter::new(&pic, rw, rh, w as usize, h as usize, Options { style, ..default_opts() });
                    let mut doc = paint_core::Document::new(w, h);
                    let none: [Option<paint_brush::Brush>; STEPS] = Default::default();
                    let steps = painter.steps();
                    let mut at = Instant::now();
                    while let Some(pass) = painter.next_pass(&doc.flatten()) {
                        let thought = at.elapsed().as_millis();
                        for s in &pass.strokes {
                            let mut st = stroke_of(&pass, s, style, false, &none);
                            s.points.iter().for_each(|p| st.add_point(*p));
                            doc.live_finish(paint_core::LiveStroke::new(vec![0], st, s.rgb));
                        }
                        doc.clear_history();
                        let k = painter.done();
                        println!("{stem} {k} {:?}: {} strokes, planned in {thought} ms, painted in {} ms", pass.step, pass.strokes.len(), at.elapsed().as_millis() - thought);
                        at = Instant::now();
                        if steps.get(k) != Some(&pass.step) {
                            paint_core::io::save_png(&out.join(format!("{stem}-{k:02}-{:?}.png", pass.step)), w, h, &doc.flatten()).unwrap();
                        }
                    }
                });
            }
        });
    }

    /// A picture to paint: sky, sun, hills, a figure and fine stripes (for detail).
    fn bench_reference(r: usize) -> Vec<u8> {
        let mut v = vec![0u8; r * r * 4];
        for y in 0..r {
            for x in 0..r {
                let (fx, fy) = (x as f32 / r as f32, y as f32 / r as f32);
                let mut c = [0.35 + 0.5 * fy, 0.5 + 0.2 * fy, 0.9 - 0.5 * fy];
                if (fx - 0.72).powi(2) + (fy - 0.25).powi(2) < 0.006 {
                    c = [1.0, 0.85, 0.4];
                }
                let hill = 0.62 + 0.06 * (fx * 9.0).sin() + 0.03 * (fx * 23.0).cos();
                if fy > hill {
                    c = [0.15 + 0.1 * fx, 0.35 - 0.1 * (fy - hill), 0.12];
                }
                if ((fx - 0.35) / 0.09).powi(2) + ((fy - 0.55) / 0.22).powi(2) < 1.0 {
                    c = [0.75, 0.2, 0.15];
                    if fy > 0.6 && ((fx * 160.0) as i32) % 2 == 0 {
                        c = [0.95, 0.9, 0.8];
                    }
                }
                if ((fx - 0.35) / 0.05).powi(2) + ((fy - 0.3) / 0.05).powi(2) < 1.0 {
                    c = [0.95, 0.78, 0.65];
                }
                let i = (y * r + x) * 4;
                for k in 0..3 {
                    v[i + k] = (c[k].clamp(0.0, 1.0) * 255.0) as u8;
                }
                v[i + 3] = 255;
            }
        }
        v
    }

    /// Autopaint at a big size, ways of making it cheaper compared:
    /// `AP_N=4096 AP_MODE=base|nohist|ground|all AP_OUT=<folder> cargo test --release bench_autopaint -- --ignored --nocapture`
    #[test]
    #[ignore = "benchmark"]
    fn bench_autopaint() {
        let n: usize = std::env::var("AP_N").ok().and_then(|v| v.parse().ok()).unwrap_or(2048);
        let mode = std::env::var("AP_MODE").unwrap_or_else(|_| "base".into());
        let out = std::path::PathBuf::from(std::env::var("AP_OUT").unwrap_or_else(|_| ".".into()));
        let nohist = mode.contains("nohist") || mode == "all";
        let ground = mode.contains("ground") || mode == "all";
        // coarse steps on a canvas this many times smaller, while the brush there stays at
        // least `lod_min` pixels across
        let lod: usize = if mode.contains("lod4") { 4 } else if mode.contains("lod2") { 2 } else { 1 };
        let lod_min: f32 = std::env::var("AP_LODMIN").ok().and_then(|v| v.parse().ok()).unwrap_or(24.0);
        let mut low = (lod > 1).then(|| paint_core::Document::new((n / lod) as u32, (n / lod) as u32));
        let r = 600;
        let reference = bench_reference(r);
        let opts = Options::default();
        let mut painter = Painter::new(&reference, r, r, n, n, opts);
        let brushes: [Option<paint_brush::Brush>; STEPS] = Default::default();
        let mut doc = paint_core::Document::new(n as u32, n as u32);
        let t0 = std::time::Instant::now();
        let (mut plan_t, mut flat_t) = (std::time::Duration::ZERO, std::time::Duration::ZERO);
        let mut per_step: Vec<(String, f64, usize)> = Vec::new();
        let mut peak_hist = 0usize;
        loop {
            let tf = std::time::Instant::now();
            let canvas = match &low {
                Some(l) => bench_up_rgba(&l.flatten(), n / lod, n),
                None => doc.flatten(),
            };
            flat_t += tf.elapsed();
            let tp = std::time::Instant::now();
            let Some(pass) = painter.next_pass(&canvas) else { break };
            plan_t += tp.elapsed();
            let ts = std::time::Instant::now();
            // a fine pass: the coarse painting goes up to full size, and the rest is painted there
            if low.is_some() && pass.size / (lod as f32) < lod_min {
                let l = low.take().unwrap();
                doc.layers[0].pixels = bench_up_map(&l.layers[0].pixels, n / lod, n);
                eprintln!("   (full size from {:?}, brush {:.0})", pass.step, pass.size);
            }
            if let Some(l) = low.as_mut() {
                let k = 1.0 / lod as f32;
                for s in &pass.strokes {
                    let mut st = stroke_of(&pass, s, opts.style, false, &brushes);
                    st.params.size *= k;
                    for pt in &s.points {
                        st.add_point(paint_core::InputPoint { x: pt.x * k, y: pt.y * k, ..*pt });
                    }
                    l.live_finish(paint_core::LiveStroke::new(vec![0], st, s.rgb));
                    if nohist {
                        l.clear_history();
                    }
                }
            } else if ground && pass.step == Step::Ground {
                bench_ground_fill(&mut doc, &pass);
            } else {
                for s in &pass.strokes {
                    let mut st = stroke_of(&pass, s, opts.style, false, &brushes);
                    for pt in &s.points {
                        st.add_point(*pt);
                    }
                    doc.gather(mode.contains("gather"));
                    doc.live_finish(paint_core::LiveStroke::new(vec![0], st, s.rgb));
                    doc.gather(false);
                    peak_hist = peak_hist.max(doc.history_bytes());
                    if nohist {
                        doc.clear_history();
                    }
                }
            }
            per_step.push((format!("{:?}", pass.step), ts.elapsed().as_secs_f64(), pass.strokes.len()));
        }
        let total = t0.elapsed().as_secs_f64();
        let px = doc.flatten();
        eprintln!("== {mode} {n}px: {total:.1} s (flatten {:.1} s, plan {:.1} s), history peak {} MB", flat_t.as_secs_f64(), plan_t.as_secs_f64(), peak_hist >> 20);
        for (k, t, c) in &per_step {
            eprintln!("   {k:<8} {t:7.2} s {c:5} strokes");
        }
        let file = out.join(format!("ap-{mode}-{n}.png"));
        paint_core::io::save_png(&file, n as u32, n as u32, &px).unwrap();
        // quality against the full painting (when there is one) and against the picture
        let base = out.join(format!("ap-base-{n}.png"));
        let sharp = |p: &[u8]| -> f64 {
            let mut e = 0u64;
            for y in (0..n).step_by(3) {
                for x in 1..n {
                    let i = (y * n + x) * 4;
                    e += (0..3).map(|k| (p[i + k] as i32 - p[i - 4 + k] as i32).unsigned_abs() as u64).sum::<u64>();
                }
            }
            e as f64 / (n * n / 3) as f64
        };
        let refbig = Img_fit(&reference, r, n);
        let err = |a: &[u8], b: &[u8]| a.iter().zip(b).enumerate().filter(|(i, _)| i % 4 != 3).map(|(_, (x, y))| (*x as i32 - *y as i32).unsigned_abs() as u64).sum::<u64>() as f64 / (n * n * 3) as f64;
        eprintln!("   sharpness {:.2}, error vs picture {:.2}", sharp(&px), err(&px, &refbig));
        if mode != "base" {
            if let Ok((_, _, b)) = paint_core::io::load_image(&base) {
                eprintln!("   vs full painting: mean diff {:.2}, sharpness there {:.2}, error vs picture there {:.2}", err(&px, &b), sharp(&b), err(&b, &refbig));
            }
        }
    }

    /// A small canvas's pixels made `n` wide, smoothly (bilinear), as RGBA bytes over white.
    fn bench_up_rgba(src: &[u8], m: usize, n: usize) -> Vec<u8> {
        let mut v = vec![0u8; n * n * 4];
        let f = m as f32 / n as f32;
        for y in 0..n {
            let sy = ((y as f32 + 0.5) * f - 0.5).clamp(0.0, (m - 1) as f32);
            let (y0, fy) = (sy as usize, sy.fract());
            let y1 = (y0 + 1).min(m - 1);
            for x in 0..n {
                let sx = ((x as f32 + 0.5) * f - 0.5).clamp(0.0, (m - 1) as f32);
                let (x0, fx) = (sx as usize, sx.fract());
                let x1 = (x0 + 1).min(m - 1);
                for k in 0..4 {
                    let g = |xx: usize, yy: usize| src[(yy * m + xx) * 4 + k] as f32;
                    let a = g(x0, y0) * (1.0 - fx) + g(x1, y0) * fx;
                    let b = g(x0, y1) * (1.0 - fx) + g(x1, y1) * fx;
                    v[(y * n + x) * 4 + k] = (a * (1.0 - fy) + b * fy).round() as u8;
                }
            }
        }
        v
    }

    /// A small layer made `n` wide, smoothly (bilinear, premultiplied).
    fn bench_up_map(src: &paint_core::tile::ColorMap, m: usize, n: usize) -> paint_core::tile::ColorMap {
        use paint_core::pixel::{from_f32, to_f32};
        let dense: Vec<[f32; 4]> = src.read_rect(0, 0, m, m).into_iter().map(to_f32).collect();
        let f = m as f32 / n as f32;
        let mut out = paint_core::tile::ColorMap::new();
        let mut row = vec![paint_core::pixel::from_f32([0.0; 4]); n];
        for y in 0..n {
            let sy = ((y as f32 + 0.5) * f - 0.5).clamp(0.0, (m - 1) as f32);
            let (y0, fy) = (sy as usize, sy.fract());
            let y1 = (y0 + 1).min(m - 1);
            for (x, o) in row.iter_mut().enumerate() {
                let sx = ((x as f32 + 0.5) * f - 0.5).clamp(0.0, (m - 1) as f32);
                let (x0, fx) = (sx as usize, sx.fract());
                let x1 = (x0 + 1).min(m - 1);
                let mut c = [0.0f32; 4];
                for k in 0..4 {
                    let a = dense[y0 * m + x0][k] * (1.0 - fx) + dense[y0 * m + x1][k] * fx;
                    let b = dense[y1 * m + x0][k] * (1.0 - fx) + dense[y1 * m + x1][k] * fx;
                    c[k] = a * (1.0 - fy) + b * fy;
                }
                *o = from_f32(c);
            }
            out.write_rect(0, y as i32, n, 1, &row);
        }
        out.tiles.retain(|_, t| t.0.iter().any(|p| p[3] != 0));
        out
    }

    /// The picture at the canvas size (nearest).
    #[allow(non_snake_case)]
    fn Img_fit(src: &[u8], r: usize, n: usize) -> Vec<u8> {
        let mut v = vec![0u8; n * n * 4];
        for y in 0..n {
            for x in 0..n {
                let (sx, sy) = (x * r / n, y * r / n);
                v[(y * n + x) * 4..(y * n + x) * 4 + 4].copy_from_slice(&src[(sy * r + sx) * 4..(sy * r + sx) * 4 + 4]);
            }
        }
        v
    }

    /// The ground as one fill: its tone and density, with a faint unevenness like broad strokes.
    fn bench_ground_fill(doc: &mut paint_core::Document, pass: &Pass) {
        let Some(rgb) = pass.strokes.first().map(|s| s.rgb) else { return };
        let (w, h) = (doc.width as i32, doc.height as i32);
        let a = pass.density.clamp(0.0, 1.0);
        let c = rgb.map(|v| v as f32 / 255.0);
        let size = pass.size.max(8.0);
        let layer = &mut doc.layers[0];
        for y in 0..h {
            // rows of broad strokes: a little lighter and darker in bands
            let band = 1.0 + 0.04 * ((y as f32 / (size * 0.4)) * std::f32::consts::TAU).sin();
            for x in 0..w {
                let wob = 1.0 + 0.02 * ((x as f32 / size * 3.0) + (y as f32 / size * 1.7)).sin();
                let k = (a * band * wob).clamp(0.0, 1.0);
                layer.pixels.set(x, y, paint_core::pixel::from_f32([c[0] * k, c[1] * k, c[2] * k, k]));
            }
        }
    }

}
