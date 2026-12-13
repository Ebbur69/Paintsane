//! Превращает PaintTool SAI Ver.1 (`.sai`) в документ редактора: растровые слои, папки,
//! прозрачность и режимы наложения.

use crate::sai1::{self, Sai1Info, Sai1Layer};
use crate::sai2_doc::blend_from_tag;
use paint_core::{BlendMode, Document, Layer};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::io;
use std::path::Path;

pub struct Loaded {
    pub document: Document,
    pub info: Sai1Info,
    pub warnings: Vec<String>,
}

fn build(
    layers: &[Sai1Layer],
    children: &HashMap<u32, Vec<usize>>,
    index: usize,
    volume: &sai1::Volume,
    notes: &mut BTreeSet<String>,
    path: &mut HashSet<u32>,
) -> io::Result<Layer> {
    let li = &layers[index];
    if !path.insert(li.id) {
        notes.insert(format!("layer «{}»: nesting loop", li.name));
        return Ok(Layer::new(&li.name));
    }
    let display_name = if li.name.is_empty() { format!("Layer {:x}", li.id) } else { li.name.clone() };
    let mut layer = Layer::new(&display_name);
    layer.opacity = li.opacity.min(100) as f32 / 100.0;
    layer.visible = li.visible;
    layer.preserve_opacity = li.preserve;
    layer.clipping = li.clipping;
    layer.mode = blend_from_tag(&li.blend).unwrap_or_else(|| {
        notes.insert(format!("mode «{}» replaced with Normal", li.blend));
        BlendMode::Normal
    });
    if li.kind == 8 {
        layer.pass_through = li.blend == "pass";
        let kids = children.get(&li.id).cloned().unwrap_or_default();
        let mut out = Vec::with_capacity(kids.len());
        for k in kids {
            out.push(build(layers, children, k, volume, notes, path)?);
        }
        layer.children = Some(out);
    } else {
        match li.kind {
            3 => layer.pixels = sai1::read_layer(volume, li)?,
            5 => {
                notes.insert(format!("SAI 1 linework layer «{}» not brought over: curves are not read", li.name));
            }
            6 => {
                notes.insert(format!("SAI 1 mask «{}» skipped", li.name));
            }
            k => {
                notes.insert(format!("SAI 1 layer «{}» of kind {k} skipped", li.name));
            }
        }
    }
    path.remove(&li.id);
    Ok(layer)
}

pub fn load(path: &Path) -> io::Result<Loaded> {
    let (volume, info) = sai1::read_info(path)?;
    let mut notes = BTreeSet::new();
    let children = sai1::layer_children(&info.layers);
    let ids: HashSet<u32> = info.layers.iter().map(|l| l.id).collect();
    let roots: Vec<usize> = (0..info.layers.len())
        .filter(|&i| info.layers[i].parent.is_none_or(|p| !ids.contains(&p)))
        .collect();
    let mut layers = Vec::with_capacity(roots.len());
    let mut path_ids = HashSet::new();
    for i in roots {
        layers.push(build(&info.layers, &children, i, &volume, &mut notes, &mut path_ids)?);
    }
    if layers.is_empty() {
        notes.insert("no layers found in the SAI 1 file".into());
        layers.push(Layer::new("Layer 1"));
    }
    let mut document = Document::new(info.width, info.height);
    document.layers = layers;
    if let Some(dpi) = info.dpi {
        document.resolution = (dpi / 2.54 * 65536.0).round() as u32;
    }
    Ok(Loaded { document, info, warnings: notes.into_iter().collect() })
}
