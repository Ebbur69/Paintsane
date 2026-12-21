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
        // a bare painting knife lays no paint of its own: it only moves what is there
        let bare = b.params.real.is_some_and(|r| r.push > 0.0 && r.fill == 0.0);
        assert!(bare || painted > 100, "{name} laid no paint");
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
    // into wet blue, the yellow turns green/teal: less red than over dry paint
    assert!(wet[0] < dry[0] - 0.08, "no mixing: wet {wet:?} dry {dry:?}");
    assert!(wet[1] > wet[0], "no green shift: {wet:?}");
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
        (thick, h.get(150, 150), path_mean(60, 100), path_mean(165, 222))
    };
    let (thick, wet_cross, wet_mid, wet_end) = run(false);
    let (_, dry_cross, dry_mid, dry_end) = run(true);
    eprintln!("first stroke {thick}; wet: cross {wet_cross} mid {wet_mid} end {wet_end}; dry: cross {dry_cross} mid {dry_mid} end {dry_end}");
    assert!(wet_cross <= thick + 4, "wet paint piled up instead of levelling: {wet_cross} vs {thick}");
    assert!(wet_cross + 10 < dry_cross, "wet and dry paint take the stroke alike: {wet_cross} vs {dry_cross}");
    assert!(dry_cross > thick, "paint over dry paint does not lie on top: {dry_cross} vs {thick}");
    assert!(wet_end > dry_end + 1.0, "the levelled paint was not dragged toward the end: {wet_end} vs {dry_end}");
    let _ = (wet_mid, dry_mid);
}

/// A bare painting knife moves paint and lays none of its own (as ArtRage's: nothing to smear,
/// nothing happens); dragged out of a patch of paint it smears that paint along, thinning out.
/// A loaded knife lays its colour.
#[test]
fn painting_knife_moves_paint() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let list = paint_brush::real_brushes();
    let get = |n: &str| list.iter().find(|(name, _)| *name == n).unwrap().1.clone();
    let (knife, loaded, flat) = (get("Мастихин"), get("Мастихин: масляный"), get("Масло: плоская"));
    let drag = |doc: &mut Document, b: &paint_brush::Brush, rgb: [u8; 3], x0: f32, x1: f32| {
        let mut st = b.stroke(None);
        st.shape_colors = Some((rgb, [255, 255, 255]));
        for i in 0..=60 {
            st.add_point(InputPoint { x: x0 + (x1 - x0) * i as f32 / 60.0, y: 100.0, pressure: 0.8 });
        }
        doc.live_finish(LiveStroke::new(vec![0], st, rgb));
    };
    let alpha = |doc: &Document, x: i32| doc.layers[0].pixels.get(x, 100)[3];
    // on an empty canvas the bare knife does nothing, the loaded one lays paint
    let mut doc = Document::new(400, 200);
    drag(&mut doc, &knife, [200, 30, 30], 40.0, 360.0);
    assert!((40..360).all(|x| alpha(&doc, x) == 0), "a bare knife laid paint on an empty canvas");
    drag(&mut doc, &loaded, [200, 30, 30], 40.0, 360.0);
    assert!((60..340).filter(|&x| alpha(&doc, x) > 0).count() > 200, "a loaded knife laid no paint");
    // a blue patch on the left, the bare knife (red chosen) dragged from it to the right
    let mut doc = Document::new(400, 200);
    for y in [80.0f32, 90.0, 100.0, 110.0, 120.0] {
        let mut st = flat.stroke(None);
        st.shape_colors = Some(([30, 60, 200], [255, 255, 255]));
        for i in 0..=20 {
            st.add_point(InputPoint { x: 30.0 + i as f32 * 5.0, y, pressure: 1.0 });
        }
        doc.live_finish(LiveStroke::new(vec![0], st, [30, 60, 200]));
    }
    assert_eq!(alpha(&doc, 200), 0);
    drag(&mut doc, &knife, [200, 30, 30], 60.0, 360.0);
    let px = doc.layers[0].pixels.get(150, 100);
    assert!(px[3] > 0, "the knife smeared nothing past the patch");
    assert!(px[2] > px[0], "the knife laid its own red instead of the blue it dragged: {px:?}");
    // it thins out: less paint far from the patch than near it
    let near: u32 = (135..160).map(|x| alpha(&doc, x) as u32).sum();
    let far: u32 = (300..325).map(|x| alpha(&doc, x) as u32).sum();
    assert!(far < near, "the smear did not thin out ({near} near, {far} far)");
    if let Ok(p) = std::env::var("KNIFE_PNG") {
        paint_core::io::save_png(std::path::Path::new(&p), 400, 200, &doc.flatten()).unwrap();
    }
}

