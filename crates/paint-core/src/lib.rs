//! Ядро редактора: пиксели, плитки, слои, наложение, кисть, штрих, документ.
//! От интерфейса и планшета не зависит — всё проверяется тестами и рендером в файл.
// the browser build with threads (built with RUSTC_BOOTSTRAP for -Z build-std): the wait on
// shared memory is not stable yet
#![cfg_attr(all(target_arch = "wasm32", target_feature = "atomics"), feature(stdarch_wasm_atomic_wait))]

pub mod adjust;
pub mod anim;
pub mod colorize;
pub mod curve;
pub mod dynamics;
pub mod blend;
pub mod brush;
pub mod canvas_ops;
pub mod dab;
pub mod document;
pub mod effects;
pub mod filters;
pub mod gridwarp;
pub mod inpaint;
pub mod io;
pub mod layer;
pub mod mix;
pub mod history_disk;
pub mod paper;
pub mod real;
pub mod pack;
pub mod pigment;
pub mod pixel;
pub mod proof;
pub mod puppet;
pub mod resample;
pub mod scatter;
pub mod selection;
pub(crate) mod simd;
pub mod stabilizer;
pub mod stroke;
pub mod style;
pub mod tile;
pub mod vector;
pub mod vectorize;

pub use blend::BlendMode;
pub use brush::BrushParams;
pub use document::{Change, Document, LiveStroke, StepInfo, StepKind};
pub use layer::Layer;
pub use stabilizer::Stabilizer;
pub use stroke::{InputPoint, Mirror, Radial, Stamp, Stroke, Tip};

/// Scoped threads that run one after another in the browser.
pub mod par;
/// `std::fs`, or files in memory in the browser.
pub mod fs;

/// Число потоков для параллельного счёта (ядра машины). Запоминается при первом вызове:
/// `available_parallelism` в Linux читает cgroup при каждом вызове — это десятки микросекунд,
/// а горячие места (каждое движение пера) спрашивают его постоянно.
/// In the browser there are no threads, so it is 1.
#[cfg(not(target_arch = "wasm32"))]
pub fn threads() -> usize {
    static N: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    // PAINT_THREADS: a fixed count (1 measures the browser, which has no threads)
    *N.get_or_init(|| std::env::var("PAINT_THREADS").ok().and_then(|v| v.parse().ok()).filter(|n| *n > 0).unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get())))
}

/// In the browser: the workers of the pool, when the page may share memory with them
/// (`par::workers`), else 1.
#[cfg(target_arch = "wasm32")]
pub fn threads() -> usize {
    par::workers().max(1)
}

/// Light mode (tablets, slow computers): real brushes with half their hairs, the relief laid
/// in longer pieces while drawing.
pub mod lite {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ON: AtomicBool = AtomicBool::new(false);
    pub fn set(on: bool) {
        ON.store(on, Ordering::Relaxed);
    }
    pub fn on() -> bool {
        ON.load(Ordering::Relaxed)
    }
}

