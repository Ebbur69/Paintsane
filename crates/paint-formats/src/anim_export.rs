//! Вывод анимации: GIF, анимированный PNG (APNG), набор PNG по кадрам и видео через ffmpeg
//! (если он установлен). Кадры — готовые RGBA по 8 бит одного размера.

use std::io::Write;
use std::path::{Path, PathBuf};

type Res<T> = Result<T, String>;

// Не открывать прежний файл на усечение до завершения кодирования.
fn publish(path: &Path, write: impl FnOnce(&Path) -> Res<()>) -> Res<()> {
    paint_core::io::atomic_output(path, |tmp| write(tmp).map_err(Into::into))
        .map_err(|e| e.to_string())
}

/// GIF: 256 цветов на кадр (NeuQuant), задержка — по частоте кадров (в сотых секунды).
pub fn gif(path: &Path, w: u32, h: u32, fps: u16, looped: bool, frames: impl Iterator<Item = Vec<u8>>) -> Res<()> {
    publish(path, |tmp| write_gif(tmp, w, h, fps, looped, frames))
}

fn write_gif(path: &Path, w: u32, h: u32, fps: u16, looped: bool, frames: impl Iterator<Item = Vec<u8>>) -> Res<()> {
    if w > u16::MAX as u32 || h > u16::MAX as u32 {
        return Err("GIF: canvas larger than 65535 pixels".into());
    }
    let file = paint_core::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut enc = gif::Encoder::new(std::io::BufWriter::new(file), w as u16, h as u16, &[]).map_err(|e| e.to_string())?;
    enc.set_repeat(if looped { gif::Repeat::Infinite } else { gif::Repeat::Finite(0) }).map_err(|e| e.to_string())?;
    let delay = (100.0 / fps.max(1) as f64).round().max(1.0) as u16;
    let mut any = false;
    for mut f in frames {
        if w as u64 * h as u64 * 4 != f.len() as u64 {
            return Err("GIF: wrong frame size".into());
        }
        any = true;
        let mut frame = gif::Frame::from_rgba_speed(w as u16, h as u16, &mut f, 10);
        frame.delay = delay;
        frame.dispose = gif::DisposalMethod::Background;
        enc.write_frame(&frame).map_err(|e| e.to_string())?;
    }
    if !any {
        return Err("GIF: no frames".into());
    }
    enc.into_inner().map_err(|e| e.to_string())?.flush().map_err(|e| e.to_string())
}

/// Анимированный PNG: полный цвет и прозрачность.
pub fn apng(path: &Path, w: u32, h: u32, fps: u16, looped: bool, frames: Vec<Vec<u8>>) -> Res<()> {
    apng_stream(path, w, h, fps, looped, frames.len(), frames.into_iter())
}

