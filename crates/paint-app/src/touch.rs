//! Tablet layout (iPad and other touch screens), laid out like the painting apps made for them
//! (Procreate, Infinite Painter): the canvas fills the screen. A slim bar on top holds the menu
//! button and the tools; a slim column at the edge holds brush size, opacity, undo and redo.
//! The panels (brushes, layers, colour) open one at a time over the canvas from the bar and close
//! again on a tap on the canvas.
//!
//! Window → Layout chooses it; "Automatic" (the default) picks it on a touch screen or in a narrow
//! window, and the desktop layout everywhere else.

use super::*;

/// The panel the tablet layout shows over the canvas.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Pop {
    #[default]
    None,
    Brushes,
    Layers,
    Color,
}

/// Window → Layout: 0 automatic, 1 desktop, 2 tablet.
pub(crate) const LAYOUT_AUTO: u8 = 0;
pub(crate) const LAYOUT_DESKTOP: u8 = 1;
pub(crate) const LAYOUT_TABLET: u8 = 2;

/// A touch screen without a mouse (iPad, Android tablet): asked once, it does not change.
fn touch_device() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        thread_local!(static T: bool = web::touch_screen());
        T.with(|t| *t)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// A slider standing on end, for the edge column: drag up for more, as in Procreate. It moves
/// by how far the finger goes, not to where it lands, so a tap never makes a jump.
fn vbar(ui: &mut egui::Ui, value: &mut f32, lo: f32, hi: f32, log: bool, text: &str, size: Vec2) -> egui::Response {
    let (rect, mut resp) = ui.allocate_exact_size(size, egui::Sense::drag());
    let (a, b) = if log { (lo.ln(), hi.ln()) } else { (lo, hi) };
    let v = if log { value.max(lo).ln() } else { *value };
    let mut t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    if resp.dragged() {
        // half the column's height for its whole range: fine steps under a finger
        t = (t - resp.drag_delta().y / (rect.height() * 2.0)).clamp(0.0, 1.0);
        let v = a + t * (b - a);
        *value = if log { v.exp() } else { v };
        resp.mark_changed();
    }
    let p = ui.painter();
    let r = rect.width() / 2.0;
    p.rect_filled(rect, r, sai_ui::gray(215));
    let fill = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - (rect.height() * t).max(rect.width())), rect.max);
    p.rect_filled(fill, r, sai_ui::select_bg());
    p.rect_stroke(rect, r, egui::Stroke::new(1.0_f32, sai_ui::border()));
    let y = rect.bottom() - rect.height() * t;
    let knob = Rect::from_center_size(Pos2::new(rect.center().x, y.clamp(rect.top() + 4.0, rect.bottom() - 4.0)), Vec2::new(rect.width() + 4.0, 6.0));
    p.rect_filled(knob, 3.0, sai_ui::select_edge());
    if resp.dragged() || resp.hovered() {
        // the value beside the column while it is held, where the finger does not cover it
        let at = Pos2::new(rect.right() + 10.0, y);
        let galley = p.layout_no_wrap(text.to_string(), egui::FontId::proportional(14.0), sai_ui::ink());
        let back = Rect::from_min_size(at - Vec2::new(0.0, galley.size().y / 2.0 + 3.0), galley.size() + Vec2::splat(6.0));
        let fg = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("vbar_value")));
        fg.rect_filled(back, 4.0, ui.visuals().panel_fill);
        fg.rect_stroke(back, 4.0, egui::Stroke::new(1.0_f32, sai_ui::border()));
        fg.galley(back.min + Vec2::splat(3.0), galley, sai_ui::ink());
    }
    resp
}

impl PaintApp {
    /// The tablet layout is on: chosen in Window → Layout, or, on Automatic, a touch screen or a
    /// narrow window.
    pub(crate) fn touch_layout(&self, ctx: &egui::Context) -> bool {
        match self.win.layout {
            LAYOUT_DESKTOP => false,
            LAYOUT_TABLET => true,
            _ => touch_device() || ctx.screen_rect().width() < 640.0,
        }
    }

