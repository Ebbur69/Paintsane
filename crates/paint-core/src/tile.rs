//! Разреженное хранение: холст из плиток 64×64, пустые плитки не занимают память.

use crate::pixel::{Px, CLEAR};
use std::collections::HashMap;

pub const TILE: i32 = 64;
pub const TILE_LEN: usize = (TILE * TILE) as usize;
pub type Key = (i32, i32);

pub fn key_of(x: i32, y: i32) -> Key {
    (x.div_euclid(TILE), y.div_euclid(TILE))
}

pub fn index_of(x: i32, y: i32) -> usize {
    (y.rem_euclid(TILE) * TILE + x.rem_euclid(TILE)) as usize
}

/// Плитка значений типа `T` (цвет слоя или покрытие штриха).
#[derive(Clone, PartialEq, Debug)]
pub struct Tile<T: Copy>(pub TileBuf<T>);

impl<T: Copy> Tile<T> {
    pub fn filled(v: T) -> Self {
        Tile(TileBuf::Own(vec![v; TILE_LEN].into_boxed_slice()))
    }

    /// Memory the tile holds of its own (a shared one-colour tile: next to none).
    pub fn bytes(&self) -> usize {
        match &self.0 {
            TileBuf::Own(b) => std::mem::size_of_val(&**b),
            TileBuf::Shared(_) => 16,
        }
    }

    /// Whether every value is the same.
    pub fn solid(&self) -> Option<T>
    where
        T: PartialEq,
    {
        let first = self.0[0];
        self.0.iter().all(|v| *v == first).then_some(first)
    }
}

/// A tile's values: its own, or shared by all tiles of one colour (a filled background is
/// one tile's memory, not one per tile). Writing to a shared tile first gives it its own copy.
#[derive(Clone, Debug)]
pub enum TileBuf<T: Copy> {
    Own(Box<[T]>),
    Shared(std::sync::Arc<[T]>),
}

impl<T: Copy> std::ops::Deref for TileBuf<T> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        match self {
            TileBuf::Own(b) => b,
            TileBuf::Shared(a) => a,
        }
    }
}

impl<T: Copy> std::ops::DerefMut for TileBuf<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        if let TileBuf::Shared(a) = self {
            *self = TileBuf::Own(a.to_vec().into_boxed_slice());
        }
        match self {
            TileBuf::Own(b) => b,
            TileBuf::Shared(_) => unreachable!(),
        }
    }
}

impl<T: Copy> TileBuf<T> {
    pub fn into_vec(self) -> Vec<T> {
        match self {
            TileBuf::Own(b) => b.into_vec(),
            TileBuf::Shared(a) => a.to_vec(),
        }
    }
}

impl<T: Copy + PartialEq> PartialEq for TileBuf<T> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl<T: Copy> From<Box<[T]>> for TileBuf<T> {
    fn from(b: Box<[T]>) -> Self {
        TileBuf::Own(b)
    }
}

impl<T: Copy> From<Vec<T>> for TileBuf<T> {
    fn from(v: Vec<T>) -> Self {
        TileBuf::Own(v.into_boxed_slice())
    }
}

impl<T: Copy> FromIterator<T> for TileBuf<T> {
    fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self {
        TileBuf::Own(it.into_iter().collect())
    }
}

/// A one-colour tile takes the shared buffer of its colour. Returns whether it is fully clear
/// (then it is left as it is: the caller drops it).
pub fn share_tile(t: &mut Tile<Px>) -> bool {
    use std::sync::{Arc, Mutex, OnceLock, Weak};
    static SHARED: OnceLock<Mutex<HashMap<Px, Weak<[Px]>>>> = OnceLock::new();
    if matches!(t.0, TileBuf::Shared(_)) {
        return false;
    }
    let Some(v) = t.solid() else { return false };
    if v[3] == 0 {
        return true;
    }
    let mut map = SHARED.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let buf = match map.get(&v).and_then(Weak::upgrade) {
        Some(a) => a,
        None => {
            let a: Arc<[Px]> = Arc::from(vec![v; TILE_LEN]);
            if map.len() > 256 {
                map.retain(|_, w| w.strong_count() > 0);
            }
            map.insert(v, Arc::downgrade(&a));
            a
        }
    };
    t.0 = TileBuf::Shared(buf);
    false
}

