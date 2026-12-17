//! Same strokes, every SAI tool: pixels to CMP_OUT/<name>.raw (RGBA, 512x256 per case).
use paint_brush::ToolKind;
use paint_core::{Document, InputPoint, LiveStroke};

#[test]
#[ignore = "comparison"]
fn cmp_brushes() {
    let out = std::path::PathBuf::from(std::env::var("CMP_OUT").unwrap());
    std::fs::create_dir_all(&out).unwrap();
    let mut tools: Vec<(String, paint_brush::Brush)> = Vec::new();
    for k in [ToolKind::Pencil, ToolKind::AirBrush, ToolKind::Brush, ToolKind::Water, ToolKind::Marker, ToolKind::Eraser, ToolKind::Blur, ToolKind::Smudge] {
        tools.push((format!("{k:?}"), k.new_brush()));
    }
    for g in 0..paint_brush::sai2_tool::PRESET_GROUPS.len() {
        for (cell, b) in paint_brush::sai2_tool::preset_group(g) {
            tools.push((format!("g{g}c{cell}-{}", b.custom.clone().unwrap_or_default()), b));
        }
    }
    let (w, h) = (512u32, 256u32);
    for (name, brush) in tools {
        for (case, size, bands) in [("s20", 20.0f32, false), ("s60", 60.0, false), ("mix", 60.0, true)] {
            let mut doc = Document::new(w, h);
            if bands {
                for y in 0..h as i32 {
                    for x in 0..w as i32 {
                        let c = if (x / 64) % 2 == 0 { [0.1, 0.3, 0.8, 1.0] } else { [0.9, 0.8, 0.1, 1.0] };
                        doc.layers[0].pixels.set(x, y, paint_core::pixel::from_f32(c));
                    }
                }
            }
            let mut b = brush.clone();
            b.params.size = size;
            let mut live = LiveStroke::new(vec![0], b.stroke(None), [200, 40, 40]);
            let pts = 120;
            for i in 0..pts {
                let t = i as f32 / (pts - 1) as f32;
                let p = InputPoint { x: 40.0 + 430.0 * t, y: 128.0 + 70.0 * (t * 6.283).sin(), pressure: (t * 3.1416).sin().max(0.05) };
                live.stroke.add_point(p);
                if i % 4 == 3 {
                    doc.live_update(&mut live);
                }
            }
            doc.live_finish(live);
            let px = doc.flatten();
            let safe: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
            std::fs::write(out.join(format!("{safe}-{case}.raw")), &px).unwrap();
        }
    }
}
