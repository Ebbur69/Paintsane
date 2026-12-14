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
    /// The tools of the bar's left side, on a phone where they do not fit in it.
    Tools,
    /// The menus, as a list (the ☰ button).
    Menu,
}

thread_local! {
    /// The brushes panel shows the chosen brush's settings instead of the library.
    static SETTINGS_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The layers panel hides the chosen layer's settings (mode, opacity, effects…).
    static LAYER_LIST_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The menu bar is drawn as a list in the tablet layout's menu panel.
    static MENU_LIST: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// The menu opened in that list (its label), or none: the list of menus.
    static MENU_OPEN: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// A menu's name without its keyboard letter: "File(F)" → "File".
fn menu_name(label: &str) -> &str {
    match label.rfind('(') {
        Some(i) if label.ends_with(')') && label.len() - i <= 4 => label[..i].trim_end(),
        _ => label,
    }
}

/// The frame of the menu bar: the bar itself, or in the tablet layout's menu panel a list.
pub(crate) fn menu_frame(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
    if MENU_LIST.with(|c| c.get()) {
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
            // rows a finger can hit, the whole width, as in Procreate's Actions
            ui.visuals_mut().button_frame = false;
            ui.spacing_mut().button_padding = Vec2::new(10.0, 9.0);
            ui.spacing_mut().interact_size.y = 38.0;
            ui.spacing_mut().item_spacing.y = 4.0;
            add(ui)
        });
    } else {
        egui::menu::bar(ui, add);
    }
}

/// A menu of the menu bar. In the tablet layout's list: a row that opens it, or, once open,
/// its items right in the list.
pub(crate) fn top_menu(ui: &mut egui::Ui, label: String, add: impl FnOnce(&mut egui::Ui)) {
    if !MENU_LIST.with(|c| c.get()) {
        ui.menu_button(label, add);
        return;
    }
    let open = MENU_OPEN.with(|m| m.borrow().clone());
    match open {
        Some(o) if o == label => add(ui),
        Some(_) => {}
        None => {
            let w = ui.available_width();
            let (r, resp) = ui.allocate_exact_size(Vec2::new(w, 40.0), egui::Sense::click());
            let p = ui.painter();
            if resp.hovered() {
                p.rect_filled(r, 6.0, sai_ui::gray(230));
            }
            p.text(r.left_center() + Vec2::new(10.0, 0.0), egui::Align2::LEFT_CENTER, menu_name(&label), egui::FontId::proportional(16.0), sai_ui::ink());
            p.text(r.right_center() - Vec2::new(10.0, 0.0), egui::Align2::RIGHT_CENTER, "›", egui::FontId::proportional(20.0), sai_ui::dim());
            if resp.clicked() {
                MENU_OPEN.with(|m| *m.borrow_mut() = Some(label));
            }
        }
    }
}

/// `left_panel` draws only the settings of the chosen brush (no groups, common tools, grid).
pub(crate) fn settings_only() -> bool {
    SETTINGS_ONLY.with(|c| c.get())
}