/// As `share_tile`, for a map of numbers (impasto height, wet stamps): `true` when it is all 0.
pub fn share_tile_u16(t: &mut Tile<u16>) -> bool {
    use std::sync::{Arc, Mutex, OnceLock, Weak};
    static SHARED: OnceLock<Mutex<HashMap<u16, Weak<[u16]>>>> = OnceLock::new();
    if matches!(t.0, TileBuf::Shared(_)) {
        return false;
    }
    let Some(v) = t.solid() else { return false };
    if v == 0 {
        return true;
    }
    let mut map = SHARED.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner());
    let buf = match map.get(&v).and_then(Weak::upgrade) {
        Some(a) => a,
        None => {
            let a: Arc<[u16]> = Arc::from(vec![v; TILE_LEN]);
            if map.len() > 1024 {
                map.retain(|_, w| w.strong_count() > 0);
            }
            map.insert(v, Arc::downgrade(&a));
            a
        }
    };
    t.0 = TileBuf::Shared(buf);
    false
}

/// Impasto: the paint's height, 0..255 (8 bits are plenty once the relief is smoothed).
pub type HeightMap = TileMap<u8>;

impl TileMap<u8> {
    /// All-zero tiles (at `keys`) go: no paint, no memory.
    pub fn drop_empty(&mut self, keys: impl IntoIterator<Item = Key>) {
        for key in keys {
            if self.tiles.get(&key).is_some_and(|t| t.0.iter().all(|&v| v == 0)) {
                self.tiles.remove(&key);
            }
        }
    }
}

impl TileMap<u16> {
    /// One-value tiles (at `keys`) share their memory; all-zero ones go.
    pub fn share_solid(&mut self, keys: impl IntoIterator<Item = Key>) {
        for key in keys {
            let Some(t) = self.tiles.get_mut(&key) else { continue };
            if share_tile_u16(t) {
                self.tiles.remove(&key);
            }
        }
    }
}

impl TileMap<Px> {
    /// Tiles of one colour (at `keys`) share one buffer per colour; fully clear ones go.
    pub fn share_solid(&mut self, keys: impl IntoIterator<Item = Key>) {
        let shared = ();
        let _ = shared;
        for key in keys {
            let Some(t) = self.tiles.get_mut(&key) else { continue };
            if share_tile(t) {
                self.tiles.remove(&key);
            }
        }
    }

