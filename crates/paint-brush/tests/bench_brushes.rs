//! How long brushes take on a big canvas:
//! `BB_N=4096 PAINT_THREADS=1 cargo test --release -p paint-brush --test bench_brushes -- --ignored --nocapture`
//! (`PAINT_THREADS=1` is the browser, which has no threads; `BB_ONLY=name` one brush).
use paint_brush::{Brush, ToolKind};
use paint_core::{Document, InputPoint, LiveStroke};
use std::time::Instant;

fn brushes() -> Vec<(String, Brush)> {
    let mut v: Vec<(String, Brush)> = Vec::new();
    for k in [ToolKind::Pencil, ToolKind::AirBrush, ToolKind::Brush, ToolKind::Water] {
        v.push((format!("{k:?}"), k.new_brush()));
    }
    for g in 0..paint_brush::sai2_tool::PRESET_GROUPS.len() {
        for (_, b) in paint_brush::sai2_tool::preset_group(g) {
            let name = b.custom.clone().unwrap_or_default();
            if ["Water", "Oil", "Chalk"].contains(&name.as_str()) && !v.iter().any(|(n, _)| *n == name) {
                v.push((name, b));
            }
        }
    }
    for (n, b) in paint_brush::real_brushes().into_iter().take(3) {
        v.push((format!("real {n}"), b));
    }
    v
}

/// A painted canvas: soft bands of colour, so mixing brushes have something to pick up.
fn canvas(n: u32) -> Document {
    let mut doc = Document::new(n, n);
    let layer = &mut doc.layers[0];
    for y in 0..n as i32 {
        for x in 0..n as i32 {
            let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
            let c = [0.5 + 0.4 * (fx * 7.0).sin(), 0.5 + 0.4 * (fy * 5.0).cos(), 0.5 + 0.3 * ((fx + fy) * 4.0).sin(), 1.0];
            layer.pixels.set(x, y, paint_core::pixel::from_f32(c));
        }
    }
    doc
}

#[test]
#[ignore = "benchmark"]
fn bench_brushes() {
    let n: u32 = std::env::var("BB_N").ok().and_then(|v| v.parse().ok()).unwrap_or(4096);
    let only = std::env::var("BB_ONLY").ok();
    let base = canvas(n);
    eprintln!("canvas {n}px, {} threads", paint_core::threads());
    for (name, brush) in brushes() {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        for size in std::env::var("BB_SIZES").ok().map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect::<Vec<f32>>()).unwrap_or(vec![30.0, 300.0, 1000.0]) {
            let mut doc = Document::new(n, n);
            doc.layers[0].pixels = base.layers[0].pixels.clone();
            let mut b = brush.clone();
            b.params.size = size;
            let st = b.stroke(None);
            let mut live = LiveStroke::new(vec![0], st, [200, 60, 40]);
            // an S across the canvas, 60 frames of input at 120 Hz pen rate
            let pts = 240;
            let t0 = Instant::now();
            let mut worst = 0.0f64;
            let (mut add_t, mut upd_t) = (0.0f64, 0.0f64);
            for i in 0..pts {
                let t = i as f32 / (pts - 1) as f32;
                let x = n as f32 * (0.15 + 0.7 * t);
                let y = n as f32 * (0.5 + 0.25 * (t * std::f32::consts::TAU).sin());
                let p = InputPoint { x, y, pressure: 0.4 + 0.6 * (t * 3.14).sin() };
                let ta = Instant::now();
                live.stroke.add_point(p);
                add_t += ta.elapsed().as_secs_f64();
                if i % 4 == 3 {
                    let tf = Instant::now();
                    doc.live_update(&mut live);
                    worst = worst.max(tf.elapsed().as_secs_f64());
                    upd_t += tf.elapsed().as_secs_f64();
                }
            }
            let tf = Instant::now();
            doc.live_finish(live);
            let fin = tf.elapsed().as_secs_f64();
            // what the stroke laid, to compare runs (FNV over the layer's tiles in order)
            let mut keys: Vec<_> = doc.layers[0].pixels.tiles.keys().copied().collect();
            keys.sort_unstable();
            let mut h: u64 = 0xcbf29ce484222325;
            for k in keys {
                for px in doc.layers[0].pixels.tiles[&k].0.iter() {
                    for c in px {
                        h = (h ^ *c as u64).wrapping_mul(0x100000001b3);
                    }
                }
            }
            let total = t0.elapsed().as_secs_f64();
            eprintln!("{name:<16} {size:>5}px  total {:7.0} ms  worst frame {:6.0} ms  finish {:6.0} ms  (points {:5.0} ms, frames {:5.0} ms) #{:016x}", total * 1e3, worst * 1e3, fin * 1e3, add_t * 1e3, upd_t * 1e3, h);
        }
    }
}
