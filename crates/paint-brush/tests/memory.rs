//! Where the memory goes in a typical painting (run: cargo test --release -p paint-brush --test memory -- --ignored --nocapture).

#[test]
#[ignore]
fn memory_report() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let (w, h) = (2732u32, 2048u32); // an iPad Air 13" screen
    let mut doc = Document::new(w, h);
    let mb = |b: usize| b as f64 / 1048576.0;
    let report = |doc: &Document, what: &str| {
        let mut px = 0;
        let mut solid = 0;
        let mut hgt = 0;
        let mut wet = 0;
        for l in &doc.layers {
            px += l.pixels.tiles.values().map(|t| t.bytes()).sum::<usize>();
            solid += l.pixels.tiles.values().filter(|t| t.0.iter().all(|p| *p == t.0[0])).count();
            hgt += l.height.tiles.values().map(|t| t.bytes()).sum::<usize>();
            wet += l.wet.tiles.values().map(|t| t.bytes()).sum::<usize>();
        }
        eprintln!(
            "{what:28} pixels {:7.1} MB ({} tiles, {solid} one colour)  height {:5.1} MB  wet {:5.1} MB  undo {:7.1} MB",
            mb(px), doc.layers.iter().map(|l| l.pixels.tiles.len()).sum::<usize>(), mb(hgt), mb(wet), mb(doc.history_bytes())
        );
    };
    report(&doc, "empty canvas");
    // a background layer painted all over (a flat colour, as with a fill)
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            doc.layers[0].pixels.set(x, y, [30000, 28000, 25000, 32768]);
        }
    }
    doc.share_solid_tiles();
    report(&doc, "filled background");
    let mut seed = 1u32;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        (seed % 10000) as f32 / 10000.0
    };
    let mut strokes = |doc: &mut Document, layer: usize, brush: &paint_brush::Brush, n: usize, rnd: &mut dyn FnMut() -> f32| {
        for _ in 0..n {
            let (x0, y0) = (rnd() * w as f32, rnd() * h as f32);
            let (dx, dy) = (rnd() * 600.0 - 300.0, rnd() * 600.0 - 300.0);
            let rgb = [(rnd() * 255.0) as u8, (rnd() * 255.0) as u8, (rnd() * 255.0) as u8];
            let mut st = brush.stroke(None);
            st.shape_colors = Some((rgb, [255, 255, 255]));
            for i in 0..=30 {
                let t = i as f32 / 30.0;
                st.add_point(InputPoint { x: x0 + dx * t, y: y0 + dy * t, pressure: 0.7 });
            }
            doc.live_finish(LiveStroke::new(vec![layer], st, rgb));
        }
    };
    let pen = paint_brush::ToolKind::Brush.new_brush();
    doc.add_layer("sketch");
    strokes(&mut doc, 1, &pen, 100, &mut rnd);
    report(&doc, "+100 brush strokes");
    let oil = paint_brush::real_brushes().into_iter().find(|(n, _)| *n == "Масло: плоская").unwrap().1;
    doc.add_layer("oil");
    strokes(&mut doc, 2, &oil, 100, &mut rnd);
    report(&doc, "+100 real oil strokes");
}
