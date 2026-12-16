//! Запись процесса рисования: включение, перенос рядом с файлом при сохранении, окно выгрузки
//! (без выбранных слоёв, с водяным знаком и паролем). Устройство записи — `paint_formats::record`.

#[allow(unused_imports)]
use paint_core::fs::PathExt as _;
use crate::i18n::{tr, trf};
use crate::{files, settings, PaintApp};
use eframe::egui;
use paint_formats::record::{self, Recorder};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{channel, Receiver};
use std::sync::Arc;

/// Окно «Выгрузить запись».
pub struct ExportDialog {
    rec: PathBuf,
    info: record::Info,
    exclude: HashSet<u64>,
    seconds: f32,
    fps: u32,
    max_side: u32,
    hold: f32,
    watermark: bool,
    password: String,
    show_password: bool,
    /// 0 — animated PNG, 2 — GIF, 3 — MP4
    format: u8,
}

/// File extension of an export kind (see `files::Ask::RecordExport`).
pub fn record_ext(k: u8) -> &'static str {
    match k {
        1 => "zip",
        2 => "gif",
        3 => "mp4",
        _ => "png",
    }
}

/// Идущая выгрузка: доля готовности (×1000) и ответ.
pub struct Job {
    progress: Arc<AtomicU32>,
    done: Receiver<Result<String, String>>,
}

/// Запись рядом с рисунком: `рисунок.sai2` → `рисунок.sai2.gsrec`.
pub fn sidecar(file: &Path) -> PathBuf {
    let mut s = file.as_os_str().to_owned();
    s.push(".gsrec");
    PathBuf::from(s)
}

/// Запись для ещё не сохранённого рисунка — в папке настроек.
fn unsaved() -> PathBuf {
    let dir = settings::dir().unwrap_or_else(std::env::temp_dir).join("recordings");
    let _ = paint_core::fs::create_dir_all(&dir);
    let t = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // two unsaved drawings started in the same second each get their own recording
    static NEXT: AtomicU32 = AtomicU32::new(0);
    loop {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(format!("unsaved-{t}-{}-{id}.gsrec", paint_core::fs::process_id()));
        if !path.fs_exists() {
            return path;
        }
    }
}

/// Перенести запись, сохраняя предыдущие шаги в уже существующем файле (GrazySAI 1.4.11):
/// both files are checked to be recordings, and a failure leaves both where they were.
fn move_record(from: &Path, to: &Path) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{Read, Write};
    let mut src = paint_core::fs::File::open(from)?;
    let mut magic = [0; 8];
    src.read_exact(&mut magic)?;
    if &magic != b"GSREC\x01\0\0" {
        return Err(trf("Не удалось прочитать запись: {0}", &[&from.display()]).into());
    }
    if to.fs_exists() && paint_core::fs::canonicalize(from)? == paint_core::fs::canonicalize(to)? {
        return Ok(());
    }
    // on one disk: a second name, no copying of a big file
    #[cfg(not(target_arch = "wasm32"))]
    if !to.fs_exists() && std::fs::hard_link(from, to).is_ok() {
        drop(src);
        return Ok(paint_core::fs::remove_file(from)?);
    }
    paint_core::io::atomic_output(to, |tmp| {
        let mut dst = paint_core::fs::File::create(tmp)?;
        dst.write_all(&magic)?;
        if to.fs_exists() {
            let mut prev = paint_core::fs::File::open(to)?;
            let mut header = [0; 8];
            prev.read_exact(&mut header)?;
            if header != magic {
                return Err(trf("Не удалось прочитать запись: {0}", &[&to.display()]).into());
            }
            std::io::copy(&mut prev, &mut dst)?;
        }
        std::io::copy(&mut src, &mut dst)?;
        dst.flush()?;
        Ok(())
    })?;
    drop(src);
    Ok(paint_core::fs::remove_file(from)?)
}

pub fn size_text(bytes: u64) -> String {
    if bytes >= 1 << 30 {
        format!("{:.2} GB", bytes as f64 / (1u64 << 30) as f64)
    } else if bytes >= 1 << 20 {
        format!("{:.1} MB", bytes as f64 / (1u64 << 20) as f64)
    } else {
        format!("{} KB", bytes.div_ceil(1024))
    }
}

