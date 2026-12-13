use paint_core::{document::Document, layer::Layer, pixel::from_rgba8, tile::{Tile, TILE_LEN}};

fn sample() -> Document {
    let mut doc = Document::new(128, 128);
    let mut tile = Tile::filled([0; 4]);
    for (i, p) in tile.0.iter_mut().enumerate() {
        *p = from_rgba8([
            (i * 17) as u8,
            (i * 29) as u8,
            (i * 41) as u8,
            (i * 13) as u8,
        ]);
    }
    doc.layers[0].pixels.tiles.insert((0, 0), tile);
    doc
}

#[test]
fn plain_layer_render_matches_general_compositor() {
    let doc = sample();
    let mut general = doc.snapshot();
    let mut hidden = Layer::new("hidden");
    hidden.visible = false;
    general.layers.push(hidden);
    for key in [(0, 0), (1, 0), (0, 1)] {
        assert_eq!(doc.render_tile(key), general.render_tile(key), "tile {key:?}");
    }
}

#[test]
#[ignore = "manual comparison of single-layer display rendering"]
fn plain_layer_render_speed() {
    let mut doc = sample();
    let tile = doc.layers[0].pixels.tiles[&(0, 0)].clone();
    for y in 0..21 {
        for x in 0..39 {
            doc.layers[0].pixels.tiles.insert((x, y), tile.clone());
        }
    }
    let mut general = doc.snapshot();
    let mut hidden = Layer::new("hidden");
    hidden.visible = false;
    general.layers.push(hidden);
    let keys: Vec<_> = (0..21).flat_map(|y| (0..39).map(move |x| (x, y))).collect();
    let run = |d: &Document| {
        let start = std::time::Instant::now();
        let mut sum = 0u64;
        for &key in &keys {
            let pixels = d.render_tile(key);
            sum += u64::from(pixels[TILE_LEN]);
        }
        (start.elapsed(), sum)
    };
    let (a, sum_a) = run(&doc);
    let (b, sum_b) = run(&general);
    assert_eq!(sum_a, sum_b);
    println!("plain {:?}, general {:?}, tiles {}", a, b, keys.len());
}
