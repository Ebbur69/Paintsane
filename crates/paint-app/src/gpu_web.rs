//! The browser version draws through WebGL (glow), which has no compute shaders: the work the
//! desktop does on the graphics card (Gaussian blur, compositing, 3D) is done by the
//! processor. These stand-ins keep the callers unchanged, and keep wgpu out of the download.

pub mod gpu_filter {
    use paint_core::tile::ColorMap;

    pub struct Gpu;

    pub fn current() -> Option<Gpu> {
        None
    }

    impl Gpu {
        pub fn gaussian(&self, _src: &ColorMap, _w: u32, _h: u32, _radius: f64, _sel: &(dyn Fn(i32, i32) -> u32 + Sync)) -> Option<ColorMap> {
            None
        }
    }
}

pub mod gpu_composite {
    use paint_core::tile::Key;
    use paint_core::Document;

    pub const MIN_QUEUE: usize = 512;
    pub const BATCH: usize = 128;

    #[derive(Default)]
    pub struct Race;

    impl Race {
        pub fn wanted(&self, _queue: usize) -> bool {
            false
        }
        pub fn note_cpu(&mut self, _per_tile: f64) {}
        pub fn render(&mut self, _doc: &Document, _keys: &[Key]) -> Option<Vec<(Key, Vec<u8>)>> {
            None
        }
    }
}

pub mod gpu_3d {
    use paint_3d::model::Model;
    use paint_3d::scene::Scene;
    use std::sync::Arc;

    pub fn render(_scene: &Scene, _models: &[Arc<Model>], _w: u32, _h: u32) -> Option<Vec<u8>> {
        None
    }

    pub fn release() {}
}
