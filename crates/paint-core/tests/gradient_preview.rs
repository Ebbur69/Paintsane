use paint_core::{filters::{self, Gradient}, pixel::ONE, tile::ColorMap};

#[test]
#[ignore = "manual large-canvas gradient preview measurement"]
fn large_gradient_preview_speed() {
    let g = Gradient {
        from: [240.5, 400.25],
        to: [1800.75, 2600.5],
        circle: false,
        fg: [80, 175, 215],
        bg: Some([255, 255, 255]),
        reverse: false,
        s_curve: false,
    };
    let start = std::time::Instant::now();
    let result = filters::gradient(&ColorMap::new(), 2480, 3508, &g, &|_, _| ONE, false);
    let elapsed = start.elapsed();
    let mut fingerprint = 0u64;
    for y in (0..3508).step_by(127) {
        for x in (0..2480).step_by(113) {
            for c in result.get(x, y) {
                fingerprint = fingerprint.wrapping_mul(1099511628211).wrapping_add(u64::from(c));
            }
        }
    }
    println!("gradient {:?}, fingerprint {fingerprint:016x}", elapsed);
}

#[test]
fn gradient_preserves_unselected_tiles_and_overflow() {
    let mut src = ColorMap::new();
    let blue = [0, 0, ONE as u16, ONE as u16];
    for x in [-1, 1, 80, 140, 179, 255] {
        src.set(x, 1, blue);
    }
    let g = Gradient {
        from: [0.0, 0.0], to: [8.0, 0.0], circle: false,
        fg: [255, 0, 0], bg: Some([255, 0, 0]), reverse: false, s_curve: false,
    };
    let result = filters::gradient(&src, 150, 63, &g, &|x, _| if !(4..128).contains(&x) { ONE } else { 0 }, false);
    for x in [-1, 80, 179, 255] {
        assert_eq!(result.get(x, 1), blue);
    }
    for x in [1, 140] {
        assert_eq!(result.get(x, 1), [ONE as u16, 0, 0, ONE as u16]);
    }
}