/// Many short strokes over wet paint (as "Paint from reference" lays them): the paint each
/// one levels is spread along its end, not dropped in a ball, so no field of round lumps.
#[test]
fn short_strokes_leave_no_lumps() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let flat = paint_brush::real_brushes().into_iter().find(|(n, _)| *n == "Масло: плоская").unwrap().1;
    let mut doc = Document::new(300, 300);
    let mut seed = 12345u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };
    for _ in 0..150 {
        let (x, y, a) = (40.0 + rnd() * 220.0, 40.0 + rnd() * 220.0, rnd() * 6.3);
        let mut st = flat.stroke(None);
        st.shape_colors = Some(([90, 140, 60], [255, 255, 255]));
        for i in 0..=8 {
            let t = i as f32 * 5.0;
            st.add_point(InputPoint { x: x + a.cos() * t, y: y + a.sin() * t, pressure: 0.8 });
        }
        doc.live_finish(LiveStroke::new(vec![0], st, [90, 140, 60]));
    }
    let h = &doc.layers[0].height;
    let (mut peak, mut sum, mut n) = (0u8, 0u64, 0u64);
    for y in 40..260 {
        for x in 40..260 {
            let v = h.get(x, y);
            peak = peak.max(v);
            sum += v as u64;
            n += 1;
        }
    }
    let mean = sum as f32 / n as f32;
    eprintln!("relief: mean {mean:.1}, peak {peak}");
    if let Ok(p) = std::env::var("RELIEF_PNG") {
        let px: Vec<u8> = (0..300).flat_map(|y| (0..300).map(move |x| (x, y))).flat_map(|(x, y)| { let v = h.get(x, y); [v, v, v, 255] }).collect();
        paint_core::io::save_png(std::path::Path::new(&p), 300, 300, &px).unwrap();
    }
    assert!((peak as f32) < mean * 3.0 + 40.0, "round lumps: peak {peak} over a mean of {mean:.1}");
}

/// Wet into wet: a red stroke across a wet blue one picks blue up and carries it on, as oil
/// paint does (the colours mix where they meet and after); and how long the strokes take.
#[test]
fn wet_colours_mix() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let list = paint_brush::real_brushes();
    for name in ["Масло: плоская", "Масло: круглая"] {
        let b = list.iter().find(|(n, _)| *n == name).unwrap().1.clone();
        let mut doc = Document::new(400, 300);
        let go = |doc: &mut Document, rgb: [u8; 3], across: bool| {
            let mut st = b.stroke(None);
            st.shape_colors = Some((rgb, [255, 255, 255]));
            for i in 0..=60 {
                let t = 20.0 + i as f32 * 6.0;
                let (x, y) = if across { (t, 150.0) } else { (150.0, t * 0.7) };
                st.add_point(InputPoint { x, y, pressure: 1.0 });
            }
            let t0 = std::time::Instant::now();
            doc.live_finish(LiveStroke::new(vec![0], st, rgb));
            t0.elapsed()
        };
        let t1 = go(&mut doc, [30, 60, 220], false);
        let t2 = go(&mut doc, [220, 30, 30], true);
        let px = |x: i32| { let p = doc.layers[0].pixels.get(x, 150); [p[0] >> 8, p[1] >> 8, p[2] >> 8, p[3] >> 8] };
        eprintln!("{name}: before {:?} cross {:?} after {:?} far {:?}; strokes {:?} {:?}", px(120), px(150), px(185), px(300), t1, t2);
        if let Ok(p) = std::env::var("MIX_PNG") {
            let l = &doc.layers[0].pixels;
            let img: Vec<u8> = (0..300).flat_map(|y| (0..400).map(move |x| (x, y))).flat_map(|(x, y)| { let q = l.get(x, y); let a = q[3] as u32; [q, q, q, q].len(); let w = |c: u16| ((c as u32 * 255 + (32768 - a) * 255) / 32768).min(255) as u8; [w(q[0]), w(q[1]), w(q[2]), 255] }).collect();
            paint_core::io::save_png(std::path::Path::new(&format!("{p}-{}.png", if name.contains("пл") { "flat" } else { "round" })), 400, 300, &img).unwrap();
        }
    }
}

