//! Таймлайн и анимация как в Clip Studio Paint: меню «Анимация», окно «Таймлайн» (дорожки папок
//! анимации, кадры, проигрывание, Onion skin), вывод в GIF, APNG, PNG-кадры и видео (ffmpeg).

use crate::i18n::{tr, trf};
use crate::{files, menu_icons, sai_ui, PaintApp};
use eframe::egui::{self, Color32, Pos2, Rect, Vec2};
use paint_core::anim::AnimTrack;
use paint_core::layer::Layer;
use std::path::PathBuf;
use web_time::Instant;

/// Состояние проигрывания и окна.
#[derive(Default)]
pub struct TimelineUi {
    pub show: bool,
    /// Идёт проигрывание: с какого мгновения и с какого кадра.
    pub playing: Option<(Instant, u32)>,
    pub onion_settings: bool,
    pub ffmpeg: Option<bool>,
    /// Скопированный cel: папка анимации и имя слоя.
    pub copied_cel: Option<(Vec<usize>, String)>,
    /// Скопированный ключ марионетки: положение каждой булавки.
    pub copied_pose: Option<Vec<paint_core::puppet::PinPose>>,
    /// A video being coded in the browser, a few frames each frame of the program.
    pub video: Option<VideoJob>,
    /// The sound track, and the name of one the browser is still decoding.
    pub audio: Option<crate::audio::Track>,
    pub audio_loading: Option<String>,
    /// The frame shown last while playing (to start the sound again when it loops).
    pub audio_last: Option<u32>,
}

/// A video coded by the browser (`web::video`): the frames still to send, then the file.
pub struct VideoJob {
    pub path: PathBuf,
    /// The frames in play order, and how many are sent.
    pub order: Vec<u32>,
    pub at: usize,
    pub fps: u32,
    /// The frame size (even: H.264 needs it).
    pub size: (u32, u32),
    /// The frame shown before, put back when done.
    pub keep: u32,
    pub finishing: bool,
    /// The coded picture, kept while the sound is coded.
    pub picture: Option<(Vec<Vec<u8>>, Vec<bool>, Vec<u8>)>,
}

/// Что сделать с дорожкой по итогам кадра окна.
enum TrackCmd {
    /// Метка cel: кадр, cel (`Some("")` — пустой кадр) или убрать (`None`).
    Key(Vec<usize>, u32, Option<String>),
    NewCel,
    /// Перенести метку папки анимации из кадра в кадр (`true` — копировать).
    MoveKey(Vec<usize>, u32, u32, bool),
    /// Копия cel как новый слой в кадр.
    PasteCel(Vec<usize>, u32),
    /// Марионетка: поставить ключ всех булавок в кадр.
    PoseKey(Vec<usize>, u32),
    PoseRemove(Vec<usize>, u32),
    PoseMove(Vec<usize>, u32, u32, bool),
    PosePaste(Vec<usize>, u32),
    /// Hold the drawing in a frame longer or shorter by so many frames.
    Hold(Vec<usize>, u32, i32),
    /// Show a cel in every frame: as the background (`false`) or the foreground (`true`);
    /// `None` — no longer.
    Always(Vec<usize>, Option<String>, bool),
    /// A suggested in-between after the drawing of this frame.
    Inbetween(Vec<usize>, u32),
}

/// The drawing in frame `f` has a drawing after it (an in-between can go between them).
fn has_next_drawing(track: &paint_core::anim::AnimTrack, f: u32) -> bool {
    track.key_at(f).is_some_and(|(k, c)| !c.is_empty() && track.keys.range(k + 1..).next().is_some_and(|(_, n)| !n.is_empty()))
}

/// Пути слоёв-марионеток (сверху вниз).
fn puppet_layers(layers: &[Layer], prefix: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
    for (i, l) in layers.iter().enumerate().rev() {
        prefix.push(i);
        if l.puppet.is_some() {
            out.push(prefix.clone());
        } else if let Some(c) = &l.children {
            puppet_layers(c, prefix, out);
        }
        prefix.pop();
    }
}

/// Пути папок анимации (сверху вниз, как в списке слоёв).
fn anim_folders(layers: &[Layer], prefix: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
    for (i, l) in layers.iter().enumerate().rev() {
        prefix.push(i);
        if l.anim.is_some() {
            out.push(prefix.clone());
        } else if let Some(c) = &l.children {
            anim_folders(c, prefix, out);
        }
        prefix.pop();
    }
}

const EXPORTS: [(&str, &str); 5] = [("GIF…", "gif"), ("APNG…", "png"), ("PNG-кадры…", "png"), ("Видео MP4 (ffmpeg)…", "mp4"), ("Спрайт-лист…", "png")];

impl PaintApp {
    /// Папка анимации, в которой выбранный слой (или она сама).
    fn current_anim_folder(&self) -> Option<Vec<usize>> {
        let p = &self.selected;
        if self.doc.layer(p).is_some_and(|l| l.anim.is_some()) {
            return Some(p.clone());
        }
        let parent = &p[..p.len().checked_sub(1)?];
        self.doc.layer(parent).filter(|l| l.anim.is_some()).map(|_| parent.to_vec())
    }

    /// Play, or stop playing.
    pub(crate) fn toggle_play(&mut self) {
        self.timeline.playing = match self.timeline.playing {
            Some(_) => None,
            None => {
                let t = &self.doc.timeline;
                let f = if t.frame < t.start || t.frame >= t.end { t.start } else { t.frame };
                self.doc.timeline.enabled = true;
                Some((Instant::now(), f))
            }
        };
        match self.timeline.playing {
            Some((_, f)) => {
                self.audio_at(f, false);
                self.timeline.audio_last = Some(f);
            }
            None => self.audio_stop(),
        }
    }

    /// The frame before or after (round the play range when it loops).
    pub(crate) fn step_frame(&mut self, delta: i32) {
        let t = &self.doc.timeline;
        let (start, end) = (t.start, t.end.max(t.start));
        let f = t.frame as i64 + delta as i64;
        let f = if t.looped && f > end as i64 { start as i64 } else if t.looped && f < start as i64 { end as i64 } else { f.clamp(0, t.frames.saturating_sub(1) as i64) };
        self.timeline.playing = None;
        self.set_frame(f as u32);
    }

