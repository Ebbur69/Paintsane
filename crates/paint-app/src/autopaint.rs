//! Filter → Paint from a reference: the painter (crate `paint-painter`) paints a reference
//! picture onto a new layer with the program's brush engine, stroke by stroke, so it can be
//! watched (and recorded with Process recording). Ground, block-in, smaller and smaller brushes,
//! accents; see the crate for how it plans.

use super::*;
use paint_painter::{ColorMode, Ground, Harmony, Options, Painter, Pass, Step, Style};

/// The picture to paint.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Source {
    /// The picture on the canvas as it is (a photo opened as a layer, say).
    Canvas,
    /// The tracing image (Window → tracing image, as in ArtRage).
    Trace,
    /// A reference image window, by id.
    Ref(u64),
}

/// The window's choices, kept while the program runs.
pub(crate) struct Dialog {
    pub open: bool,
    source: Source,
    /// Reference images seen: one opened since becomes the picture to paint.
    known_refs: usize,
    /// A tracing image was there already.
    trace_seen: bool,
    opts: Options,
    /// Milliseconds of painting a frame: how fast it is watched.
    speed: u32,
    /// The brush of each step, from the brush grid (its index), or the style's own (`None`).
    brushes: [Option<usize>; STEPS],
}

/// The steps whose brush can be chosen.
const STEPS: usize = 5;

fn step_slot(s: Step) -> Option<usize> {
    match s {
        Step::Ground => Some(0),
        Step::BlockIn => Some(1),
        Step::Refine => Some(2),
        Step::Accents => Some(3),
        Step::Soften => Some(4),
        _ => None,
    }
}

const SLOT_STEPS: [Step; STEPS] = [Step::Ground, Step::BlockIn, Step::Refine, Step::Accents, Step::Soften];

/// Brushes that put down or move paint (not erasers, selections or fills).
fn paints(k: paint_brush::ToolKind) -> bool {
    use paint_brush::ToolKind::*;
    matches!(k, Pencil | AirBrush | Brush | Water | Marker | Binary | Blur | Smudge | Scatter | EffectPen | PixelPen)
}

/// The painter's options as the window starts them.
fn default_opts() -> Options {
    Options { detail: 0.55, ..Options::default() }
}

impl Default for Dialog {
    fn default() -> Self {
        Self { open: false, source: Source::Canvas, known_refs: 0, trace_seen: false, opts: default_opts(), speed: 14, brushes: [None; STEPS] }
    }
}

/// A painting under way.
pub(crate) struct Run {
    painter: Painter,
    style: Style,
    pass: Option<Pass>,
    stroke: usize,
    /// The layer it paints on.
    layer: Vec<usize>,
    /// The chosen brush of each step (copies, taken at the start).
    brushes: [Option<paint_brush::Brush>; STEPS],
    strokes_done: usize,
}