    /// The bar, the edge column and the open panel of the tablet layout. Called where the desktop
    /// layout puts its menu bar and panels, before the canvas.
    pub(crate) fn touch_ui(&mut self, ctx: &egui::Context) {
        let pop_id = egui::Id::new("touch_pop");
        let menu_id = egui::Id::new("touch_menu");
        let last_id = egui::Id::new("touch_last_brush");
        let mut pop: Pop = ctx.data(|d| d.get_temp(pop_id)).unwrap_or_default();
        let mut menu: bool = ctx.data(|d| d.get_temp(menu_id)).unwrap_or(false);
        let mut last: usize = ctx.data(|d| d.get_temp(last_id)).unwrap_or(self.brush);
        if self.kind() != ToolKind::Eraser {
            last = self.brush;
        }
        let b = Vec2::splat(30.0);
        // the whole menu bar of the desktop layout, under the ☰ button
        if menu {
            egui::TopBottomPanel::top("menu").show(ctx, |ui| self.menu_bar(ui));
        }
        let color = self.color();
        let erasing = self.tool == Tool::Brush && self.kind() == ToolKind::Eraser;
        let painting = self.tool == Tool::Brush && !erasing;
        let icon = if erasing { self.brushes[last.min(self.brushes.len() - 1)].brush.icon } else { self.brushes[self.brush].brush.icon };
        let bar = egui::TopBottomPanel::top("touch_bar")
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if sai_ui::icon_button(ui, b, menu, true, tr("Меню"), |p, r, c| {
                        for k in 0..3 {
                            let y = r.top() + r.height() * (0.2 + 0.3 * k as f32);
                            p.line_segment([Pos2::new(r.left() + 1.0, y), Pos2::new(r.right() - 1.0, y)], egui::Stroke::new(2.0_f32, c));
                        }
                    })
                    .clicked()
                    {
                        menu = !menu;
                    }
                    ui.separator();
                    let tools = [
                        ("select", tr("Выделение (M): Shift — добавить, Alt — вычесть"), Tool::Marquee),
                        ("lasso", tr("Лассо (L): Shift — добавить, Alt — вычесть"), Tool::Lasso),
                        ("wand", tr("Волшебная палочка (W): Shift — добавить, Alt — вычесть"), Tool::Wand),
                        ("bucket", tr("Заливка (Alt+Delete — залить выделенное)"), Tool::Fill),
                        ("text", tr("Текст: щелчок — новая надпись, по текстовому слою — правка"), Tool::Text),
                        ("move", tr("Перемещение слоя или выделенного (Ctrl + перетаскивание, Alt+стрелки)"), Tool::Move),
                        ("hand", tr("Рука (пробел)"), Tool::Hand),
                        ("picker", tr("Пипетка (Alt)"), Tool::Picker),
                    ];
                    for (g, tip, tool) in tools {
                        if sai_ui::icon_button(ui, b, self.tool == tool, true, tip, |p, r, c| sai_ui::glyph(p, r, c, g)).clicked() {
                            self.tool = tool;
                            pop = Pop::None;
                        }
                    }
                    // right side, from the edge inwards: colour, layers, eraser, brush
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        if sai_ui::icon_button(ui, b, pop == Pop::Color, true, tr("Цвет"), |p, r, _| {
                            p.circle_filled(r.center(), r.width() / 2.0, color);
                            p.circle_stroke(r.center(), r.width() / 2.0, egui::Stroke::new(1.5_f32, sai_ui::ink()));
                        })
                        .clicked()
                        {
                            pop = if pop == Pop::Color { Pop::None } else { Pop::Color };
                        }
                        if sai_ui::icon_button(ui, b, pop == Pop::Layers, true, tr("Слои"), |p, r, c| {
                            for k in 0..3 {
                                let q = Rect::from_min_size(r.min + Vec2::new(k as f32 * 2.0, k as f32 * 4.5), Vec2::new(r.width() - 4.0, r.height() * 0.45));
                                p.rect_filled(q, 1.0, sai_ui::gray(245));
                                p.rect_stroke(q, 1.0, egui::Stroke::new(1.3_f32, c));
                            }
                        })
                        .clicked()
                        {
                            pop = if pop == Pop::Layers { Pop::None } else { Pop::Layers };
                        }
                        ui.separator();
                        // a second tap on the chosen brush or eraser opens the brushes, as in Procreate
                        if sai_ui::icon_button(ui, b, erasing, true, tr("Ластик"), |p, r, c| sai_ui::glyph(p, r, c, "eraser")).clicked() {
                            if erasing {
                                pop = if pop == Pop::Brushes { Pop::None } else { Pop::Brushes };
                            } else {
                                self.tool = Tool::Brush;
                                self.brush = self.eraser_index();
                            }
                        }
                        if sai_ui::icon_button(ui, b, painting, true, tr("Инструменты"), |p, r, c| sai_ui::glyph(p, r, c, icon)).clicked() {
                            if painting {
                                pop = if pop == Pop::Brushes { Pop::None } else { Pop::Brushes };
                            } else {
                                self.tool = Tool::Brush;
                                if erasing && last < self.brushes.len() {
                                    self.brush = last;
                                }
                            }
                        }
                    });
                });
            })
            .response
            .rect;

        // the edge column: brush size, opacity, undo, redo
        let screen = ctx.screen_rect();
        let k = sai_ui::touch().max(1.0);
        let col_w = 30.0 * (1.0 + (k - 1.0) * 0.5);
        let bar_h = ((screen.height() - bar.bottom()) * 0.28).clamp(90.0, 240.0);
        let right = self.win.tools_right;
        let x = if right { screen.right() - col_w - 20.0 } else { screen.left() + 6.0 };
        let side = egui::Area::new(egui::Id::new("touch_side"))
            .order(egui::Order::Middle)
            .fixed_pos(Pos2::new(x, bar.bottom() + 40.0))
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).inner_margin(5.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    let n = self.brushes.len();
                    let i = if self.tool == Tool::Brush { self.brush } else { last.min(n - 1) };
                    let params = &mut self.brushes[i].brush.params;
                    // up to 500 px here; the brushes panel goes further
                    let (lo, hi) = (SIZE_RANGES[0].1, 500.0f32.max(params.size));
                    let mut s = params.size;
                    let text = if s < 10.0 { format!("{} {s:.1}", tr("Размер")) } else { format!("{} {s:.0}", tr("Размер")) };
                    if vbar(ui, &mut s, lo, hi, true, &text, Vec2::new(col_w, bar_h)).changed() {
                        let step = if s < 10.0 { 0.1 } else if s < 100.0 { 0.5 } else { 1.0 };
                        params.size = ((s / step).round() * step).clamp(lo, hi);
                    }
                    let mut d = params.density;
                    let text = format!("{} {:.0}%", tr("Плотность"), d * 100.0);
                    if vbar(ui, &mut d, 0.0, 1.0, false, &text, Vec2::new(col_w, bar_h)).changed() {
                        params.density = (d * 100.0).round() / 100.0;
                    }
                    let ub = Vec2::splat(col_w - 6.0);
                    if sai_ui::icon_button(ui, ub, false, self.doc.can_undo(), &keys::hint(tr("Отменить (Ctrl+Z)")), |p, r, c| sai_ui::glyph(p, r, c, "undo")).clicked() {
                        self.undo();
                    }
                    if sai_ui::icon_button(ui, ub, false, self.doc.can_redo(), &keys::hint(tr("Повторить (Ctrl+Y)")), |p, r, c| sai_ui::glyph(p, r, c, "redo")).clicked() {
                        self.redo();
                    }
                    // pen pressure of the last stroke, as the pen reported it: shows at a glance
                    // that the Pencil's pressure arrives
                    let (r, _) = ui.allocate_exact_size(Vec2::new(col_w, 6.0), egui::Sense::hover());
                    let p = ui.painter();
                    p.rect_filled(r, 3.0, sai_ui::gray(215));
                    let level = self.last_raw.clamp(0.0, 1.0);
                    p.rect_filled(Rect::from_min_size(r.min, Vec2::new(r.width() * level, r.height())), 3.0, sai_ui::select_edge());
                });
            });
        let _ = side;

        // the open panel, at the edge on the side of the bar's buttons
        if pop != Pop::None {
            let top = bar.bottom() + 6.0;
            let base = if pop == Pop::Layers { 240.0 } else { 300.0 };
            let w = (base * (1.0 + (k - 1.0) * 0.6) + 12.0).min(screen.width() - 16.0);
            let x = if right { screen.left() + 8.0 } else { screen.right() - w - 8.0 };
            let x = if right { x } else { x.max(screen.left() + 8.0) };
            let area = egui::Area::new(egui::Id::new("touch_pop_area"))
                .order(egui::Order::Foreground)
                .fixed_pos(Pos2::new(x, top))
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_width(w - 12.0);
                        egui::ScrollArea::both().id_salt(("touch_pop_scroll", pop as u8)).max_height(screen.bottom() - top - 30.0).min_scrolled_height(screen.bottom() - top - 30.0).show(ui, |ui| match pop {
                            Pop::Brushes => self.left_panel(ui, false, true),
                            Pop::Layers => self.right_panel(ui, false, true),
                            Pop::Color => self.left_panel(ui, true, false),
                            Pop::None => {}
                        });
                    });
                });
            // a tap on the canvas closes it; a tap in its own menus and lists does not
            let tap = ctx.input(|i| if i.pointer.any_pressed() { i.pointer.interact_pos() } else { None });
            if let Some(p) = tap {
                let on_canvas = ctx.layer_id_at(p).is_none_or(|l| l.order == egui::Order::Background);
                if on_canvas && !area.response.rect.contains(p) && !bar.contains(p) {
                    pop = Pop::None;
                }
            }
        }
        ctx.data_mut(|d| {
            d.insert_temp(pop_id, pop);
            d.insert_temp(menu_id, menu);
            d.insert_temp(last_id, last);
        });
    }
}
