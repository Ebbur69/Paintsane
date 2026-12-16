//! Чтение и запись файлов. Сейчас — `.sai2`: структура и пиксели растровых слоёв
//! (см. docs/03-sai2-format.md).

pub mod anim_export;
pub mod brush_tip;
#[cfg(not(target_arch = "wasm32"))]
pub mod clip_3d;
#[cfg(not(target_arch = "wasm32"))]
mod clip_3d_cipher;
#[cfg(not(target_arch = "wasm32"))]
mod clip_3d_mesh;
#[cfg(not(target_arch = "wasm32"))]
pub mod clip_doc;
pub mod convert;
#[cfg(not(target_arch = "wasm32"))]
pub mod csp;
#[cfg(target_arch = "wasm32")]
mod clip_web;
#[cfg(target_arch = "wasm32")]
pub use clip_web::{clip_3d, clip_doc, csp};
pub mod descriptor;
pub mod jssf;
pub mod krita;
pub mod mp4;
pub mod mypaint;
pub mod linework;
pub mod ora;
pub mod pack;
pub mod palette;
pub mod preview;
pub mod pat;
pub mod procreate;
pub mod psd;
pub mod record;
pub mod sai1;
pub mod sai1_doc;
pub mod sai2;
pub mod sai2_3d;
pub mod sai2_doc;
pub mod sai2_pixels;
pub mod sai2_text;
pub mod sai2_vector;
pub mod watermark;
pub mod sai2_write;
