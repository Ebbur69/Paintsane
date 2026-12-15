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

/// Wet paint mixes as pigment (blue into yellow gives green); dry paint is painted over; the
/// wetness is kept only while it is wet, and undo takes it back.
#[test]
fn real_paint_wet_and_dry() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let flat = paint_brush::real_brushes().into_iter().find(|(n, _)| *n == "Масло: плоская").unwrap().1;
    let white = [32768u16, 32768, 32768, 32768];
    let cross = |dry: bool| {
        let mut doc = Document::new(300, 300);
        for y in 0..300 {
            for x in 0..300 {
                doc.layers[0].pixels.set(x, y, white);
            }
        }
        let go = |doc: &mut Document, rgb: [u8; 3], across: bool| {
            let mut st = flat.stroke(None);
            st.shape_colors = Some((rgb, [255, 255, 255]));
            for i in 0..=40 {
                let t = 20.0 + i as f32 * 6.5;
                let (x, y) = if across { (t, 150.0) } else { (150.0, t) };
                st.add_point(InputPoint { x, y, pressure: 0.9 });
            }
            doc.live_finish(LiveStroke::new(vec![0], st, rgb));
        };
        go(&mut doc, [30, 60, 200], true);
        assert!(!doc.layers[0].wet.tiles.is_empty(), "the stroke left no wet paint");
        if dry {
            // long enough for oil to dry
            doc.layers[0].wet_clock += 2000;
        }
        go(&mut doc, [240, 210, 20], false);
        let px = doc.layers[0].pixels.get(150, 150);
        (doc, [px[0] as f32 / 32768.0, px[1] as f32 / 32768.0, px[2] as f32 / 32768.0])
    };
    let (mut doc, wet) = cross(false);
    let (_, dry) = cross(true);
    eprintln!("wet crossing {wet:?}, dry crossing {dry:?}");
    // into wet blue, the yellow turns green: less red than over dry paint
    assert!(wet[0] < dry[0] - 0.08, "no mixing: wet {wet:?} dry {dry:?}");
    assert!(wet[1] > wet[0] && wet[1] > wet[2], "not green: {wet:?}");
    // undo takes the second stroke's wetness back
    let tiles = doc.layers[0].wet.tiles.len();
    doc.undo();
    doc.undo();
    assert!(doc.layers[0].wet.tiles.len() < tiles || doc.layers[0].wet.tiles.is_empty());
    // dry paint costs no memory: after a while the wet tiles are dropped
    let (mut doc, _) = cross(true);
    doc.layers[0].wet_clock = doc.layers[0].wet_clock.wrapping_add(5000) / 64 * 64 + 63;
    let flat2 = flat.clone();
    let mut st = flat2.stroke(None);
    st.add_point(InputPoint { x: 10.0, y: 10.0, pressure: 1.0 });
    st.add_point(InputPoint { x: 12.0, y: 10.0, pressure: 1.0 });
    doc.live_finish(LiveStroke::new(vec![0], st, [0, 0, 0]));
    assert!(doc.layers[0].wet.tiles.len() <= 2, "dry tiles kept: {}", doc.layers[0].wet.tiles.len());
}