impl PaintApp {
    pub(crate) fn start_recording(&mut self) {
        if self.rec.is_some() {
            return;
        }
        let path = self.file.as_deref().map_or_else(unsaved, sidecar);
        self.start_recording_at(path);
    }

    fn start_recording_at(&mut self, path: PathBuf) {
        match Recorder::start(&path, &mut self.doc) {
            Ok(r) => {
                self.status = trf("Запись процесса: {0}", &[&path.display()]);
                self.rec = Some(r);
            }
            Err(e) => self.status = trf("Не удалось начать запись: {0}", &[&e]),
        }
    }

    /// Остановить запись. `by_user` — из меню: тогда при открытии рисунка она сама не продолжится.
    pub(crate) fn stop_recording_by(&mut self, by_user: bool) {
        if let Some(r) = self.rec.take() {
            let path = r.path.clone();
            match r.stop(&mut self.doc, by_user) {
                Ok(()) => self.status = trf("Запись остановлена: {0}", &[&path.display()]),
                Err(e) => self.status = trf("Сбой записи: {0}", &[&e]),
            }
        }
    }

    pub(crate) fn stop_recording(&mut self) {
        self.stop_recording_by(false);
    }

    /// После открытия рисунка: если рядом есть его запись — продолжить её.
    pub(crate) fn resume_recording(&mut self) {
        let Some(rec) = self.file.as_deref().map(sidecar).filter(|p| p.fs_exists()) else { return };
        if self.rec.is_none() && record::info(&rec).is_ok_and(|i| !i.stopped) {
            self.start_recording();
            if self.rec.is_some() {
                self.status = format!("{} — {}", self.status, tr("запись процесса продолжается"));
            }
        }
    }

    /// После сохранения в `path`: запись переезжает к рисунку.
    pub(crate) fn recording_saved_as(&mut self, path: &Path) {
        let target = sidecar(path);
        if self.rec.as_ref().is_none_or(|r| r.path == target) {
            return;
        }
        let old = self.rec.as_ref().map(|r| r.path.clone()).unwrap_or_default();
        let status = self.status.clone();
        if let Some(rec) = self.rec.take() {
            if let Err(e) = rec.stop(&mut self.doc, false) {
                self.status = trf("Сбой записи: {0}", &[&e]);
                return;
            }
        }
        if let Err(e) = move_record(&old, &target) {
            self.status = trf("Не удалось перенести запись: {0}", &[&e]);
            return;
        }
        self.start_recording_at(target);
        if self.rec.is_some() {
            self.status = status;
        }
    }

    /// Раз в кадр: записать сделанные шаги, следить за выгрузкой.
    pub(crate) fn recording_tick(&mut self, ctx: &egui::Context) {
        #[cfg(target_arch = "wasm32")]
        self.timelapse_tick(ctx);
        if self.live.is_none() {
            if let Some(r) = self.rec.as_mut() {
                r.capture(&mut self.doc);
            }
        }
        if let Some(job) = &self.rec_job {
            match job.done.try_recv() {
                Ok(Ok(s)) => {
                    self.status = s;
                    self.rec_job = None;
                }
                Ok(Err(e)) => {
                    self.status = trf("Не удалось выгрузить запись: {0}", &[&e]);
                    self.rec_job = None;
                }
                Err(_) => {
                    let p = job.progress.load(Ordering::Relaxed) as f32 / 10.0;
                    self.status = trf("Выгрузка записи: {0} %", &[&format!("{p:.0}")]);
                    ctx.request_repaint_after(std::time::Duration::from_millis(200));
                }
            }
        }
    }

    /// Файл записи текущего рисунка (идущей или лежащей рядом).
    fn record_file(&self) -> Option<PathBuf> {
        self.rec.as_ref().map(|r| r.path.clone()).or_else(|| self.file.as_deref().map(sidecar).filter(|p| p.fs_exists()))
    }

