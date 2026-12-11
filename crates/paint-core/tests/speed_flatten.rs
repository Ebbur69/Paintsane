//! Замер сведения больших документов (OPT-02): сколько занимает показ всех плиток.
//! Запуск: `cargo test --release --test speed_flatten -- --ignored --nocapture`
//! Базовая линия фиксируется ДО правок ядра сведения; после правок значение не должно
//! вырасти, а отпечаток `render_tile_fingerprint` (tests/core.rs) — не измениться.

use paint_core::pixel::from_rgba8;
use paint_core::tile::Key;
use paint_core::{BlendMode, Document, Layer};

/// Документ: `layers` слоёв режима `mode`, заполненных узором целиком (чтобы плитки
/// были непустыми — быстрый путь сведения проходит по всем пикселям) и с
/// непрозрачностью 0.85 — как в реальной работе.
fn big_doc(w: u32, h: u32, layers: usize, mode: BlendMode) -> Document {
    let mut doc = Document::new(w, h);
    let nx = (w as i32 + paint_core::tile::TILE - 1) / paint_core::tile::TILE;
    let ny = (h as i32 + paint_core::tile::TILE - 1) / paint_core::tile::TILE;
    for i in 0..layers {
        let mut l = Layer::new("слой");
        l.mode = mode;
        l.opacity = 0.85;
        for ty in 0..ny {
            for tx in 0..nx {
                // заполняем плитку целиком через tile_mut — без HashMap-поиска на пиксель
                let t = l.pixels.tile_mut((tx, ty));
                for (j, v) in t.0.iter_mut().enumerate() {
                    let x = tx * paint_core::tile::TILE + (j % 64) as i32;
                    let y = ty * paint_core::tile::TILE + (j / 64) as i32;
                    *v = from_rgba8([
                        ((x as u32 * 7 + i as u32 * 40) % 256) as u8,
                        ((y as u32 * 3) % 256) as u8,
                        120,
                        200,
                    ]);
                }
            }
        }
        doc.layers.push(l);
    }
    doc
}

/// Ключи всех плиток документа (по верхнему слою — покрытие у всех слоёв одинаковое;
/// `Document::new` сам создаёт пустой нулевой слой).
fn tile_keys(doc: &Document) -> Vec<Key> {
    let mut keys: Vec<Key> = doc.layers[doc.layers.len() - 1].pixels.tiles.keys().copied().collect();
    keys.sort();
    keys
}

fn bench(mode: BlendMode, name: &str) {
    let doc = big_doc(2300, 4096, 5, mode);
    let keys = tile_keys(&doc);
    // первый прогон — разогрев (аллокатор, кэш плиток), замеряем второй
    for k in &keys {
        let _ = doc.render_tile(*k);
    }
    let t = std::time::Instant::now();
    for k in &keys {
        let _ = doc.render_tile(*k);
    }
    let dt = t.elapsed().as_secs_f32();
    let ms = dt * 1e3 / keys.len() as f32;
    eprintln!("{name}: {dt:.3} с ({} плиток, {ms:.1} мс/плитку)", keys.len());
}

#[test]
#[ignore]
fn bench_flatten_normal() {
    bench(BlendMode::Normal, "сведение Normal ×5 слоёв");
}

#[test]
#[ignore]
fn bench_flatten_multiply() {
    bench(BlendMode::Multiply, "сведение Multiply ×5 слоёв");
}

#[test]
#[ignore]
fn bench_flatten_mixed() {
    // как в реальной работе: снизу Normal, сверху режимы наложения
    let mut doc = big_doc(2300, 4096, 5, BlendMode::Normal);
    let n = doc.layers.len();
    for (i, m) in [BlendMode::Multiply, BlendMode::Screen, BlendMode::Overlay].into_iter().enumerate() {
        doc.layers[n - 3 + i].mode = m;
    }
    let keys = tile_keys(&doc);
    for k in &keys {
        let _ = doc.render_tile(*k);
    }
    let t = std::time::Instant::now();
    for k in &keys {
        let _ = doc.render_tile(*k);
    }
    let dt = t.elapsed().as_secs_f32();
    eprintln!("сведение смешанных режимов: {dt:.3} с ({} плиток)", keys.len());
}