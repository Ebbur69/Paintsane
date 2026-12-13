//! FBX in the browser: the ufbx library is C code and is not built for WebAssembly,
//! so FBX models cannot be opened there. glTF, OBJ, VRM, PMX and COLLADA still work.

use crate::model::{err, Model, Res};

pub fn texture_files(_data: &[u8]) -> Vec<String> {
    Vec::new()
}

pub fn load(_data: &[u8], _files: &[(String, Vec<u8>)]) -> Res<Model> {
    err("FBX is not available in the browser version")
}