    /// Подменю «Файл → Запись процесса».
    pub(crate) fn recording_menu(&mut self, ui: &mut egui::Ui) {
        ui.menu_button(crate::menu_icons::label("Запись процесса"), |ui| {
            // the browser has no file recording: its timelapse is below
            if cfg!(target_arch = "wasm32") {
            } else if self.rec.is_none() {
                if ui.add(crate::menu_icons::button("Начать запись")).on_hover_text(tr("Каждый шаг рисования пишется в файл рядом с рисунком (.gsrec)")).clicked() {
                    self.start_recording();
                    ui.close_menu();
                }
            } else if ui.add(crate::menu_icons::button("Остановить запись")).clicked() {
                self.stop_recording_by(true);
                ui.close_menu();
            }
            let file = self.record_file();
            #[cfg(target_arch = "wasm32")]
            {
                ui.separator();
                if ui.add_enabled(self.tl_job.is_none(), egui::Button::new(tr("Таймлапс в GIF (одно касание)"))).on_hover_text(tr("15-секундный GIF о том, как рисовалась картинка")).clicked() {
                    self.timelapse_gif();
                    ui.close_menu();
                }
                if ui.checkbox(&mut self.tl_on, tr("Записывать таймлапс во время рисования")).changed() {
                    if !self.tl_on {
                        self.tl = None;
                        self.doc.journal = None;
                    }
                    self.save_settings();
                }
                if self.opts.light {
                    ui.weak(tr("Выключено в лёгком режиме (см. Настройки)"));
                } else if let Some(t) = &self.tl {
                    ui.weak(format!("{} frames, {}", t.frames(), size_text(t.bytes() as u64)));
                }
            }
            ui.separator();
            #[cfg(not(target_arch = "wasm32"))]
            if ui.add_enabled(self.rec_job.is_none(), egui::Button::new(tr("Таймлапс в GIF (одно касание)"))).on_hover_text(tr("Сохраняет запись как 15-секундный GIF; если записи ещё нет, сначала начинает её")).clicked() {
                self.quick_timelapse(2);
                ui.close_menu();
            }
            #[cfg(not(target_arch = "wasm32"))]
            if ui.add_enabled(self.rec_job.is_none(), egui::Button::new(tr("Таймлапс в видео MP4 (одно касание)"))).on_hover_text(tr("Нужен установленный ffmpeg (ffmpeg.org)")).clicked() {
                self.quick_timelapse(3);
                ui.close_menu();
            }
            #[cfg(not(target_arch = "wasm32"))]
            ui.checkbox(&mut self.auto_record, tr("Записывать каждый рисунок автоматически")).on_hover_text(tr("Запись начинается с первого мазка. Она пишется в файл, а не хранится в памяти."));
            if cfg!(target_arch = "wasm32") {
                return;
            }
            ui.separator();
            if ui.add_enabled(file.is_some() && self.rec_job.is_none(), crate::menu_icons::button("Выгрузить видео…")).clicked() {
                if let Some(f) = file {
                    self.open_record_export(f);
                }
                ui.close_menu();
            }
        });
    }

    /// Browser: keep the timelapse up to date and make a GIF a few frames at a time.
    #[cfg(target_arch = "wasm32")]
    fn timelapse_tick(&mut self, ctx: &egui::Context) {
        if self.tl_on && !self.opts.light && self.live.is_none() {
            crate::timelapse::capture(&mut self.tl, &mut self.doc);
        }
        if let Some(job) = self.tl_job.as_mut() {
            match job.work() {
                Some(Ok(bytes)) => {
                    let name = format!("{}-timelapse.gif", self.file_name().trim_end_matches(".sai2"));
                    crate::web::download(Path::new(&name), &bytes);
                    self.status = trf("Таймлапс сохранён: {0} ({1})", &[&name, &size_text(bytes.len() as u64)]);
                    self.tl_job = None;
                }
                Some(Err(e)) => {
                    self.status = trf("Таймлапс не получился: {0}", &[&e]);
                    self.tl_job = None;
                }
                None => {
                    self.status = trf("Создаю GIF таймлапса: {0} %", &[&format!("{:.0}", job.progress() * 100.0)]);
                    ctx.request_repaint();
                }
            }
        }
    }