/// Таймлайн рендерит по одному кадру. Память не зависит от длины ролика.
pub fn apng_stream(path: &Path, w: u32, h: u32, fps: u16, looped: bool, count: usize, frames: impl Iterator<Item = Vec<u8>>) -> Res<()> {
    if count == 0 || count > u32::MAX as usize {
        return Err("APNG: wrong number of frames".into());
    }
    publish(path, |tmp| {
        let file = paint_core::fs::File::create(tmp).map_err(|e| e.to_string())?;
        let mut out = std::io::BufWriter::new(file);
        let mut enc = png::Encoder::new(&mut out, w, h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.set_animated(count as u32, if looped { 0 } else { 1 }).map_err(|e| e.to_string())?;
        enc.set_frame_delay(1, fps.max(1)).map_err(|e| e.to_string())?;
        let mut wr = enc.write_header().map_err(|e| e.to_string())?;
        let mut written = 0;
        for f in frames {
            wr.write_image_data(&f).map_err(|e| e.to_string())?;
            written += 1;
        }
        if written != count {
            return Err("APNG: the number of frames does not match".into());
        }
        wr.finish().map_err(|e| e.to_string())?;
        out.flush().map_err(|e| e.to_string())
    })
}

/// Кадры отдельными PNG: `<имя>_0001.png`, `<имя>_0002.png`… рядом с `path`. Возвращает пути.
pub fn png_sequence(path: &Path, w: u32, h: u32, frames: impl Iterator<Item = Vec<u8>>) -> Res<Vec<PathBuf>> {
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "frame".into());
    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    // Системный диалог проверяет имя без номера. Нумерованные файлы
    // резервируем отдельно и при ошибке убираем только свои результаты.
    let mut out = Vec::new();
    let result = (|| -> Res<()> {
        for (i, f) in frames.enumerate() {
            let p = dir.join(format!("{stem}_{:04}.png", i + 1));
            // In the browser an empty reserved file would be handed over as a download of its own:
            // there only check that the name is free.
            #[cfg(target_arch = "wasm32")]
            if paint_core::fs::exists(&p) {
                return Err(format!("{}: already exists", p.display()));
            }
            #[cfg(not(target_arch = "wasm32"))]
            std::fs::File::create_new(&p).map_err(|e| format!("{}: {e}", p.display()))?;
            out.push(p.clone());
            paint_core::io::save_png(&p, w, h, &f).map_err(|e| e.to_string())?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        for p in out {
            let _ = paint_core::fs::remove_file(p);
        }
        return Err(e);
    }
    Ok(out)
}

/// Спрайт-лист для игровых движков: все кадры упаковываются в сеточный атлас (PNG), рядом
/// пишется JSON с прямоугольниками кадров (имя, координаты, размер, длительность).
/// `cols` — число колонок (0 — авто, близкое к квадрату); `padding` — зазор между кадрами
/// в пикселях (по краям атласа зазора нет); `first` — номер первого кадра таймлайна (для имён
/// в JSON. Возвращает размер атласа и число кадров.
#[allow(clippy::too_many_arguments, reason = "формат экспорта: путь к PNG, путь к JSON, размер холста, сетка, зазор, fps, первый кадр, кадры")]
pub fn sprite_sheet(png: &Path, json: &Path, w: u32, h: u32, cols: u32, padding: u32, fps: u16, first: u32, frames: impl Iterator<Item = Vec<u8>>) -> Res<(u32, u32, usize)> {
    let frames: Vec<Vec<u8>> = frames.collect();
    let n = frames.len();
    if n == 0 {
        return Err("Sprite sheet: no frames".into());
    }
    let fw = w as usize;
    let fh = h as usize;
    if fw == 0 || fh == 0 {
        return Err("Sprite sheet: empty canvas".into());
    }
    for f in &frames {
        if fw * fh * 4 != f.len() {
            return Err("Sprite sheet: wrong frame size".into());
        }
    }
    let cols = if cols == 0 { ((n as f64).sqrt().ceil() as usize).max(1) } else { cols as usize };
    let cols = cols.min(n);
    let rows = n.div_ceil(cols);
    let pad = padding as usize;
    let cell_w = fw + pad;
    let cell_h = fh + pad;
    let atlas_w = (cols * cell_w - pad) as u32;
    let atlas_h = (rows * cell_h - pad) as u32;
    if (atlas_w as u64) * (atlas_h as u64) > (1u64 << 29) {
        return Err("Sprite sheet: too large (needs more than 2 GB of memory at once)".into());
    }
    let mut atlas = vec![0u8; atlas_w as usize * atlas_h as usize * 4];
    for (i, f) in frames.iter().enumerate() {
        let ox = (i % cols) * cell_w;
        let oy = (i / cols) * cell_h;
        for y in 0..fh {
            let src = &f[y * fw * 4..(y + 1) * fw * 4];
            let start = ((oy + y) * atlas_w as usize + ox) * 4;
            atlas[start..start + src.len()].copy_from_slice(src);
        }
    }
    paint_core::io::save_png(png, atlas_w, atlas_h, &atlas).map_err(|e| e.to_string())?;
    let dur = (1000.0 / fps.max(1) as f64).round() as u32;
    let img = png.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "sheet.png".into());
    let mut s = format!("{{\n  \"image\": \"{img}\",\n  \"size\": {{ \"width\": {atlas_w}, \"height\": {atlas_h} }},\n  \"fps\": {fps},\n  \"frame_count\": {n},\n  \"frames\": [\n");
    for i in 0..n {
        let x = (i % cols) * cell_w;
        let y = (i / cols) * cell_h;
        let comma = if i + 1 < n { "," } else { "" };
        s.push_str(&format!("    {{ \"name\": \"frame_{:03}\", \"x\": {x}, \"y\": {y}, \"width\": {w}, \"height\": {h}, \"duration_ms\": {dur} }}{comma}\n", first + i as u32));
    }
    s.push_str("  ]\n}\n");
    publish(json, |tmp| paint_core::fs::write(tmp, s).map_err(|e| e.to_string()))?;
    Ok((atlas_w, atlas_h, n))
}

/// Есть ли ffmpeg (для видео).
pub fn has_ffmpeg() -> bool {
    std::process::Command::new("ffmpeg").arg("-version").stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

/// Видео MP4 (H.264) через ffmpeg: кадры идут ему по трубе; нечётный размер дополняется на точку.
pub fn video(path: &Path, w: u32, h: u32, fps: u16, frames: impl Iterator<Item = Vec<u8>>) -> Res<()> {
    publish(path, |tmp| write_video(tmp, w, h, fps, frames))
}

fn write_video(path: &Path, w: u32, h: u32, fps: u16, frames: impl Iterator<Item = Vec<u8>>) -> Res<()> {
    let mut child = std::process::Command::new("ffmpeg")
        .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{w}x{h}"), "-r", &fps.max(1).to_string(), "-i", "-"])
        .args(["-vf", "pad=ceil(iw/2)*2:ceil(ih/2)*2", "-c:v", "libx264", "-pix_fmt", "yuv420p", "-f", "mp4"])
        .arg(path)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("ffmpeg did not start (install it from ffmpeg.org): {e}"))?;
    let mut broken = false;
    {
        let mut stdin = child.stdin.take().ok_or("ffmpeg: no input")?;
        for f in frames {
            if stdin.write_all(&f).is_err() {
                broken = true;
                break;
            }
        }
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if out.status.success() && !broken {
        Ok(())
    } else {
        Err(format!("ffmpeg: {}", String::from_utf8_lossy(&out.stderr).trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frames(n: usize) -> Vec<Vec<u8>> {
        (0..n).map(|k| (0..16 * 8).flat_map(|i| if i % 16 == k { [255, 0, 0, 255] } else { [255, 255, 255, 255] }).collect()).collect()
    }

    #[test]
    fn failed_export_preserves_existing_files() {
        let dir = std::env::temp_dir().join(format!("gs-export-check-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = dir.join("a.gif");
        std::fs::write(&path, b"old").unwrap();
        assert!(gif(&path, 16, 8, 10, true, std::iter::once(vec![0; 3])).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        assert!(apng_stream(&path, 16, 8, 10, true, 2, frames(1).into_iter()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        let occupied = dir.join("seq_0002.png");
        std::fs::write(&occupied, b"original").unwrap();
        assert!(png_sequence(&dir.join("seq.png"), 16, 8, frames(3).into_iter()).is_err());
        assert_eq!(std::fs::read(&occupied).unwrap(), b"original");
        assert!(!dir.join("seq_0001.png").exists());
        assert!(!dir.join("seq_0003.png").exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 2);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn gif_and_apng_decode_back() {
        let dir = paint_core::fs::temp_dir().join(format!("gs-anim-{}", paint_core::fs::process_id()));
        paint_core::fs::create_dir_all(&dir).unwrap();
        let g = dir.join("a.gif");
        gif(&g, 16, 8, 10, true, frames(5).into_iter()).unwrap();
        let mut opts = gif::DecodeOptions::new();
        opts.set_color_output(gif::ColorOutput::RGBA);
        let mut dec = opts.read_info(paint_core::fs::File::open(&g).unwrap()).unwrap();
        let mut n = 0;
        while let Some(f) = dec.read_next_frame().unwrap() {
            assert_eq!(f.delay, 10);
            n += 1;
        }
        assert_eq!(n, 5);
        let a = dir.join("a.png");
        apng(&a, 16, 8, 12, true, frames(4)).unwrap();
        let dec = png::Decoder::new(paint_core::fs::File::open(&a).unwrap());
        let r = dec.read_info().unwrap();
        let ac = r.info().animation_control().unwrap();
        assert_eq!((ac.num_frames, ac.num_plays), (4, 0));
        let seq = png_sequence(&dir.join("k.png"), 16, 8, frames(3).into_iter()).unwrap();
        assert_eq!(seq.len(), 3);
        assert!(seq[2].ends_with("k_0003.png"));
        paint_core::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn sprite_sheet_packs_grid_and_json() {
        let dir = std::env::temp_dir().join(format!("gs-sheet-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("sheet.png");
        let json = dir.join("sheet.json");
        // 5 кадров 16×8, 2 колонки → 3 ряда, зазор 1 px. Кадр k красный в пикселе (k, 0).
        let (aw, ah, n) = sprite_sheet(&png, &json, 16, 8, 2, 1, 10, 3, frames(5).into_iter()).unwrap();
        assert_eq!((aw, ah, n), (33, 26, 5)); // 2×16+1=33; 3×8+2=26
        let (dw, dh, img) = paint_core::io::load_png(&png).unwrap();
        assert_eq!((dw, dh), (33, 26));
        let px = |x: u32, y: u32| &img[((y * aw + x) * 4) as usize..];
        // Кадр 0 — ячейка (0,0): красный в (0,0); кадр 1 — ячейка (17,0): красный в (18,0);
        // кадр 4 — ячейка (0,18): красный в (4,18).
        assert_eq!(&px(0, 0)[..3], &[255u8, 0, 0]);
        assert_eq!(&px(18, 0)[..3], &[255u8, 0, 0]);
        assert_eq!(&px(4, 18)[..3], &[255u8, 0, 0]);
        // Зазор между кадрами прозрачен.
        assert_eq!(&px(16, 0)[..4], &[0u8, 0, 0, 0]);
        // Фон ячеек — белый (кадры из frames() белые, кроме красного пикселя).
        assert_eq!(&px(5, 0)[..3], &[255u8, 255, 255]);
        // JSON: счётчик, имена от 3-го кадра таймлайна, координаты, длительность.
        let text = std::fs::read_to_string(&json).unwrap();
        assert!(text.contains("\"frame_count\": 5"));
        assert!(text.contains("\"name\": \"frame_003\""));
        assert!(text.contains("\"name\": \"frame_007\""));
        assert!(text.contains("\"x\": 17"));
        assert!(text.contains("\"y\": 18"));
        assert!(text.contains("\"duration_ms\": 100"));
        assert!(text.contains("\"image\": \"sheet.png\""));
        std::fs::remove_dir_all(dir).ok();
    }
}