/// Watercolour flows: into a still wet wash the next colour runs and mixes; on a dry one it
/// keeps its edge. Undo puts every pixel back (WATER_PNG=sheet.png to look).
#[test]
fn watercolour_flow() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let mut water = paint_brush::real_brushes().into_iter().find(|(n, _)| *n == "Акварель: круглая").unwrap().1;
    if let Ok(f) = std::env::var("WATER_FLOW") {
        if let Some(r) = water.params.real.as_mut() {
            r.flow = f.parse().unwrap_or(r.flow);
        }
    }
    let (w, h) = (700u32, 300u32);
    let mut doc = Document::new(w, h);
    let white = [32768u16, 32768, 32768, 32768];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            doc.layers[0].pixels.set(x, y, white);
        }
    }
    let stroke = |doc: &mut Document, rgb: [u8; 3], pts: &[(f32, f32)]| {
        let mut st = water.stroke(None);
        st.shape_colors = Some((rgb, [255, 255, 255]));
        for &(x, y) in pts {
            st.add_point(InputPoint { x, y, pressure: 0.8 });
        }
        let mut live = LiveStroke::new(vec![0], st, rgb);
        // as the app paints: part of the stroke while the pen moves, the rest as it lifts
        let before: std::collections::HashSet<_> = doc.live_update(&mut live).into_iter().collect();
        let keys: std::collections::HashSet<_> = doc.live_finish(live).into_iter().collect();
        // every tile the stroke's passes touched is drawn again
        assert!(before.is_subset(&keys), "tiles changed but not redrawn: {:?}", before.difference(&keys).collect::<Vec<_>>());
    };
    let line = |x0: f32, y0: f32, x1: f32, y1: f32| (0..=30).map(|i| (x0 + (x1 - x0) * i as f32 / 30.0, y0 + (y1 - y0) * i as f32 / 30.0)).collect::<Vec<_>>();
    if std::env::var("WATER_SLOPE").is_ok() {
        stroke(&mut doc, [40, 80, 200], &line(60.0, 60.0, 640.0, 90.0));
        paint_core::io::save_png(std::path::Path::new(&std::env::var("WATER_PNG").unwrap()), w, h, &doc.flatten()).unwrap();
        return;
    }
    // left: blue, then yellow at once (wet in wet)
    stroke(&mut doc, [40, 80, 200], &line(60.0, 150.0, 300.0, 150.0));
    let before = doc.layers[0].pixels.clone();
    stroke(&mut doc, [240, 200, 20], &line(180.0, 40.0, 180.0, 260.0));
    // undo of the second stroke puts back the first exactly, flowed pixels too
    doc.undo();
    assert!(doc.layers[0].pixels == before, "undo left flowed pixels behind");
    doc.redo();
    // right: blue, dried, then yellow
    stroke(&mut doc, [40, 80, 200], &line(400.0, 150.0, 640.0, 150.0));
    doc.layers[0].wet.tiles.clear();
    stroke(&mut doc, [240, 200, 20], &line(520.0, 40.0, 520.0, 260.0));
    if let Ok(p) = std::env::var("WATER_PNG") {
        paint_core::io::save_png(std::path::Path::new(&p), w, h, &doc.flatten()).unwrap();
    }
}

/// Impasto follows the paint: a light stroke across wet thick paint levels it and drags the
/// paint to where it lifts; across dry paint it lies on top.
#[test]
fn real_relief_wet_and_dry() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let flat = paint_brush::real_brushes().into_iter().find(|(n, _)| *n == "Масло: плоская").unwrap().1;
    let run = |dry: bool| {
        let mut doc = Document::new(300, 300);
        let go = |doc: &mut Document, across: bool, pressure: f32| {
            let mut st = flat.stroke(None);
            st.shape_colors = Some(([200, 80, 40], [255, 255, 255]));
            for i in 0..=30 {
                let t = 40.0 + i as f32 * 6.0;
                let (x, y) = if across { (t, 150.0) } else { (150.0, t) };
                st.add_point(InputPoint { x, y, pressure });
            }
            doc.live_finish(LiveStroke::new(vec![0], st, [200, 80, 40]));
        };
        go(&mut doc, true, 1.0);
        let thick = doc.layers[0].height.get(150, 150);
        if dry {
            doc.layers[0].wet_clock += 2000;
        }
        go(&mut doc, false, 0.3);
        let h = &doc.layers[0].height;
        let path_mean = |y0: i32, y1: i32| (y0..y1).map(|y| h.get(150, y) as f32).sum::<f32>() / (y1 - y0) as f32;
        (thick, h.get(150, 150), path_mean(60, 100), path_mean(205, 222))
    };
    let (thick, wet_cross, wet_mid, wet_end) = run(false);
    let (_, dry_cross, dry_mid, dry_end) = run(true);
    eprintln!("first stroke {thick}; wet: cross {wet_cross} mid {wet_mid} end {wet_end}; dry: cross {dry_cross} mid {dry_mid} end {dry_end}");
    assert!(wet_cross <= thick + 4, "wet paint piled up instead of levelling: {wet_cross} vs {thick}");
    assert!(wet_cross + 10 < dry_cross, "wet and dry paint take the stroke alike: {wet_cross} vs {dry_cross}");
    assert!(dry_cross > thick, "paint over dry paint does not lie on top: {dry_cross} vs {thick}");
    assert!(wet_end > dry_end + 2.0, "the levelled paint was not dragged to the end: {wet_end} vs {dry_end}");
    let _ = (wet_mid, dry_mid);
}