/// How long the relief of a long stroke takes to lay (it is laid when the pen lifts).
#[test]
fn relief_time() {
    let b = paint_brush::real_brushes().into_iter().find(|(n, _)| *n == "Масло: плоская").unwrap().1;
    let trail: Vec<paint_core::InputPoint> = (0..400).map(|i| paint_core::InputPoint { x: 100.0 + i as f32 * 2.0, y: 300.0 + (i as f32 * 0.05).sin() * 100.0, pressure: 1.0 }).collect();
    let mut h = paint_core::tile::HeightMap::default();
    let t = std::time::Instant::now();
    for _ in 0..5 {
        paint_core::effects::lay_relief(&mut h, &trail, &b.params, None);
    }
    eprintln!("relief: {:?} a stroke", t.elapsed() / 5);
}

/// How long the screen takes to compose a canvas of many impasto layers (Paint from reference
/// paints each step on a layer of its own, each lit as relief).
#[test]
fn impasto_layers_render_time() {
    use paint_core::Document;
    let mut doc = Document::new(1024, 768);
    for l in 0..8 {
        if l > 0 {
            doc.add_layer("step");
        }
        let layer = doc.layers.last_mut().unwrap();
        for y in 0..768 {
            for x in 0..1024 {
                if (x / 7 + y / 11 + l) % 3 != 0 {
                    layer.pixels.set(x, y, [9000, 12000, 15000, 32768]);
                    layer.height.set(x, y, ((x * 7 + y * 3 + l * 50) % 255) as u8);
                }
            }
        }
        layer.effect = Some(paint_core::effects::Effect::Impasto { depth: 50, light: 135 });
    }
    let mut out = vec![0u8; 64 * 64 * 4];
    let t = std::time::Instant::now();
    let mut n = 0;
    for ky in 0..12 {
        for kx in 0..16 {
            doc.render_tile_into((kx, ky), &mut out);
            n += 1;
        }
    }
    eprintln!("impasto: {:?} a tile ({n} tiles, 8 layers)", t.elapsed() / n);
    for l in doc.layers.iter_mut() {
        l.effect = Some(paint_core::effects::Effect::Impasto { depth: 0, light: 135 });
    }
    let t = std::time::Instant::now();
    for ky in 0..12 {
        for kx in 0..16 {
            doc.render_tile_into((kx, ky), &mut out);
        }
    }
    eprintln!("set aside (depth 0): {:?} a tile", t.elapsed() / n);
    for l in doc.layers.iter_mut() {
        l.effect = None;
    }
    let t = std::time::Instant::now();
    for ky in 0..12 {
        for kx in 0..16 {
            doc.render_tile_into((kx, ky), &mut out);
        }
    }
    eprintln!("plain: {:?} a tile", t.elapsed() / n);
}