fn style_name(s: Style) -> &'static str {
    match s {
        Style::Oil => tr("Масло"),
        Style::Watercolor => tr("Акварелью"),
        Style::Pencil => tr("Карандаш"),
        Style::Anime => tr("Аниме"),
        Style::Pixel => tr("Пиксель-арт"),
        Style::Impressionism => tr("Импрессионизм"),
        Style::Pointillism => tr("Пуантилизм"),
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
fn more_settings(ui: &mut egui::Ui, d: &mut Dialog, names: &[(usize, String)]) {
    let o = &mut d.opts;
    let painterly = !matches!(o.style, Style::Pixel | Style::Anime);
    egui::Grid::new("autopaint_more").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
        ui.label(if o.style == Style::Pixel { tr("Размер пикселя") } else { tr("Размер кисти") });
        ui.add(egui::Slider::new(&mut o.brush_scale, 0.3..=3.0).logarithmic(true).fixed_decimals(1).suffix("×"));
        ui.end_row();
        if painterly || o.style == Style::Anime {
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
        if o.style == Style::Anime {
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
    if painterly {
        ui.add_space(6.0);
        ui.label(egui::RichText::new(tr("Кисти по шагам")).strong());
        ui.label(egui::RichText::new(tr("Своя кисть берёт размер и плотность шага, остальное — из её настроек.")).small().weak());
        egui::Grid::new("autopaint_brushes").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            for (slot, step) in SLOT_STEPS.iter().enumerate() {
                if *step == Step::Soften && !o.soften {
                    continue;
                }
                ui.label(step_name(*step));
                let now = d.brushes[slot].and_then(|i| names.iter().find(|(k, _)| *k == i)).map_or_else(|| tr("Кисть стиля").to_string(), |(_, n)| n.clone());
                egui::ComboBox::from_id_salt(("autopaint_brush", slot)).selected_text(now).width(180.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut d.brushes[slot], None, tr("Кисть стиля"));
                    for (i, n) in names {
                        ui.selectable_value(&mut d.brushes[slot], Some(*i), n);
                    }
                });
                ui.end_row();
            }
        });
    }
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
    }
}

impl PaintApp {
    /// The window, and the painting's next strokes (a few milliseconds' worth a frame).
    pub(crate) fn autopaint_frame(&mut self, ctx: &egui::Context) {
        self.autopaint_strokes(ctx);
        if !self.autopaint_ui.open {
            return;
        }
        let mut open = true;
        let mut start = false;
        let mut stop = false;
        let mut pick = false;
        egui::Window::new(tr("Нарисовать по образцу")).open(&mut open).collapsible(false).resizable(false).default_width(320.0).show(ctx, |ui| {
            ui.label(tr("Рисует на новом слое кистями программы, как художник: грунт, крупные формы, всё более мелкие кисти, акценты."));
            ui.add_space(6.0);
            let running = self.autopaint.is_some();
            ui.add_enabled_ui(!running, |ui| {
                egui::Grid::new("autopaint_grid").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                    ui.label(tr("Образец"));
                    ui.vertical(|ui| {
                        let d = &mut self.autopaint_ui;
                        let name = match d.source {
                            Source::Ref(id) => self.refs.iter().find(|r| r.id == id).map_or_else(|| tr("Холст как сейчас").to_string(), |r| r.name.clone()),
                            Source::Trace => self.trace.as_ref().map_or_else(|| tr("Холст как сейчас").to_string(), |t| t.name.clone()),
                            Source::Canvas => tr("Холст как сейчас").to_string(),
                        };
                        egui::ComboBox::from_id_salt("autopaint_source").selected_text(name).width(200.0).show_ui(ui, |ui| {
                            ui.selectable_value(&mut d.source, Source::Canvas, tr("Холст как сейчас"));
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
                    });
                    ui.end_row();
                    ui.label(tr("Стиль"));
                    ui.horizontal_wrapped(|ui| {
                        ui.set_max_width(230.0);
                        for s in Style::ALL {
                            ui.radio_value(&mut self.autopaint_ui.opts.style, s, style_name(s));
                        }
                    });
                    ui.end_row();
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
                });
                let names: Vec<(usize, String)> = self.brushes.iter().enumerate().filter(|(_, b)| b.enabled && paints(b.kind)).map(|(i, b)| (i, b.title())).collect();
                egui::CollapsingHeader::new(tr("Ещё настройки")).id_salt("autopaint_more_h").show(ui, |ui| more_settings(ui, &mut self.autopaint_ui, &names));
            });
            ui.add_space(6.0);
            if let Some(run) = &self.autopaint {
                let total = run.painter.passes();
                let n = run.painter.done().max(1);
                let (what, frac) = match &run.pass {
                    Some(p) => (step_name(p.step), if p.strokes.is_empty() { 1.0 } else { run.stroke as f32 / p.strokes.len() as f32 }),
                    None => (tr("Уточнение"), 0.0),
                };
                ui.label(trf("Шаг {0} из {1}: {2}", &[&n, &total, &what]));
                ui.add(egui::ProgressBar::new(((n - 1) as f32 + frac) / total as f32).show_percentage());
                if ui.button(tr("Остановить")).clicked() {
                    stop = true;
                }
            } else if ui.button(tr("Начать")).clicked() {
                start = true;
            }
        });
        if pick {
            let dir = self.file.clone().unwrap_or_else(|| paint_core::fs::current_dir().unwrap_or_default().join("x"));
            if !self.native_dialog(files::Ask::Reference, &dir) {
                self.status = String::from(tr("Перетащите картинку в окно с Ctrl"));
            }
        }
        // a reference just opened becomes the picture to paint; with only a tracing image, that
        if self.refs.len() > self.autopaint_ui.known_refs {
            if let Some(r) = self.refs.last() {
                self.autopaint_ui.source = Source::Ref(r.id);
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
            self.autopaint_start();
        }
        self.autopaint_ui.open = open;
    }

    fn autopaint_start(&mut self) {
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
        };
        if rw == 0 || rh == 0 {
            return;
        }
        let d = &mut self.autopaint_ui;
        let opts = d.opts;
        // each painting a new variant
        d.opts.seed = d.opts.seed.wrapping_add(1);
        let painter = Painter::new(&rgba, rw, rh, w, h, opts);
        // a new layer on top of the chosen one, named for the painting
        self.add_layer(false);
        let layer = self.selected.clone();
        let _ = self.doc.rename_layer(&layer, tr("Картина"));
        self.thumbs.clear();
        let brushes = self.autopaint_ui.brushes.map(|i| i.and_then(|i| self.brushes.get(i)).filter(|b| paints(b.kind)).map(|b| b.brush.clone()));
        self.autopaint = Some(Run { painter, style: opts.style, pass: None, stroke: 0, layer, strokes_done: 0, brushes });
    }

