//! The real brushes: each lays paint (a quick look at them all: REAL_PNG=sheet.png).

#[test]
fn real_brushes_paint() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let list = paint_brush::real_brushes();
    let (w, h) = (900u32, 70 * list.len() as u32 + 20);
    let mut doc = Document::new(w, h);
    let white = [32768u16, 32768, 32768, 32768];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            doc.layers[0].pixels.set(x, y, white);
        }
    }
    for (row, (name, b)) in list.iter().enumerate() {
        let y0 = 45.0 + row as f32 * 70.0;
        for (k, rgb) in [[40u8, 70, 150], [210, 120, 40]].into_iter().enumerate() {
            let mut st = b.stroke(None);
            st.shape_colors = Some((rgb, [255, 255, 255]));
            for i in 0..=80 {
                let t = i as f32 / 80.0;
                let x = 40.0 + k as f32 * 120.0 + t * 680.0;
                let y = y0 + (t * 9.0 + k as f32).sin() * 10.0;
                st.add_point(InputPoint { x, y, pressure: (0.35 + 0.65 * (t * std::f32::consts::PI).sin()).max(0.2) });
            }
            doc.live_finish(LiveStroke::new(vec![0], st, rgb));
        }
        let painted = (40..860).filter(|&x| doc.layers[0].pixels.get(x, y0 as i32) != white).count();
        assert!(painted > 100, "{name} laid no paint");
    }
    if let Ok(p) = std::env::var("REAL_PNG") {
        paint_core::io::save_png(std::path::Path::new(&p), w, h, &doc.flatten()).unwrap();
    }
}