/// The relief shows while the stroke is drawn, and ends as when it is laid when the pen lifts.
#[test]
fn relief_while_drawing() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let b = paint_brush::real_brushes().into_iter().find(|(n, _)| *n == "Масло: плоская").unwrap().1;
    let pts: Vec<InputPoint> = (0..120).map(|i| InputPoint { x: 40.0 + i as f32 * 3.0, y: 150.0 + (i as f32 * 0.06).sin() * 60.0, pressure: 0.6 + 0.4 * (i as f32 * 0.05).sin().abs() }).collect();
    let mut whole = Document::new(420, 300);
    let mut st = b.stroke(None);
    st.shape_colors = Some(([200, 80, 40], [255, 255, 255]));
    for q in &pts {
        st.add_point(*q);
    }
    whole.live_finish(LiveStroke::new(vec![0], st, [200, 80, 40]));
    let mut live_doc = Document::new(420, 300);
    let mut st = b.stroke(None);
    st.shape_colors = Some(([200, 80, 40], [255, 255, 255]));
    let mut live = LiveStroke::new(vec![0], st, [200, 80, 40]);
    let mut seen_mid = false;
    for (i, q) in pts.iter().enumerate() {
        live.stroke.add_point(*q);
        live_doc.live_update(&mut live);
        if i == 80 {
            seen_mid = live_doc.layers[0].height.get(100, (150.0 + (20.0f32 * 0.06).sin() * 60.0) as i32) > 0;
        }
    }
    live_doc.live_finish(live);
    assert!(seen_mid, "no relief while the stroke was drawn");
    let (a, b) = (&whole.layers[0].height, &live_doc.layers[0].height);
    let (mut diff, mut n) = (0.0f64, 0usize);
    for y in 0..300 {
        for x in 0..420 {
            let (u, v) = (a.get(x, y), b.get(x, y));
            if u > 0 || v > 0 {
                diff += (u as f64 - v as f64).abs();
                n += 1;
            }
        }
    }
    let mean = diff / n.max(1) as f64;
    eprintln!("relief while drawing: mean difference {mean:.2} over {n} px");
    if let Ok(p) = std::env::var("LIVE_PNG") {
        for (name, m) in [("whole", a), ("live", b)] {
            let px: Vec<u8> = (0..300).flat_map(|y| (0..420).map(move |x| (x, y))).flat_map(|(x, y)| { let v = m.get(x, y); [v, v, v, 255] }).collect();
            paint_core::io::save_png(std::path::Path::new(&format!("{p}-{name}.png")), 420, 300, &px).unwrap();
        }
    }
    assert!(mean < 6.0, "the relief laid while drawing differs: {mean:.2}");
    // undo takes all of it away
    live_doc.undo();
    assert!(live_doc.layers[0].height.tiles.values().all(|t| t.0.iter().all(|&v| v == 0)), "undo left relief");
}

/// A painting knife's relief: a loaded knife lays a flat slab with raised lips at its sides and
/// a heap where it lifts; dragged through thick paint, it pushes the paint aside into ridges.
#[test]
fn knife_relief_has_ridges() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let list = paint_brush::real_brushes();
    let get = |n: &str| list.iter().find(|(name, _)| *name == n).unwrap().1.clone();
    let mut doc = Document::new(400, 300);
    let go = |doc: &mut Document, b: &paint_brush::Brush, y: f32, x0: f32, x1: f32| {
        let mut st = b.stroke(None);
        for i in 0..=40 {
            let x = x0 + (x1 - x0) * i as f32 / 40.0;
            st.add_point(InputPoint { x, y, pressure: 0.8 });
        }
        doc.live_finish(LiveStroke::new(vec![0], st, [60, 90, 200]));
    };
    // a loaded knife across the top
    go(&mut doc, &get("Мастихин: масляный"), 80.0, 40.0, 360.0);
    // thick paint below, then a bare knife dragged through it
    let flat = get("Масло: плоская");
    for k in 0..5 {
        go(&mut doc, &flat, 190.0 + k as f32 * 8.0, 60.0, 340.0);
    }
    go(&mut doc, &get("Мастихин"), 205.0, 40.0, 360.0);
    let h = &doc.layers[0].height;
    // across the loaded stroke: the lip at its edge stands over its middle
    let col: Vec<u8> = (40..120).map(|y| h.get(200, y)).collect();
    eprintln!("loaded knife across: {:?}", col);
    let col2: Vec<u8> = (160..250).map(|y| h.get(200, y)).collect();
    eprintln!("bare knife through paint across: {:?}", col2);
    // the loaded knife's slab is flat, its lips stand over it
    let mid = col[40];
    let lip = *col[15..35].iter().max().unwrap();
    assert!(lip as f32 > mid as f32 * 1.6, "lip {lip} over slab {mid}");
    assert!(col[30..50].iter().all(|v| v.abs_diff(mid) <= 4), "slab not flat: {col:?}");
    // thick paint under the stroke's start does not pile into a tower
    let start = (20..60).map(|x| h.get(x, 205)).max().unwrap();
    assert!(start < 160, "tower at the start: {start}");
    if let Ok(p) = std::env::var("KNIFE_RELIEF_PNG") {
        let px: Vec<u8> = (0..300).flat_map(|y| (0..400).map(move |x| (x, y))).flat_map(|(x, y)| { let v = h.get(x, y); [v, v, v, 255] }).collect();
        paint_core::io::save_png(std::path::Path::new(&p), 400, 300, &px).unwrap();
    }
}

