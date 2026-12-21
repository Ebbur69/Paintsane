//! Системные окна «Открыть» и «Сохранить»: в Windows — проводник, в Linux — окно рабочего стола
//! через xdg-desktop-portal (KDE, GNOME и другие). Окно ждёт ответа в своём потоке, программа
//! тем временем рисует кадры; ответ забирается в `poll`.
//!
//! Если системного окна нет (в Linux не запущен portal) — ответ приходит сразу пустым, тогда
//! показывается встроенное окно с путём. `PAINT_NATIVE_DIALOGS=off` — всегда встроенное (так
//! устроены проверки на скрытом экране).

#[allow(unused_imports)]
use paint_core::fs::PathExt as _;
use crate::i18n::tr;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use web_time::{Duration, Instant};

/// Что спрашиваем.
#[derive(Clone, Debug, PartialEq)]
pub enum Ask {
    Open,
    SaveAs,
    /// Экспорт: расширение `png`, `jpg` или `psd`.
    Export(&'static str),
    /// Опорная картинка поверх холста.
    Reference,
    /// Картинка — отпечаток кисти.
    Tip,
    /// Сохранить инструмент сетки `n` в файл кисти `.gsbrush`.
    SaveBrush(usize),
    /// Сохранить все инструменты сетки набором `.gsbrushes`.
    SaveBrushSet,
    /// Сохранить пакет плагина `.gsplugin` (только мастерская).
    #[allow(dead_code, reason = "используется только мастерской")]
    SavePlugin,
    /// Модуль WebAssembly для плагина (только мастерская).
    #[allow(dead_code, reason = "используется только мастерской")]
    OpenWasm,
    /// Модель для слоя 3D (`true` — добавить в сцену выбранного слоя 3D).
    Model3d(bool),
    /// Вывод анимации: 0 — GIF, 1 — APNG, 2 — PNG-кадры, 3 — видео MP4.
    AnimExport(u8),
    /// Выгрузка записи процесса: `true` — zip с паролем, иначе анимированный PNG.
    /// 0 — animated PNG, 1 — zip with password, 2 — GIF, 3 — MP4
    RecordExport(u8),
    /// Картинка водяного знака.
    #[allow(dead_code, reason = "модуль общий с мастерской, там не используется")]
    Watermark,
    /// Сторонние кисти — в библиотеку.
    LibraryAdd,
    /// A palette file (GIMP, Krita, Procreate, Adobe) for a new swatch set.
    #[allow(dead_code, reason = "shared with the studio, which does not use it")]
    Palette,
    /// A picture whose main colours become a new swatch set.
    #[allow(dead_code, reason = "shared with the studio, which does not use it")]
    PalettePicture,
    /// Tracing image (ArtRage): a picture shown over the canvas that the brush can take colour from.
    #[allow(dead_code, reason = "shared with the studio, which does not use it")]
    Trace,
    /// A sound file for the animation's sound track.
    Audio,
    /// Colour table (`.cube`) for Filter → Color lookup.
    #[allow(dead_code, reason = "shared with the studio, which does not use it")]
    Lut,
    /// A font file for the text tool.
    #[allow(dead_code, reason = "shared with the studio, which does not use it")]
    Font,
}

pub struct Pending {
    pub ask: Ask,
    rx: Receiver<Option<Vec<PathBuf>>>,
    started: Instant,
}

/// Ответ системного окна.
pub enum Answer {
    Path(PathBuf),
    /// Несколько файлов (добавление кистей в библиотеку пачкой).
    Many(Vec<PathBuf>),
    Cancelled,
    /// Системного окна нет — нужно встроенное.
    Unavailable,
}

pub fn native() -> bool {
    std::env::var("PAINT_NATIVE_DIALOGS").map_or(true, |v| v != "off")
}

/// Открыть системное окно; `suggested` — папка и имя по умолчанию.
pub fn ask(ask: Ask, suggested: &Path, ctx: &eframe::egui::Context) -> Pending {
    let (tx, rx) = channel();
    let dir = suggested.parent().map(Path::to_path_buf).filter(|d| d.fs_is_dir());
    let name = suggested.file_name().map(|n| n.to_string_lossy().into_owned());
    let (title, filters): (&str, Vec<(String, Vec<&'static str>)>) = match &ask {
        Ask::Open => (
            tr("Открыть"),
            vec![
                (tr("Рисунки").to_string(), vec!["sai", "sai2", "clip", "procreate", "psd", "psb", "ora", "png", "jpg", "jpeg", "bmp", "tga", "tif", "tiff", "webp", "qoi"]),
                (tr("Модели 3D (glTF, VRM, OBJ, FBX, PMX, DAE)").to_string(), vec!["glb", "gltf", "vrm", "obj", "fbx", "pmx", "dae"] /* = paint_3d::MODEL_EXTS (Studio без paint-3d) */),
                (tr("Палитры (GIMP, Krita)").to_string(), vec!["gpl", "kpl", "swatches", "ase"]),
                (tr("Кисти GrazySAI").to_string(), vec!["gsbrush", "gsbrushes"]),
                (tr("Плагины GrazySAI").to_string(), vec!["gsplugin"]),
                (tr("Кисти Clip Studio Paint").to_string(), vec!["sut", "bfps"]),
                (tr("Кисти Krita и GIMP").to_string(), vec!["kpp", "bundle", "gbr", "gih", "abr"]),
                (tr("Все файлы").to_string(), vec!["*"]),
            ],
        ),
        Ask::LibraryAdd => (
            tr("Добавить кисти в библиотеку"),
            vec![(tr("Кисти (SAI 2, Clip Studio, Krita, Photoshop, GIMP, Procreate, MyPaint, GrazySAI)").to_string(), vec!["saitdat", "saitgrp", "sut", "bfps", "kpp", "bundle", "abr", "gbr", "gih", "gsbrush", "gsbrushes", "brushset", "brush", "myb"])],
        ),
        Ask::Tip => (
            tr("Отпечаток кисти"),
            vec![(tr("Картинки и кисти GIMP").to_string(), vec!["png", "jpg", "jpeg", "bmp", "tga", "tif", "tiff", "webp", "qoi", "svg", "gbr", "gih", "abr"])],
        ),
        Ask::Reference => (
            tr("Опорная картинка"),
            vec![(tr("Картинки").to_string(), vec!["png", "jpg", "jpeg", "bmp", "tga", "tif", "tiff", "webp", "qoi"])],
        ),
        Ask::SaveBrush(_) => (tr("Сохранить кисть"), vec![(tr("Кисть GrazySAI").to_string(), vec!["gsbrush"])]),
        Ask::SaveBrushSet => (tr("Сохранить набор кистей"), vec![(tr("Набор кистей GrazySAI").to_string(), vec!["gsbrushes"])]),
        Ask::SavePlugin => (tr("Сохранить плагин"), vec![(tr("Плагины GrazySAI").to_string(), vec!["gsplugin"])]),
        Ask::OpenWasm => (tr("Модуль WebAssembly"), vec![("WebAssembly (.wasm)".to_string(), vec!["wasm"])]),
        Ask::Palette => (tr("Импорт палитры"), vec![(tr("Палитры (Procreate, Adobe, GIMP, Krita)").to_string(), vec!["swatches", "ase", "gpl", "kpl"])]),
        Ask::PalettePicture => (tr("Цвета из картинки"), vec![(tr("Картинки").to_string(), vec!["png", "jpg", "jpeg", "bmp", "tga", "tif", "tiff", "webp", "qoi"])]),
        Ask::Trace => (tr("Картинка для обводки"), vec![(tr("Картинки").to_string(), vec!["png", "jpg", "jpeg", "bmp", "tga", "tif", "tiff", "webp", "qoi"])]),
        Ask::Audio => (tr("Звук для анимации"), vec![(tr("Звук").to_string(), vec!["wav", "mp3", "m4a", "aac", "ogg", "oga", "flac", "opus", "webm"])]),
        Ask::Lut => (tr("Таблица цветов"), vec![("3D LUT (.cube)".to_string(), vec!["cube"])]),
        Ask::Font => (tr("Шрифт"), vec![("TrueType, OpenType".to_string(), vec!["ttf", "otf", "ttc", "otc"])]),
        Ask::Watermark => (tr("Водяной знак"), vec![(tr("Картинки").to_string(), vec!["png", "webp", "bmp", "tga", "tif", "tiff", "qoi", "jpg", "jpeg"])]),
        Ask::Model3d(_) => (tr("Модель 3D"), vec![(tr("Модели 3D (glTF, VRM, OBJ, FBX, PMX, DAE)").to_string(), vec!["glb", "gltf", "vrm", "obj", "fbx", "pmx", "dae"])]),
        Ask::AnimExport(k) => (
            tr("Вывод анимации"),
            vec![match k {
                0 => ("GIF".to_string(), vec!["gif"]),
                3 => ("MP4".to_string(), vec!["mp4"]),
                _ => ("PNG".to_string(), vec!["png"]),
            }],
        ),
        Ask::RecordExport(k) => (
            tr("Выгрузить запись процесса"),
            vec![match k {
                1 => (tr("Zip с паролем").to_string(), vec!["zip"]),
                2 => ("GIF".to_string(), vec!["gif"]),
                3 => ("MP4".to_string(), vec!["mp4"]),
                _ => (tr("Анимированный PNG").to_string(), vec!["png"]),
            }],
        ),
        Ask::SaveAs => (
            tr("Сохранить как"),
            vec![("SAI 2 (.sai2)".to_string(), vec!["sai2"]), ("OpenRaster (.ora)".to_string(), vec!["ora"]), ("Photoshop (.psd)".to_string(), vec!["psd"]), ("Photoshop PSB (.psb)".to_string(), vec!["psb"])],
        ),
        Ask::Export(ext) => (
            tr("Экспорт"),
            vec![(
                match *ext {
                    "jpg" => "JPEG (.jpg)".to_string(),
                    "psd" => "Photoshop (.psd)".to_string(),
                    "psb" => "Photoshop (.psb)".to_string(),
                    "ora" => "OpenRaster (.ora)".to_string(),
                    e => format!("{} (.{e})", e.to_ascii_uppercase()),
                },
                vec![*ext],
            )],
        ),
    };
    let kind = ask.clone();
    let ctx = ctx.clone();
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(move || {
        let mut d = rfd::FileDialog::new().set_title(title);
        for (label, exts) in &filters {
            d = d.add_filter(label, exts);
        }
        if let Some(dir) = dir {
            d = d.set_directory(dir);
        }
        let picked = match kind {
            Ask::LibraryAdd => d.pick_files(),
            Ask::Open | Ask::Reference | Ask::Tip | Ask::OpenWasm | Ask::Watermark | Ask::Lut | Ask::Font | Ask::Audio | Ask::Trace | Ask::Palette | Ask::PalettePicture | Ask::Model3d(_) => d.pick_file().map(|p| vec![p]),
            _ => {
                if let Some(n) = name {
                    d = d.set_file_name(n);
                }
                d.save_file().map(|p| vec![p])
            }
        };
        let _ = tx.send(picked);
        ctx.request_repaint();
    });
    // Browser: opening asks the page for a file (rfd shows a small dialog so that the
    // tap that opens the picker counts as the user's own) and puts it into the in-memory
    // files; saving writes into the downloads folder, which the page offers as a download.
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (dir, title);
        match kind {
            Ask::LibraryAdd | Ask::Open | Ask::Reference | Ask::Tip | Ask::OpenWasm | Ask::Watermark | Ask::Lut | Ask::Font | Ask::Audio | Ask::Trace | Ask::Palette | Ask::PalettePicture | Ask::Model3d(_) => {
                let many = kind == Ask::LibraryAdd;
                wasm_bindgen_futures::spawn_local(async move {
                    let d = rfd::AsyncFileDialog::new();
                    // iPad Safari greys out files whose type it does not know (brushes, .sai2,
                    // .psd…) when the picker lists extensions: every file can be picked, and the
                    // app tells about one it cannot open
                    let _ = &filters;
                    let handles = if many { d.pick_files().await.unwrap_or_default() } else { d.pick_file().await.into_iter().collect() };
                    let mut paths = Vec::new();
                    for h in handles {
                        let path = Path::new(paint_core::fs::UPLOADS).join(h.file_name());
                        paint_core::fs::insert(&path, h.read().await);
                        paths.push(path);
                    }
                    let _ = tx.send(if paths.is_empty() { Some(Vec::new()) } else { Some(paths) });
                    ctx.request_repaint();
                });
            }
            _ => {
                let ext = filters.first().and_then(|(_, e)| e.first()).copied().unwrap_or("png");
                let name = name.unwrap_or_else(|| format!("{}.{ext}", tr("Untitled")));
                let _ = tx.send(Some(vec![Path::new(paint_core::fs::DOWNLOADS).join(name)]));
                ctx.request_repaint();
            }
        }
    }
    Pending { ask, rx, started: Instant::now() }
}

impl Pending {
    /// Ответ, если он уже есть.
    pub fn poll(&self) -> Option<Answer> {
        let picked = match self.rx.try_recv() {
            Ok(picked) => picked,
            Err(std::sync::mpsc::TryRecvError::Empty) => return None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => return Some(Answer::Cancelled),
        };
        Some(match picked {
            Some(v) if self.ask == Ask::LibraryAdd => Answer::Many(v),
            Some(mut v) if !v.is_empty() => Answer::Path(v.swap_remove(0)),
            Some(_) => Answer::Cancelled,
            // Быструю отмену нельзя отличить от сбоя portal. Без пути
            // допустимо предложить другое окно, но не начать запись.
            None if matches!(self.ask, Ask::Export(_) | Ask::AnimExport(_) | Ask::RecordExport(_) |
                Ask::SaveBrush(_) | Ask::SaveBrushSet | Ask::SavePlugin) => Answer::Cancelled,
            None if cfg!(xdg) && self.started.elapsed() < Duration::from_millis(250) => Answer::Unavailable,
            None => Answer::Cancelled,
        })
    }
}

/// Путь с нужным расширением (системные окна Linux его не всегда добавляют).
pub fn with_ext(path: PathBuf, ext: &str) -> PathBuf {
    let has = path.extension().is_some_and(|e| {
        let e = e.to_string_lossy().to_lowercase();
        e == ext || (ext == "jpg" && e == "jpeg")
    });
    if has {
        path
    } else {
        let mut s = path.into_os_string();
        s.push(format!(".{ext}"));
        PathBuf::from(s)
    }
}

#[cfg(test)]
pub fn test_reply(ask: Ask, path: Option<PathBuf>) -> Pending {
    let (tx, rx) = channel();
    tx.send(path.map(|p| vec![p])).unwrap();
    Pending { ask, rx, started: Instant::now() }
}

#[test]
fn empty_export_response_never_falls_back_to_writing() {
    for ask in [Ask::Export("png"), Ask::AnimExport(0), Ask::RecordExport(0), Ask::SaveBrush(0)] {
        assert!(matches!(test_reply(ask, None).poll(), Some(Answer::Cancelled)));
    }
}