    /// The flip bar at the foot of the canvas (with the timeline on and an animation folder):
    /// drag along it with a finger or the pencil to riffle through the frames like a flip book,
    /// buttons for the frame before, after, and play.
    pub(crate) fn flip_strip(&mut self, ctx: &egui::Context) {
        let t = &self.doc.timeline;
        if !t.enabled || self.timeline.video.is_some() {
            return;
        }
        let mut folders = Vec::new();
        anim_folders(&self.doc.layers, &mut Vec::new(), &mut folders);
        if folders.is_empty() {
            return;
        }
        let (frames, cur, start, end) = (t.frames.max(1), t.frame, t.start, t.end.max(t.start));
        let playing = self.timeline.playing.is_some();
        let mut go = None;
        let (mut back, mut fwd, mut play) = (false, false, false);
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("flip_strip"))
            .anchor(egui::Align2::CENTER_BOTTOM, Vec2::new(0.0, -62.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let big = Vec2::new(36.0, 30.0) * sai_ui::touch().max(1.0);
                        back = ui.add_sized(big, egui::Button::new("◀")).on_hover_text(tr("Предыдущий кадр")).clicked();
                        play = ui.add_sized(big, egui::Button::new(if playing { "⏸" } else { "▶" })).on_hover_text(tr("Проиграть / стоп")).clicked();
                        fwd = ui.add_sized(big, egui::Button::new("▶|")).on_hover_text(tr("Следующий кадр")).clicked();
                        // the riffle bar: each frame a slice; dragging across shows them in turn
                        let w = (screen.width() * 0.4).clamp(160.0, 520.0);
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, big.y), egui::Sense::click_and_drag());
                        let p = ui.painter();
                        p.rect_filled(rect, 4.0, sai_ui::gray(235));
                        let cw = rect.width() / frames as f32;
                        for f in 0..frames {
                            let r = Rect::from_min_size(Pos2::new(rect.left() + cw * f as f32, rect.top()), Vec2::new(cw, rect.height()));
                            if f < start || f > end {
                                p.rect_filled(r, 0.0, sai_ui::gray(205));
                            }
                            if cw >= 4.0 && f > 0 {
                                p.line_segment([r.left_top() + Vec2::new(0.0, 6.0), r.left_bottom() - Vec2::new(0.0, 6.0)], egui::Stroke::new(1.0_f32, sai_ui::gray(190)));
                            }
                        }
                        let x = rect.left() + cw * (cur as f32 + 0.5);
                        p.rect_filled(Rect::from_center_size(Pos2::new(x, rect.center().y), Vec2::new(cw.max(4.0), rect.height())), 2.0, Color32::from_rgb(120, 150, 230));
                        p.text(rect.right_center() - Vec2::new(6.0, 0.0), egui::Align2::RIGHT_CENTER, format!("{}/{}", cur + 1, frames), egui::FontId::proportional(11.0), sai_ui::gray(60));
                        if let Some(pos) = resp.interact_pointer_pos().filter(|_| resp.clicked() || resp.dragged()) {
                            let f = ((pos.x - rect.left()) / cw).floor().clamp(0.0, (frames - 1) as f32) as u32;
                            if f != cur {
                                go = Some(f);
                            }
                        }
                        resp.on_hover_text(tr("Дорожка кадров: проведите по ней пальцем или пером, чтобы листать кадры"));
                    });
                });
            });
        if back {
            self.step_frame(-1);
        }
        if fwd {
            self.step_frame(1);
        }
        if play {
            self.toggle_play();
        }
        if let Some(f) = go {
            self.timeline.playing = None;
            self.set_frame(f);
        }
    }

    /// Перейти к кадру: показать его, выбрать его cel в папке выбранного слоя.
    pub(crate) fn set_frame(&mut self, f: u32) {
        let t = &mut self.doc.timeline;
        t.frame = f.min(t.frames.saturating_sub(1));
        let f = t.frame;
        if let Some(folder) = self.current_anim_folder() {
            if let Some(l) = self.doc.layer(&folder) {
                let cel = l.anim.as_ref().and_then(|a| a.cel_at(f)).map(str::to_string);
                if let Some(i) = cel.and_then(|c| l.children.as_ref()?.iter().position(|x| x.name == c)) {
                    let mut p = folder.clone();
                    p.push(i);
                    self.selected = p;
                }
            }
        }
        self.frame_changed();
        // stepping or scrubbing: the sound of this frame
        if self.timeline.playing.is_none() && self.timeline.video.is_none() {
            self.audio_at(f, true);
        }
    }

    /// Кадр сменился: пересчитать только рисунок папок анимации и марионетки, не весь холст.
    fn frame_changed(&mut self) {
        match paint_core::document::anim_tiles(&self.doc.layers) {
            Some(keys) => self.invalidate(keys),
            None => self.refresh_all(),
        }
        self.refresh_puppets();
    }

    /// Новая папка анимации с первым cel «1» в кадре 0; таймлайн включается.
    pub(crate) fn new_anim_folder(&mut self) {
        let mut path = self.selected.clone();
        let index = path.pop().map_or(0, |i| i + 1);
        let mut folder = Layer::folder(tr("Анимация"), vec![Layer::new("1")]);
        let mut track = AnimTrack::default();
        track.keys.insert(self.doc.timeline.frame, "1".into());
        folder.anim = Some(Box::new(track));
        path.push(index);
        let keys = self.doc.insert_layer(&path, folder);
        path.push(0);
        self.selected = path;
        self.doc.timeline.enabled = true;
        self.after_structure(keys);
        self.refresh_all();
        self.timeline.show = true;
    }

    /// A suggested in-between: a new cel halfway to the next drawing (a frame is made when they
    /// sit side by side), both drawings moved to the middle and mixed, half see-through.
    fn make_inbetween(&mut self, folder: &[usize], f: u32) {
        let Some(l) = self.doc.layer(folder) else { return };
        let Some(mut track) = l.anim.as_deref().cloned() else { return };
        if !has_next_drawing(&track, f) {
            return;
        }
        let Some((ka, ca)) = track.key_at(f).map(|(k, c)| (k, c.to_string())) else { return };
        let Some((mut kb, cb)) = track.keys.range(ka + 1..).next().map(|(k, c)| (*k, c.clone())) else { return };
        let children = l.children.as_deref().unwrap_or(&[]);
        let pix = |n: &str| children.iter().find(|c| c.name == n).map(|c| c.pixels.clone());
        let (Some(pa), Some(pb)) = (pix(&ca), pix(&cb)) else { return };
        let names: Vec<String> = children.iter().map(|c| c.name.clone()).collect();
        let count = names.len();
        let mut n = count + 1;
        while names.contains(&n.to_string()) {
            n += 1;
        }
        let name = n.to_string();
        // side by side: room for one frame between them
        if kb - ka < 2 {
            track.hold(ka, 1);
            kb += 1;
            let t = &mut self.doc.timeline;
            if kb >= t.frames {
                let grow = t.end + 1 == t.frames;
                t.frames = kb + 1;
                if grow {
                    t.end = kb;
                }
            }
        }
        let m = ka + (kb - ka) / 2;
        let mut layer = Layer::new(&name);
        layer.pixels = paint_core::anim::inbetween(&pa, &pb, (m - ka) as f32 / (kb - ka) as f32);
        layer.opacity = 0.5;
        let mark = self.doc.history_mark();
        let mut at = folder.to_vec();
        at.push(count);
        let mut keys = self.doc.insert_layer(&at, layer);
        track.keys.insert(m, name);
        keys.extend(self.doc.set_anim(folder, Some(track)));
        self.doc.squash_since(mark);
        self.selected = at;
        self.after_structure(keys);
        self.refresh_all();
        self.dirty = true;
        self.set_frame(m);
        self.status = tr("Промежуточный кадр: обведите его и поднимите непрозрачность (или рисуйте поверх)").to_string();
    }

    /// Новый cel в текущей папке анимации — в текущий кадр.
    pub(crate) fn new_cel(&mut self) {
        let Some(folder) = self.current_anim_folder() else {
            self.status = tr("Сначала создайте папку анимации («Анимация → Новая папка анимации»)").to_string();
            return;
        };
        let Some(l) = self.doc.layer(&folder) else { return };
        let names: Vec<String> = l.children.as_deref().unwrap_or(&[]).iter().map(|c| c.name.clone()).collect();
        let mut n = names.len() + 1;
        while names.contains(&n.to_string()) {
            n += 1;
        }
        let name = n.to_string();
        let count = names.len();
        let mark = self.doc.history_mark();
        let mut at = folder.clone();
        at.push(count);
        let mut keys = self.doc.insert_layer(&at, Layer::new(&name));
        let f = self.doc.timeline.frame;
        let mut track = self.doc.layer(&folder).and_then(|l| l.anim.as_deref().cloned()).unwrap_or_default();
        track.keys.insert(f, name);
        keys.extend(self.doc.set_anim(&folder, Some(track)));
        // новый слой и метка — одна отмена
        self.doc.squash_since(mark);
        self.selected = at;
        self.after_structure(keys);
        self.refresh_all();
    }

    /// Поставить метку в кадр `f` дорожки `folder`: cel (`Some("")` — пустой кадр) или убрать (`None`).
    fn set_key(&mut self, folder: &[usize], f: u32, cel: Option<String>) {
        let mut track = self.doc.layer(folder).and_then(|l| l.anim.as_deref().cloned()).unwrap_or_default();
        match cel {
            Some(c) => {
                track.keys.insert(f, c);
            }
            None => {
                track.keys.remove(&f);
            }
        }
        let keys = self.doc.set_anim(folder, Some(track));
        self.invalidate(keys);
        self.dirty = true;
        self.set_frame(f);
    }

    /// Перенести метку дорожки `folder` из кадра `a` в `b` (`copy` — оставить и там).
    fn move_key(&mut self, folder: &[usize], a: u32, b: u32, copy: bool) {
        let mut track = self.doc.layer(folder).and_then(|l| l.anim.as_deref().cloned()).unwrap_or_default();
        let Some(c) = (if copy { track.keys.get(&a).cloned() } else { track.keys.remove(&a) }) else { return };
        track.keys.insert(b, c);
        let keys = self.doc.set_anim(folder, Some(track));
        self.invalidate(keys);
        self.dirty = true;
        self.set_frame(b);
    }

    /// Вставить скопированный cel в кадр `f`: копия слоя — новым cel папки, метка на него.
    fn paste_cel(&mut self, folder: &[usize], f: u32) {
        let Some((_, name)) = self.timeline.copied_cel.clone() else { return };
        let Some(i) = self.doc.layer(folder).and_then(|l| l.children.as_ref()?.iter().position(|c| c.name == name)) else { return };
        let mark = self.doc.history_mark();
        let mut src = folder.to_vec();
        src.push(i);
        let mut keys = self.doc.duplicate_layer(&src);
        let mut copy = src.clone();
        *copy.last_mut().unwrap_or(&mut 0) += 1;
        let Some(new_name) = self.doc.rename_layer(&copy, &name) else { return };
        let mut track = self.doc.layer(folder).and_then(|l| l.anim.as_deref().cloned()).unwrap_or_default();
        track.keys.insert(f, new_name);
        keys.extend(self.doc.set_anim(folder, Some(track)));
        // копия слоя и метка — одна отмена
        self.doc.squash_since(mark);
        self.selected = copy;
        self.after_structure(keys);
        self.dirty = true;
        self.set_frame(f);
    }

    /// Изменить ключи булавок марионетки `path` (одна отмена) и показать кадр заново.
    fn edit_pose(&mut self, path: &[usize], edit: impl FnOnce(&mut Vec<paint_core::puppet::Pin>, &mut std::collections::BTreeMap<u32, paint_core::puppet::MotionKey>)) {
        let Some(before) = self.doc.layer(path).and_then(|l| l.puppet.as_deref()).cloned() else { return };
        if let Some(pp) = self.doc.layer_mut(path).and_then(|l| l.puppet.as_deref_mut()) {
            edit(&mut pp.pins, &mut pp.motion);
        }
        self.doc.puppet_edited(path, before);
        self.dirty = true;
        self.refresh_puppets();
    }

    /// The browser's video: frames sent as long as its encoder keeps up, then the file.
    #[cfg(target_arch = "wasm32")]
    fn video_tick(&mut self, ctx: &egui::Context) {
        use crate::web::video;
        let Some(mut job) = self.timeline.video.take() else { return };
        ctx.request_repaint();
        let (state, err) = video::state();
        let fail = |app: &mut Self, job: &VideoJob, e: &str| {
            app.doc.timeline.frame = job.keep;
            let keys = app.doc.update_puppets();
            app.invalidate(keys);
            app.status = trf("Не удалось вывести анимацию: {0}", &[&e]);
        };
        match state.as_str() {
            "error" => return fail(self, &job, &err),
            "config" | "flush" => {}
            "ready" if !job.finishing => {
                let t0 = web_time::Instant::now();
                while job.at < job.order.len() && video::queue() < 4 && t0.elapsed().as_millis() < 30 {
                    let f = job.order[job.at];
                    self.doc.timeline.frame = f;
                    self.doc.update_puppets();
                    let full = self.doc.flatten_frame(f);
                    let (w, h) = job.size;
                    let dw = self.doc.width as usize;
                    // the even size: a column or row less where the canvas is odd
                    let rgba: Vec<u8> = if w as usize == dw && h == self.doc.height { full } else { (0..h as usize).flat_map(|y| full[y * dw * 4..(y * dw + w as usize) * 4].to_vec()).collect() };
                    let i = job.at as u32;
                    video::frame(&rgba, w, h, i, job.fps, i % (job.fps * 2) == 0);
                    job.at += 1;
                }
                self.status = trf("Видео: кадр {0} из {1}", &[&job.at, &job.order.len()]);
                if job.at >= job.order.len() {
                    video::finish();
                    job.finishing = true;
                }
            }
            "done" => {
                let (samples, keys, avcc) = video::take();
                if samples.is_empty() || avcc.is_empty() {
                    return fail(self, &job, "no video");
                }
                // with a sound track: the sound is coded next, from the first frame on
                if self.timeline.audio.is_some() && crate::web::audio::supports_aac() {
                    let from = job.order.first().copied().unwrap_or(0) as f32 / job.fps as f32;
                    crate::web::audio::encode(from, job.order.len() as f32 / job.fps as f32);
                    job.picture = Some((samples, keys, avcc));
                    self.status = tr("Видео: звук…").to_string();
                    self.timeline.video = Some(job);
                    return;
                }
                return self.video_write(job, (samples, keys, avcc), None);
            }
            _ if job.picture.is_some() => {
                let (st, _) = crate::web::audio::state();
                if st == "coded" || st == "error" {
                    let sound = (st == "coded").then(crate::web::audio::take_aac);
                    let picture = job.picture.take().unwrap_or_default();
                    return self.video_write(job, picture, sound);
                }
            }
            _ => {}
        }
        self.timeline.video = Some(job);
    }

    /// The finished video file: the picture, and the sound when there is one.
    #[cfg(target_arch = "wasm32")]
    fn video_write(&mut self, job: VideoJob, picture: (Vec<Vec<u8>>, Vec<bool>, Vec<u8>), sound: Option<(Vec<Vec<u8>>, Vec<u8>, u32, u16)>) {
        {
            {
                let (samples, keys, avcc) = picture;
                let n = samples.len();
                let track = paint_formats::mp4::Track {
                    kind: paint_formats::mp4::Kind::Avc { width: job.size.0 as u16, height: job.size.1 as u16, avcc },
                    timescale: job.fps * 1000,
                    durations: vec![1000; n],
                    keys,
                    samples,
                };
                let mut tracks = vec![track];
                if let Some((frames, config, rate, channels)) = sound.filter(|s| !s.0.is_empty() && !s.1.is_empty()) {
                    let k = frames.len();
                    tracks.push(paint_formats::mp4::Track { kind: paint_formats::mp4::Kind::Aac { channels, rate, config }, timescale: rate, durations: vec![1024; k], keys: vec![true; k], samples: frames });
                }
                let bytes = paint_formats::mp4::write(&tracks);
                crate::web::download(&job.path, &bytes);
                self.doc.timeline.frame = job.keep;
                let keys = self.doc.update_puppets();
                self.invalidate(keys);
                self.status = trf("Анимация выведена ({0} кадров): {1}", &[&n, &job.path.display()]);
            }
        }
    }

    /// Open a sound file as the animation's sound track.
    pub(crate) fn load_audio(&mut self, path: &std::path::Path) {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let bytes = match paint_core::fs::read(path) {
            Ok(b) => b,
            Err(e) => {
                self.status = trf("Звук не открылся: {0}", &[&e]);
                return;
            }
        };
        #[cfg(target_arch = "wasm32")]
        {
            crate::web::audio::load(&bytes);
            self.timeline.audio_loading = Some(name);
        }
        #[cfg(not(target_arch = "wasm32"))]
        match crate::audio::read_wav(&bytes) {
            Some((samples, rate)) => {
                self.timeline.audio = Some(crate::audio::Track { name, seconds: samples.len() as f32 / rate, peaks: crate::audio::peaks_of(&samples, rate) });
                self.status = tr("Звук открыт: волна видна на таймлайне (играет он в браузере и на iPad)").to_string();
            }
            None => self.status = tr("Здесь открываются только файлы WAV; в браузере и на iPad — и MP3, M4A, OGG").to_string(),
        }
    }

    /// The browser decoding a sound: take it when ready.
    fn audio_tick(&mut self, ctx: &egui::Context) {
        let Some(_name) = self.timeline.audio_loading.as_ref() else { return };
        #[cfg(target_arch = "wasm32")]
        {
            let (st, err) = crate::web::audio::state();
            match st.as_str() {
                "loading" => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
                "ready" => {
                    let name = self.timeline.audio_loading.take().unwrap_or_default();
                    if let Some((seconds, peaks)) = crate::web::audio::decoded() {
                        self.timeline.audio = Some(crate::audio::Track { name, seconds, peaks });
                        self.status = tr("Звук открыт").to_string();
                    }
                }
                _ => {
                    self.timeline.audio_loading = None;
                    self.status = trf("Звук не открылся: {0}", &[&err]);
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = ctx;
    }

    /// Sound from frame `f`: to the end while playing, else a frame's blip (lip sync by ear).
    fn audio_at(&mut self, f: u32, blip: bool) {
        if self.timeline.audio.is_none() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            let fps = self.doc.timeline.fps.max(1) as f32;
            crate::web::audio::play(f as f32 / fps, if blip { 1.5 / fps } else { 0.0 });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (f, blip);
    }

    fn audio_stop(&mut self) {
        self.timeline.audio_last = None;
        #[cfg(target_arch = "wasm32")]
        crate::web::audio::stop();
    }

    pub(crate) fn audio_clear(&mut self) {
        self.audio_stop();
        self.timeline.audio = None;
        #[cfg(target_arch = "wasm32")]
        crate::web::audio::clear();
    }

    /// Проигрывание: следующий кадр по времени.
    pub(crate) fn timeline_tick(&mut self, ctx: &egui::Context) {
        #[cfg(target_arch = "wasm32")]
        self.video_tick(ctx);
        self.audio_tick(ctx);
        let Some((t0, f0)) = self.timeline.playing else { return };
        let t = &self.doc.timeline;
        let fps = t.fps.max(1);
        let order = t.play_order();
        let base = order.iter().position(|&x| x == f0).unwrap_or(0) as u64;
        let passed = (t0.elapsed().as_secs_f64() * fps as f64) as u64;
        let f = match t.frame_after(base + passed) {
            Some(f) => f,
            None => {
                self.timeline.playing = None;
                *order.last().unwrap_or(&t.end)
            }
        };
        // the sound goes on with the frames: again from the start when it loops round; not
        // backwards (forth and back plays it only going forth)
        let pingpong = t.pingpong;
        if self.timeline.playing.is_none() {
            self.audio_stop();
        } else if self.timeline.audio.is_some() {
            let last = self.timeline.audio_last;
            if last.is_some_and(|l| f < l) {
                self.audio_stop();
                if !pingpong || f == order[0] {
                    self.audio_at(f, false);
                }
            }
            self.timeline.audio_last = Some(f);
        }
        // прошлый кадр ещё не показан целиком — подождать, а потом перескочить по времени:
        // каждый показанный кадр целый, без «волн» (на медленной машине кадры пропускаются)
        if f != self.doc.timeline.frame && self.visible_pending() {
            ctx.request_repaint();
            return;
        }
        if f != self.doc.timeline.frame {
            self.doc.timeline.frame = f;
            self.frame_changed();
        }
        if self.timeline.playing.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(0.5 / fps as f64));
        }
    }

    /// Меню «Анимация».
    pub(crate) fn anim_menu(&mut self, ui: &mut egui::Ui) {
        crate::touch::top_menu(ui, tr("Анимация").to_string(), |ui| {
            if ui.add(menu_icons::button("Новая папка анимации")).clicked() {
                self.new_anim_folder();
                ui.close_menu();
            }
            if ui.add(menu_icons::button("Новый кадр (cel)")).clicked() {
                self.new_cel();
                ui.close_menu();
            }
            ui.separator();
            let mut on = self.doc.timeline.enabled;
            if ui.checkbox(&mut on, tr("Включить таймлайн")).changed() {
                self.doc.timeline.enabled = on;
                self.refresh_all();
                self.dirty = true;
            }
            if ui.checkbox(&mut self.timeline.show, tr("Окно «Таймлайн»")).changed() {
                ui.close_menu();
            }
            let mut onion = self.doc.timeline.onion_on;
            if ui.checkbox(&mut onion, tr("Калька")).changed() {
                self.doc.timeline.onion_on = onion;
                self.refresh_all();
            }
            if ui.button(tr("Настройки Onion skin…")).clicked() {
                self.timeline.onion_settings = true;
                ui.close_menu();
            }
            ui.separator();
            crate::touch::sub_menu(ui, menu_icons::label("Вывод анимации"), |ui| {
                #[cfg(target_arch = "wasm32")]
                let ffmpeg = *self.timeline.ffmpeg.get_or_insert_with(crate::web::video::supported);
                #[cfg(not(target_arch = "wasm32"))]
                let ffmpeg = *self.timeline.ffmpeg.get_or_insert_with(paint_formats::anim_export::has_ffmpeg);
                for (k, (label, _)) in EXPORTS.iter().enumerate() {
                    let enabled = k != 3 || ffmpeg;
                    // in the browser the video is the browser's own, no ffmpeg
                    let label = if k == 3 && cfg!(target_arch = "wasm32") { "Видео MP4…" } else { label };
                    let r = ui.add_enabled(enabled, egui::Button::new(tr(label)));
                    let r = if enabled { r } else { r.on_disabled_hover_text(tr("Нужен ffmpeg: установите его и перезапустите программу")) };
                    if r.clicked() {
                        let path = self.anim_export_default(k as u8);
                        if !self.native_dialog(files::Ask::AnimExport(k as u8), &path) {
                            self.export_fallback(files::Ask::AnimExport(k as u8), path);
                        }
                        ui.close_menu();
                    }
                }
            });
        });
    }

    pub(crate) fn anim_export_default(&self, kind: u8) -> PathBuf {
        let ext = EXPORTS[kind.min(4) as usize].1;
        let base = self.file.clone().unwrap_or_else(|| paint_core::fs::current_dir().unwrap_or_default().join("animation"));
        let suffix = if kind == 1 { "apng.png".to_string() } else { ext.to_string() };
        base.with_extension(suffix)
    }

    pub(crate) fn run_anim_export(&mut self, kind: u8, path: PathBuf) {
        use paint_formats::anim_export as ex;
        if self.too_big_for_whole() {
            return;
        }
        let t = self.doc.timeline.clone();
        let (w, h) = (self.doc.width, self.doc.height);
        // GIF, APNG and video play in the timeline's order (forth and back too); frames and
        // sprite sheets are the range as it is
        let order: Vec<u32> = if matches!(kind, 0 | 1 | 3) { t.play_order() } else { (t.start..=t.end.max(t.start)).collect() };
        let n = order.len();
        let keep = self.doc.timeline.frame;
        // Спрайт-лист: размер атласа проверяем до рендера кадров (защита памяти).
        if kind == 4 {
            let cols = ((n as f64).sqrt().ceil() as usize).max(1);
            let rows = n.div_ceil(cols);
            let (aw, ah) = (cols * w as usize, rows * h as usize);
            if (aw as u64) * (ah as u64) > (1u64 << 29) {
                self.status = trf("Спрайт-лист {0}×{1} слишком велик: нужно больше 2 ГБ памяти разом", &[&aw, &ah]);
                return;
            }
        }
        // in the browser, video is coded by the browser over the next frames
        #[cfg(target_arch = "wasm32")]
        if kind == 3 {
            let (vw, vh) = (w & !1, h & !1);
            if vw == 0 || vh == 0 {
                return;
            }
            crate::web::video::start(vw, vh, t.fps.max(1) as u32);
            self.timeline.video = Some(VideoJob { path, order, at: 0, fps: t.fps.max(1) as u32, size: (vw, vh), keep, finishing: false, picture: None });
            self.status = tr("Видео: подготовка…").to_string();
            return;
        }
        let doc = &mut self.doc;
        // у марионеток пиксели — кадр таймлайна: пересчитать для каждого кадра
        let frames = order.into_iter().map(|f| {
            doc.timeline.frame = f;
            doc.update_puppets();
            doc.flatten_frame(f)
        });
        let res = match kind {
            0 => ex::gif(&path, w, h, t.fps, t.looped, frames).map(|_| path.display().to_string()),
            1 => ex::apng_stream(&path, w, h, t.fps, t.looped, n, frames).map(|_| path.display().to_string()),
            2 => ex::png_sequence(&path, w, h, frames).map(|v| v.first().map_or(String::new(), |p| p.display().to_string())),
            3 => ex::video(&path, w, h, t.fps, frames).map(|_| path.display().to_string()),
            _ => {
                let json = path.with_extension("json");
                ex::sprite_sheet(&path, &json, w, h, 0, 0, t.fps, t.start, frames).map(|(aw, ah, _)| format!("{aw}×{ah} px: {} + {}", path.display(), json.display()))
            },
        };
        self.doc.timeline.frame = keep;
        let keys = self.doc.update_puppets();
        self.invalidate(keys);
        self.status = match res {
            Ok(p) if kind == 4 => trf("Спрайт-лист выведен: {0}", &[&p]),
            Ok(p) => trf("Анимация выведена ({0} кадров): {1}", &[&n, &p]),
            Err(e) if kind == 4 => trf("Не удалось вывести спрайт-лист: {0}", &[&e]),
            Err(e) => trf("Не удалось вывести анимацию: {0}", &[&e]),
        };
    }

    /// Окно «Таймлайн» и настройки Onion skin.
    pub(crate) fn timeline_window(&mut self, ctx: &egui::Context) {
        self.timeline_tick(ctx);
        if self.timeline.onion_settings {
            let mut open = true;
            let mut changed = false;
            egui::Window::new(tr("Настройки Onion skin")).open(&mut open).resizable(false).show(ctx, |ui| {
                let o = &mut self.doc.timeline.onion;
                changed |= ui.add(egui::Slider::new(&mut o.before, 0..=10).text(tr("кадров до"))).changed();
                changed |= ui.add(egui::Slider::new(&mut o.after, 0..=10).text(tr("кадров после"))).changed();
                changed |= ui.add(egui::Slider::new(&mut o.opacity, 0.0..=1.0).text(tr("непрозрачность"))).changed();
                changed |= ui.add(egui::Slider::new(&mut o.step, 0.0..=0.5).text(tr("ослабление на кадр"))).changed();
                changed |= ui.checkbox(&mut o.tint, tr("Окрашивать")).changed();
                ui.horizontal(|ui| {
                    ui.label(tr("до"));
                    changed |= ui.color_edit_button_srgb(&mut o.color_before).changed();
                    ui.label(tr("после"));
                    changed |= ui.color_edit_button_srgb(&mut o.color_after).changed();
                });
            });
            if !open {
                self.timeline.onion_settings = false;
            }
            if changed {
                self.refresh_all();
                self.dirty = true;
            }
        }
        if !self.timeline.show {
            return;
        }
        // во вкладке стыкуемых панелей — там и рисуется
        if self.win.dock && !self.win.panels_hidden && self.dock.find_tab(&crate::dock::Tab::Timeline).is_some() {
            return;
        }
        let mut open = true;
        egui::Window::new(tr("Таймлайн")).id(egui::Id::new("timeline")).open(&mut open).default_width(640.0).default_pos([440.0, 600.0]).resizable(true).show(ctx, |ui| self.timeline_panel(ui));
        if !open {
            self.timeline.show = false;
        }
    }

    /// Содержимое таймлайна: в своём окне или во вкладке.
    pub(crate) fn timeline_panel(&mut self, ui: &mut egui::Ui) {
        let mut folders = Vec::new();
        anim_folders(&self.doc.layers, &mut Vec::new(), &mut folders);
        let mut go: Option<u32> = None;
        let mut puppets = Vec::new();
        puppet_layers(&self.doc.layers, &mut Vec::new(), &mut puppets);
        let mut cmd: Option<TrackCmd> = None;
        let mut copy_cel = None;
        let mut copy_pose = None;
        let mut select: Option<Vec<usize>> = None;
        let mut settings_changed = false;
        let mut play_toggle = false;
        let (mut pick_audio, mut drop_audio) = (false, false);
        let mut body = |ui: &mut egui::Ui| {
            let t = &mut self.doc.timeline;
            let playing = self.timeline.playing.is_some();
            ui.horizontal(|ui| {
                if ui.button("⏮").on_hover_text(tr("В начало")).clicked() {
                    go = Some(t.start);
                }
                if ui.button("◀").on_hover_text(tr("Предыдущий кадр")).clicked() {
                    go = Some(t.frame.saturating_sub(1));
                }
                if ui.button(if playing { "⏸" } else { "▶" }).on_hover_text(tr("Проиграть / стоп")).clicked() {
                    play_toggle = true;
                }
                if ui.button("▶|").on_hover_text(tr("Следующий кадр")).clicked() {
                    go = Some((t.frame + 1).min(t.frames - 1));
                }
                if ui.button("⏭").on_hover_text(tr("В конец")).clicked() {
                    go = Some(t.end);
                }
                // playing: round, forth and back, or once
                let mode = if !t.looped { 2 } else if t.pingpong { 1 } else { 0 };
                let names = ["Повторять", "Туда и обратно", "Один раз"];
                let mut m = mode;
                egui::ComboBox::from_id_salt("play_mode").width(110.0).selected_text(tr(names[mode])).show_ui(ui, |ui| {
                    for (i, n) in names.iter().enumerate() {
                        ui.selectable_value(&mut m, i, tr(n));
                    }
                });
                if m != mode {
                    t.looped = m != 2;
                    t.pingpong = m == 1;
                    settings_changed = true;
                }
                settings_changed |= ui.checkbox(&mut t.onion_on, tr("Калька")).changed();
                settings_changed |= ui.checkbox(&mut t.enabled, tr("Таймлайн")).changed();
            });
            ui.horizontal(|ui| {
                ui.label(trf("Кадр {0} из {1}", &[&(t.frame + 1), &t.frames]));
                settings_changed |= ui.add(egui::DragValue::new(&mut t.fps).range(1..=120).suffix(" fps")).changed();
                ui.label(tr("кадров:"));
                settings_changed |= ui.add(egui::DragValue::new(&mut t.frames).range(1..=100_000)).changed();
                ui.label(tr("проигрывать:"));
                let (mut s, mut e) = (t.start + 1, t.end + 1);
                settings_changed |= ui.add(egui::DragValue::new(&mut s).range(1..=t.frames)).changed();
                ui.label("–");
                settings_changed |= ui.add(egui::DragValue::new(&mut e).range(1..=t.frames)).changed();
                t.start = s.saturating_sub(1);
                t.end = e.saturating_sub(1);
                t.clamp();
            });
            // the sound track for lip sync
            ui.horizontal(|ui| {
                pick_audio = ui.button(tr("♪ Звук…")).on_hover_text(tr("Звук под анимацию: волна на таймлайне, звучит при проигрывании и коротко при смене кадра; попадает в видео")).clicked();
                if let Some(a) = self.timeline.audio.as_ref() {
                    ui.label(format!("{} — {:.1} s", a.name, a.seconds));
                    drop_audio = ui.small_button("✕").on_hover_text(tr("Убрать звук")).clicked();
                } else if let Some(n) = self.timeline.audio_loading.as_ref() {
                    ui.spinner();
                    ui.label(n.as_str());
                }
            });
            ui.separator();
            if folders.is_empty() && puppets.is_empty() {
                ui.label(tr("Нет папок анимации: «Анимация → Новая папка анимации»"));
                return;
            }
            let cell = 22.0f32;
            let name_w = 110.0f32;
            let frames = t.frames;
            let fps_now = t.fps.max(1) as f32;
            let cur = t.frame;
            let (r0, r1) = (t.start, t.end);
            let alt = ui.input(|i| i.modifiers.alt);
            egui::ScrollArea::horizontal().show(ui, |ui| {
                // шкала с номерами
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(name_w + cell * frames as f32, 18.0), egui::Sense::click_and_drag());
                let p = ui.painter();
                for f in 0..frames {
                    let x = rect.left() + name_w + cell * f as f32;
                    let r = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(cell, 18.0));
                    if f == cur {
                        p.rect_filled(r, 0.0, Color32::from_rgb(120, 150, 230));
                    } else if f < r0 || f > r1 {
                        p.rect_filled(r, 0.0, sai_ui::gray(200));
                    }
                    if (f + 1) % 5 == 0 || f == 0 {
                        p.text(r.center(), egui::Align2::CENTER_CENTER, (f + 1).to_string(), egui::FontId::proportional(10.0), sai_ui::gray(40));
                    }
                }
                if let Some(pos) = resp.interact_pointer_pos().filter(|_| resp.clicked() || resp.dragged()) {
                    let f = ((pos.x - rect.left() - name_w) / cell).floor();
                    if f >= 0.0 {
                        go = Some((f as u32).min(frames - 1));
                    }
                }
                // the sound's wave under the frame numbers: where a sound starts, a mouth opens
                if let Some(a) = self.timeline.audio.as_ref() {
                    let fps = fps_now;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(name_w + cell * frames as f32, 26.0), egui::Sense::click_and_drag());
                    let p = ui.painter();
                    p.text(rect.min + Vec2::new(4.0, 13.0), egui::Align2::LEFT_CENTER, "♪", egui::FontId::proportional(13.0), sai_ui::ink());
                    let mid = rect.center().y;
                    for f in 0..frames {
                        let x = rect.left() + name_w + cell * f as f32;
                        let (a0, a1) = (f as f32 / fps, (f + 1) as f32 / fps);
                        if a0 >= a.seconds {
                            break;
                        }
                        // a few bars a frame
                        for k in 0..4 {
                            let (s0, s1) = (a0 + (a1 - a0) * k as f32 / 4.0, a0 + (a1 - a0) * (k + 1) as f32 / 4.0);
                            let v = a.peak(s0, s1) * 12.0;
                            let xx = x + 2.0 + (cell - 4.0) * (k as f32 + 0.5) / 4.0;
                            p.line_segment([Pos2::new(xx, mid - v.max(0.5)), Pos2::new(xx, mid + v.max(0.5))], egui::Stroke::new(2.0_f32, if f == cur { Color32::from_rgb(60, 90, 200) } else { Color32::from_rgb(90, 160, 120) }));
                        }
                    }
                    if let Some(pos) = resp.interact_pointer_pos().filter(|_| resp.clicked() || resp.dragged()) {
                        let f = ((pos.x - rect.left() - name_w) / cell).floor();
                        if f >= 0.0 && (f as u32) != cur {
                            go = Some((f as u32).min(frames - 1));
                        }
                    }
                }
                let frame_at = |x: f32, rect: Rect| -> Option<u32> {
                    let f = ((x - rect.left() - name_w) / cell).floor();
                    (f >= 0.0).then(|| (f as u32).min(frames - 1))
                };
                // строка дорожки: имя слева, клетки кадров; щелчок, перетаскивание метки, меню
                let row = |ui: &mut egui::Ui, path: &Vec<usize>, name: &str, has_key: &dyn Fn(u32) -> bool| {
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(name_w + cell * frames as f32, cell), egui::Sense::click_and_drag());
                    let sel = self.selected.starts_with(path);
                    let p = ui.painter();
                    p.rect_filled(Rect::from_min_size(rect.min, Vec2::new(name_w - 2.0, cell)), 0.0, if sel { sai_ui::select_bg() } else { sai_ui::gray(230) });
                    p.text(rect.min + Vec2::new(4.0, cell / 2.0), egui::Align2::LEFT_CENTER, name, egui::FontId::proportional(12.0), sai_ui::ink());
                    // перетаскивание метки: откуда (кадр с меткой) — запоминается при начале
                    let drag_id = resp.id.with("drag_from");
                    if resp.drag_started() {
                        let from = resp.interact_pointer_pos().and_then(|q| frame_at(q.x, rect)).filter(|f| has_key(*f));
                        ui.ctx().data_mut(|d| d.insert_temp(drag_id, from));
                    }
                    let from = ui.ctx().data(|d| d.get_temp::<Option<u32>>(drag_id)).flatten();
                    let hover = resp.interact_pointer_pos().or(resp.hover_pos()).and_then(|q| frame_at(q.x, rect));
                    let mut drop = None;
                    if let (Some(a), true) = (from, resp.dragged() || resp.drag_stopped()) {
                        if let Some(b) = hover {
                            let x = rect.left() + name_w + cell * b as f32;
                            ui.painter().rect_stroke(Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(cell, cell)).shrink(1.0), 2.0, egui::Stroke::new(2.0_f32, Color32::from_rgb(230, 120, 40)));
                            if resp.drag_stopped() && a != b {
                                drop = Some((a, b));
                            }
                        }
                        if resp.drag_stopped() {
                            ui.ctx().data_mut(|d| d.remove::<Option<u32>>(drag_id));
                        }
                    }
                    let clicked = resp.clicked().then(|| resp.interact_pointer_pos().and_then(|q| frame_at(q.x, rect)));
                    let menu_id = resp.id.with("menu_frame");
                    if resp.secondary_clicked() {
                        let f = resp.interact_pointer_pos().and_then(|q| frame_at(q.x, rect));
                        ui.ctx().data_mut(|d| d.insert_temp(menu_id, f));
                    }
                    let menu = ui.ctx().data(|d| d.get_temp::<Option<u32>>(menu_id)).flatten();
                    (rect, resp, clicked, drop, menu)
                };
                for path in &folders {
                    let Some(layer) = self.doc.layer(path) else { continue };
                    let Some(track) = layer.anim.as_deref() else { continue };
                    let cels: Vec<String> = layer.children.as_deref().unwrap_or(&[]).iter().map(|c| c.name.clone()).collect();
                    let (rect, resp, clicked, drop, menu) = row(ui, path, &layer.name, &|f| track.keys.contains_key(&f));
                    let p = ui.painter();
                    for f in 0..frames {
                        let x = rect.left() + name_w + cell * f as f32;
                        let r = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(cell, cell)).shrink(1.0);
                        let key = track.keys.get(&f);
                        let shown = track.cel_at(f);
                        let fill = match (key, shown) {
                            (Some(_), Some(_)) => Color32::from_rgb(250, 220, 150),
                            (None, Some(_)) => Color32::from_rgb(252, 238, 205),
                            _ => sai_ui::gray(245),
                        };
                        p.rect_filled(r, 2.0, fill);
                        if f == cur {
                            p.rect_stroke(r, 2.0, egui::Stroke::new(1.5_f32, Color32::from_rgb(60, 90, 200)));
                        }
                        match key {
                            Some(c) if !c.is_empty() => {
                                p.text(r.center(), egui::Align2::CENTER_CENTER, c, egui::FontId::proportional(10.0), Color32::from_gray(20));
                            }
                            Some(_) => {
                                p.text(r.center(), egui::Align2::CENTER_CENTER, "×", egui::FontId::proportional(11.0), Color32::from_gray(120));
                            }
                            None => {}
                        }
                    }
                    match clicked {
                        Some(Some(f)) => go = Some(f),
                        Some(None) => select = Some(path.clone()),
                        None => {}
                    }
                    if let Some((a, b)) = drop {
                        cmd = Some(TrackCmd::MoveKey(path.clone(), a, b, alt));
                    }
                    if let Some(f) = menu {
                        let shown = track.cel_at(f).map(str::to_string);
                        resp.context_menu(|ui| {
                            ui.label(trf("Кадр {0}", &[&(f + 1)]));
                            for c in &cels {
                                if ui.button(trf("Показать «{0}»", &[c])).clicked() {
                                    cmd = Some(TrackCmd::Key(path.clone(), f, Some(c.clone())));
                                    ui.close_menu();
                                }
                            }
                            ui.separator();
                            if ui.button(tr("Пустой кадр")).clicked() {
                                cmd = Some(TrackCmd::Key(path.clone(), f, Some(String::new())));
                                ui.close_menu();
                            }
                            if ui.add_enabled(track.keys.contains_key(&f), egui::Button::new(tr("Убрать метку"))).clicked() {
                                cmd = Some(TrackCmd::Key(path.clone(), f, None));
                                ui.close_menu();
                            }
                            // a suggested in-between to draw over
                            ui.separator();
                            if ui.add_enabled(has_next_drawing(track, f), egui::Button::new(tr("Промежуточный кадр"))).on_hover_text(tr("Новый cel посередине до следующего рисунка: оба рисунка, сдвинутые к середине и смешанные, полупрозрачно — обведите его")).clicked() {
                                cmd = Some(TrackCmd::Inbetween(path.clone(), f));
                                ui.close_menu();
                            }
                            // a cel in every frame: background under the drawings, foreground over
                            ui.separator();
                            for (fg, label) in [(false, "Фон во всех кадрах"), (true, "Передний план во всех кадрах")] {
                                let now = if fg { track.foreground.clone() } else { track.background.clone() };
                                let on = now.is_some() && now == shown.clone();
                                let mut tick = on;
                                if ui.add_enabled(shown.is_some() || on, egui::Checkbox::new(&mut tick, tr(label))).clicked() {
                                    cmd = Some(TrackCmd::Always(path.clone(), if on { None } else { shown.clone() }, fg));
                                    ui.close_menu();
                                }
                            }
                            // the drawing's hold: how many frames it stays (the later keys move)
                            let has_next = track.key_at(f).is_some_and(|(k, _)| track.keys.range(k + 1..).next().is_some());
                            ui.horizontal(|ui| {
                                ui.label(tr("Держать:"));
                                if ui.add_enabled(has_next, egui::Button::new("+1")).on_hover_text(tr("Рисунок держится на кадр дольше, следующие метки сдвигаются")).clicked() {
                                    cmd = Some(TrackCmd::Hold(path.clone(), f, 1));
                                    ui.close_menu();
                                }
                                if ui.add_enabled(has_next, egui::Button::new("−1")).on_hover_text(tr("Рисунок держится на кадр меньше")).clicked() {
                                    cmd = Some(TrackCmd::Hold(path.clone(), f, -1));
                                    ui.close_menu();
                                }
                            });
                            ui.separator();
                            if ui.add_enabled(shown.is_some(), egui::Button::new(tr("Копировать cel"))).clicked() {
                                copy_cel = shown.clone().map(|c| (path.clone(), c));
                                ui.close_menu();
                            }
                            let can_paste = self.timeline.copied_cel.as_ref().is_some_and(|(p, _)| p == path);
                            if ui.add_enabled(can_paste, egui::Button::new(tr("Вставить cel"))).on_hover_text(tr("Копия слоя — новым cel в этот кадр")).clicked() {
                                cmd = Some(TrackCmd::PasteCel(path.clone(), f));
                                ui.close_menu();
                            }
                        });
                    }
                }
                for path in &puppets {
                    let Some(layer) = self.doc.layer(path) else { continue };
                    let Some(pp) = layer.puppet.as_deref() else { continue };
                    let keyed = |f: u32| pp.motion.contains_key(&f) || pp.pins.iter().any(|pin| pin.keys.contains_key(&f));
                    let (rect, resp, clicked, drop, menu) = row(ui, path, &layer.name, &keyed);
                    let p = ui.painter();
                    for f in 0..frames {
                        let x = rect.left() + name_w + cell * f as f32;
                        let r = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(cell, cell)).shrink(1.0);
                        p.rect_filled(r, 2.0, sai_ui::gray(245));
                        if f == cur {
                            p.rect_stroke(r, 2.0, egui::Stroke::new(1.5_f32, Color32::from_rgb(60, 90, 200)));
                        }
                        if keyed(f) {
                            // ромбик ключа, как в After Effects
                            let c = r.center();
                            let d = 5.0;
                            p.add(egui::Shape::convex_polygon(vec![c + Vec2::new(0.0, -d), c + Vec2::new(d, 0.0), c + Vec2::new(0.0, d), c + Vec2::new(-d, 0.0)], Color32::from_rgb(230, 170, 40), egui::Stroke::new(1.0_f32, Color32::from_gray(60))));
                        }
                    }
                    match clicked {
                        Some(Some(f)) => {
                            go = Some(f);
                            select = Some(path.clone());
                        }
                        Some(None) => select = Some(path.clone()),
                        None => {}
                    }
                    if let Some((a, b)) = drop {
                        cmd = Some(TrackCmd::PoseMove(path.clone(), a, b, alt));
                    }
                    if let Some(f) = menu {
                        resp.context_menu(|ui| {
                            ui.label(trf("Кадр {0}", &[&(f + 1)]));
                            if ui.button(tr("Поставить ключ")).on_hover_text(tr("Запомнить положение всех булавок в этом кадре")).clicked() {
                                cmd = Some(TrackCmd::PoseKey(path.clone(), f));
                                ui.close_menu();
                            }
                            if ui.add_enabled(keyed(f), egui::Button::new(tr("Убрать ключ"))).clicked() {
                                cmd = Some(TrackCmd::PoseRemove(path.clone(), f));
                                ui.close_menu();
                            }
                            ui.separator();
                            if ui.button(tr("Копировать ключ")).clicked() {
                                copy_pose = Some(pp.pins.iter().map(|pin| pin.pose(f)).collect());
                                ui.close_menu();
                            }
                            let can_paste = self.timeline.copied_pose.as_ref().is_some_and(|v| v.len() == pp.pins.len());
                            if ui.add_enabled(can_paste, egui::Button::new(tr("Вставить ключ"))).clicked() {
                                cmd = Some(TrackCmd::PosePaste(path.clone(), f));
                                ui.close_menu();
                            }
                        });
                    }
                }
            });
            ui.horizontal(|ui| {
                if ui.button(tr("Новый кадр (cel)")).clicked() {
                    cmd = Some(TrackCmd::NewCel);
                }
                ui.label(egui::RichText::new(tr("Правый щелчок по клетке — меню кадра; метку можно перетащить, с Alt — копия")).small());
            });
        };
        body(ui);
        if play_toggle {
            self.toggle_play();
        }
        if pick_audio {
            let dir = paint_core::fs::current_dir().unwrap_or_default().join("x");
            self.native_dialog(crate::files::Ask::Audio, &dir);
        }
        if drop_audio {
            self.audio_clear();
        }
        if settings_changed {
            self.refresh_all();
            self.dirty = true;
        }
        if let Some(p) = select {
            self.selected = p;
        }
        if copy_cel.is_some() {
            self.timeline.copied_cel = copy_cel;
        }
        if copy_pose.is_some() {
            self.timeline.copied_pose = copy_pose;
        }
        match cmd {
            Some(TrackCmd::NewCel) => self.new_cel(),
            Some(TrackCmd::Key(path, f, cel)) => self.set_key(&path, f, cel),
            Some(TrackCmd::MoveKey(path, a, b, copy)) => self.move_key(&path, a, b, copy),
            Some(TrackCmd::Inbetween(path, f)) => self.make_inbetween(&path, f),
            Some(TrackCmd::Always(path, cel, fg)) => {
                let mut track = self.doc.layer(&path).and_then(|l| l.anim.as_deref().cloned()).unwrap_or_default();
                if fg {
                    track.foreground = cel;
                } else {
                    track.background = cel;
                }
                let keys = self.doc.set_anim(&path, Some(track));
                self.invalidate(keys);
                self.dirty = true;
            }
            Some(TrackCmd::Hold(path, f, d)) => {
                let mut track = self.doc.layer(&path).and_then(|l| l.anim.as_deref().cloned()).unwrap_or_default();
                if track.hold(f, d) {
                    // the timeline grows to the last key
                    let last = track.keys.keys().next_back().copied().unwrap_or(0);
                    let t = &mut self.doc.timeline;
                    if last >= t.frames {
                        let grow = t.end + 1 == t.frames;
                        t.frames = last + 1;
                        if grow {
                            t.end = last;
                        }
                    }
                    let keys = self.doc.set_anim(&path, Some(track));
                    self.invalidate(keys);
                    self.dirty = true;
                }
            }
            Some(TrackCmd::PasteCel(path, f)) => self.paste_cel(&path, f),
            Some(TrackCmd::PoseKey(path, f)) => self.edit_pose(&path, |pins, _| {
                for pin in pins {
                    let pose = pin.pose(f);
                    pin.keys.insert(f, pose);
                }
            }),
            Some(TrackCmd::PoseRemove(path, f)) => self.edit_pose(&path, |pins, motion| {
                motion.remove(&f);
                for pin in pins {
                    pin.keys.remove(&f);
                }
            }),
            Some(TrackCmd::PoseMove(path, a, b, copy)) => self.edit_pose(&path, |pins, motion| {
                let k = if copy { motion.get(&a).copied() } else { motion.remove(&a) };
                if let Some(k) = k {
                    motion.insert(b, k);
                }
                for pin in pins {
                    let k = if copy { pin.keys.get(&a).copied() } else { pin.keys.remove(&a) };
                    if let Some(k) = k {
                        pin.keys.insert(b, k);
                    }
                }
            }),
            Some(TrackCmd::PosePaste(path, f)) => {
                let poses = self.timeline.copied_pose.clone().unwrap_or_default();
                self.edit_pose(&path, |pins, _| {
                    for (pin, pose) in pins.iter_mut().zip(poses) {
                        pin.keys.insert(f, pose);
                    }
                })
            }
            None => {}
        }
        if let Some(f) = go {
            self.timeline.playing = None;
            self.set_frame(f);
        }
    }
}
