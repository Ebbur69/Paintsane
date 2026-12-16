//! How long each pass of a painting takes: planning it, and painting its strokes.
//! (Run with `--ignored --nocapture`: it times, it checks nothing.)

#[test]
#[ignore]
fn pass_timing() {
    use paint_core::{Document, LiveStroke};
    let (w, h) = std::env::var("PAINT_W").ok().and_then(|v| v.parse::<usize>().ok()).map_or((1200usize, 900usize), |w| (w, w * 3 / 4));
    // a picture with soft areas and sharp detail: smooth colour fields and a pattern of rings
    let mut img = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = (x as f32 / w as f32, y as f32 / h as f32);
            let ring = (((fx - 0.5).hypot(fy - 0.45) * 60.0).sin() * 0.5 + 0.5) * if (fx - 0.5).hypot(fy - 0.45) < 0.25 { 1.0 } else { 0.0 };
            let o = (y * w + x) * 4;
            img[o] = (80.0 + 150.0 * fx + 20.0 * ring) as u8;
            img[o + 1] = (60.0 + 100.0 * fy * (1.0 - ring)) as u8;
            img[o + 2] = (170.0 * (1.0 - fx) + 80.0 * ring) as u8;
            img[o + 3] = 255;
        }
    }
    let opts = paint_painter::Options::default();
    let style = opts.style;
    let mut p = paint_painter::Painter::new(&img, w, h, w, h, opts);
    let mut doc = Document::new(w as u32, h as u32);
    let total = std::time::Instant::now();
    loop {
        let t = std::time::Instant::now();
        let canvas = doc.flatten();
        let flat = t.elapsed();
        let t = std::time::Instant::now();
        let Some(pass) = p.next_pass(&canvas) else { break };
        let plan = t.elapsed();
        let t = std::time::Instant::now();
        for s in &pass.strokes {
            let mut st = pass.stroke_for(style, s, true);
            for q in &s.points {
                st.add_point(*q);
            }
            doc.live_finish(LiveStroke::new(vec![0], st, s.rgb));
        }
        eprintln!("{:?}: {} strokes, flatten {:?}, plan {:?}, paint {:?}", pass.step, pass.strokes.len(), flat, plan, t.elapsed());
    }
    eprintln!("all: {:?}", total.elapsed());
    if let Ok(p) = std::env::var("PAINT_PNG") {
        paint_core::io::save_png(std::path::Path::new(&p), w as u32, h as u32, &doc.flatten()).unwrap();
    }
}

/// One small refining stroke, many times: where its time goes.
#[test]
#[ignore]
fn stroke_cost() {
    use paint_core::{Document, LiveStroke};
    let (w, h) = (1200usize, 900usize);
    let img = vec![128u8; w * h * 4];
    let opts = paint_painter::Options::default();
    let style = opts.style;
    let mut p = paint_painter::Painter::new(&img, w, h, w, h, opts);
    let mut doc = Document::new(w as u32, h as u32);
    let mut pass = None;
    while let Some(q) = p.next_pass(&doc.flatten()) {
        if format!("{:?}", q.step) == "Refine" && !q.strokes.is_empty() {
            pass = Some(q);
            break;
        }
    }
    let pass = pass.expect("a refining pass");
    let s = pass.strokes[0].clone();
    eprintln!("size {} points {}", pass.size, s.points.len());
    for (impasto, variant) in [(false, 0), (true, 0), (false, 1), (false, 2)] {
        let (mut make, mut add, mut fin) = (std::time::Duration::ZERO, std::time::Duration::ZERO, std::time::Duration::ZERO);
        for i in 0..100 {
            let t = std::time::Instant::now();
            let mut st = pass.stroke_for(style, &s, impasto);
            if variant == 1 {
                st.set_grain(None);
            }
            if variant == 2 {
                st.params.mix = None;
            }
            make += t.elapsed();
            let t = std::time::Instant::now();
            for q in &s.points {
                st.add_point(paint_core::InputPoint { x: q.x + (i % 10) as f32 * 80.0, y: q.y + (i / 10) as f32 * 60.0, pressure: q.pressure });
            }
            add += t.elapsed();
            let t = std::time::Instant::now();
            doc.live_finish(LiveStroke::new(vec![0], st, s.rgb));
            fin += t.elapsed();
        }
        eprintln!("impasto {impasto} variant {variant}: make {:?} add {:?} finish {:?} (a stroke)", make / 100, add / 100, fin / 100);
    }
}
