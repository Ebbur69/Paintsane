//! Clip Studio Paint files in the browser: reading them needs SQLite, which is C code and is
//! not built for WebAssembly, so `.clip`, `.sut` and `.bfps` files cannot be opened there.
//! These stand-ins keep the same functions and report a clear error.

pub mod csp {
    use std::path::Path;

    /// Кисть CSP в величинах GrazySAI (общая для всех чужих кистей).
    pub type CspBrush = crate::brush_tip::ImportedBrush;

    type Res<T> = Result<T, Box<dyn std::error::Error>>;

    pub fn load(_path: &Path) -> Res<Vec<CspBrush>> {
        Err("Clip Studio brushes are not available in the browser version".into())
    }
}

pub mod clip_doc {
    use paint_core::document::Document;
    use std::{error::Error, path::Path};

    type Res<T> = Result<T, Box<dyn Error>>;

    pub fn load(_path: &Path) -> Res<(Document, Vec<String>)> {
        Err("Clip Studio files are not available in the browser version".into())
    }
}

pub mod clip_3d {
    use paint_3d::model::Model;
    use std::{error::Error, path::Path};

    type Res<T> = Result<T, Box<dyn Error>>;

    /// Одна встроенная модель с проверенным внешним блоком и заголовком.
    pub struct EmbeddedModel {
        pub loader_id: i64,
        pub model_type: i64,
        pub revision: u32,
        pub kind: String,
        pub declared_data_len: u32,
        pub payload: Vec<u8>,
    }

    pub fn read_models(_path: &Path) -> Res<Vec<EmbeddedModel>> {
        Ok(Vec::new())
    }

    pub fn load_models(_path: &Path) -> Res<Vec<Model>> {
        Ok(Vec::new())
    }

    pub fn load_model(_path: &Path) -> Res<Model> {
        Err("Clip Studio 3D models are not available in the browser version".into())
    }
}