/// `right_panel` draws the layer buttons and list without the chosen layer's settings.
pub(crate) fn layer_list_only() -> bool {
    LAYER_LIST_ONLY.with(|c| c.get())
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
        let last_id = egui::Id::new("touch_last_brush");
        let mut pop: Pop = ctx.data(|d| d.get_temp(pop_id)).unwrap_or_default();
        let mut last: usize = ctx.data(|d| d.get_temp(last_id)).unwrap_or(self.brush);
        if self.kind() != ToolKind::Eraser {
            last = self.brush;
        }
        let color = self.color();
        let erasing = self.tool == Tool::Brush && self.kind() == ToolKind::Eraser;
        let painting = self.tool == Tool::Brush && !erasing;
        let icon = if erasing { self.brushes[last.min(self.brushes.len() - 1)].brush.icon } else { self.brushes[self.brush].brush.icon };
        // a phone: the bar's tools behind one button, panels as sheets from the bottom
        let phone = ctx.screen_rect().width() < 600.0;
        // smaller on a phone: the bar must hold its six buttons in a narrow screen
        let b = Vec2::splat(if phone { 22.0 } else { 30.0 });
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
        let bar = egui::TopBottomPanel::top("touch_bar")
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    if sai_ui::icon_button(ui, b, pop == Pop::Menu, true, tr("Меню"), |p, r, c| {
                        for k in 0..3 {
                            let y = r.top() + r.height() * (0.2 + 0.3 * k as f32);
                            p.line_segment([Pos2::new(r.left() + 1.0, y), Pos2::new(r.right() - 1.0, y)], egui::Stroke::new(2.0_f32, c));
                        }
                    })
                    .clicked()
                    {
                        pop = if pop == Pop::Menu { Pop::None } else { Pop::Menu };
                        MENU_OPEN.with(|m| *m.borrow_mut() = None);
                    }
                    ui.separator();
                    if phone {
                        // one button for them all, showing the tool in use
                        let g = tools.iter().find(|t| t.2 == self.tool).map_or("select", |t| t.0);
                        if sai_ui::icon_button(ui, b, pop == Pop::Tools || tools.iter().any(|t| t.2 == self.tool), true, tr("Инструменты"), |p, r, c| sai_ui::glyph(p, r, c, g)).clicked() {
                            pop = if pop == Pop::Tools { Pop::None } else { Pop::Tools };
                        }
                    } else {
                        for (g, tip, tool) in tools {
                            if sai_ui::icon_button(ui, b, self.tool == tool, true, tip, |p, r, c| sai_ui::glyph(p, r, c, g)).clicked() {
                                self.tool = tool;
                                pop = Pop::None;
                            }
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
        let col_w = if phone { 22.0 } else { 30.0 } * (1.0 + (k - 1.0) * 0.5);
        let bar_h = ((screen.height() - bar.bottom()) * if phone { 0.2 } else { 0.28 }).clamp(80.0, 240.0);
        let right = self.win.tools_right;
        let x = if right { screen.right() - col_w - 20.0 } else { screen.left() + 6.0 };
        let side = egui::Area::new(egui::Id::new("touch_side"))
            .order(egui::Order::Middle)
            .fixed_pos(Pos2::new(x, bar.bottom() + if phone { 16.0 } else { 40.0 }))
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

        // The open panel: a card at the edge under the bar's buttons, or on a phone a sheet from
        // the bottom (as Procreate Pocket). Its own title row; its contents scroll up and down
        // only, inside a width that fits them.
        let settings_id = egui::Id::new("touch_brush_settings");
        let layer_opts_id = egui::Id::new("touch_layer_options");
        let mut settings: bool = ctx.data(|d| d.get_temp(settings_id)).unwrap_or(false);
        let mut layer_opts: bool = ctx.data(|d| d.get_temp(layer_opts_id)).unwrap_or(false);
        if pop != Pop::Brushes {
            settings = false;
        }
        if pop != Pop::None {
            let grow = 1.0 + (k - 1.0) * 0.6;
            let base = match pop {
                Pop::Brushes => 330.0,
                Pop::Tools => 4.0 * 44.0,
                Pop::Menu => 300.0,
                _ => 270.0,
            };
            let room = screen.bottom() - bar.bottom();
            let (w, pos, pivot, max_h) = if phone {
                (screen.width(), screen.left_bottom(), egui::Align2::LEFT_BOTTOM, room * 0.55)
            } else {
                let w = (base * grow).min(screen.width() - 16.0);
                // the menu and tools under their buttons on the left, the rest on the right
                let left = matches!(pop, Pop::Menu | Pop::Tools) != right;
                let x = if left { screen.left() + 8.0 } else { screen.right() - w - 8.0 };
                (w, Pos2::new(x.max(screen.left() + 8.0), bar.bottom() + 6.0), egui::Align2::LEFT_TOP, room * 0.75)
            };
            let area = egui::Area::new(egui::Id::new("touch_pop_area"))
                .order(egui::Order::Foreground)
                .pivot(pivot)
                .fixed_pos(pos)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).rounding(if phone { 10.0 } else { 8.0 }).inner_margin(8.0).show(ui, |ui| {
                        let inner = w - 16.0;
                        ui.set_width(inner);
                        // title row: back (in a brush's settings), name, close
                        ui.horizontal(|ui| {
                            let menu_open = MENU_OPEN.with(|m| m.borrow().clone()).filter(|_| pop == Pop::Menu);
                            if (settings || menu_open.is_some()) && ui.add(egui::Button::new(egui::RichText::new("‹").size(22.0)).frame(false)).clicked() {
                                settings = false;
                                MENU_OPEN.with(|m| *m.borrow_mut() = None);
                            }
                            let title = match pop {
                                Pop::Brushes if settings => self.brushes[self.brush].title(),
                                Pop::Brushes => tr("Кисти").to_string(),
                                Pop::Layers => tr("Слои").to_string(),
                                Pop::Color => tr("Цвет").to_string(),
                                Pop::Tools => tr("Инструменты").to_string(),
                                Pop::Menu => menu_open.as_deref().map_or_else(|| tr("Меню").to_string(), |l| menu_name(l).to_string()),
                                Pop::None => String::new(),
                            };
                            ui.label(egui::RichText::new(title).strong().size(15.0));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.add(egui::Button::new(egui::RichText::new("×").size(22.0)).frame(false)).clicked() {
                                    pop = Pop::None;
                                }
                                if pop == Pop::Layers && ui.selectable_label(layer_opts, tr("Свойства…")).clicked() {
                                    layer_opts = !layer_opts;
                                }
                            });
                        });
                        ui.separator();
                        let h = max_h - 60.0;
                        egui::ScrollArea::vertical().id_salt(("touch_pop_scroll", pop as u8, settings)).max_height(h).min_scrolled_height(h).auto_shrink([false, true]).show(ui, |ui| {
                            ui.set_width(inner - 10.0);
                            match pop {
                                Pop::Brushes if settings => {
                                    SETTINGS_ONLY.with(|c| c.set(true));
                                    self.left_panel(ui, false, true);
                                    SETTINGS_ONLY.with(|c| c.set(false));
                                }
                                Pop::Brushes => {
                                    if self.brush_library(ui, inner - 10.0) {
                                        settings = true;
                                    }
                                }
                                Pop::Layers => {
                                    LAYER_LIST_ONLY.with(|c| c.set(!layer_opts));
                                    self.right_panel(ui, false, true);
                                    LAYER_LIST_ONLY.with(|c| c.set(false));
                                }
                                Pop::Color => self.left_panel(ui, true, false),
                                Pop::Tools => {
                                    ui.horizontal_wrapped(|ui| {
                                        for (g, tip, tool) in tools {
                                            if sai_ui::icon_button(ui, Vec2::splat(34.0), self.tool == tool, true, tip, |p, r, c| sai_ui::glyph(p, r, c, g)).clicked() {
                                                self.tool = tool;
                                                pop = Pop::None;
                                            }
                                        }
                                    });
                                }
                                Pop::Menu => {
                                    MENU_LIST.with(|c| c.set(true));
                                    self.menu_bar(ui);
                                    MENU_LIST.with(|c| c.set(false));
                                }
                                Pop::None => {}
                            }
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
            d.insert_temp(settings_id, settings);
            d.insert_temp(layer_opts_id, layer_opts);
        });
        ctx.data_mut(|d| {
            d.insert_temp(pop_id, pop);
            d.insert_temp(last_id, last);
        });
    }

    /// The brushes as a library, as in Procreate: the groups in a narrow column on the left, the
    /// group's brushes as a list on the right. A tap picks a brush; a tap on the chosen one opens
    /// its settings (returns true then).
    fn brush_library(&mut self, ui: &mut egui::Ui, width: f32) -> bool {
        // the group of the brush in use, when the brush changed elsewhere
        if self.tab_brush != self.brush {
            self.tab_brush = self.brush;
            if let Some(b) = self.brushes.get(self.brush) {
                self.tool_group = b.group.min(self.tool_groups.len().saturating_sub(1));
            }
        }
        let k = sai_ui::touch().max(1.0);
        let row_h = 34.0 * (1.0 + (k - 1.0) * 0.5);
        let mut open = false;
        let groups = self.tool_groups.clone();
        let gw = (width * 0.3).clamp(64.0, 120.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(gw);
                for (g, name) in groups.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(gw, row_h * 0.9), egui::Sense::click());
                    let on = self.tool_group == g;
                    if on {
                        ui.painter().rect_filled(r, 6.0, sai_ui::select_bg());
                    }
                    ui.painter().with_clip_rect(r.shrink(4.0)).text(r.left_center() + Vec2::new(8.0, 0.0), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(13.0), sai_ui::ink());
                    if resp.clicked() {
                        self.tool_group = g;
                    }
                }
            });
            ui.separator();
            ui.vertical(|ui| {
                let bw = ui.available_width();
                ui.set_width(bw);
                let shown: Vec<usize> = (0..self.brushes.len()).filter(|&i| self.brushes[i].group == self.tool_group).collect();
                for i in shown {
                    let tool = &self.brushes[i];
                    let (title, extra, icon, enabled, size) = (tool.title(), tool.extra.clone(), tool.icon, tool.enabled, tool.params.size);
                    let (r, resp) = ui.allocate_exact_size(Vec2::new(bw, row_h), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
                    let chosen = self.tool == Tool::Brush && self.brush == i;
                    let p = ui.painter();
                    if chosen {
                        p.rect_filled(r, 6.0, sai_ui::select_bg());
                        p.rect_stroke(r.shrink(0.5), 6.0, egui::Stroke::new(1.0_f32, sai_ui::select_edge()));
                    }
                    let ink = if enabled { sai_ui::ink() } else { sai_ui::dim() };
                    let ic = Rect::from_center_size(r.left_center() + Vec2::new(row_h / 2.0, 0.0), Vec2::splat(row_h * 0.55));
                    sai_ui::glyph(p, ic, ink, icon);
                    let text_x = r.left() + row_h + 2.0;
                    let size_txt = if size < 10.0 { format!("{size:.1}") } else { format!("{size:.0}") };
                    let clip = Rect::from_min_max(Pos2::new(text_x, r.top()), Pos2::new(r.right() - 40.0, r.bottom()));
                    let pc = p.with_clip_rect(clip);
                    if extra.is_empty() {
                        pc.text(Pos2::new(text_x, r.center().y), egui::Align2::LEFT_CENTER, &title, egui::FontId::proportional(14.0), ink);
                    } else {
                        pc.text(Pos2::new(text_x, r.center().y - 1.0), egui::Align2::LEFT_BOTTOM, &title, egui::FontId::proportional(14.0), ink);
                        pc.text(Pos2::new(text_x, r.center().y + 1.0), egui::Align2::LEFT_TOP, &extra, egui::FontId::proportional(11.0), sai_ui::dim());
                    }
                    p.text(r.right_center() - Vec2::new(8.0, 0.0), egui::Align2::RIGHT_CENTER, size_txt, egui::FontId::proportional(11.0), sai_ui::dim());
                    if resp.clicked() {
                        if chosen {
                            open = true;
                        } else {
                            self.tool = Tool::Brush;
                            self.brush = i;
                        }
                    }
                }
            });
        });
        open
    }
}