    /// Browser: one tap — the timelapse as a GIF.
    #[cfg(target_arch = "wasm32")]
    pub(crate) fn timelapse_gif(&mut self) {
        if !self.tl_on {
            self.tl_on = true;
            self.save_settings();
            self.status = String::from(tr("Таймлапс начат: рисуйте, затем коснитесь ещё раз, чтобы сохранить"));
            return;
        }
        match self.tl.as_ref().and_then(|t| crate::timelapse::start_gif(t, 15.0)) {
            Some(job) => self.tl_job = Some(job),
            None => self.status = String::from(tr("Ещё ничего не записано: сначала рисуйте")),
        }
    }

    /// One tap: export the drawing's recording with ready settings (15 s, 720 px), or start
    /// recording when there is none yet.
    pub(crate) fn quick_timelapse(&mut self, format: u8) {
        let Some(file) = self.record_file() else {
            self.start_recording();
            self.status = String::from(tr("Запись начата: рисуйте, затем снова нажмите «Таймлапс», чтобы сохранить"));
            return;
        };
        self.open_record_export(file);
        let Some(d) = self.rec_export.as_mut() else { return };
        d.format = format;
        d.seconds = 15.0;
        d.fps = if format == 2 { 12 } else { 30 };
        d.max_side = if format == 2 { 640 } else { 1080 };
        d.hold = 2.0;
        let path = self.record_export_default(format);
        if !self.native_dialog(files::Ask::RecordExport(format), &path) {
            self.run_record_export(path);
        }
    }

    fn open_record_export(&mut self, rec: PathBuf) {
        if let Some(r) = self.rec.as_mut() {
            r.capture(&mut self.doc);
        }
        match record::info(&rec) {
            Ok(info) => {
                self.rec_export = Some(ExportDialog {
                    rec,
                    info,
                    exclude: HashSet::new(),
                    seconds: 30.0,
                    fps: 20,
                    max_side: 1280,
                    hold: 3.0,
                    watermark: self.watermark_on,
                    password: String::new(),
                    show_password: false,
                    format: 0,
                })
            }
            Err(e) => self.status = trf("Не удалось прочитать запись: {0}", &[&e]),
        }
    }

