//! Filter → Paint from a reference: the painter (crate `paint-painter`) paints a reference
//! picture onto a new layer with the program's brush engine, stroke by stroke, so it can be
//! watched (and recorded with Process recording). Ground, block-in, smaller and smaller brushes,
//! accents; see the crate for how it plans.

use super::*;
use paint_painter::{Options, Painter, Pass, Step, Style};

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
    style: Style,
    detail: f32,
    seed: u64,
}

impl Default for Dialog {
    fn default() -> Self {
        Self { open: false, source: Source::Canvas, known_refs: 0, trace_seen: false, style: Style::Oil, detail: 0.55, seed: 1 }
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
    strokes_done: usize,
}

fn style_name(s: Style) -> &'static str {
    match s {
        Style::Oil => tr("Масло"),
        Style::Watercolor => tr("Акварелью"),
        Style::Pencil => tr("Карандаш"),
        Style::Anime => tr("Аниме"),
        Style::Pixel => tr("Пиксель-арт"),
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
                            ui.radio_value(&mut self.autopaint_ui.style, s, style_name(s));
                        }
                    });
                    ui.end_row();
                    ui.label(tr("Детали"));
                    ui.add(egui::Slider::new(&mut self.autopaint_ui.detail, 0.0..=1.0).show_value(false));
                    ui.end_row();
                });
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
        let opts = Options { style: d.style, detail: d.detail, seed: d.seed };
        d.seed = d.seed.wrapping_add(1);
        let painter = Painter::new(&rgba, rw, rh, w, h, opts);
        // a new layer on top of the chosen one, named for the painting
        self.add_layer(false);
        let layer = self.selected.clone();
        let _ = self.doc.rename_layer(&layer, tr("Картина"));
        self.thumbs.clear();
        self.autopaint = Some(Run { painter, style: opts.style, pass: None, stroke: 0, layer, strokes_done: 0 });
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
        let budget = Duration::from_millis(14);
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
            let mut st = pass.stroke(run.style);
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