    fn autopaint_stop(&mut self) {
        if let Some(run) = self.autopaint.take() {
            self.status = trf("Нарисовано мазков: {0}", &[&run.strokes_done]);
        }
    }

    /// Paints for a few milliseconds: the next strokes of the pass, or plans the next pass.
    fn autopaint_strokes(&mut self, ctx: &egui::Context) {
        let Some(mut run) = self.autopaint.take() else { return };
        // the layer is gone (deleted, another file): stop
        if self.doc.layer(&run.layer).is_none_or(|l| l.children.is_some()) {
            self.status = String::from(tr("Остановлено: слоя картины больше нет"));
            return;
        }
        let budget = Duration::from_millis(self.autopaint_ui.speed.max(1) as u64);
        let started = Instant::now();
        while started.elapsed() < budget {
            if run.pass.as_ref().is_none_or(|p| run.stroke >= p.strokes.len()) {
                // the next pass, planned against the picture as it is now
                let canvas = self.doc.flatten();
                match run.painter.next_pass(&canvas) {
                    Some(p) => {
                        run.pass = Some(p);
                        run.stroke = 0;
                    }
                    None => {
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
            let mut st = match step_slot(pass.step).and_then(|k| run.brushes[k].as_ref()) {
                // the user's own brush, at the step's size and density
                Some(b) => {
                    let mut b = b.clone();
                    b.params.size = pass.size;
                    b.params.density = pass.density;
                    b.stroke(None)
                }
                None => pass.stroke(run.style),
            };
            for p in &s.points {
                st.add_point(*p);
            }
            let keys = self.doc.live_finish(paint_core::LiveStroke::new(run.layer.clone(), st, s.rgb));
            self.invalidate(keys);
            run.stroke += 1;
            run.strokes_done += 1;
        }
        self.dirty = true;
        if run.strokes_done % 200 == 0 {
            self.thumbs.clear();
        }
        self.autopaint = Some(run);
        ctx.request_repaint();
    }
}