    pub(crate) fn record_export_window(&mut self, ctx: &egui::Context) {
        let Some(d) = self.rec_export.as_mut() else { return };
        let mut open = true;
        let mut go = false;
        egui::Window::new(tr("Выгрузить запись процесса")).open(&mut open).resizable(false).show(ctx, |ui| {
            let secs = d.info.last_ms.saturating_sub(d.info.first_ms) / 1000;
            ui.label(trf("Шагов: {0}, время записи: {1}, файл: {2}", &[&d.info.frames, &format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60), &size_text(d.info.bytes)]));
            ui.separator();
            ui.label(tr("Не показывать слои:"));
            egui::ScrollArea::vertical().max_height(180.0).show(ui, |ui| {
                for (uid, name) in &d.info.layers {
                    let mut off = d.exclude.contains(uid);
                    if ui.checkbox(&mut off, name).changed() {
                        if off {
                            d.exclude.insert(*uid);
                        } else {
                            d.exclude.remove(uid);
                        }
                    }
                }
            });
            ui.separator();
            ui.spacing_mut().slider_width = 180.0;
            ui.add(egui::Slider::new(&mut d.seconds, 5.0..=600.0).logarithmic(true).suffix(" s").text(tr("Длительность")));
            ui.add(egui::Slider::new(&mut d.fps, 5..=60).text(tr("Кадров в секунду")));
            ui.add(egui::Slider::new(&mut d.max_side, 256..=3840).suffix(" px").text(tr("Большая сторона кадра")));
            ui.add(egui::Slider::new(&mut d.hold, 0.0..=10.0).suffix(" s").text(tr("Показ готовой картинки в конце")));
            ui.horizontal(|ui| {
                ui.label(tr("Формат"));
                ui.selectable_value(&mut d.format, 0, tr("Анимированный PNG"));
                ui.selectable_value(&mut d.format, 2, "GIF");
                #[cfg(not(target_arch = "wasm32"))]
                ui.selectable_value(&mut d.format, 3, tr("Видео MP4")).on_hover_text(tr("Нужен установленный ffmpeg (ffmpeg.org)"));
            });
            if d.format == 2 {
                ui.weak(tr("GIF: 256 цветов на кадр, играет везде (чаты, веб). Небольшой кадр — небольшой файл."));
            }
            ui.checkbox(&mut d.watermark, tr("Водяной знак (настройки — «Файл → Водяной знак…»)"));
            ui.horizontal(|ui| {
                ui.label(tr("Пароль"));
                ui.add(egui::TextEdit::singleline(&mut d.password).password(!d.show_password).desired_width(160.0));
                ui.checkbox(&mut d.show_password, tr("показать"));
            });
            ui.weak(if d.password.is_empty() {
                tr("Без пароля — анимированный PNG (открывается в браузере).")
            } else {
                tr("С паролем — zip с шифрованием AES-256; открыть: 7-Zip, WinRAR, Keka (проводник Windows такой zip не откроет).")
            });
            ui.weak(tr("Сам файл записи (.gsrec) хранит все слои — передавайте только выгрузку."));
            if ui.button(tr("Выгрузить…")).clicked() {
                go = true;
            }
        });
        if !open {
            self.rec_export = None;
        }
        if go {
            let k = self.rec_export.as_ref().map_or(0, |d| if !d.password.is_empty() { 1 } else { d.format });
            let path = self.record_export_default(k);
            if !self.native_dialog(files::Ask::RecordExport(k), &path) {
                self.run_record_export(path);
            }
        }
    }

    pub(crate) fn record_export_default(&self, k: u8) -> PathBuf {
        let ext = record_ext(k);
        match &self.file {
            Some(f) => f.with_extension(format!("process.{ext}")),
            None => paint_core::fs::current_dir().unwrap_or_default().join(format!("grazysai-process.{ext}")),
        }
    }

    /// Выгрузить в `out` в своём потоке; окно закрывается.
    pub(crate) fn run_record_export(&mut self, out: PathBuf) {
        let Some(d) = self.rec_export.take() else { return };
        let opts = record::Export {
            exclude: d.exclude,
            max_side: d.max_side,
            seconds: d.seconds,
            fps: d.fps,
            hold: d.hold,
            watermark: d.watermark.then(|| self.watermark.clone()),
            password: (!d.password.is_empty()).then_some(d.password),
        };
        let progress = Arc::new(AtomicU32::new(0));
        let (tx, rx) = channel();
        let p = progress.clone();
        let rec = d.rec;
        let ctx = self.ctx.clone();
        crate::bg::spawn(move || {
            let r = record::export(&rec, &out, &opts, &|f| p.store((f * 1000.0) as u32, Ordering::Relaxed))
                .map(|n| trf("Запись выгружена: {0} (кадров: {1})", &[&out.display(), &n]))
                .map_err(|e| e.to_string());
            let _ = tx.send(r);
            if let Some(c) = ctx {
                c.request_repaint();
            }
        });
        self.rec_job = Some(Job { progress, done: rx });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unsaved_drawings_have_distinct_recordings() {
        assert_ne!(unsaved(), unsaved());
    }

    #[test]
    fn moving_appends_to_existing_record() {
        let dir = paint_core::fs::temp_dir().join(format!("grazysai-mv-{}", paint_core::fs::process_id()));
        paint_core::fs::create_dir_all(&dir).unwrap();
        let (a, b) = (dir.join("a.gsrec"), dir.join("b.gsrec"));
        paint_core::fs::write(&a, b"GSREC\x01\0\0AAAA").unwrap();
        paint_core::fs::write(&b, b"GSREC\x01\0\0BBBB").unwrap();
        let other = dir.join("other");
        paint_core::fs::write(&other, b"not a recording").unwrap();
        assert!(move_record(&a, &other).is_err());
        assert_eq!(paint_core::fs::read(&other).unwrap(), b"not a recording");
        move_record(&a, &a).unwrap();
        move_record(&a, &b).unwrap();
        assert_eq!(paint_core::fs::read(&b).unwrap(), b"GSREC\x01\0\0BBBBAAAA");
        assert!(!a.exists());
        assert_eq!(sidecar(Path::new("x/рисунок.sai2")), PathBuf::from("x/рисунок.sai2.gsrec"));
        paint_core::fs::remove_dir_all(dir).ok();
    }
}