    /// `share_solid` over every tile.
    pub fn share_all(&mut self) {
        let keys: Vec<Key> = self.tiles.keys().copied().collect();
        self.share_solid(keys);
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct TileMap<T: Copy + Default> {
    pub tiles: HashMap<Key, Tile<T>>,
}

impl<T: Copy + Default> TileMap<T> {
    pub fn new() -> Self {
        Self { tiles: HashMap::new() }
    }

    pub fn get(&self, x: i32, y: i32) -> T {
        match self.tiles.get(&key_of(x, y)) {
            Some(t) => t.0[index_of(x, y)],
            None => T::default(),
        }
    }

    pub fn tile_mut(&mut self, key: Key) -> &mut Tile<T> {
        self.tiles.entry(key).or_insert_with(|| Tile::filled(T::default()))
    }

    pub fn set(&mut self, x: i32, y: i32, v: T) {
        self.tile_mut(key_of(x, y)).0[index_of(x, y)] = v;
    }

    /// Прямоугольник `w`×`h` от (`x0`, `y0`) построчно; где плиток нет — `T::default()`. Копирует
    /// строками плиток, а не поиском плитки на каждую точку.
    pub fn read_rect(&self, x0: i32, y0: i32, w: usize, h: usize) -> Vec<T> {
        let mut out = vec![T::default(); w * h];
        self.copy_rect_into(x0, y0, w, h, &mut out);
        out
    }

    /// Как `read_rect`, но с повторным использованием буфера прежней плитки.
    pub fn read_rect_into(&self, x0: i32, y0: i32, w: usize, h: usize, out: &mut [T]) {
        assert_eq!(out.len(), w * h);
        out.fill(T::default());
        self.copy_rect_into(x0, y0, w, h, out);
    }

    fn copy_rect_into(&self, x0: i32, y0: i32, w: usize, h: usize, out: &mut [T]) {
        if w == 0 || h == 0 {
            return;
        }
        let (x1, y1) = (x0 + w as i32, y0 + h as i32);
        let (k0, k1) = (key_of(x0, y0), key_of(x1 - 1, y1 - 1));
        for ky in k0.1..=k1.1 {
            for kx in k0.0..=k1.0 {
                let Some(t) = self.tiles.get(&(kx, ky)) else { continue };
                let (tx, ty) = (kx * TILE, ky * TILE);
                let (xs, xe) = (x0.max(tx), x1.min(tx + TILE));
                for y in y0.max(ty)..y1.min(ty + TILE) {
                    let row = ((y - ty) * TILE) as usize;
                    let src = &t.0[row + (xs - tx) as usize..row + (xe - tx) as usize];
                    let o = (y - y0) as usize * w + (xs - x0) as usize;
                    out[o..o + src.len()].copy_from_slice(src);
                }
            }
        }
    }

    /// Записать прямоугольник `w`×`h` от (`x0`, `y0`) из построчного буфера (обратное к
    /// `read_rect`); недостающие плитки создаются.
    pub fn write_rect(&mut self, x0: i32, y0: i32, w: usize, h: usize, data: &[T]) {
        if w == 0 || h == 0 {
            return;
        }
        let (x1, y1) = (x0 + w as i32, y0 + h as i32);
        let (k0, k1) = (key_of(x0, y0), key_of(x1 - 1, y1 - 1));
        for ky in k0.1..=k1.1 {
            for kx in k0.0..=k1.0 {
                let t = self.tile_mut((kx, ky));
                let (tx, ty) = (kx * TILE, ky * TILE);
                let (xs, xe) = (x0.max(tx), x1.min(tx + TILE));
                for y in y0.max(ty)..y1.min(ty + TILE) {
                    let row = ((y - ty) * TILE) as usize;
                    let o = (y - y0) as usize * w + (xs - x0) as usize;
                    t.0[row + (xs - tx) as usize..row + (xe - tx) as usize].copy_from_slice(&data[o..o + (xe - xs) as usize]);
                }
            }
        }
    }
}

impl<T: Copy + Default + Send + Sync> TileMap<T> {
    /// Независимые плитки большого слоя копируются на нескольких ядрах перед переносом.
    pub fn clone_parallel(&self) -> Self {
        let len = self.tiles.len();
        if len < 256 || crate::threads() < 2 {
            return self.clone();
        }
        let workers = crate::threads().min(len.div_ceil(128)).min(8);
        let entries: Vec<_> = self.tiles.iter().collect();
        let chunk = entries.len().div_ceil(workers);
        let tiles = crate::par::scope(|scope| {
            let handles: Vec<_> = entries.chunks(chunk).map(|part| {
                scope.spawn(move || part.iter().map(|(&key, tile)| (key, (*tile).clone())).collect::<Vec<_>>())
            }).collect();
            let mut out = HashMap::with_capacity(len);
            for handle in handles {
                out.extend(handle.join().expect("tile copy worker panicked"));
            }
            out
        });
        Self { tiles }
    }
}

pub type ColorMap = TileMap<Px>;
pub type MaskMap = TileMap<u16>;

pub const EMPTY_PX: Px = CLEAR;