/// A real brush's soft ends: the stroke narrows to a point where it starts and flicks out past
/// where the pen lifted.
#[test]
fn soft_ends_taper() {
    use paint_core::{Document, InputPoint, LiveStroke};
    let list = paint_brush::real_brushes();
    let b = list.iter().find(|(n, _)| *n == "Масло: круглая").unwrap().1.clone();
    let mut doc = Document::new(400, 120);
    let mut st = b.stroke(None);
    for i in 0..=60 {
        st.add_point(InputPoint { x: 50.0 + 5.0 * i as f32, y: 60.0, pressure: 0.8 });
    }
    doc.live_finish(LiveStroke::new(vec![0], st, [40, 60, 160]));
    let px = doc.flatten();
    let width = |x: usize| (0..120).filter(|&y| px[(y * 400 + x) * 4 + 3] > 40 && px[(y * 400 + x) * 4] < 200).count();
    let (start, mid) = (width(52), width(200));
    eprintln!("width start {start} mid {mid} at lift {} past {} {} {}", width(350), width(360), width(375), width(390));
    assert!(mid > 0 && start * 10 < mid * 7, "start {start} not narrower than middle {mid}");
    // it goes on past the lift, thinning
    assert!(width(360) > 0 && width(390) < mid / 3, "no flick past the lift");
    if let Ok(p) = std::env::var("TAPER_PNG") {
        paint_core::io::save_png(std::path::Path::new(&p), 400, 120, &px).unwrap();
    }
}

/// One's own real brush survives a brush file: its paint, soft ends and canvas come back.
#[test]
fn real_brush_file_round_trip() {
    let list = paint_brush::real_brushes();
    let mut b = list.iter().find(|(n, _)| *n == "Масло: плоская").unwrap().1.clone();
    if let Some(r) = b.params.real.as_mut() {
        r.taper = 2.3;
        r.load = 17.0;
        r.thin = 0.4;
    }
    let files = paint_brush::to_files(&b, "Min pensel", "");
    let back = paint_brush::from_files(&files, "Brush");
    assert_eq!(back.len(), 1);
    let (r0, r1) = (b.params.real.unwrap(), back[0].params.real.unwrap());
    assert_eq!(r0, r1);
    assert_eq!(back[0].grain.bristle, b.grain.bristle);
    assert!(matches!(&back[0].grain.tex, paint_brush::TexChoice::File(n) if n == "~canvas"));
    assert_eq!(back[0].custom.as_deref(), Some("Min pensel"));
}

/// A brush with a nearly pure colour dragged through other wet paint lays only colours between
/// the two: dividing by a channel near zero once threw white, blue and magenta specks.
#[test]
fn wet_paint_throws_no_stray_colours() {
    use paint_core::{Document, InputPoint, LiveStroke};
    for (name, b) in paint_brush::real_brushes().into_iter().filter(|(n, _)| n.starts_with("Масло")) {
        let mut doc = Document::new(260, 160);
        for (rgb, x0) in [([90u8, 130, 230], 20.0f32), ([90, 60, 0], 20.0), ([20, 90, 0], 40.0)] {
            for row in 0..5 {
                let mut st = b.stroke(None);
                st.params.size = 30.0;
                for i in 0..=30 {
                    st.add_point(InputPoint { x: x0 + i as f32 * 6.0, y: 25.0 + row as f32 * 25.0, pressure: 0.9 });
                }
                doc.live_finish(LiveStroke::new(vec![0], st, rgb));
            }
        }
        // no paint here has more red than 90 or green than 130 (hairs vary by some 15 %)
        for y in 30..125 {
            for x in 60..200 {
                let [r, g, bl, a] = paint_core::pixel::to_rgba8(doc.layers[0].pixels.get(x, y));
                assert!(a < 60 || r < 125 && g < 170, "{name} at {x},{y}: {r} {g} {bl}");
            }
        }
    }
}
