//! Undo steps packed in memory: the tiles of an older step are compressed (as Krita does with
//! its tiles), so a hundred steps of painting take a fraction of their size. One-colour tiles
//! (shared, `tile::TileBuf::Shared`) and cleared ones are kept as they are: they cost nothing.

use crate::pixel::Px;
use crate::tile::{Key, Tile, TileBuf, TILE_LEN};

pub struct Packed {
    /// Tiles not worth packing: none (clear) or shared.
    plain: Vec<(Key, Option<Tile<Px>>)>,
    /// The packed tiles' keys, in the order of `data`.
    keys: Vec<Key>,
    data: Vec<u8>,
}

impl Packed {
    pub fn bytes(&self) -> usize {
        self.data.len() + self.plain.len() * 32 + self.keys.len() * 8
    }
}

/// Packs a step's tiles. Each tile's bytes are split into planes (the high bytes of a colour
/// together, then the low ones): neighbouring values are alike, so they deflate well.
pub fn pack(tiles: Vec<(Key, Option<Tile<Px>>)>) -> Packed {
    let mut plain = Vec::new();
    let mut keys = Vec::new();
    let mut raw = Vec::new();
    for (k, t) in tiles {
        match t {
            Some(Tile(TileBuf::Own(b))) => {
                keys.push(k);
                let start = raw.len();
                raw.resize(start + TILE_LEN * 8, 0);
                let out = &mut raw[start..];
                for (i, p) in b.iter().enumerate() {
                    for c in 0..4 {
                        let [lo, hi] = p[c].to_le_bytes();
                        out[(c * 2) * TILE_LEN + i] = hi;
                        out[(c * 2 + 1) * TILE_LEN + i] = lo;
                    }
                }
            }
            other => plain.push((k, other)),
        }
    }
    let data = if raw.is_empty() { Vec::new() } else { miniz_oxide::deflate::compress_to_vec(&raw, 1) };
    Packed { plain, keys, data }
}

/// The tiles back, as `pack` got them (None if the data is damaged).
pub fn unpack(p: Packed) -> Option<Vec<(Key, Option<Tile<Px>>)>> {
    let raw = if p.data.is_empty() { Vec::new() } else { miniz_oxide::inflate::decompress_to_vec(&p.data).ok()? };
    if raw.len() != p.keys.len() * TILE_LEN * 8 {
        return None;
    }
    let mut out = p.plain;
    for (n, k) in p.keys.into_iter().enumerate() {
        let src = &raw[n * TILE_LEN * 8..(n + 1) * TILE_LEN * 8];
        let mut px = vec![[0u16; 4]; TILE_LEN];
        for (i, p) in px.iter_mut().enumerate() {
            for c in 0..4 {
                p[c] = u16::from_le_bytes([src[(c * 2 + 1) * TILE_LEN + i], src[(c * 2) * TILE_LEN + i]]);
            }
        }
        out.push((k, Some(Tile(TileBuf::Own(px.into_boxed_slice())))));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn round_trip() {
        use crate::tile::Tile;
        let mut a = Tile::filled([1000u16, 2000, 3000, 32768]);
        for (i, p) in a.0.iter_mut().enumerate() {
            p[0] = (i * 7) as u16;
        }
        let tiles = vec![((0, 0), Some(a.clone())), ((1, 0), None)];
        let p = super::pack(tiles.clone());
        assert!(p.bytes() < 32768 / 2, "packed {}", p.bytes());
        let mut back = super::unpack(p).unwrap();
        back.sort_by_key(|(k, _)| *k);
        assert_eq!(back, tiles);
    }
}
