//! Документ: холст, стопка слоёв, отмена и повтор, сведение в картинку.

use crate::blend::composite;
use crate::layer::{Layer, TileBackup};
use crate::pixel::{from_f32, to_f32, to_rgba8, Px, ONE};
use crate::selection::{Combine, Selection};
use crate::stroke::Stroke;
use crate::tile::{ColorMap, Key, MaskMap, Tile, TILE, TILE_LEN};
use std::collections::{HashMap, HashSet};

// Промежуточный f32-буфер сведения плитки (OPT-03, аудит 11.12.2026): переиспользуется
// по потоку вместо выделения 64 КБ на каждую плитку при непрерывном мазке. Содержимое
// всегда перезаписывается перед чтением (`fill`), поэтому начальное значение не важно.
thread_local! {
    static TILE_F32: std::cell::RefCell<Vec<[f32; 4]>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// Шаг истории. Обратный шаг получается при выполнении (`Document::apply_op`).
enum Op {
    /// Вернуть плитки слоя к сохранённому виду.
    Tiles { path: Vec<usize>, tiles: TileBackup },
    /// То же, плитки выгружены на диск (`history_disk`).
    TilesOnDisk { path: Vec<usize>, spill: crate::history_disk::Spill },
    /// `Tiles`, compressed in memory (an older undo step: `pack.rs`).
    TilesPacked { path: Vec<usize>, packed: crate::pack::Packed },
    /// Вставить слой на место `path` (последний номер — место в стопке).
    Insert { path: Vec<usize>, layer: Box<Layer> },
    /// Убрать слой с места `path`.
    Remove { path: Vec<usize> },
    /// Заменить выделение (обратный шаг — прежнее выделение).
    Selection { mask: MaskMap },
    /// Заменить кривые слоя контура или фигур (обратный шаг — прежние кривые).
    Vector { path: Vec<usize>, vector: Option<crate::layer::VectorData> },
    /// Заменить сцену слоя 3D (обратный шаг — прежняя сцена).
    Scene { path: Vec<usize>, scene: Option<Box<crate::layer::Scene3dData>> },
    /// Заменить метки папки анимации (обратный шаг — прежние).
    Anim { path: Vec<usize>, anim: Option<Box<crate::anim::AnimTrack>> },
    /// Заменить марионетку слоя (обратный шаг — прежняя); пиксели пересчитывает `update_puppets`.
    Puppet { path: Vec<usize>, puppet: Option<Box<crate::puppet::Puppet>> },
    /// Заменить маску слоя (обратный шаг — прежняя маска).
    Mask { path: Vec<usize>, mask: Option<crate::layer::LayerMask> },
    /// Return tiles of the layer's paint height (impasto) to how they were.
    /// `effect`: the layer's effect before, when the stroke switched Impasto on.
    Height { path: Vec<usize>, tiles: Vec<(Key, Option<Tile<u8>>)>, effect: Option<Option<crate::effects::Effect>> },
    /// Real brushes: when the paint of these tiles was laid (`Layer::wet`), before.
    Wet { path: Vec<usize>, tiles: Vec<(Key, Option<Tile<u16>>)> },
    /// Заменить весь холст: размер, слои, выделение (для действий над холстом).
    Canvas { width: u32, height: u32, layers: Vec<Layer>, selection: MaskMap },
}

/// Вид шага истории (по убыванию важности для подписи).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepKind {
    Canvas,
    NewLayer,
    DeleteLayer,
    Mask,
    Vector,
    Scene3d,
    Paint,
    Selection,
    Other,
}

/// Подпись шага: вид и слой, если он понятен.
#[derive(Clone, Debug, PartialEq)]
pub struct StepInfo {
    pub kind: StepKind,
    pub layer: Option<String>,
}

/// Одно действие пользователя: шаги выполняются по порядку, отмена — обратными шагами в обратном
/// порядке.
struct HistoryEntry(Vec<Op>);

/// Шагов отмены не больше этого — как в SAI (100).
pub const HISTORY_STEPS: usize = 100;
/// И не больше этой памяти на шаги, которые нельзя выгрузить на диск (слои целиком, холст);
/// плитки сверх `history_disk::ram_budget` уходят на диск.
pub const HISTORY_BYTES: usize = 512 << 20;

impl HistoryEntry {
    /// Сколько памяти занимает шаг (плитки и слои — по их пикселям).
    fn bytes(&self) -> usize {
        fn layer_bytes(l: &Layer) -> usize {
            l.pixels.tiles.values().map(Tile::bytes).sum::<usize>() + l.children.as_ref().map_or(0, |c| c.iter().map(layer_bytes).sum())
        }
        self.0
            .iter()
            .map(|op| match op {
                Op::Tiles { tiles, .. } => tiles.iter().filter_map(|(_, t)| t.as_ref().map(Tile::bytes)).sum(),
                Op::Insert { layer, .. } => layer_bytes(layer),
                Op::Canvas { layers, selection, .. } => layers.iter().map(layer_bytes).sum::<usize>() + selection.tiles.len() * TILE_LEN * 2,
                Op::Selection { mask } => mask.tiles.len() * TILE_LEN * 2,
                Op::Vector { vector, .. } => vector.as_ref().map_or(0, |v| v.raw.len()),
                Op::Scene { scene, .. } => scene.as_ref().map_or(0, |s| s.state.len()),
                Op::Anim { anim, .. } => anim.as_ref().map_or(0, |a| a.keys.len() * 16),
                Op::Puppet { puppet, .. } => puppet.as_ref().map_or(0, |p| p.source.tiles.len() * TILE_LEN * 8 + p.pins.len() * 64),
                Op::Remove { .. } | Op::TilesOnDisk { .. } => 0,
                Op::TilesPacked { packed, .. } => packed.bytes(),
                Op::Mask { mask, .. } => mask.as_ref().map_or(0, |m| m.hide.tiles.len() * TILE_LEN * 2),
                Op::Height { tiles, .. } => tiles.iter().filter_map(|(_, t)| t.as_ref().map(Tile::bytes)).sum(),
                Op::Wet { tiles, .. } => tiles.iter().filter_map(|(_, t)| t.as_ref().map(Tile::bytes)).sum(),
            })
            .sum::<usize>()
            + 64
    }
}

/// Штрих, который ещё рисуется: слой уже показывает его, но отмена пока не записана.
pub struct LiveStroke {
    pub path: Vec<usize>,
    pub stroke: Stroke,
    pub rgb: [u8; 3],
    /// The app's clock (seconds) when the stroke was made: real brushes' paint dries with it
    /// (0: no clock, each stroke counts as two seconds).
    pub seconds: f64,
    originals: HashMap<Key, Option<Tile<Px>>>,
    /// The relief laid while the stroke is drawn: up to which point of the trail, the height
    /// tiles before it (for undo), the paint levelled off so far, and the layer's effect before
    /// it switched Impasto on.
    relief_at: usize,
    relief_backup: HashMap<Key, Option<Tile<u8>>>,
    relief_dragged: f32,
    relief_effect: Option<Option<crate::effects::Effect>>,
    /// The pixels whose relief is laid (1), so that none is laid twice.
    relief_done: crate::tile::HeightMap,
}

impl LiveStroke {
    pub fn new(path: Vec<usize>, stroke: Stroke, rgb: [u8; 3]) -> Self {
        Self { path, stroke, rgb, seconds: 0.0, originals: HashMap::new(), relief_at: 0, relief_backup: HashMap::new(), relief_dragged: 0.0, relief_effect: None, relief_done: crate::tile::HeightMap::default() }
    }
}

/// Что изменилось в документе — для записи процесса (`Document::journal`).
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// У слоя `uid` изменились плитки `keys`.
    Tiles { uid: u64, keys: Vec<Key> },
    /// Слой `uid` целиком (вставлен, маска, кривые): записать заново.
    Layer(u64),
    /// Весь холст (размер, сведение, поворот…): записать всё заново.
    Canvas,
}

pub struct Document {
    /// Журнал изменений для записи процесса; `None` — запись не идёт (ничего не копится).
    pub journal: Option<Vec<Change>>,
    pub width: u32,
    pub height: u32,
    /// Слои снизу вверх.
    pub layers: Vec<Layer>,
    /// Цвет фона холста; `None` — прозрачный (следует из `bg_code`, см. `set_background`).
    pub background: Option<[u8; 3]>,
    /// Фон холста, как байт 0x11 заголовка `.sai2` (поле холста +0x249 в SAI 2017): младшие
    /// 4 бита — 0 прозрачный, 1 непрозрачный; старшие — вид. Прозрачный показывается: 0 — светлой
    /// шашкой, 1 — тёмной, 2 — белым, 3 — чёрным, 4 — цветом `bg_color`; непрозрачный: 0 — белый,
    /// 1 — чёрный, 2 — цвет `bg_color` (docs/03-sai2-format.md).
    pub bg_code: u8,
    /// Цвет «Canvas Background Color» (смещение 0x38 заголовка).
    pub bg_color: [u8; 3],
    /// «Layer Effect Color» (0x3C заголовка): `norm`, `vivd`, `deep`, `mult`, `ver1` — хранится как был.
    pub effect_color: [u8; 4],
    /// Таймлайн анимации (`anim.rs`).
    pub timeline: crate::anim::Timeline,
    /// Разрешение печати, как в `.sai2` (0x1C): точек на сантиметр × 65536; 96 dpi по умолчанию.
    pub resolution: u32,
    /// Выделение; пустое — рисовать можно везде.
    pub selection: Selection,
    undo: Vec<HistoryEntry>,
    /// Сколько шагов записано в историю с начала (метки автодействий).
    pushes: u64,
    redo: Vec<HistoryEntry>,
    /// Steps go into one (`gather`): on, the step they go into (`pushes` when it was made) and
    /// the tiles it already holds (layer uid, tile, 0 pixels / 1 height / 2 wet).
    gathering: bool,
    gather_at: u64,
    gather_seen: HashSet<(u64, Key, u8)>,
}

/// Снимок слоя для независимого расчёта трансформации без блокировки документа.
#[derive(Clone)]
pub struct TransformSource {
    pub pixels: ColorMap,
    pub mask: Option<MaskMap>,
    pub selection: Selection,
}

impl TransformSource {
    pub fn render(&self, warp: crate::selection::Warp, grid: Option<&crate::gridwarp::GridWarp>, mode: crate::resample::Mode) -> Self {
        // Целочисленный сдвиг всего слоя не требует плотных буферов
        // ресэмплинга. Особенно важно для разреженных больших документов.
        if let crate::selection::Warp::Affine([1.0, 0.0, dx, 0.0, 1.0, dy]) = warp {
            if grid.is_none() && self.selection.mask.tiles.is_empty()
                && matches!(mode, crate::resample::Mode::Nearest | crate::resample::Mode::Bilinear)
                && dx == dx as i32 as f64 && dy == dy as i32 as f64
            {
                let (dx, dy) = (dx as i32, dy as i32);
                return Self {
                    pixels: crate::selection::shift_pixels(&self.pixels, &self.selection, dx, dy),
                    mask: self.mask.as_ref().map(|m| crate::selection::shift_mask(m, dx, dy)),
                    selection: Selection::default(),
                };
            }
        }
        Self::map(&self.pixels, self.mask.as_ref(), |pixels| match grid {
            Some(g) => crate::gridwarp::warp_pixels(pixels, &self.selection, g, mode),
            None => crate::selection::warp_pixels(pixels, &self.selection, warp, mode),
        })
    }

    fn map(pixels: &ColorMap, mask: Option<&MaskMap>, transform: impl Fn(&ColorMap) -> (ColorMap, MaskMap)) -> Self {
        let (pixels, sel) = transform(pixels);
        let mask = mask.map(|m| color_as_mask(&transform(&mask_as_color(m)).0));
        Self { pixels, mask, selection: Selection { mask: sel } }
    }
}

impl Document {
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            journal: None,
            width,
            height,
            layers: vec![Layer::new("Layer 1")],
            background: Some([255, 255, 255]),
            bg_code: 0x01,
            bg_color: [0x80, 0x80, 0x80],
            effect_color: *b"norm",
            timeline: Default::default(),
            resolution: (96.0f64 / 2.54 * 65536.0).round() as u32,
            selection: Selection::default(),
            undo: Vec::new(),
            pushes: 0,
            redo: Vec::new(),
            gathering: false,
            gather_at: 0,
            gather_seen: HashSet::new(),
        }
    }

    /// Копия холста без истории (для записи в фоне).
    pub fn snapshot(&self) -> Document {
        Document {
            journal: None,
            width: self.width,
            height: self.height,
            layers: self.layers.clone(),
            background: self.background,
            bg_code: self.bg_code,
            bg_color: self.bg_color,
            effect_color: self.effect_color,
            timeline: self.timeline.clone(),
            resolution: self.resolution,
            selection: self.selection.clone(),
            undo: Vec::new(),
            pushes: 0,
            redo: Vec::new(),
            gathering: false,
            gather_at: 0,
            gather_seen: HashSet::new(),
        }
    }

    /// Документ из картинки RGBA по 8 бит (один слой; фон — белый, как у нового холста).
    pub fn from_rgba(width: u32, height: u32, rgba: &[u8]) -> Self {
        let mut doc = Document::new(width, height);
        for (i, p) in rgba.chunks(4).enumerate() {
            if p[3] > 0 {
                doc.layers[0].pixels.set((i as u32 % width) as i32, (i as u32 / width) as i32, crate::pixel::from_rgba8([p[0], p[1], p[2], p[3]]));
            }
        }
        doc
    }

    /// Memory the undo and redo steps hold in RAM (bytes).
    pub fn history_bytes(&self) -> usize {
        self.undo.iter().chain(self.redo.iter()).map(|e| e.bytes()).sum()
    }

    pub fn add_layer(&mut self, name: &str) -> usize {
        self.layers.push(Layer::new(name));
        self.layers.len() - 1
    }

    pub fn layer(&self, path: &[usize]) -> Option<&Layer> {
        let (first, rest) = path.split_first()?;
        let mut layer = self.layers.get(*first)?;
        for i in rest {
            layer = layer.children.as_ref()?.get(*i)?;
        }
        Some(layer)
    }

    pub fn layer_mut(&mut self, path: &[usize]) -> Option<&mut Layer> {
        let (first, rest) = path.split_first()?;
        let mut layer = self.layers.get_mut(*first)?;
        for i in rest {
            layer = layer.children.as_mut()?.get_mut(*i)?;
        }
        Some(layer)
    }

    /// Завершает штрих: переносит его на слой и запоминает для отмены.
    pub fn commit_stroke(&mut self, layer: usize, stroke: &Stroke, rgb: [u8; 3]) {
        let tiles = self.layers[layer].apply_stroke(stroke, rgb, &self.selection);
        self.push(vec![Op::Tiles { path: vec![layer], tiles }]);
    }

    /// Перевести все обычные слои в оттенки серого (SAI 2026: «перевод в оттенки серого» с
    /// предупреждением — цвет не вернуть, кроме отмены). Яркость — как у PSD/Rec. 601. Одна
    /// запись истории.
    pub fn to_grayscale(&mut self) -> Vec<Key> {
        fn paths(layers: &[Layer], prefix: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
            for (i, l) in layers.iter().enumerate() {
                prefix.push(i);
                match &l.children {
                    Some(c) => paths(c, prefix, out),
                    None if l.vector.is_none() && l.scene3d.is_none() => out.push(prefix.clone()),
                    None => {}
                }
                prefix.pop();
            }
        }
        let mut all = Vec::new();
        paths(&self.layers, &mut Vec::new(), &mut all);
        let mut ops = Vec::new();
        let mut keys = Vec::new();
        for path in all {
            let Some(layer) = self.layer_mut(&path) else { continue };
            let mut tiles: TileBackup = Vec::new();
            for (k, t) in layer.pixels.tiles.iter_mut() {
                let before = t.clone();
                let mut changed = false;
                for p in t.0.iter_mut() {
                    let y = ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114 + 500) / 1000).min(p[3] as u32) as u16;
                    if p[0] != y || p[1] != y || p[2] != y {
                        *p = [y, y, y, p[3]];
                        changed = true;
                    }
                }
                if changed {
                    tiles.push((*k, Some(before)));
                    keys.push(*k);
                }
            }
            if !tiles.is_empty() {
                ops.push(Op::Tiles { path, tiles });
            }
        }
        if !ops.is_empty() {
            self.push(ops);
        }
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Показывает на слое новые отпечатки незавершённого штриха. Возвращает изменившиеся плитки.
    pub fn live_update(&mut self, live: &mut LiveStroke) -> Vec<Key> {
        let mut keys = self.live_paint(live, false);
        keys.extend(self.live_relief(live, false));
        keys
    }

    /// The paint's thickness laid as the stroke goes (it used to appear only when the pen
    /// lifted, all at once): each time, the part of the trail that the brush has left behind by
    /// two of its widths, so what comes next no longer changes it; `finish`: the rest, and the
    /// levelled paint left where the brush lifts. Not for a painting knife, whose paint is
    /// pushed along the whole stroke at once, nor an eraser (laid when the pen lifts). Returns
    /// the tiles to draw again.
    fn live_relief(&mut self, live: &mut LiveStroke, finish: bool) -> Vec<Key> {
        let p = &live.stroke.params;
        let knife = p.real.is_some_and(|r| r.push > 0.0);
        if p.erase || knife || crate::effects::relief_thickness(p) <= 0.0 {
            return Vec::new();
        }
        let trail = &live.stroke.trail;
        let n = trail.len();
        if n == 0 || (!finish && n < 2) {
            return Vec::new();
        }
        let reach = p.diameter_at(1.0).max(2.0) * 1.0 + 4.0;
        // back along the trail from point `i` until `len` of it lies behind: that point
        let back = |i: usize, len: f32| -> usize {
            let mut k = i;
            let mut went = 0.0;
            while k > 0 && went < len {
                went += (trail[k].x - trail[k - 1].x).hypot(trail[k].y - trail[k - 1].y);
                k -= 1;
            }
            k
        };
        let hi = if finish { n } else { back(n - 1, reach) };
        let at = live.relief_at;
        if hi <= at {
            return Vec::new();
        }
        // not every frame for a step of a pixel or two: at least a quarter of the brush
        let step: f32 = trail[at.max(1) - 1..hi].windows(2).map(|w| (w[1].x - w[0].x).hypot(w[1].y - w[0].y)).sum();
        if !finish && step < p.diameter_at(1.0) * if crate::lite::on() { 0.6 } else { 0.25 } {
            return Vec::new();
        }
        let window = back(at, reach)..if finish { n } else { (hi + 1).max(n.min(hi + 64)).min(n) };
        let Some(layer) = self.layer_mut(&live.path) else { return Vec::new() };
        let clock = wet_now(layer, live.seconds);
        let wet = p.real.filter(|r| r.load > 0.0).map(|r| (&layer.wet, clock, r.open_seconds()));
        let before: std::collections::HashSet<Key> = live.relief_backup.keys().copied().collect();
        let mut fresh: HashMap<Key, Option<Tile<u8>>> = HashMap::new();
        let ahead = if finish { usize::MAX } else { hi };
        live.relief_dragged += crate::effects::relief_part(&mut layer.height, trail, window, ahead, p, wet, &mut live.relief_done, &mut fresh);
        if finish {
            crate::effects::relief_heap(&mut layer.height, trail, p, live.relief_dragged, &mut fresh);
        }
        live.relief_at = hi;
        // the relief shows through the Impasto effect: switch it on the first time
        if p.thickness > 0.0 && layer.effect.is_none() && live.relief_effect.is_none() {
            live.relief_effect = Some(None);
            layer.effect = Some(crate::effects::Effect::Impasto { depth: 50, light: 135 });
        }
        let mut keys = Vec::new();
        for (k, t) in fresh {
            if !before.contains(&k) {
                live.relief_backup.insert(k, t);
            }
            // the light reaches two pixels past a changed tile
            for dy in -1..=1 {
                for dx in -1..=1 {
                    keys.push((k.0 + dx, k.1 + dy));
                }
            }
        }
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    fn live_paint(&mut self, live: &mut LiveStroke, finish: bool) -> Vec<Key> {
        if live.stroke.is_real() {
            // a real brush's paint: picks up the wet paint under it (`Stroke::paint_real`)
            let sel = std::mem::take(&mut self.selection);
            let Some(layer) = self.layer_mut(&live.path) else {
                self.selection = sel;
                return Vec::new();
            };
            let preserve = layer.preserve_opacity;
            let clock = wet_now(layer, live.seconds);
            let keys = live.stroke.paint_real(&mut layer.pixels, &layer.wet, &layer.height, clock, live.rgb, preserve, &sel, &mut live.originals);
            self.selection = sel;
            live.stroke.take_touched();
            return keys;
        }
        if live.stroke.is_mixing() {
            // Смешивающая кисть рисует прямо в слой: краска зависит от того, что уже на холсте.
            let sel = std::mem::take(&mut self.selection);
            let Some(layer) = self.layer_mut(&live.path) else {
                self.selection = sel;
                return Vec::new();
            };
            let preserve = layer.preserve_opacity;
            let keys = live.stroke.paint_mixed(&mut layer.pixels, live.rgb, preserve, &sel, &mut live.originals, finish);
            self.selection = sel;
            live.stroke.take_touched();
            return keys;
        }
        let touched: Vec<Key> = live.stroke.take_touched().into_iter().collect();
        let sel: HashMap<Key, Option<Tile<u16>>> = touched.iter().map(|k| (*k, self.selection.tile(*k))).collect();
        let Some(layer) = self.layer_mut(&live.path) else { return Vec::new() };
        // Плитку возвращаем к исходному виду и накладываем покрытие штриха заново целиком;
        // плитки независимы — у огромных кистей их тысячи, считаются параллельно.
        let mut jobs: Vec<(Key, Option<Tile<Px>>)> = touched
            .iter()
            .map(|key| (*key, live.originals.entry(*key).or_insert_with(|| layer.pixels.tiles.get(key).cloned()).clone()))
            .collect();
        let (erase, rgb, preserve, mask, effect) = (live.stroke.params.erase, live.rgb, layer.preserve_opacity, &live.stroke.mask, live.stroke.params.effect);
        let run = |job: &mut (Key, Option<Tile<Px>>)| {
            if let Some(m) = mask.tiles.get(&job.0) {
                let t = job.1.get_or_insert_with(|| Tile::filled(Px::default()));
                crate::layer::mask_into_tile(t, m, erase, rgb, preserve, sel[&job.0].as_ref(), effect);
            }
        };
        let threads = crate::threads();
        if jobs.len() < 32 || threads < 2 {
            jobs.iter_mut().for_each(run);
        } else {
            let chunk = jobs.len().div_ceil(threads);
            crate::par::scope(|scope| {
                for part in jobs.chunks_mut(chunk) {
                    let run = &run;
                    scope.spawn(move || part.iter_mut().for_each(run));
                }
            });
        }
        for (key, tile) in jobs {
            match tile {
                Some(t) => {
                    layer.pixels.tiles.insert(key, t);
                }
                None => {
                    layer.pixels.tiles.remove(&key);
                }
            }
        }
        touched
    }

    /// Убрать штрих, который ещё рисуется: плитки слоя — как до него, в историю ничего.
    pub fn live_cancel(&mut self, live: LiveStroke) -> Vec<Key> {
        let Some(layer) = self.layer_mut(&live.path) else { return Vec::new() };
        let mut keys: Vec<Key> = live.originals.keys().copied().collect();
        // the relief laid so far goes too
        for (key, original) in live.relief_backup {
            keys.push(key);
            match original {
                Some(t) => {
                    layer.height.tiles.insert(key, t);
                }
                None => {
                    layer.height.tiles.remove(&key);
                }
            }
        }
        if let Some(e) = live.relief_effect {
            layer.effect = e;
        }
        for (key, original) in live.originals {
            match original {
                Some(t) => {
                    layer.pixels.tiles.insert(key, t);
                }
                None => {
                    layer.pixels.tiles.remove(&key);
                }
            }
        }
        keys
    }

    /// A healing stroke is done: the marked pixels get their final look (`inpaint::heal_stroke`).
    fn live_heal(&mut self, live: &mut LiveStroke) {
        let (w, h) = (self.width, self.height);
        let Some(layer) = self.layer_mut(&live.path) else { return };
        let cover = &live.stroke.heal_cover;
        let mut b = [i32::MAX, i32::MAX, i32::MIN, i32::MIN];
        for (k, t) in &cover.tiles {
            for (i, _) in t.0.iter().enumerate().filter(|(_, v)| **v > 0) {
                let (x, y) = (k.0 * TILE + i as i32 % TILE, k.1 * TILE + i as i32 / TILE);
                b = [b[0].min(x), b[1].min(y), b[2].max(x + 1), b[3].max(y + 1)];
            }
        }
        if b[0] > b[2] {
            return;
        }
        let (pixels, originals) = (&layer.pixels, &live.originals);
        let before = |x: i32, y: i32| match originals.get(&crate::tile::key_of(x, y)) {
            Some(t) => t.as_ref().map_or(Px::default(), |t| t.0[crate::tile::index_of(x, y)]),
            None => pixels.get(x, y),
        };
        let off = if live.stroke.heal == 1 { live.stroke.clone_from } else { None };
        let out = crate::inpaint::heal_stroke(&before, &|x, y| cover.get(x, y) as f32 / ONE as f32, b, off, w, h);
        let preserve = layer.preserve_opacity;
        let old: Vec<Px> = if preserve { out.iter().map(|&(x, y, _)| before(x, y)).collect() } else { Vec::new() };
        for (n, (x, y, mut p)) in out.into_iter().enumerate() {
            if preserve {
                let a = old[n][3];
                for c in 0..3 {
                    p[c] = (p[c] as u32 * a as u32 / (p[3] as u32).max(1)).min(a as u32) as u16;
                }
                p[3] = a;
            }
            let key = crate::tile::key_of(x, y);
            live.originals.entry(key).or_insert_with(|| layer.pixels.tiles.get(&key).cloned());
            layer.pixels.set(x, y, p);
        }
    }

    /// Перо поднято: записывает штрих в историю.
    pub fn live_finish(&mut self, mut live: LiveStroke) -> Vec<Key> {
        live.stroke.taper_end();
        let mut keys = self.live_paint(&mut live, true);
        if live.stroke.heal > 0 {
            self.live_heal(&mut live);
            keys.extend(live.originals.keys().copied());
            keys.sort_unstable();
            keys.dedup();
        }
        // impasto: the paint's thickness along the stroke (an eraser scrapes it off)
        let mut height = Vec::new();
        let mut effect_before = None;
        let live_keys = self.live_relief(&mut live, true);
        if live.relief_at > 0 {
            keys.extend(live_keys);
            keys.sort_unstable();
            keys.dedup();
            height = std::mem::take(&mut live.relief_backup).into_iter().collect();
            effect_before = live.relief_effect.take();
        }
        let p = &live.stroke.params;
        if live.relief_at == 0 && !live.stroke.trail.is_empty() && (p.thickness > 0.0 || p.erase) {
            if let Some(layer) = self.layer_mut(&live.path) {
                if p.thickness > 0.0 || !layer.height.tiles.is_empty() {
                    let clock = wet_now(layer, live.seconds);
                    let wet = p.real.filter(|r| r.load > 0.0).map(|r| (&layer.wet, clock, r.open_seconds()));
                    height = crate::effects::lay_relief(&mut layer.height, &live.stroke.trail, p, wet);
                    // the relief shows through the Impasto effect: switch it on the first time
                    if p.thickness > 0.0 && layer.effect.is_none() {
                        effect_before = Some(None);
                        layer.effect = Some(crate::effects::Effect::Impasto { depth: 50, light: 135 });
                    }
                    // the light reaches two pixels past a changed tile
                    for (k, _) in &height {
                        for dy in -1..=1 {
                            for dx in -1..=1 {
                                keys.push((k.0 + dx, k.1 + dy));
                            }
                        }
                    }
                    keys.sort_unstable();
                    keys.dedup();
                }
            }
        }
        // watercolour: dark edges and granulation, where the stroke laid paint
        if let Some(r) = live.stroke.params.real.filter(|r| r.edge > 0.0 || r.granulation > 0.0) {
            if !live.originals.is_empty() {
                if let Some(layer) = self.layer_mut(&live.path) {
                    crate::effects::water_marks(&mut layer.pixels, &live.originals, r.edge, r.granulation);
                }
            }
        }
        // watercolour: the pigment flows in the wet stroke and into wet paint next to it (after the
        // edges, so they apply to this stroke alone)
        if let Some(r) = live.stroke.params.real.filter(|r| r.flow > 0.0) {
            if !live.originals.is_empty() {
                if let Some(layer) = self.layer_mut(&live.path) {
                    let clock = wet_now(layer, live.seconds);
                    crate::effects::water_flow(&mut layer.pixels, &mut live.originals, &layer.wet, clock, r.open_seconds(), r.flow);
                }
            }
        }
        // the watercolour passes change the whole stroke, and flow reaches past it: all of it is
        // drawn again, not just the stroke's last part
        if live.stroke.params.real.is_some_and(|r| r.edge > 0.0 || r.granulation > 0.0 || r.flow > 0.0) {
            keys.extend(live.originals.keys().copied());
            keys.sort_unstable();
            keys.dedup();
        }
        // real brushes: the paint just laid is wet; the clock moves on
        let mut wet = Vec::new();
        if (live.stroke.is_real() || live.stroke.params.real.is_some_and(|r| r.flow > 0.0)) && !live.originals.is_empty() {
            if let Some(layer) = self.layer_mut(&live.path) {
                wet = stamp_wet(layer, &live.originals, &height, live.seconds);
            }
        }
        let mut ops = Vec::new();
        // a stroke's wet stamps and relief are mostly one value per tile: shared, and the
        // undo copies too
        if !wet.is_empty() || !height.is_empty() {
            if let Some(layer) = self.layer_mut(&live.path) {
                layer.wet.share_solid(wet.iter().map(|(k, _)| *k));
                layer.height.drop_empty(height.iter().map(|(k, _)| *k));
            }
            for (_, t) in wet.iter_mut() {
                if let Some(tile) = t {
                    if crate::tile::share_tile_u16(tile) {
                        *t = None;
                    }
                }
            }
        }
        if !wet.is_empty() {
            ops.push(Op::Wet { path: live.path.clone(), tiles: wet });
        }
        if !live.originals.is_empty() {
            ops.push(Op::Tiles { path: live.path.clone(), tiles: live.originals.into_iter().collect() });
        }
        if !height.is_empty() {
            ops.push(Op::Height { path: live.path, tiles: height, effect: effect_before });
        }
        if !ops.is_empty() {
            self.push(ops);
        }
        keys
    }

    /// Записать в журнал то, что сделали шаги `ops`, если запись идёт. `inverse` — это обратные
    /// шаги (история хранит их): `Remove` значит «вставили», `Insert` — «убрали».
    fn journal_ops(&mut self, ops: &[Op], inverse: bool) {
        if self.journal.is_none() {
            return;
        }
        let mut out = Vec::new();
        for op in ops {
            match op {
                Op::Tiles { path, tiles } => {
                    if let Some(l) = self.layer(path) {
                        out.push(Change::Tiles { uid: l.uid, keys: tiles.iter().map(|(k, _)| *k).collect() });
                    }
                }
                Op::TilesOnDisk { path, .. } | Op::TilesPacked { path, .. } | Op::Vector { path, .. } | Op::Scene { path, .. } | Op::Anim { path, .. } | Op::Puppet { path, .. } | Op::Mask { path, .. } => {
                    if let Some(l) = self.layer(path) {
                        out.push(Change::Layer(l.uid));
                    }
                }
                Op::Height { path, tiles, effect } => {
                    if let Some(l) = self.layer(path) {
                        if effect.is_some() {
                            out.push(Change::Layer(l.uid));
                        } else {
                            out.push(Change::Tiles { uid: l.uid, keys: tiles.iter().map(|(k, _)| *k).collect() });
                        }
                    }
                }
                // wetness is not drawn and not saved
                Op::Wet { .. } => {}
                Op::Remove { path } if inverse => {
                    if let Some(l) = self.layer(path) {
                        out.push(Change::Layer(l.uid));
                    }
                }
                Op::Insert { path, .. } if !inverse => {
                    if let Some(l) = self.layer(path) {
                        out.push(Change::Layer(l.uid));
                    }
                }
                Op::Canvas { .. } => out.push(Change::Canvas),
                _ => {}
            }
        }
        if let Some(j) = self.journal.as_mut() {
            j.extend(out);
        }
    }

    /// Forgets the undo and redo steps (a document no one undoes, as a preview's).
    pub fn clear_history(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    fn push(&mut self, mut ops: Vec<Op>) {
        self.journal_ops(&ops, true);
        // one-colour tiles share their memory: in the layer and in the step
        for op in ops.iter_mut() {
            if let Op::Tiles { path, tiles } = op {
                for (_, t) in tiles.iter_mut() {
                    if let Some(tile) = t {
                        crate::tile::share_tile(tile);
                    }
                }
                let keys: Vec<Key> = tiles.iter().map(|(k, _)| *k).collect();
                if let Some(layer) = self.layer_mut(path) {
                    layer.pixels.share_solid(keys);
                }
            }
        }
        self.push_raw(ops);
    }

    /// Every layer's one-colour tiles share their memory (after a file is opened).
    pub fn share_solid_tiles(&mut self) {
        fn walk(layers: &mut [Layer]) {
            for l in layers {
                l.pixels.share_all();
                if let Some(c) = l.children.as_mut() {
                    walk(c);
                }
            }
        }
        walk(&mut self.layers);
    }

    /// While on, the steps recorded join the one before them, which keeps each tile as it was
    /// before the first of them: a long automatic painting is one step, and costs one copy of
    /// each tile it touches instead of one for each stroke.
    pub fn gather(&mut self, on: bool) {
        self.gathering = on;
    }

    /// Joins `ops` to the gathered step, when it is still the last; true when it did.
    fn gather_into(&mut self, ops: &mut Vec<Op>) -> bool {
        let joins = self.gather_at != 0 && self.gather_at == self.pushes && self.redo.is_empty() && !self.undo.is_empty();
        if !joins {
            self.gather_seen.clear();
        }
        // keep only tiles the step does not hold yet (it holds them as they were before)
        let mut seen = std::mem::take(&mut self.gather_seen);
        for op in ops.iter_mut() {
            let (path, kind) = match op {
                Op::Tiles { path, .. } => (path.clone(), 0u8),
                Op::Height { path, effect: None, .. } => (path.clone(), 1),
                Op::Wet { path, .. } => (path.clone(), 2),
                _ => continue,
            };
            let Some(uid) = self.layer(&path).map(|l| l.uid) else { continue };
            match op {
                Op::Tiles { tiles, .. } => tiles.retain(|(k, _)| seen.insert((uid, *k, kind))),
                Op::Height { tiles, .. } => tiles.retain(|(k, _)| seen.insert((uid, *k, kind))),
                Op::Wet { tiles, .. } => tiles.retain(|(k, _)| seen.insert((uid, *k, kind))),
                _ => {}
            }
        }
        self.gather_seen = seen;
        if !joins {
            return false;
        }
        // the newer step is undone first
        let last = self.undo.last_mut().expect("checked");
        let older = std::mem::take(&mut last.0);
        last.0 = std::mem::take(ops);
        last.0.extend(older);
        true
    }

    fn push_raw(&mut self, mut ops: Vec<Op>) {
        if self.gathering {
            if self.gather_into(&mut ops) {
                return;
            }
            self.pushes += 1;
            self.gather_at = self.pushes;
            self.undo.push(HistoryEntry(ops));
            self.redo.clear();
            while self.undo.len() > HISTORY_STEPS {
                self.undo.remove(0);
            }
            return;
        }
        self.gather_at = 0;
        self.pushes += 1;
        self.undo.push(HistoryEntry(ops));
        self.redo.clear();
        // как в SAI: не больше 100 шагов
        while self.undo.len() > HISTORY_STEPS {
            self.undo.remove(0);
        }
        // older steps (all but the last two, so undo stays instant) are packed in memory
        let n = self.undo.len();
        for e in self.undo.iter_mut().take(n.saturating_sub(2)) {
            for op in e.0.iter_mut() {
                if let Op::Tiles { path, tiles } = op {
                    if tiles.iter().any(|(_, t)| matches!(t, Some(Tile(crate::tile::TileBuf::Own(_))))) {
                        let packed = crate::pack::pack(std::mem::take(tiles));
                        *op = Op::TilesPacked { path: std::mem::take(path), packed };
                    }
                }
            }
        }
        // сверх бюджета памяти — старые плитки на диск, начиная с самых старых шагов
        let budget = crate::history_disk::ram_budget();
        let mut total: usize = self.undo.iter().map(HistoryEntry::bytes).sum();
        let mut i = 0;
        // in the browser there is no disk: the "files" would stay in memory, unpacked, and the
        // page runs out of its 4 GB. The oldest steps go instead
        #[cfg(target_arch = "wasm32")]
        {
            while total > budget && self.undo.len() > 1 {
                total -= self.undo.remove(0).bytes();
            }
            i = self.undo.len();
        }
        while total > budget && i + 1 < self.undo.len() {
            let before = self.undo[i].bytes();
            for op in self.undo[i].0.iter_mut() {
                if let Op::TilesPacked { path, .. } = op {
                    // to disk as plain tiles (the disk format)
                    let path = std::mem::take(path);
                    let Op::TilesPacked { packed, .. } = std::mem::replace(op, Op::Remove { path: Vec::new() }) else { unreachable!() };
                    *op = match crate::pack::unpack(packed) {
                        Some(tiles) => Op::Tiles { path, tiles },
                        None => Op::Tiles { path, tiles: Vec::new() },
                    };
                }
                if let Op::Tiles { path, tiles } = op {
                    if let Some(spill) = crate::history_disk::spill(tiles) {
                        *op = Op::TilesOnDisk { path: std::mem::take(path), spill };
                    } else {
                        let packed = crate::pack::pack(std::mem::take(tiles));
                        *op = Op::TilesPacked { path: std::mem::take(path), packed };
                    }
                }
            }
            total = total - before + self.undo[i].bytes();
            i += 1;
        }
        // и общий предел памяти для того, что на диск не ушло
        while total > HISTORY_BYTES && self.undo.len() > 1 {
            total -= self.undo.remove(0).bytes();
        }
    }

    /// Сколько шагов отмены сейчас доступно.
    pub fn undo_steps(&self) -> usize {
        self.undo.len()
    }

    /// Стопка, в которой лежит слой `path`, и его место в ней.
    fn stack_mut(&mut self, path: &[usize]) -> Option<(&mut Vec<Layer>, usize)> {
        let (last, parent) = path.split_last()?;
        let stack = if parent.is_empty() { &mut self.layers } else { self.layer_mut(parent)?.children.as_mut()? };
        Some((stack, *last))
    }

    /// Выполняет шаг; возвращает обратный шаг и плитки, которые надо перерисовать.
    fn apply_op(&mut self, op: Op) -> Option<(Op, Vec<Key>)> {
        match op {
            Op::Tiles { path, tiles } => {
                let keys = tiles.iter().map(|(k, _)| *k).collect();
                let back = self.layer_mut(&path)?.restore(tiles);
                Some((Op::Tiles { path, tiles: back }, keys))
            }
            Op::TilesOnDisk { path, spill } => {
                let tiles = crate::history_disk::load(&spill)?;
                self.apply_op(Op::Tiles { path, tiles })
            }
            Op::TilesPacked { path, packed } => {
                let tiles = crate::pack::unpack(packed)?;
                self.apply_op(Op::Tiles { path, tiles })
            }
            Op::Insert { path, layer } => {
                let keys = layer_keys(&layer);
                let (stack, at) = self.stack_mut(&path)?;
                stack.insert(at.min(stack.len()), *layer);
                Some((Op::Remove { path }, keys))
            }
            Op::Canvas { width, height, layers, selection } => {
                let back = Op::Canvas {
                    width: self.width,
                    height: self.height,
                    layers: std::mem::replace(&mut self.layers, layers),
                    selection: std::mem::replace(&mut self.selection.mask, selection),
                };
                let mut keys: Vec<Key> = Vec::new();
                for (w, h) in [(self.width, self.height), (width, height)] {
                    for ty in 0..(h as i32 + TILE - 1) / TILE {
                        for tx in 0..(w as i32 + TILE - 1) / TILE {
                            keys.push((tx, ty));
                        }
                    }
                }
                self.width = width;
                self.height = height;
                keys.sort_unstable();
                keys.dedup();
                Some((back, keys))
            }
            Op::Vector { path, vector } => {
                let layer = self.layer_mut(&path)?;
                let old = std::mem::replace(&mut layer.vector, vector);
                Some((Op::Vector { path, vector: old }, Vec::new()))
            }
            Op::Scene { path, scene } => {
                let layer = self.layer_mut(&path)?;
                let old = std::mem::replace(&mut layer.scene3d, scene);
                Some((Op::Scene { path, scene: old }, Vec::new()))
            }
            Op::Puppet { path, puppet } => {
                let layer = self.layer_mut(&path)?;
                let old = std::mem::replace(&mut layer.puppet, puppet);
                let keys = layer_keys(layer);
                Some((Op::Puppet { path, puppet: old }, keys))
            }
            Op::Anim { path, anim } => {
                let layer = self.layer_mut(&path)?;
                let old = std::mem::replace(&mut layer.anim, anim);
                let keys = layer_keys(layer);
                Some((Op::Anim { path, anim: old }, keys))
            }
            Op::Height { path, tiles, effect } => {
                let layer = self.layer_mut(&path)?;
                let effect = effect.map(|e| std::mem::replace(&mut layer.effect, e));
                let mut back = Vec::with_capacity(tiles.len());
                let mut keys = Vec::new();
                for (key, old) in tiles {
                    let now = match old {
                        Some(t) => layer.height.tiles.insert(key, t),
                        None => layer.height.tiles.remove(&key),
                    };
                    back.push((key, now));
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            keys.push((key.0 + dx, key.1 + dy));
                        }
                    }
                }
                keys.sort_unstable();
                keys.dedup();
                Some((Op::Height { path, tiles: back, effect }, keys))
            }
            Op::Wet { path, tiles } => {
                let layer = self.layer_mut(&path)?;
                let back = tiles
                    .into_iter()
                    .map(|(key, old)| {
                        let now = match old {
                            Some(t) => layer.wet.tiles.insert(key, t),
                            None => layer.wet.tiles.remove(&key),
                        };
                        (key, now)
                    })
                    .collect();
                Some((Op::Wet { path, tiles: back }, Vec::new()))
            }
            Op::Mask { path, mask } => {
                let layer = self.layer_mut(&path)?;
                let old = std::mem::replace(&mut layer.mask, mask);
                let mut keys = layer_keys(layer);
                keys.extend(old.iter().chain(layer.mask.iter()).flat_map(|m| m.hide.tiles.keys().copied()));
                keys.sort_unstable();
                keys.dedup();
                Some((Op::Mask { path, mask: old }, keys))
            }
            Op::Selection { mask } => {
                let old = std::mem::replace(&mut self.selection.mask, mask);
                Some((Op::Selection { mask: old }, Vec::new()))
            }
            Op::Remove { path } => {
                let (stack, at) = self.stack_mut(&path)?;
                if at >= stack.len() {
                    return None;
                }
                let layer = stack.remove(at);
                let keys = layer_keys(&layer);
                Some((Op::Insert { path, layer: Box::new(layer) }, keys))
            }
        }
    }

    /// Выполняет шаги по порядку; возвращает обратную запись и изменившиеся плитки.
    fn apply_entry(&mut self, ops: Vec<Op>) -> (Vec<Op>, Vec<Key>) {
        let mut back = Vec::with_capacity(ops.len());
        let mut keys = Vec::new();
        for op in ops {
            if let Some((inv, k)) = self.apply_op(op) {
                // в журнал — по уже применённому шагу (его обратный — `inv`)
                self.journal_ops(std::slice::from_ref(&inv), true);
                back.push(inv);
                keys.extend(k);
            }
        }
        back.reverse();
        (back, keys)
    }

    /// Выполняет действие и записывает его в историю.
    fn perform(&mut self, ops: Vec<Op>) -> Vec<Key> {
        let (back, keys) = self.apply_entry(ops);
        if !back.is_empty() {
            // в журнал уже записано по шагам (apply_entry)
            self.push_raw(back);
        }
        keys
    }

    /// Метка истории: сколько шагов записано с начала (для [`Document::squash_since`]).
    pub fn history_mark(&self) -> u64 {
        self.pushes
    }

    /// Слить шаги истории, записанные после метки `mark`, в один (автодействие отменяется целиком).
    pub fn squash_since(&mut self, mark: u64) {
        let k = (self.pushes.saturating_sub(mark) as usize).min(self.undo.len());
        if k < 2 {
            return;
        }
        let tail = self.undo.split_off(self.undo.len() - k);
        // обратные шаги — от последнего к первому
        let ops: Vec<Op> = tail.into_iter().rev().flat_map(|e| e.0).collect();
        self.undo.push(HistoryEntry(ops));
    }

    /// Отменяет последнее действие; возвращает плитки, которые изменились.
    pub fn undo(&mut self) -> Option<Vec<Key>> {
        let HistoryEntry(ops) = self.undo.pop()?;
        let (back, keys) = self.apply_entry(ops);
        self.redo.push(HistoryEntry(back));
        Some(keys)
    }

    pub fn redo(&mut self) -> Option<Vec<Key>> {
        let HistoryEntry(ops) = self.redo.pop()?;
        let (back, keys) = self.apply_entry(ops);
        self.undo.push(HistoryEntry(back));
        Some(keys)
    }

    /// Вставляет слой на место `path` (с отменой).
    pub fn insert_layer(&mut self, path: &[usize], layer: Layer) -> Vec<Key> {
        self.perform(vec![Op::Insert { path: path.to_vec(), layer: Box::new(layer) }])
    }

    /// Удаляет слой (с отменой).
    pub fn delete_layer(&mut self, path: &[usize]) -> Vec<Key> {
        let mut ops = self.cel_leaves(path);
        ops.push(Op::Remove { path: path.to_vec() });
        self.perform(ops)
    }

    /// Слой уходит из папки анимации: его метки становятся пустыми кадрами, иначе таймлайн
    /// показывал бы имя слоя, которого в папке нет (или чужой слой с тем же именем).
    fn cel_leaves(&self, path: &[usize]) -> Vec<Op> {
        let Some((_, parent)) = path.split_last() else { return Vec::new() };
        let (Some(layer), Some(track)) = (self.layer(path), self.layer(parent).and_then(|p| p.anim.as_deref())) else { return Vec::new() };
        if !track.keys.values().any(|v| *v == layer.name) {
            return Vec::new();
        }
        let mut track = track.clone();
        track.rename(&layer.name, "");
        vec![Op::Anim { path: parent.to_vec(), anim: Some(Box::new(track)) }]
    }

    /// Копия слоя над ним (с отменой).
    pub fn duplicate_layer(&mut self, path: &[usize]) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        let mut copy = layer.clone();
        copy.fresh_uid();
        copy.name = format!("{} (copy)", layer.name);
        let mut at = path.to_vec();
        *at.last_mut().unwrap() += 1;
        self.insert_layer(&at, copy)
    }

    /// Очищает обычный слой (с отменой).
    /// Очищает слой; при выделении — только выделенное (как Delete в SAI).
    pub fn clear_layer(&mut self, path: &[usize]) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        if layer.children.is_some() || !layer.paintable() {
            return Vec::new();
        }
        let tiles: TileBackup = if self.selection.is_empty() {
            layer.pixels.tiles.keys().map(|k| (*k, None)).collect()
        } else {
            let mut out = Vec::new();
            for (key, tile) in &layer.pixels.tiles {
                let Some(sel) = self.selection.tile(*key) else { continue };
                if sel.0.iter().all(|&v| v == 0) {
                    continue;
                }
                let mut t = tile.clone();
                for (px, &s) in t.0.iter_mut().zip(sel.0.iter()) {
                    let keep = ONE - s as u32;
                    for c in px.iter_mut() {
                        *c = ((*c as u32 * keep + ONE / 2) / ONE) as u16;
                    }
                }
                out.push((*key, Some(t)));
            }
            out
        };
        self.perform(vec![Op::Tiles { path: path.to_vec(), tiles }])
    }

    /// Соединяет область с выделением (`selection::Combine`) — одна запись истории.
    pub fn select(&mut self, area: &MaskMap, mode: Combine) {
        let mut next = if mode == Combine::Replace { Selection::default() } else { self.selection.clone() };
        next.combine(area, mode);
        if next != self.selection {
            self.perform(vec![Op::Selection { mask: next.mask }]);
        }
    }

    pub fn select_all(&mut self) {
        let all = Selection::all(self.width, self.height);
        self.select(&all, Combine::Replace);
    }

    pub fn deselect(&mut self) {
        if !self.selection.is_empty() {
            self.perform(vec![Op::Selection { mask: MaskMap::new() }]);
        }
    }

    /// Показ сдвига без записи в историю: пиксели слоя `path` и выделение берутся из исходных
    /// (`original`, `orig_sel`) и сдвигаются на (`dx`, `dy`); маска слоя (`orig_mask` — какой она
    /// была до сдвига) едет вместе с ними. Возвращает плитки для перерисовки.
    pub fn move_preview(&mut self, path: &[usize], original: &ColorMap, orig_mask: Option<&MaskMap>, orig_sel: &Selection, dx: i32, dy: i32) -> Vec<Key> {
        let previous = if original.tiles.len() >= 256 && crate::threads() >= 2 {
            self.layer_mut(path).map(|layer| std::mem::take(&mut layer.pixels))
        } else {
            None
        };
        let old_keys: Vec<Key> = previous.as_ref().map(|pixels| pixels.tiles.keys().copied().collect()).unwrap_or_default();
        let moved = if let Some(previous) = previous {
            crate::selection::shift_pixels_reusing(original, orig_sel, dx, dy, previous)
        } else {
            crate::selection::shift_pixels(original, orig_sel, dx, dy)
        };
        let mask = orig_mask.map(|m| {
            if orig_sel.mask.tiles.is_empty() {
                crate::selection::shift_mask(m, dx, dy)
            } else {
                color_as_mask(&crate::selection::shift_pixels(&mask_as_color(m), orig_sel, dx, dy))
            }
        });
        let new_sel = if orig_sel.mask.tiles.is_empty() { MaskMap::new() } else { crate::selection::shift_mask(&orig_sel.mask, dx, dy) };
        self.selection.mask = new_sel;
        let mut keys = self.replace_preview(path, moved, mask);
        keys.extend(old_keys);
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Показ трансформации без записи в историю (как `move_preview`): матрица `m` переводит точку
    /// исходного слоя в точку результата.
    pub fn transform_preview(&mut self, path: &[usize], original: &ColorMap, orig_mask: Option<&MaskMap>, orig_sel: &Selection, m: [f64; 6], mode: crate::resample::Mode) -> Vec<Key> {
        self.warp_preview(path, original, orig_mask, orig_sel, crate::selection::Warp::Affine(m), mode)
    }

    /// Как `transform_preview`, но с любым отображением (в том числе перспективой).
    pub fn warp_preview(&mut self, path: &[usize], original: &ColorMap, orig_mask: Option<&MaskMap>, orig_sel: &Selection, warp: crate::selection::Warp, mode: crate::resample::Mode) -> Vec<Key> {
        let result = TransformSource::map(original, orig_mask, |pixels| crate::selection::warp_pixels(pixels, orig_sel, warp, mode));
        self.show_transform(path, result)
    }

    /// Показ деформации сеткой (как `warp_preview`).
    pub fn grid_preview(&mut self, path: &[usize], original: &ColorMap, orig_mask: Option<&MaskMap>, orig_sel: &Selection, grid: &crate::gridwarp::GridWarp, mode: crate::resample::Mode) -> Vec<Key> {
        let result = TransformSource::map(original, orig_mask, |pixels| crate::gridwarp::warp_pixels(pixels, orig_sel, grid, mode));
        self.show_transform(path, result)
    }

    pub fn show_transform(&mut self, path: &[usize], result: TransformSource) -> Vec<Key> {
        self.selection = result.selection;
        self.replace_preview(path, result.pixels, result.mask)
    }

    /// Поставить слою пиксели (и маску, если есть) без записи в историю; плитки для перерисовки.
    fn replace_preview(&mut self, path: &[usize], pixels: ColorMap, mask: Option<MaskMap>) -> Vec<Key> {
        let Some(layer) = self.layer_mut(path) else { return Vec::new() };
        let mut keys: Vec<Key> = layer.pixels.tiles.keys().copied().collect();
        keys.extend(pixels.tiles.keys().copied());
        layer.pixels = pixels;
        if let (Some(new), Some(m)) = (mask, layer.mask.as_mut()) {
            keys.extend(m.hide.tiles.keys().copied());
            keys.extend(new.tiles.keys().copied());
            m.hide = new;
        }
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Заменить пиксели слоя без записи в историю (показ фильтра); возвращает плитки для перерисовки.
    pub fn set_layer_pixels(&mut self, path: &[usize], pixels: ColorMap) -> Vec<Key> {
        let Some(layer) = self.layer_mut(path) else { return Vec::new() };
        let mut keys: Vec<Key> = layer.pixels.tiles.keys().copied().collect();
        keys.extend(pixels.tiles.keys().copied());
        layer.pixels = pixels;
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Закончить сдвиг или трансформацию: одна запись истории, отмена возвращает исходные
    /// пиксели, маску (`orig_mask`, если она двигалась) и выделение.
    pub fn move_commit(&mut self, path: &[usize], original: ColorMap, orig_mask: Option<MaskMap>, orig_sel: Selection) {
        self.move_commit_inner(path, original, orig_mask, orig_sel, None);
    }

    /// Закончить сдвиг редактируемого текстового слоя: координаты текста и пиксели
    /// возвращаются одним шагом отмены.
    pub fn move_commit_vector(&mut self, path: &[usize], original: ColorMap, orig_mask: Option<MaskMap>, orig_sel: Selection, original_vector: crate::layer::VectorData) {
        self.move_commit_inner(path, original, orig_mask, orig_sel, Some(original_vector));
    }

    fn move_commit_inner(&mut self, path: &[usize], mut original: ColorMap, orig_mask: Option<MaskMap>, orig_sel: Selection, original_vector: Option<crate::layer::VectorData>) {
        let Some(layer) = self.layer(path) else { return };
        let mask_changed = match (&orig_mask, &layer.mask) {
            (Some(o), Some(m)) => *o != m.hide,
            _ => false,
        };
        let vector_changed = original_vector.as_ref().is_some_and(|v| layer.vector.as_ref() != Some(v));
        if layer.pixels == original && self.selection == orig_sel && !mask_changed && !vector_changed {
            return;
        }
        let mut keys: Vec<Key> = layer.pixels.tiles.keys().copied().collect();
        keys.extend(original.tiles.keys().copied());
        keys.sort_unstable();
        keys.dedup();
        // Снимок уже принадлежит операции. Передаём плитки истории без копирования.
        let tiles: TileBackup = keys.into_iter().map(|k| (k, original.tiles.remove(&k))).collect();
        let mut ops = vec![Op::Tiles { path: path.to_vec(), tiles }, Op::Selection { mask: orig_sel.mask }];
        if mask_changed {
            let flags = layer.mask.as_ref().map_or([1, 1, 1, 0], |m| m.flags);
            ops.push(Op::Mask { path: path.to_vec(), mask: orig_mask.map(|hide| crate::layer::LayerMask { hide, flags }) });
        }
        if vector_changed {
            ops.push(Op::Vector { path: path.to_vec(), vector: original_vector });
        }
        self.push(ops);
    }

    /// Маска слоя такой, какая она сейчас (для `move_preview` и `move_commit`).
    pub fn mask_snapshot(&self, path: &[usize]) -> Option<MaskMap> {
        self.layer(path)?.mask.as_ref().map(|m| m.hide.clone())
    }

    /// Сдвиг слоя (или выделенного на нём) на целые пиксели одной записью истории; маска — вместе.
    pub fn move_layer_pixels(&mut self, path: &[usize], dx: i32, dy: i32) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        if layer.children.is_some() {
            return Vec::new();
        }
        let original = layer.pixels.clone();
        let mask = self.mask_snapshot(path);
        let orig_sel = self.selection.clone();
        let keys = self.move_preview(path, &original, mask.as_ref(), &orig_sel, dx, dy);
        self.move_commit(path, original, mask, orig_sel);
        keys
    }

    /// Новый холст той же истории: размер, слои (выделение снимается).
    fn replace_canvas(&mut self, width: u32, height: u32, layers: Vec<Layer>) -> Vec<Key> {
        self.perform(vec![Op::Canvas { width, height, layers, selection: MaskMap::new() }])
    }

    /// Отразить холст по горизонтали (`horizontal`) или вертикали.
    pub fn flip_canvas(&mut self, horizontal: bool) -> Vec<Key> {
        let (w, h) = (self.width as i32, self.height as i32);
        let mut layers = self.layers.clone();
        if horizontal {
            crate::canvas_ops::remap_layers(&mut layers, &|x, y| (w - 1 - x, y));
        } else {
            crate::canvas_ops::remap_layers(&mut layers, &|x, y| (x, h - 1 - y));
        }
        self.replace_canvas(self.width, self.height, layers)
    }

    /// Повернуть холст на 90° по часовой (`clockwise`) или против.
    pub fn rotate_canvas(&mut self, clockwise: bool) -> Vec<Key> {
        let (w, h) = (self.width as i32, self.height as i32);
        let mut layers = self.layers.clone();
        if clockwise {
            crate::canvas_ops::remap_layers(&mut layers, &|x, y| (h - 1 - y, x));
        } else {
            crate::canvas_ops::remap_layers(&mut layers, &|x, y| (y, w - 1 - x));
        }
        self.replace_canvas(self.height, self.width, layers)
    }

    /// Новый размер холста; рисунок не масштабируется, а сдвигается по привязке.
    pub fn resize_canvas(&mut self, width: u32, height: u32, anchor: (u8, u8)) -> Vec<Key> {
        let (dx, dy) = crate::canvas_ops::anchor_offset(self.width, self.height, width, height, anchor);
        self.reframe_canvas(width, height, dx, dy)
    }

    /// «Обрезать по выделению» (Trim Canvas by Selection в SAI 2017): холст — прямоугольник
    /// выделения. Без выделения ничего не делает.
    pub fn trim_to_selection(&mut self) -> Vec<Key> {
        let Some((x0, y0, x1, y1)) = self.selection.bounds() else { return Vec::new() };
        let (x0, y0) = (x0.max(0), y0.max(0));
        let (x1, y1) = (x1.min(self.width as i32), y1.min(self.height as i32));
        if x0 >= x1 || y0 >= y1 {
            return Vec::new();
        }
        self.reframe_canvas((x1 - x0) as u32, (y1 - y0) as u32, -x0, -y0)
    }

    /// Новый размер холста, рисунок сдвигается на (dx, dy); вышедшее за холст отбрасывается.
    pub fn reframe_canvas(&mut self, width: u32, height: u32, dx: i32, dy: i32) -> Vec<Key> {
        let mut layers = self.layers.clone();
        crate::canvas_ops::remap_layers(&mut layers, &|x, y| (x + dx, y + dy));
        // всё, что вышло за новый холст, отбрасывается
        let (w, h) = (width as i32, height as i32);
        fn crop(layers: &mut [Layer], w: i32, h: i32) {
            for l in layers {
                match l.children.as_mut() {
                    Some(ch) => crop(ch, w, h),
                    None => {
                        let keys: Vec<Key> = l.pixels.tiles.keys().copied().collect();
                        for k in keys {
                            let t = l.pixels.tile_mut(k);
                            for (i, p) in t.0.iter_mut().enumerate() {
                                let (x, y) = (k.0 * TILE + i as i32 % TILE, k.1 * TILE + i as i32 / TILE);
                                if x < 0 || y < 0 || x >= w || y >= h {
                                    *p = [0; 4];
                                }
                            }
                        }
                        l.pixels.tiles.retain(|_, t| t.0.iter().any(|p| p[3] != 0));
                        if let Some(m) = l.mask.as_mut() {
                            let keys: Vec<Key> = m.hide.tiles.keys().copied().collect();
                            for k in keys {
                                let t = m.hide.tile_mut(k);
                                for (i, v) in t.0.iter_mut().enumerate() {
                                    let (x, y) = (k.0 * TILE + i as i32 % TILE, k.1 * TILE + i as i32 / TILE);
                                    if x < 0 || y < 0 || x >= w || y >= h {
                                        *v = 0;
                                    }
                                }
                            }
                            m.hide.tiles.retain(|_, t| t.0.iter().any(|&v| v != 0));
                        }
                    }
                }
            }
        }
        crop(&mut layers, w, h);
        self.replace_canvas(width, height, layers)
    }

    /// Новое разрешение холста: все слои пересэмплируются способом `mode`.
    pub fn resample_canvas(&mut self, width: u32, height: u32, mode: crate::resample::Mode) -> Vec<Key> {
        let mut layers = self.layers.clone();
        crate::canvas_ops::resample_layers(&mut layers, self.width, self.height, width, height, mode);
        self.replace_canvas(width, height, layers)
    }

    /// Повернуть слой на 90° (`cw` — по часовой) вокруг середины его рисунка, как «Rotate Layer
    /// 90deg.» SAI 2017 (с выделением — выделенное, вокруг его середины). Середина — целая точка,
    /// чтобы пиксели легли на сетку.
    pub fn rotate_layer(&mut self, path: &[usize], cw: bool) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        if layer.children.is_some() {
            return Vec::new();
        }
        let sel = self.selection.clone();
        let bounds = if sel.mask.tiles.is_empty() { crate::selection::content_bounds(&layer.pixels) } else { sel.bounds() };
        let Some((x0, y0, x1, y1)) = bounds else { return Vec::new() };
        let (cx, cy) = (((x0 + x1) / 2) as f64, ((y0 + y1) / 2) as f64);
        // по часовой (y вниз): (dx, dy) → (−dy, dx)
        let m = if cw { [0.0, -1.0, cx + cy, 1.0, 0.0, cy - cx] } else { [0.0, 1.0, cx - cy, -1.0, 0.0, cx + cy] };
        let original = layer.pixels.clone();
        let mask = self.mask_snapshot(path);
        let keys = self.transform_preview(path, &original, mask.as_ref(), &sel, m, crate::resample::Mode::Nearest);
        self.move_commit(path, original, mask, sel);
        keys
    }

    /// «Слить видимые» (Merge Visible Layers в SAI 2017): видимые слои верхнего уровня сводятся в
    /// новый слой `name` на месте самого верхнего из них; скрытые остаются. Возвращает его номер.
    pub fn merge_visible(&mut self, name: &str) -> Option<(usize, Vec<Key>)> {
        let top = self.layers.iter().rposition(|l| l.visible)?;
        let mut merged = Layer::new(name);
        let (tw, th) = ((self.width as i32 + TILE - 1) / TILE, (self.height as i32 + TILE - 1) / TILE);
        for ty in 0..th {
            for tx in 0..tw {
                let mut buf = vec![[0f32; 4]; TILE_LEN];
                render_group(&self.layers, (tx, ty), &mut buf, &self.rcx());
                if buf.iter().any(|p| p[3] > 0.0) {
                    merged.pixels.tiles.insert((tx, ty), Tile(buf.iter().map(|p| from_f32(*p)).collect()));
                }
            }
        }
        let mut layers = Vec::new();
        let mut index = 0;
        for (i, l) in self.layers.iter().enumerate() {
            if !l.visible {
                layers.push(l.clone());
            }
            if i == top {
                index = layers.len();
                layers.push(merged.clone());
            }
        }
        let selection = self.selection.mask.clone();
        let keys = self.perform(vec![Op::Canvas { width: self.width, height: self.height, layers, selection }]);
        Some((index, keys))
    }

    /// Отразить слой `path` (с выделением — только выделенное, вокруг его середины).
    pub fn flip_layer(&mut self, path: &[usize], horizontal: bool) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        if layer.children.is_some() {
            return Vec::new();
        }
        let sel = self.selection.clone();
        let (x0, y0, x1, y1) = if sel.mask.tiles.is_empty() {
            (0, 0, self.width as i32, self.height as i32)
        } else {
            sel.bounds().unwrap_or((0, 0, self.width as i32, self.height as i32))
        };
        let m = if horizontal {
            [-1.0, 0.0, (x0 + x1) as f64, 0.0, 1.0, 0.0]
        } else {
            [1.0, 0.0, 0.0, 0.0, -1.0, (y0 + y1) as f64]
        };
        let original = layer.pixels.clone();
        let mask = self.mask_snapshot(path);
        let keys = self.transform_preview(path, &original, mask.as_ref(), &sel, m, crate::resample::Mode::Nearest);
        self.move_commit(path, original, mask, sel);
        keys
    }

    /// «Обводка» слоя, как в SAI 2017 (сверено с живой SAI, docs/31-gradient-selection.md):
    /// основной цвет поверх слоя с долей «расширенная на `outside` непрозрачность минус суженная на
    /// `inside`». Снаружи — (N, 0), внутри — (0, N), по центру — (⌊N/2⌋, ⌈N/2⌉). `canvas_edges` —
    /// «Apply to Canvas Edges too»: за краем холста прозрачно, иначе непрозрачно (у края нет обводки).
    pub fn outline(&mut self, path: &[usize], outside: u32, inside: u32, canvas_edges: bool, rgb: [u8; 3]) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        if layer.children.is_some() || !layer.paintable() {
            return Vec::new();
        }
        let tiles: TileBackup = self.outline_tiles(&layer.pixels, layer.preserve_opacity, outside, inside, canvas_edges, rgb).into_iter().map(|(k, t)| (k, Some(t))).collect();
        let keys = tiles.iter().map(|(k, _)| *k).collect();
        if !tiles.is_empty() {
            self.perform(vec![Op::Tiles { path: path.to_vec(), tiles }]);
        }
        keys
    }

    /// Плитки слоя `src` после обводки (для предпросмотра и для `outline`).
    pub fn outline_tiles(&self, src: &ColorMap, preserve: bool, outside: u32, inside: u32, canvas_edges: bool, rgb: [u8; 3]) -> Vec<(Key, Tile<Px>)> {
        let Some((cx0, cy0, cx1, cy1)) = crate::selection::content_bounds(src) else { return Vec::new() };
        let pad = outside as i32 + 1;
        let (x0, y0) = ((cx0 - pad).max(0), (cy0 - pad).max(0));
        let (x1, y1) = ((cx1 + pad).min(self.width as i32), (cy1 + pad).min(self.height as i32));
        if x0 >= x1 || y0 >= y1 {
            return Vec::new();
        }
        let (bw, bh) = ((x1 - x0) as usize, (y1 - y0) as usize);
        let alpha: Vec<u16> = (0..bw * bh).map(|i| src.get(x0 + (i % bw) as i32, y0 + (i / bw) as i32)[3]).collect();
        let grown = crate::selection::morph(alpha.clone(), bw, bh, outside, true, 0);
        // за краем карты, но внутри холста — пустой запас (pad), так что `edge` действует только у края холста
        let edge = if canvas_edges { 0 } else { ONE as u16 };
        let shrunk = crate::selection::morph(alpha, bw, bh, inside, false, edge);
        let mut tiles: std::collections::HashMap<Key, Tile<Px>> = std::collections::HashMap::new();
        for (i, (&g, &s)) in grown.iter().zip(&shrunk).enumerate() {
            let band = g.saturating_sub(s) as u32;
            if band == 0 {
                continue;
            }
            let (x, y) = (x0 + (i % bw) as i32, y0 + (i / bw) as i32);
            let m = (band * self.selection.amount(x, y) + ONE / 2) / ONE;
            if m == 0 {
                continue;
            }
            let key = crate::tile::key_of(x, y);
            let t = tiles.entry(key).or_insert_with(|| src.tiles.get(&key).cloned().unwrap_or_else(|| Tile::filled([0; 4])));
            let j = crate::tile::index_of(x, y);
            t.0[j] = blend_paint(t.0[j], rgb, m, preserve);
        }
        tiles.into_iter().collect()
    }

    /// Залить слой цветом `rgb` в пределах `area` (доля 0..=ONE) и выделения — одна запись истории.
    /// С «сохранять непрозрачность» меняется только цвет.
    pub fn fill(&mut self, path: &[usize], area: &MaskMap, rgb: [u8; 3]) -> Vec<Key> {
        self.fill_with(path, area, rgb, true)
    }

    /// То же; `clip` — только в пределах выделения (иначе выделение не учитывается).
    pub fn fill_with(&mut self, path: &[usize], area: &MaskMap, rgb: [u8; 3], clip: bool) -> Vec<Key> {
        self.fill_inner(path, area, rgb, clip, false)
    }

    /// Recolour: paint `area` with `rgb` but keep every pixel's opacity (soft edges stay soft).
    pub fn recolor(&mut self, path: &[usize], area: &MaskMap, rgb: [u8; 3]) -> Vec<Key> {
        self.fill_inner(path, area, rgb, true, true)
    }

    fn fill_inner(&mut self, path: &[usize], area: &MaskMap, rgb: [u8; 3], clip: bool, keep_alpha: bool) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        if layer.children.is_some() || !layer.paintable() {
            return Vec::new();
        }
        let mut tiles: TileBackup = Vec::new();
        for (key, a) in &area.tiles {
            let sel = if clip && !self.selection.mask.tiles.is_empty() {
                let Some(tile) = self.selection.mask.tiles.get(key) else { continue };
                Some(tile)
            } else { None };
            if sel.is_none() && !layer.preserve_opacity && a.0.iter().all(|&v| v as u32 == ONE) {
                tiles.push((*key, Some(Tile::filled(blend_paint([0; 4], rgb, ONE, false)))));
                continue;
            }
            let mut t = layer.pixels.tiles.get(key).cloned().unwrap_or_else(|| Tile::filled([0; 4]));
            let mut any = false;
            for (i, px) in t.0.iter_mut().enumerate() {
                let m = match &sel {
                    Some(s) => crate::selection::limit(a.0[i] as u32, s.0[i]),
                    None => a.0[i] as u32,
                };
                if m == 0 {
                    continue;
                }
                any = true;
                *px = blend_paint(*px, rgb, m, layer.preserve_opacity || keep_alpha);
            }
            if any {
                tiles.push((*key, Some(t)));
            }
        }
        let keys = tiles.iter().map(|(k, _)| *k).collect();
        if !tiles.is_empty() {
            self.perform(vec![Op::Tiles { path: path.to_vec(), tiles }]);
        }
        keys
    }

    /// Откуда палочка и заливка берут цвет: сведённые слои с «Источником выбора», а если таких
    /// нет — пиксели слоя `path`.
    pub fn pick_source(&self, path: &[usize]) -> ColorMap {
        self.pick_source_view(path).into_owned()
    }

    /// Без отмеченных источников читаем текущий слой напрямую.
    pub fn pick_source_view(&self, path: &[usize]) -> std::borrow::Cow<'_, ColorMap> {
        use std::borrow::Cow;
        fn marked(layers: &[Layer]) -> bool {
            layers.iter().any(|l| l.selection_source || l.children.as_deref().is_some_and(marked))
        }
        if !marked(&self.layers) {
            return self.layer(path).map(|l| Cow::Borrowed(&l.pixels)).unwrap_or_default();
        }
        fn hide_others(layers: &mut [Layer]) {
            for layer in layers {
                if layer.selection_source {
                    continue;
                }
                if let Some(children) = &mut layer.children {
                    hide_others(children);
                } else {
                    layer.visible = false;
                }
            }
        }
        let mut layers = self.layers.clone();
        hide_others(&mut layers);
        let mut out = ColorMap::new();
        let (tw, th) = ((self.width as i32 + TILE - 1) / TILE, (self.height as i32 + TILE - 1) / TILE);
        for ty in 0..th {
            for tx in 0..tw {
                let mut buf = vec![[0f32; 4]; TILE_LEN];
                render_group(&layers, (tx, ty), &mut buf, &self.rcx());
                if buf.iter().any(|p| p[3] > 0.0) {
                    out.tiles.insert((tx, ty), Tile(buf.iter().map(|p| from_f32(*p)).collect()));
                }
            }
        }
        Cow::Owned(out)
    }

    /// Сведённое изображение всех видимых слоёв (без фона холста) — плитками.
    pub fn merged_pixels(&self) -> ColorMap {
        let mut out = ColorMap::new();
        let (tw, th) = ((self.width as i32 + TILE - 1) / TILE, (self.height as i32 + TILE - 1) / TILE);
        for ty in 0..th {
            for tx in 0..tw {
                let mut buf = vec![[0f32; 4]; TILE_LEN];
                render_group(&self.layers, (tx, ty), &mut buf, &self.rcx());
                if buf.iter().any(|p| p[3] > 0.0) {
                    out.tiles.insert((tx, ty), Tile(buf.iter().map(|p| from_f32(*p)).collect()));
                }
            }
        }
        out
    }

    /// «Яркость в прозрачность»: белое становится прозрачным, тёмное остаётся, цвет линий
    /// сохраняется (как «цвет в альфу» по белому). С выделением — только выделенное.
    pub fn luminance_to_alpha(&mut self, path: &[usize]) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        if layer.children.is_some() || !layer.paintable() {
            return Vec::new();
        }
        let mut tiles: TileBackup = Vec::new();
        for (key, t) in &layer.pixels.tiles {
            let sel = self.selection.tile(*key);
            let mut nt = t.clone();
            for (i, px) in nt.0.iter_mut().enumerate() {
                let s = sel.as_ref().map_or(ONE, |s| s.0[i] as u32);
                if s == 0 || px[3] == 0 {
                    continue;
                }
                let f = to_f32(*px);
                let a = f[3];
                let c = [f[0] / a, f[1] / a, f[2] / a];
                // новая альфа — насколько цвет темнее белого; цвет — такой, чтобы поверх белого было то же
                let na = (1.0 - c[0]).max(1.0 - c[1]).max(1.0 - c[2]);
                let out = if na <= 1e-6 {
                    [0.0; 4]
                } else {
                    let nc = c.map(|v| ((v - (1.0 - na)) / na).clamp(0.0, 1.0));
                    let aa = a * na;
                    [nc[0] * aa, nc[1] * aa, nc[2] * aa, aa]
                };
                let k = s as f32 / ONE as f32;
                let mixed = [0, 1, 2, 3].map(|c| f[c] + (out[c] - f[c]) * k);
                *px = from_f32(mixed);
            }
            tiles.push((*key, Some(nt)));
        }
        let keys = tiles.iter().map(|(k, _)| *k).collect();
        if !tiles.is_empty() {
            self.perform(vec![Op::Tiles { path: path.to_vec(), tiles }]);
        }
        keys
    }

    /// Новые кривые слоя и их пиксели — одна запись истории.
    pub fn set_vector_layer(&mut self, path: &[usize], vector: crate::layer::VectorData, mut pixels: ColorMap) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        let mut keys: Vec<Key> = layer.pixels.tiles.keys().copied().collect();
        keys.extend(pixels.tiles.keys().copied());
        keys.sort_unstable();
        keys.dedup();
        let tiles: TileBackup = keys.into_iter().map(|k| (k, pixels.tiles.remove(&k))).collect();
        self.perform(vec![Op::Vector { path: path.to_vec(), vector: Some(vector) }, Op::Tiles { path: path.to_vec(), tiles }])
    }

    /// Новая сцена слоя 3D и её пиксели — одна запись истории.
    /// Сделать слой марионеткой (исходник — его рисунок) или снять её (рисунок — снова исходник).
    pub fn set_puppet(&mut self, path: &[usize], on: bool) -> Vec<Key> {
        let Some(l) = self.layer(path) else { return Vec::new() };
        if on {
            if l.puppet.is_some() || l.children.is_some() {
                return Vec::new();
            }
            let p = crate::puppet::Puppet::new(l.pixels.clone());
            return self.perform(vec![Op::Puppet { path: path.to_vec(), puppet: Some(Box::new(p)) }]);
        }
        let Some(p) = l.puppet.as_deref() else { return Vec::new() };
        let mut keys: Vec<Key> = l.pixels.tiles.keys().chain(p.source.tiles.keys()).copied().collect();
        keys.sort_unstable();
        keys.dedup();
        let tiles: TileBackup = keys.iter().map(|k| (*k, p.source.tiles.get(k).cloned())).collect();
        self.perform(vec![Op::Puppet { path: path.to_vec(), puppet: None }, Op::Tiles { path: path.to_vec(), tiles }])
    }

    /// Записать в историю правку марионетки, сделанную напрямую (`before` — как было).
    pub fn puppet_edited(&mut self, path: &[usize], before: crate::puppet::Puppet) {
        if self.layer(path).and_then(|l| l.puppet.as_deref()) == Some(&before) {
            return;
        }
        self.push_raw(vec![Op::Puppet { path: path.to_vec(), puppet: Some(Box::new(before)) }]);
    }

    /// Пересчитать пиксели слоёв-марионеток для текущего кадра (без записи в историю).
    pub fn update_puppets(&mut self) -> Vec<Key> {
        fn walk(layers: &mut [Layer], f: u32, keys: &mut Vec<Key>) {
            for l in layers {
                if let Some(c) = l.children.as_mut() {
                    walk(c, f, keys);
                } else if let Some(p) = l.puppet.as_deref() {
                    let px = p.frame(f);
                    keys.extend(l.pixels.tiles.keys().chain(px.tiles.keys()).copied());
                    l.pixels = px;
                }
            }
        }
        let mut keys = Vec::new();
        let f = self.timeline.frame;
        walk(&mut self.layers, f, &mut keys);
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Метки папки анимации (с записью в историю); `None` — папка перестаёт быть анимацией.
    pub fn set_anim(&mut self, path: &[usize], anim: Option<crate::anim::AnimTrack>) -> Vec<Key> {
        self.perform(vec![Op::Anim { path: path.to_vec(), anim: anim.map(Box::new) }])
    }

    /// Переименовать слой; у cel папки анимации имя меняется и в метках (имя — уникальное в
    /// папке: при совпадении добавляется номер). Возвращает итоговое имя.
    pub fn rename_layer(&mut self, path: &[usize], name: &str) -> Option<String> {
        let (last, parent) = path.split_last()?;
        let old = self.layer(path)?.name.clone();
        let mut name = name.to_string();
        if let Some(p) = self.layer(parent).filter(|p| p.anim.is_some()) {
            let siblings: Vec<&str> = p.children.as_deref().unwrap_or(&[]).iter().enumerate().filter(|(i, _)| i != last).map(|(_, c)| c.name.as_str()).collect();
            let base = name.clone();
            let mut k = 2;
            while siblings.contains(&name.as_str()) {
                name = format!("{base}-{k}");
                k += 1;
            }
        }
        self.layer_mut(path)?.name = name.clone();
        if let Some(a) = self.layer_mut(parent).and_then(|p| p.anim.as_mut()) {
            a.rename(&old, &name);
        }
        Some(name)
    }

    pub fn set_scene_layer(&mut self, path: &[usize], scene: crate::layer::Scene3dData, pixels: ColorMap) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        let mut keys: Vec<Key> = layer.pixels.tiles.keys().copied().collect();
        keys.extend(pixels.tiles.keys().copied());
        keys.sort_unstable();
        keys.dedup();
        let tiles: TileBackup = keys.iter().map(|k| (*k, pixels.tiles.get(k).cloned())).collect();
        self.perform(vec![Op::Scene { path: path.to_vec(), scene: Some(Box::new(scene)) }, Op::Tiles { path: path.to_vec(), tiles }])
    }

    /// Сцена и пиксели слоя 3D без записи в историю (живая правка: камера, поза). Итог — потом
    /// `set_scene_layer` от прежнего состояния.
    pub fn set_scene_quiet(&mut self, path: &[usize], scene: Option<crate::layer::Scene3dData>, pixels: ColorMap) -> Vec<Key> {
        let Some(layer) = self.layer_mut(path) else { return Vec::new() };
        let mut keys: Vec<Key> = layer.pixels.tiles.keys().copied().collect();
        keys.extend(pixels.tiles.keys().copied());
        keys.sort_unstable();
        keys.dedup();
        layer.scene3d = scene.map(Box::new);
        layer.pixels = pixels;
        keys
    }

    /// Вставить слой без записи в историю — для живой правки (итог потом записывается обычным
    /// шагом, а этот снимается `remove_layer_quiet`).
    pub fn insert_layer_quiet(&mut self, path: &[usize], layer: Layer) -> Vec<Key> {
        self.apply_op(Op::Insert { path: path.to_vec(), layer: Box::new(layer) }).map_or(Vec::new(), |(_, k)| k)
    }

    /// Убрать слой без записи в историю.
    pub fn remove_layer_quiet(&mut self, path: &[usize]) -> (Option<Layer>, Vec<Key>) {
        match self.apply_op(Op::Remove { path: path.to_vec() }) {
            Some((Op::Insert { layer, .. }, k)) => (Some(*layer), k),
            _ => (None, Vec::new()),
        }
    }

    /// Заменить кривые и пиксели слоя без записи в историю (живая правка надписи).
    pub fn set_vector_quiet(&mut self, path: &[usize], vector: Option<crate::layer::VectorData>, pixels: ColorMap) -> Vec<Key> {
        let Some(layer) = self.layer_mut(path) else { return Vec::new() };
        let mut keys: Vec<Key> = layer.pixels.tiles.keys().copied().collect();
        keys.extend(pixels.tiles.keys().copied());
        keys.sort_unstable();
        keys.dedup();
        layer.vector = vector;
        layer.pixels = pixels;
        keys
    }

    /// Растеризовать слой контура или фигур: кривые отбрасываются, пиксели остаются; отмена —
    /// одним шагом.
    pub fn rasterize_layer(&mut self, path: &[usize]) -> Vec<Key> {
        if self.layer(path).is_none_or(|l| l.vector.is_none() && l.scene3d.is_none()) {
            return Vec::new();
        }
        let mut layers = self.layers.clone();
        fn at<'a>(ls: &'a mut [Layer], path: &[usize]) -> Option<&'a mut Layer> {
            let (first, rest) = path.split_first()?;
            let l = ls.get_mut(*first)?;
            if rest.is_empty() {
                Some(l)
            } else {
                at(l.children.as_deref_mut()?, rest)
            }
        }
        if let Some(l) = at(&mut layers, path) {
            l.vector = None;
            l.scene3d = None;
        }
        let selection = self.selection.mask.clone();
        self.perform(vec![Op::Canvas { width: self.width, height: self.height, layers, selection }])
    }

    /// «Применить стиль»: обводка, тень, свечение и наложение цвета становятся пикселями слоя
    /// (для SAI и PSD, которые стилей не знают); стиль снимается. Одна запись истории.
    pub fn bake_styles(&mut self, path: &[usize]) -> Vec<Key> {
        let Some(l) = self.layer(path) else { return Vec::new() };
        let Some(st) = l.styles.as_deref() else { return Vec::new() };
        if l.children.is_some() || l.adjust.is_some() {
            return Vec::new();
        }
        let n = (st.reach() + TILE - 1) / TILE;
        let mut keys: Vec<Key> = l.pixels.tiles.keys().flat_map(|k| (-n..=n).flat_map(move |dy| (-n..=n).map(move |dx| (k.0 + dx, k.1 + dy)))).collect();
        keys.sort_unstable();
        keys.dedup();
        let mut solo = l.clone();
        solo.opacity = 1.0;
        solo.mode = crate::blend::BlendMode::Normal;
        solo.visible = true;
        solo.clipping = false;
        solo.mask = None;
        let solo = [solo];
        let mut tiles: TileBackup = Vec::with_capacity(keys.len());
        for key in &keys {
            let mut buf = vec![[0f32; 4]; TILE_LEN];
            render_group(&solo, *key, &mut buf, &self.rcx());
            let tile: Vec<Px> = buf.iter().map(|c| from_f32(*c)).collect();
            tiles.push((*key, (!tile.iter().all(|p| p[3] == 0)).then(|| Tile(tile.into_boxed_slice().into()))));
        }
        let mut layer = self.layer(path).cloned().unwrap_or_else(|| Layer::new(""));
        layer.styles = None;
        // a caption with its style baked in is a picture: no longer text to edit
        layer.vector = None;
        for (k, t) in tiles {
            match t {
                Some(t) => {
                    layer.pixels.tiles.insert(k, t);
                }
                None => {
                    layer.pixels.tiles.remove(&k);
                }
            }
        }
        // слой целиком: стиль и пиксели возвращаются одной отменой
        let mut at = path.to_vec();
        let ops = vec![Op::Remove { path: at.clone() }, Op::Insert { path: std::mem::take(&mut at), layer: Box::new(layer) }];
        let mut k = self.perform(ops);
        k.extend(keys);
        k
    }

    /// «Свести всё»: все слои в один обычный слой (фон холста не входит).
    pub fn flatten_layers(&mut self) -> Vec<Key> {
        let mut layer = Layer::new("Layer 1");
        let (tw, th) = ((self.width as i32 + TILE - 1) / TILE, (self.height as i32 + TILE - 1) / TILE);
        for ty in 0..th {
            for tx in 0..tw {
                let mut buf = vec![[0f32; 4]; TILE_LEN];
                render_group(&self.layers, (tx, ty), &mut buf, &self.rcx());
                if buf.iter().any(|p| p[3] > 0.0) {
                    layer.pixels.tiles.insert((tx, ty), Tile(buf.iter().map(|p| from_f32(*p)).collect()));
                }
            }
        }
        let selection = self.selection.mask.clone();
        self.perform(vec![Op::Canvas { width: self.width, height: self.height, layers: vec![layer], selection }])
    }

    /// Сдвинуть только рамку выделения (Nudge в SAI при выделении) — одна запись истории.
    pub fn nudge_selection(&mut self, dx: i32, dy: i32) {
        if self.selection.is_empty() || (dx, dy) == (0, 0) {
            return;
        }
        let mask = crate::selection::shift_mask(&self.selection.mask, dx, dy);
        self.perform(vec![Op::Selection { mask }]);
    }

    /// Есть ли на слое `path` непрозрачные точки внутри выделения (без выделения — на всём слое).
    pub fn has_pixels_in_selection(&self, path: &[usize]) -> bool {
        let Some(layer) = self.layer(path) else { return false };
        let all = self.selection.mask.tiles.is_empty();
        layer.pixels.tiles.iter().any(|(key, t)| {
            if all {
                return t.0.iter().any(|p| p[3] > 0);
            }
            let Some(s) = self.selection.mask.tiles.get(key) else { return false };
            t.0.iter().zip(s.0.iter()).any(|(p, &m)| p[3] > 0 && m > 0)
        })
    }

    /// Расширить или сузить выделение на 1 px.
    pub fn grow_selection(&mut self, grow: bool) {
        let mut next = self.selection.clone();
        next.grow(grow);
        if next != self.selection {
            self.perform(vec![Op::Selection { mask: next.mask }]);
        }
    }

    /// Расширить или сузить выделение на `n` px (как в SAI: углы срезаются под 45°).
    pub fn grow_selection_by(&mut self, n: u32, grow: bool) {
        let mut next = self.selection.clone();
        next.grow_by(n, grow);
        if next != self.selection {
            self.perform(vec![Op::Selection { mask: next.mask }]);
        }
    }

    pub fn invert_selection(&mut self) {
        let mut next = self.selection.clone();
        next.invert(self.width, self.height);
        self.perform(vec![Op::Selection { mask: next.mask }]);
    }

    /// Переставляет слой на `delta` мест в той же стопке (+1 — выше). Возвращает новый путь.
    pub fn move_layer(&mut self, path: &[usize], delta: isize) -> Option<(Vec<usize>, Vec<Key>)> {
        let (last, parent) = path.split_last()?;
        let len = if parent.is_empty() { self.layers.len() } else { self.layer(parent)?.children.as_ref()?.len() };
        let to = *last as isize + delta;
        if to < 0 || to >= len as isize || delta == 0 {
            return None;
        }
        let layer = self.layer(path)?.clone();
        let mut dst = parent.to_vec();
        dst.push(to as usize);
        let keys = self.perform(vec![Op::Remove { path: path.to_vec() }, Op::Insert { path: dst.clone(), layer: Box::new(layer) }]);
        Some((dst, keys))
    }

    /// Переносит слой в стопку `parent` на место `index` (номер считается до переноса, как
    /// видно в списке; +1 — выше), в том числе в другую папку (с отменой). Возвращает новый путь.
    pub fn move_layer_to(&mut self, from: &[usize], parent: &[usize], index: usize) -> Option<(Vec<usize>, Vec<Key>)> {
        let (last, from_parent) = from.split_last()?;
        if parent.starts_with(from) {
            return None; // папку в саму себя
        }
        let len = if parent.is_empty() { self.layers.len() } else { self.layer(parent)?.children.as_ref()?.len() };
        if index > len {
            return None;
        }
        // после изъятия слоя номера за ним в той же стопке сдвигаются на один
        let mut dst = parent.to_vec();
        let n = from_parent.len();
        if dst.len() > n && dst.starts_with(from_parent) && dst[n] > *last {
            dst[n] -= 1;
        }
        let at = if parent == from_parent && index > *last { index - 1 } else { index };
        dst.push(at);
        if dst == from {
            return None;
        }
        let mut layer = self.layer(from)?.clone();
        // в папке анимации имена cel уникальны: метки ссылаются на cel по имени
        if parent != from_parent {
            if let Some(p) = self.layer(parent).filter(|p| p.anim.is_some()) {
                let names: Vec<&str> = p.children.as_deref().unwrap_or(&[]).iter().map(|c| c.name.as_str()).collect();
                let base = layer.name.clone();
                let mut k = 2;
                while names.contains(&layer.name.as_str()) {
                    layer.name = format!("{base}-{k}");
                    k += 1;
                }
            }
        }
        let mut ops = if parent == from_parent { Vec::new() } else { self.cel_leaves(from) };
        ops.extend([Op::Remove { path: from.to_vec() }, Op::Insert { path: dst.clone(), layer: Box::new(layer) }]);
        let keys = self.perform(ops);
        Some((dst, keys))
    }

    /// Задать или убрать маску слоя (с отменой).
    pub fn set_mask(&mut self, path: &[usize], mask: Option<crate::layer::LayerMask>) -> Vec<Key> {
        if self.layer(path).is_none() {
            return Vec::new();
        }
        self.perform(vec![Op::Mask { path: path.to_vec(), mask }])
    }

    /// Новая маска слоя: пустая, слой виден целиком (как в SAI).
    pub fn new_mask(&mut self, path: &[usize]) -> Vec<Key> {
        if self.layer(path).is_none_or(|l| l.mask.is_some()) {
            return Vec::new();
        }
        self.set_mask(path, Some(crate::layer::LayerMask { hide: MaskMap::new(), flags: [1, 1, 1, 0] }))
    }

    /// Применить маску: скрытое по маске стирается из пикселей слоя, маска убирается (с отменой).
    /// Только у обычных слоёв.
    pub fn apply_mask(&mut self, path: &[usize]) -> Vec<Key> {
        let Some(layer) = self.layer(path) else { return Vec::new() };
        let Some(mask) = &layer.mask else { return Vec::new() };
        if layer.children.is_some() {
            return Vec::new();
        }
        let mut pixels = layer.pixels.clone();
        for (key, tile) in pixels.tiles.iter_mut() {
            if let Some(m) = mask.hide.tiles.get(key) {
                for (px, &h) in tile.0.iter_mut().zip(m.0.iter()) {
                    let k = 0x4000 - h.min(0x4000) as u32;
                    *px = px.map(|c| ((c as u32 * k + 0x2000) >> 14) as u16);
                }
            }
        }
        let tiles: TileBackup = pixels.tiles.into_iter().map(|(k, t)| (k, Some(t))).collect();
        self.perform(vec![Op::Tiles { path: path.to_vec(), tiles }, Op::Mask { path: path.to_vec(), mask: None }])
    }

    /// Мазок в маске без записи в историю (показ, пока перо не поднято): `orig` — маска до мазка,
    /// `cover` — покрытие мазка (0..=ONE), `target` — значение маски, к которому ведёт мазок
    /// (0 — показать, 16384 — скрыть). Возвращает изменившиеся плитки.
    pub fn mask_stroke_preview(&mut self, path: &[usize], orig: &MaskMap, cover: &MaskMap, target: u16) -> Vec<Key> {
        self.mask_stroke_tiles(path, orig, cover, target, cover.tiles.keys().copied())
    }

    /// При продолжении штриха меняются только плитки новых отпечатков.
    pub fn mask_stroke_delta(&mut self, path: &[usize], orig: &MaskMap, stroke: &mut Stroke, target: u16) -> Vec<Key> {
        let touched = stroke.take_touched();
        self.mask_stroke_tiles(path, orig, &stroke.mask, target, touched)
    }

    fn mask_stroke_tiles(&mut self, path: &[usize], orig: &MaskMap, cover: &MaskMap, target: u16, changed: impl IntoIterator<Item = Key>) -> Vec<Key> {
        let Some(mask) = self.layer_mut(path).and_then(|l| l.mask.as_mut()) else { return Vec::new() };
        let target = target.min(0x4000) as i32;
        let mut keys = Vec::new();
        for key in changed {
            let Some(c) = cover.tiles.get(&key) else { continue };
            let base = orig.tiles.get(&key);
            let tile = mask.hide.tile_mut(key);
            for (i, &cv) in c.0.iter().enumerate() {
                let o = base.map_or(0, |t| t.0[i]) as i32;
                tile.0[i] = (o + ((target - o) * cv as i32 + (ONE as i32) / 2) / ONE as i32).clamp(0, 0x4000) as u16;
            }
            keys.push(key);
        }
        keys
    }

    /// Записать мазок в маске в историю: `orig` — маска до мазка.
    pub fn mask_stroke_commit(&mut self, path: &[usize], orig: crate::layer::LayerMask) {
        if self.layer(path).is_some() {
            self.push(vec![Op::Mask { path: path.to_vec(), mask: Some(orig) }]);
        }
    }

    /// Сливает обычный слой с нижним обычным слоем той же стопки (с отменой): нижний получает
    /// результат наложения верхнего с его режимом и непрозрачностью, верхний убирается.
    /// Возвращает путь нижнего слоя.
    pub fn merge_down(&mut self, path: &[usize]) -> Option<(Vec<usize>, Vec<Key>)> {
        self.combine_down(path, false)
    }

    /// «Перенести на нижний», как в образце: рисунок слоя накладывается на нижний слой, а сам
    /// слой остаётся пустым (с отменой). Возвращает путь нижнего слоя.
    pub fn transfer_down(&mut self, path: &[usize]) -> Option<(Vec<usize>, Vec<Key>)> {
        self.combine_down(path, true)
    }

    fn combine_down(&mut self, path: &[usize], keep_upper: bool) -> Option<(Vec<usize>, Vec<Key>)> {
        let (last, parent) = path.split_last()?;
        if *last == 0 {
            return None;
        }
        let mut below = parent.to_vec();
        below.push(last - 1);
        let upper = self.layer(path)?;
        let lower = self.layer(&below)?;
        // слой 3D рисует сам себя: в него не сливают, и «перенести» его нельзя (сцена осталась бы)
        if upper.children.is_some() || lower.children.is_some() || lower.scene3d.is_some() || lower.adjust.is_some() || (keep_upper && (upper.scene3d.is_some() || upper.adjust.is_some())) {
            return None;
        }
        // У нижнего слоя с маской маска сначала применяется (как «Применить маску»), иначе она
        // легла бы и на рисунок верхнего; у верхнего маска учитывается при наложении. Итоговый
        // нижний слой — без маски.
        let lower_masked = lower.mask.is_some();
        // Нижний слой — как обычный непрозрачный «фон» пары; верхний — со своими свойствами.
        let mut base = lower.clone();
        base.mode = crate::blend::BlendMode::Normal;
        base.opacity = 1.0;
        base.visible = true;
        base.clipping = false;
        // стиль нижнего остаётся на слое (теперь и на рисунке верхнего), в пиксели не входит
        base.styles = None;
        let mut top = upper.clone();
        top.visible = true;
        let pair = [base, top];
        let mut keys: Vec<Key> = lower.pixels.tiles.keys().chain(upper.pixels.tiles.keys()).copied().collect();
        if let Some(m) = &lower.mask {
            keys.extend(m.hide.tiles.keys().copied());
        }
        // стиль верхнего выходит за его рисунок
        let n = upper.styles.as_deref().map_or(0, |s| (s.reach() + TILE - 1) / TILE);
        if n > 0 {
            let near: Vec<Key> = upper.pixels.tiles.keys().flat_map(|k| (-n..=n).flat_map(move |dy| (-n..=n).map(move |dx| (k.0 + dx, k.1 + dy)))).collect();
            keys.extend(near);
        }
        keys.sort_unstable();
        keys.dedup();
        let mut tiles: TileBackup = Vec::with_capacity(keys.len());
        for key in &keys {
            let mut buf = vec![[0f32; 4]; TILE_LEN];
            render_group(&pair, *key, &mut buf, &self.rcx());
            let tile: Vec<Px> = buf.iter().map(|c| from_f32(*c)).collect();
            if tile.iter().all(|p| p[3] == 0) {
                tiles.push((*key, None));
            } else {
                tiles.push((*key, Some(Tile(tile.into_boxed_slice().into()))));
            }
        }
        let second = if keep_upper {
            let upper_tiles: TileBackup = self.layer(path)?.pixels.tiles.keys().map(|k| (*k, None)).collect();
            Op::Tiles { path: path.to_vec(), tiles: upper_tiles }
        } else {
            Op::Remove { path: path.to_vec() }
        };
        // слитый в нижний слой уходит, и в папке анимации его кадры — пустые, как при удалении
        let mut ops = if keep_upper { Vec::new() } else { self.cel_leaves(path) };
        ops.push(Op::Tiles { path: below.clone(), tiles });
        if lower_masked {
            ops.push(Op::Mask { path: below.clone(), mask: None });
        }
        ops.push(second);
        let k = self.perform(ops);
        Some((below, k))
    }

    /// Что делал шаг истории — для окна истории. В шаге отмены лежит обратная операция (возврат
    /// слоя — значит, его удалили), в шаге повтора — прямая (`forward`).
    fn step_info(&self, e: &HistoryEntry, forward: bool) -> StepInfo {
        let name = |path: &[usize]| self.layer(path).map(|l| l.name.clone());
        let mut kind = StepKind::Other;
        let mut layer = None;
        for op in &e.0 {
            let (k, path): (StepKind, Option<&[usize]>) = match op {
                Op::Tiles { path, .. } | Op::TilesOnDisk { path, .. } | Op::TilesPacked { path, .. } | Op::Height { path, .. } | Op::Wet { path, .. } => (StepKind::Paint, Some(path)),
                Op::Insert { layer: l, .. } => {
                    layer = layer.or(Some(l.name.clone()));
                    (if forward { StepKind::NewLayer } else { StepKind::DeleteLayer }, None)
                }
                Op::Remove { path } => (if forward { StepKind::DeleteLayer } else { StepKind::NewLayer }, Some(path)),
                Op::Selection { .. } => (StepKind::Selection, None),
                Op::Vector { path, .. } => (StepKind::Vector, Some(path)),
                Op::Puppet { path, .. } => (StepKind::Other, Some(path)),
                Op::Anim { path, .. } => (StepKind::Other, Some(path)),
                Op::Scene { path, .. } => (StepKind::Scene3d, Some(path)),
                Op::Mask { path, .. } => (StepKind::Mask, Some(path)),
                Op::Canvas { .. } => (StepKind::Canvas, None),
            };
            // главное действие шага: холст и слои важнее рисования и выделения
            if kind == StepKind::Other || (k as u8) < (kind as u8) {
                kind = k;
            }
            if layer.is_none() {
                layer = path.and_then(name);
            }
        }
        StepInfo { kind, layer }
    }

    /// Шаги отмены (самый старый первым) и повтора (ближайший первым).
    pub fn history_steps(&self) -> (Vec<StepInfo>, Vec<StepInfo>) {
        (self.undo.iter().map(|e| self.step_info(e, false)).collect(), self.redo.iter().rev().map(|e| self.step_info(e, true)).collect())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    fn size(&self) -> (i32, i32) {
        (self.width as i32, self.height as i32)
    }

    /// Задать фон холста кодом SAI (`bg_code`) и цветом; неизвестный код — белый непрозрачный.
    pub fn set_background(&mut self, code: u8, color: [u8; 3]) {
        let (opaque, kind) = (code & 0xf != 0, code >> 4);
        let ok = if opaque { kind <= 2 } else { kind <= 4 };
        self.bg_code = if ok { code } else { 0x01 };
        self.bg_color = color;
        self.background = match (self.bg_code & 0xf != 0, self.bg_code >> 4) {
            (false, _) => None,
            (true, 1) => Some([0, 0, 0]),
            (true, 2) => Some(color),
            _ => Some([255, 255, 255]),
        };
    }

    /// Чем показывается прозрачный холст в точке (x, y), как в SAI: шашка клетками 16 px или цвет.
    fn display_bg(&self, x: i32, y: i32) -> [f32; 4] {
        let g = |v: f32| [v, v, v, 1.0];
        match self.bg_code >> 4 {
            k @ (0 | 1) => {
                let odd = ((x >> 4) + (y >> 4)) & 1 == 1;
                // светлая: 0x4000 и 0x3800 из 0x4000; тёмная: 0x2000 и 0x1800
                let (a, b) = if k == 0 { (1.0, 0.875) } else { (0.5, 0.375) };
                g(if odd { b } else { a })
            }
            2 => g(1.0),
            3 => g(0.0),
            _ => [self.bg_color[0] as f32 / 255.0, self.bg_color[1] as f32 / 255.0, self.bg_color[2] as f32 / 255.0, 1.0],
        }
    }

    /// Цвет эффектов слоя (номер для `effects`/`paper`).
    /// Сведение для файла и команд: кадр таймлайна, без Onion skin.
    pub fn rcx(&self) -> Rcx {
        Rcx { size: self.size(), fx: self.fx(), frame: self.timeline.enabled.then_some(self.timeline.frame), onion: None }
    }

    /// Сведение для экрана: ещё и Onion skin.
    pub fn rcx_display(&self) -> Rcx {
        let t = &self.timeline;
        Rcx { onion: (t.enabled && t.onion_on).then_some(t.onion), ..self.rcx() }
    }

    /// Сведённая картинка кадра `frame` (для вывода анимации): RGBA по 8 бит, с фоном холста.
    pub fn flatten_frame(&self, frame: u32) -> Vec<u8> {
        let cx = Rcx { frame: Some(frame), ..self.rcx() };
        let (w, h) = (self.width as i32, self.height as i32);
        let bg = self.background_f32();
        // размер — в usize: w·h·4 в i32 переполнялся уже на холсте 23170×23170
        let mut out = vec![0u8; w as usize * h as usize * 4];
        for ty in 0..(h + TILE - 1) / TILE {
            for tx in 0..(w + TILE - 1) / TILE {
                let mut buf = vec![bg; TILE_LEN];
                render_group(&self.layers, (tx, ty), &mut buf, &cx);
                for y in 0..TILE {
                    let py = ty * TILE + y;
                    if py >= h {
                        break;
                    }
                    for x in 0..TILE {
                        let px = tx * TILE + x;
                        if px >= w {
                            break;
                        }
                        let o = (py as usize * w as usize + px as usize) * 4;
                        out[o..o + 4].copy_from_slice(&to_rgba8(from_f32(buf[(y * TILE + x) as usize])));
                    }
                }
            }
        }
        out
    }

    pub fn fx(&self) -> u8 {
        crate::paper::fx_of(&self.effect_color)
    }

    fn background_f32(&self) -> [f32; 4] {
        match self.background {
            Some(c) => [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0, 1.0],
            None => [0.0; 4],
        }
    }

    /// Для сведения на видеокарте: фон и слои снизу вверх со своими номером режима
    /// (`BlendMode::ALL`) и непрозрачностью. `None` — есть то, что умеет только процессор: годятся
    /// лишь обычные слои, как в быстрой ветке `render_group`, и сквозные папки без ослабления.
    pub fn gpu_stack(&self) -> Option<([f32; 4], GpuStack<'_>)> {
        fn add<'a>(layers: &'a [Layer], out: &mut Vec<(&'a Layer, u32, f32)>) -> Option<()> {
            for l in layers {
                if l.clipping {
                    return None;
                }
                if !l.visible || l.opacity <= 0.0 {
                    continue;
                }
                if l.mask.is_some() || l.effect.as_ref().is_some_and(|e| e.active()) || l.paper.is_some() || l.styles.is_some() || l.adjust.is_some() || l.anim.is_some() {
                    return None;
                }
                if let Some(ch) = &l.children {
                    if !l.pass_through || l.opacity < 1.0 {
                        return None;
                    }
                    add(ch, out)?;
                    continue;
                }
                let mode = crate::blend::BlendMode::ALL.iter().position(|m| *m == l.mode)? as u32;
                out.push((l, mode, l.opacity));
            }
            Some(())
        }
        if self.background.is_none() || self.rcx_display().onion.is_some() {
            return None;
        }
        let mut out = Vec::new();
        add(&self.layers, &mut out)?;
        Some((self.background_f32(), out))
    }

    /// Сведённая плитка для показа: RGBA по 8 бит, 64×64.
    /// Where the layer's paint is still wet, one value per block of `WET_BLOCK` pixels
    /// (0 dry … 255 just laid; the paint stays wet `open` seconds): width, height and the values.
    /// `seconds`: the time now, as given to the strokes.
    pub fn wet_map(&self, path: &[usize], seconds: f64, open: f32) -> Option<(usize, usize, Vec<u8>)> {
        let layer = self.layer(path)?;
        if layer.wet.tiles.is_empty() {
            return None;
        }
        let b = crate::stroke::WET_BLOCK;
        let (w, h) = (((self.width as i32 + b - 1) / b) as usize, ((self.height as i32 + b - 1) / b) as usize);
        let clock = wet_now(layer, seconds);
        let mut out = vec![0u8; w * h];
        for (key, tile) in &layer.wet.tiles {
            for (i, &stamp) in tile.0.iter().enumerate() {
                if stamp == 0 {
                    continue;
                }
                let (bx, by) = (key.0 * TILE + i as i32 % TILE, key.1 * TILE + i as i32 / TILE);
                if bx < 0 || by < 0 || bx as usize >= w || by as usize >= h {
                    continue;
                }
                let wet = (1.0 - clock.wrapping_sub(stamp) as f32 / open.max(1.0)).clamp(0.0, 1.0);
                out[by as usize * w + bx as usize] = (wet * 255.0) as u8;
            }
        }
        Some((w, h, out))
    }

    /// The tile as the paint is, without the relief's light and shade (the Impasto effect):
    /// the colour an eyedropper should take from thick paint, not its highlight or shadow.
    pub fn render_paint_tile(&mut self, key: Key) -> Vec<u8> {
        fn take(layers: &mut [Layer], out: &mut Vec<Option<crate::effects::Effect>>) {
            for l in layers {
                let relief = matches!(l.effect, Some(crate::effects::Effect::Impasto { .. }));
                out.push(if relief { l.effect.take() } else { None });
                if let Some(c) = l.children.as_mut() {
                    take(c, out);
                }
            }
        }
        fn give(layers: &mut [Layer], back: &mut std::vec::IntoIter<Option<crate::effects::Effect>>) {
            for l in layers {
                if let Some(Some(e)) = back.next() {
                    l.effect = Some(e);
                }
                if let Some(c) = l.children.as_mut() {
                    give(c, back);
                }
            }
        }
        let mut kept = Vec::new();
        take(&mut self.layers, &mut kept);
        let out = self.render_tile(key);
        give(&mut self.layers, &mut kept.into_iter());
        out
    }

    pub fn render_tile(&self, key: Key) -> Vec<u8> {
        let mut out = vec![0u8; TILE_LEN * 4];
        self.render_tile_into(key, &mut out);
        out
    }

    /// То же сведение в готовый буфер `out` (TILE_LEN·4 байта, RGBA8) — без выделения
    /// памяти на вызов. Промежуточный f32-буфер берётся из `TILE_F32` (переиспользуется
    /// по потоку): при непрерывном мазке показ выделял по 16 КБ + 64 КБ на каждую плитку
    /// (аудит 11.12.2026, OPT-03). Результат побитово тот же, что у прежнего `render_tile`.
    pub fn render_tile_into(&self, key: Key, out: &mut [u8]) {
        assert_eq!(out.len(), TILE_LEN * 4);
        // Частый случай большого мазка: один обычный слой на белом холсте. Предумноженный
        // цвет слоя + (1 - alpha) белого фона точно даёт тот же результат, что и float-сведение,
        // но не требует буфера f32 и прохода через дерево слоёв на каждую плитку.
        if self.background == Some([255, 255, 255]) && self.layers.len() == 1 {
            let layer = &self.layers[0];
            if layer.visible && layer.opacity == 1.0 && layer.mode == crate::blend::BlendMode::Normal
                && !layer.clipping && layer.children.is_none() && layer.mask.is_none()
                && layer.paper.is_none() && !layer.effect.as_ref().is_some_and(|e| e.active()) && layer.styles.is_none()
                && layer.adjust.is_none() && layer.anim.is_none() && layer.puppet.is_none()
                && layer.vector.is_none() && layer.scene3d.is_none()
            {
                out.fill(255);
                if let Some(tile) = layer.pixels.tiles.get(&key) {
                    for (src, dst) in tile.0.iter().zip(out.as_chunks_mut::<4>().0) {
                        let white = ONE.saturating_sub(u32::from(src[3]));
                        for c in 0..3 {
                            let v = (u32::from(src[c]) + white).min(ONE);
                            dst[c] = ((v * 255 + ONE / 2) / ONE) as u8;
                        }
                    }
                }
                return;
            }
        }
        TILE_F32.with(|cell| {
            let mut buf = cell.borrow_mut();
            if buf.len() < TILE_LEN {
                buf.resize(TILE_LEN, [0.0; 4]);
            }
            buf.fill(self.background_f32());
            if self.background.is_none() {
                // прозрачный холст на экране — шашкой или цветом, как выбрано в «Фоне холста»
                for (i, b) in buf.iter_mut().enumerate() {
                    *b = self.display_bg(key.0 * TILE + i as i32 % TILE, key.1 * TILE + i as i32 / TILE);
                }
            }
            let cx = self.rcx_display();
            render_group(&self.layers, key, buf.as_mut_slice(), &cx);
            for (px, o) in buf.iter().zip(out.as_chunks_mut::<4>().0) {
                *o = to_rgba8(from_f32(*px));
            }
        });
    }

    /// Помещается ли сведение всего холста в память одним буфером (до 30000×30000, 3,6 ГБ RGBA).
    /// Больше — у холстов до 100000×100000: такие пишутся в `.sai2` полосами, а действия, которым
    /// нужна вся картинка сразу (PSD, PNG, раскраска по контуру…), отказываются с сообщением.
    pub fn fits_flat(&self) -> bool {
        u64::from(self.width) * u64::from(self.height) <= MAX_FLAT
    }

    /// Сводит все видимые слои в RGBA по 8 бит на канал (без предумножения).
    pub fn flatten(&self) -> Vec<u8> {
        self.flatten_on(self.background_f32())
    }

    /// Сведение без подложки фона (прозрачное остаётся прозрачным).
    pub fn flatten_clear(&self) -> Vec<u8> {
        self.flatten_on([0.0; 4])
    }

    /// Сводит все видимые слои в RGBA по 16 бит на канал (без предумножения), с подложкой фона.
    pub fn flatten16(&self) -> Vec<u16> {
        self.flatten_into(self.background_f32(), crate::pixel::f32_to_rgba16)
    }

    /// Сведение без подложки фона по 16 бит на канал (без предумножения).
    pub fn flatten_clear16(&self) -> Vec<u16> {
        self.flatten_into([0.0; 4], crate::pixel::f32_to_rgba16)
    }

    fn flatten_on(&self, bg: [f32; 4]) -> Vec<u8> {
        self.flatten_into(bg, |c| to_rgba8(from_f32(c)))
    }

    /// Полоса строк `y0..y1` сведения (RGBA по 8 бит без предумножения): с фоном холста или без.
    /// `y0` — кратно 64. Для больших холстов: сохранение пишет сведённую картинку полосами, а не
    /// одним буфером (у 100000×100000 он был бы 40 ГБ).
    pub fn flatten_rows(&self, y0: u32, y1: u32, with_background: bool) -> Vec<u8> {
        let bg = if with_background { self.background_f32() } else { [0.0; 4] };
        self.flatten_rows_into(bg, |c| to_rgba8(from_f32(c)), y0 as i32, y1.min(self.height) as i32)
    }

    fn flatten_into<T: Copy + Default + Send>(&self, bg: [f32; 4], conv: impl Fn([f32; 4]) -> [T; 4] + Sync) -> Vec<T> {
        self.flatten_rows_into(bg, conv, 0, self.height as i32)
    }

    fn flatten_rows_into<T: Copy + Default + Send>(&self, bg: [f32; 4], conv: impl Fn([f32; 4]) -> [T; 4] + Sync, y0: i32, y1: i32) -> Vec<T> {
        debug_assert!(y0 % TILE == 0);
        let w = self.width as i32;
        let h = (y1 - y0).max(0);
        // размеры — в usize: w·h·4 в i32 переполнялся уже на холсте 23170×23170
        let mut out = vec![T::default(); w as usize * h as usize * 4];
        let rows = (h + TILE - 1) / TILE;
        let cols = (w + TILE - 1) / TILE;
        let row_bytes = w as usize * 4 * TILE as usize;
        // полосы по высоте плитки — каждая в своём потоке
        let threads = crate::threads();
        let next = std::sync::atomic::AtomicI32::new(0);
        let strips: Vec<std::sync::Mutex<&mut [T]>> = out.chunks_mut(row_bytes).map(std::sync::Mutex::new).collect();
        crate::par::scope(|scope| {
            for _ in 0..threads.min(rows.max(1) as usize) {
                scope.spawn(|| {
                    let mut buf = vec![bg; TILE_LEN];
                    loop {
                        let ty = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if ty >= rows {
                            break;
                        }
                        let mut strip = strips[ty as usize].lock().unwrap();
                        // Буфер строки: сворачиваем всю строку сразу и копируем её в полосу
                        // одним вызовом — проверки границ на каждый пиксель и copy_from_slice
                        // по 4 байта были горячим местом на больших холстах (OPT-05, аудит
                        // 11.12.2026). Результат свёртки побитово тот же, что у цикла попиксельно.
                        let mut row = [T::default(); (TILE * 4) as usize];
                        for tx in 0..cols {
                            buf.fill(bg);
                            render_group(&self.layers, (tx, y0 / TILE + ty), &mut buf, &self.rcx());
                            for y in 0..TILE {
                                let gy = ty * TILE + y;
                                if gy >= h {
                                    break;
                                }
                                // Пикселей в этой строке: полная плитка, кроме последней колонки
                                let n = (w - tx * TILE).min(TILE) as usize;
                                let src = &buf[(y * TILE) as usize..][..n];
                                for (px, o) in src.iter().zip(row.as_chunks_mut::<4>().0.iter_mut()) {
                                    let c = conv(*px);
                                    o.copy_from_slice(&c);
                                }
                                let o = (y as usize * w as usize + tx as usize * TILE as usize) * 4;
                                strip[o..o + n * 4].copy_from_slice(&row[..n * 4]);
                            }
                        }
                    }
                });
            }
        });
        drop(strips);
        out
    }
}

type Buf = Vec<[f32; 4]>;

/// Наибольшая площадь холста, которую сводят одним буфером (см. `fits_flat`): 30000×30000 —
/// наибольший холст в окне программы (3,6 ГБ RGBA).
pub const MAX_FLAT: u64 = 30_000 * 30_000;

/// Выше этой площади заливки с закрытием щелей считаются в рамке рисунка, а не по всему холсту.
pub const DENSE_LIMIT: u64 = 1 << 29;

/// Как сводить: размер холста и цвет эффектов (для каймы и бумаги), кадр таймлайна (у папок
/// анимации — только его cel) и Onion skin (только на экране).
pub struct Rcx {
    pub size: (i32, i32),
    pub fx: u8,
    pub frame: Option<u32>,
    pub onion: Option<crate::anim::Onion>,
}

/// Есть ли в этом месте холста хоть что-то от слоя (для папки — от любого вложенного).
/// Плитки слоя (у папки — всех вложенных).
fn layer_keys(layer: &Layer) -> Vec<Key> {
    match &layer.children {
        Some(children) => children.iter().flat_map(layer_keys).collect(),
        None => layer.pixels.tiles.keys().copied().collect(),
    }
}

/// Плитки, которые меняются при смене кадра таймлайна: рисунок всех папок анимации (cel
/// и Onion skin). `None` — где-то есть то, что действует на весь холст (слой коррекции в папке
/// анимации), тогда пересчитывать всё.
pub fn anim_tiles(layers: &[Layer]) -> Option<Vec<Key>> {
    fn walk(ls: &[Layer], out: &mut std::collections::HashSet<Key>) -> bool {
        ls.iter().all(|l| match &l.children {
            Some(_) if l.anim.is_some() => all(l, out),
            Some(ch) => walk(ch, out),
            None => true,
        })
    }
    let mut out = std::collections::HashSet::new();
    walk(layers, &mut out).then(|| out.into_iter().collect())
}

/// Плитки рисунка слоя (с папкой — всего, что в ней): что меняется на экране, если слой
/// скрыть или показать. `None` — слой действует на весь холст (слой коррекции).
pub fn layer_tiles(layer: &Layer) -> Option<Vec<Key>> {
    let mut out = std::collections::HashSet::new();
    all(layer, &mut out).then(|| out.into_iter().collect())
}

fn all(l: &Layer, out: &mut std::collections::HashSet<Key>) -> bool {
    if l.adjust.is_some() {
        return false;
    }
    out.extend(l.pixels.tiles.keys().copied());
    if let Some(m) = &l.mask {
        out.extend(m.hide.tiles.keys().copied());
    }
    l.children.iter().flatten().all(|c| all(c, out))
}

fn touches(layer: &Layer, key: Key) -> bool {
    match &layer.children {
        Some(children) => children.iter().any(|c| c.visible && touches(c, key)),
        // слой коррекции действует везде
        None if layer.adjust.is_some() => true,
        None => layer.pixels.tiles.contains_key(&key) || styled_near(layer, key),
    }
}

/// У слоя со стилем рядом с плиткой `key` (в пределах выхода стиля) есть рисунок.
fn styled_near(layer: &Layer, key: Key) -> bool {
    let Some(st) = layer.styles.as_deref() else { return false };
    let n = (st.reach() + TILE - 1) / TILE;
    n > 0 && (-n..=n).any(|dy| (-n..=n).any(|dx| layer.pixels.tiles.contains_key(&(key.0 + dx, key.1 + dy))))
}

/// Насколько плиток вокруг выходят стили слоёв документа (0 — стилей нет).
pub fn style_ring(layers: &[Layer]) -> i32 {
    layers
        .iter()
        .map(|l| match &l.children {
            Some(c) => style_ring(c),
            None => l.styles.as_deref().map_or(0, |s| (s.reach() + TILE - 1) / TILE),
        })
        .max()
        .unwrap_or(0)
}

/// Слой коррекции на точки `buf` (`key` — для маски): цвет — по коррекции, режимом и
/// непрозрачностью слоя, альфа прежняя.
fn adjust_into(layer: &Layer, a: &crate::adjust::Adjust, key: Key, buf: &mut [[f32; 4]]) {
    let mask = layer.mask.as_ref().and_then(|m| m.hide.tiles.get(&key));
    for (i, b) in buf.iter_mut().enumerate() {
        if b[3] <= 0.0 {
            continue;
        }
        let k = mask.map_or(1.0, |t| 1.0 - t.0[i].min(0x4000) as f32 / 16384.0) * layer.opacity;
        if k <= 0.0 {
            continue;
        }
        let al = b[3];
        let adj = crate::pixel::to_f32(a.apply(crate::pixel::from_f32(*b)));
        let opaque = [b[0] / al, b[1] / al, b[2] / al, 1.0];
        let top = [adj[0] / al, adj[1] / al, adj[2] / al, 1.0];
        let mixed = composite(layer.mode, opaque, top, k);
        *b = [mixed[0] * al, mixed[1] * al, mixed[2] * al, al];
    }
}

/// Содержимое слоя или папки в одной плитке, без учёта его режима и непрозрачности.
fn layer_source(layer: &Layer, key: Key, cx: &Rcx) -> Option<Buf> {
    let mut buf = layer_content(layer, key, cx)?;
    if let Some(tile) = layer.mask.as_ref().and_then(|m| m.hide.tiles.get(&key)) {
        for (px, &m) in buf.iter_mut().zip(tile.0.iter()) {
            let k = 1.0 - m.min(0x4000) as f32 / 16384.0;
            *px = px.map(|v| v * k);
        }
    }
    Some(buf)
}

/// Содержимое слоя или папки без маски.
fn layer_content(layer: &Layer, key: Key, cx: &Rcx) -> Option<Buf> {
    match &layer.children {
        Some(children) if layer.anim.is_some() && cx.frame.is_some() => anim_content(layer, children, key, cx),
        Some(children) => {
            if !children.iter().any(|c| c.visible && touches(c, key)) {
                return None;
            }
            let mut buf = vec![[0.0f32; 4]; TILE_LEN];
            render_group(children, key, &mut buf, cx);
            Some(buf)
        }
        None => layer.pixels.tiles.get(&key).map(|t| t.0.iter().map(|p| to_f32(*p)).collect()),
    }
}

/// Папка анимации при включённом таймлайне: cel текущего кадра, на экране — с Onion skin
/// (соседние cel окрашены и полупрозрачны, под текущим).
fn anim_content(layer: &Layer, children: &[Layer], key: Key, cx: &Rcx) -> Option<Buf> {
    let track = layer.anim.as_deref()?;
    let f = cx.frame?;
    let one = |name: &str| -> Option<Buf> {
        let i = children.iter().position(|c| c.name == name)?;
        let c = &children[i];
        if !c.visible || !touches(c, key) {
            return None;
        }
        let mut buf = vec![[0.0f32; 4]; TILE_LEN];
        render_group(&children[i..=i], key, &mut buf, cx);
        Some(buf)
    };
    let mut out: Option<Buf> = None;
    // over `out`, premultiplied
    let over = |out: &mut Option<Buf>, src: Buf| match out.as_mut() {
        Some(dst) => {
            for (d, s) in dst.iter_mut().zip(&src) {
                for ch in 0..4 {
                    d[ch] = s[ch] + d[ch] * (1.0 - s[3]);
                }
            }
        }
        None => *out = Some(src),
    };
    // the background in every frame, under all (also under the onion skin)
    let cur_name = track.cel_at(f);
    if let Some(b) = track.background.as_deref().filter(|b| Some(*b) != cur_name).and_then(one) {
        over(&mut out, b);
    }
    if let Some(o) = cx.onion {
        let (before, after) = track.neighbours(f, o.before as usize, o.after as usize);
        let fixed = |n: &str| Some(n) == track.background.as_deref() || Some(n) == track.foreground.as_deref();
        let (before, after): (Vec<&str>, Vec<&str>) = (before.into_iter().filter(|n| !fixed(n)).collect(), after.into_iter().filter(|n| !fixed(n)).collect());
        // дальние снизу: сначала самые далёкие
        let mut skins: Vec<(&str, usize, [u8; 3])> = before.iter().enumerate().map(|(k, n)| (*n, k, o.color_before)).collect();
        skins.extend(after.iter().enumerate().map(|(k, n)| (*n, k, o.color_after)));
        skins.sort_by_key(|s| std::cmp::Reverse(s.1));
        for (name, k, color) in skins {
            let Some(src) = one(name) else { continue };
            let a = (o.opacity - o.step * k as f32).clamp(0.0, 1.0);
            if a <= 0.0 {
                continue;
            }
            let c = color.map(|v| v as f32 / 255.0);
            let dst = out.get_or_insert_with(|| vec![[0.0f32; 4]; TILE_LEN]);
            for (d, s) in dst.iter_mut().zip(&src) {
                let sa = s[3] * a;
                if sa <= 0.0 {
                    continue;
                }
                let col = if o.tint { [c[0] * sa, c[1] * sa, c[2] * sa] } else { [s[0] * a, s[1] * a, s[2] * a] };
                for ch in 0..3 {
                    d[ch] = col[ch] + d[ch] * (1.0 - sa);
                }
                d[3] = sa + d[3] * (1.0 - sa);
            }
        }
    }
    if let Some(cur) = cur_name.and_then(one) {
        over(&mut out, cur);
    }
    // the foreground in every frame, over all
    if let Some(fg) = track.foreground.as_deref().filter(|n| Some(*n) != cur_name).and_then(one) {
        over(&mut out, fg);
    }
    out
}

/// Бумага слоя на его плитку.
fn apply_paper(layer: &Layer, key: Key, buf: &mut [[f32; 4]], fx: u8) {
    let Some(paper) = &layer.paper else { return };
    let Some(tex) = &paper.texture else { return };
    if paper.strength > 0 {
        let vals = crate::paper::sample(tex, paper.scale, key.0 * TILE, key.1 * TILE, TILE as usize, TILE as usize);
        crate::paper::apply(buf, &vals, paper.strength, fx);
    }
}

/// Накладывает стопку слоёв (снизу вверх) на `backdrop` в пределах одной плитки.
/// `size` — размер холста (кайма за краем холста продолжает крайние точки, как в SAI).
/// Маска как картинка (значение — во всех каналах), чтобы сдвигать и трансформировать её теми
/// же функциями, что и пиксели слоя. 0x4000 у маски — это ONE у пикселя.
fn mask_as_color(m: &MaskMap) -> ColorMap {
    let mut out = ColorMap::new();
    for (k, t) in &m.tiles {
        let tile = out.tile_mut(*k);
        for (p, &v) in tile.0.iter_mut().zip(t.0.iter()) {
            let a = (v.min(0x4000) as u32 * 2).min(ONE) as u16;
            *p = [a, a, a, a];
        }
    }
    out.tiles.retain(|_, t| t.0.iter().any(|p| p[3] != 0));
    out
}

fn color_as_mask(c: &ColorMap) -> MaskMap {
    let mut out = MaskMap::new();
    for (k, t) in &c.tiles {
        let tile = out.tile_mut(*k);
        for (v, p) in tile.0.iter_mut().zip(t.0.iter()) {
            *v = (p[3] as u32).div_ceil(2).min(0x4000) as u16;
        }
    }
    out.tiles.retain(|_, t| t.0.iter().any(|&v| v != 0));
    out
}

fn render_group(layers: &[Layer], key: Key, backdrop: &mut [[f32; 4]], cx: &Rcx) {
    let mut i = 0;
    while i < layers.len() {
        let base = &layers[i];
        // Слои с обтравкой, лежащие сразу над этим, привязаны к нему.
        let mut end = i + 1;
        if !base.clipping {
            while end < layers.len() && layers[end].clipping {
                end += 1;
            }
        }
        let clips = &layers[i + 1..end];
        i = end;
        if !base.visible || base.opacity <= 0.0 {
            continue;
        }
        if base.children.is_some() && base.pass_through && clips.is_empty() {
            if !touches(base, key) {
                continue;
            }
            let mut inner = backdrop.to_vec();
            render_group(base.children.as_deref().unwrap_or(&[]), key, &mut inner, cx);
            let k = base.opacity.clamp(0.0, 1.0);
            for (dst, src) in backdrop.iter_mut().zip(inner.iter()) {
                for c in 0..4 {
                    dst[c] += (src[c] - dst[c]) * k;
                }
            }
            continue;
        }
        if let (Some(a), None) = (&base.adjust, &base.children) {
            adjust_into(base, a, key, backdrop);
            continue;
        }
        // обычный слой без маски, эффекта, бумаги, стиля и прикреплённых — прямо из плитки,
        // без промежуточного буфера (самый частый случай: на 4K с десятками слоёв — основное время)
        if clips.is_empty() && base.children.is_none() && base.mask.is_none() && !base.effect.as_ref().is_some_and(|e| e.active()) && base.paper.is_none() && base.styles.is_none() {
            let Some(tile) = base.pixels.tiles.get(&key) else { continue };
            let op = base.opacity;
            // Единый диспетч (OPT-02): Normal и Multiply/Screen — векторные ядра
            // с проверкой железа, остальные режимы — прежний скалярный цикл.
            // Бит-в-бит как скаляр, прозрачные пиксели ничего не вносят.
            crate::simd::composite_layer(backdrop, &tile.0, op, base.mode);
            continue;
        }
        let src = layer_source(base, key, cx).or_else(|| styled_near(base, key).then(|| vec![[0.0f32; 4]; TILE_LEN]));
        let Some(mut src) = src else { continue };
        // эффект и бумага — до прикреплённых слоёв (бумага сверена со сведённой картинкой образца)
        crate::effects::apply(base, key, &mut src, cx.size, cx.fx);
        apply_paper(base, key, &mut src, cx.fx);
        crate::style::overlay(base, &mut src);
        for clip in clips.iter().filter(|c| c.visible && c.opacity > 0.0) {
            if let (Some(a), None) = (&clip.adjust, &clip.children) {
                // коррекция с обтравкой — только рисунок слоя под ней
                adjust_into(clip, a, key, &mut src);
                continue;
            }
            let Some(mut top) = layer_source(clip, key, cx) else { continue };
            crate::effects::apply(clip, key, &mut top, cx.size, cx.fx);
            apply_paper(clip, key, &mut top, cx.fx);
            for (b, t) in src.iter_mut().zip(top.iter()) {
                if b[3] <= 0.0 || t[3] <= 0.0 {
                    continue;
                }
                // Цвет основы считаем непрозрачным, накладываем на него слой, альфу основы сохраняем.
                let a = b[3];
                let opaque = [b[0] / a, b[1] / a, b[2] / a, 1.0];
                let mixed = composite(clip.mode, opaque, *t, clip.opacity);
                *b = [mixed[0] * a, mixed[1] * a, mixed[2] * a, a];
            }
        }
        // обводка, тень, свечение — под рисунком вместе с прикреплёнными слоями
        crate::style::outer(base, key, &mut src);
        for (dst, s) in backdrop.iter_mut().zip(src.iter()) {
            if s[3] > 0.0 {
                *dst = composite(base.mode, *dst, *s, base.opacity);
            }
        }
    }
}

/// Слои для сведения на видеокарте: слой, номер режима, непрозрачность.
pub type GpuStack<'a> = Vec<(&'a Layer, u32, f32)>;

/// Пиксель после наложения краски `rgb` с долей `m` (0..=ONE): «поверх»; при сохранении
/// непрозрачности — только цвет, альфа прежняя.
pub(crate) fn blend_paint(px: Px, rgb: [u8; 3], m: u32, preserve: bool) -> Px {
    let color = rgb.map(|c| (c as u32 * ONE + 127) / 255);
    let inv = ONE - m;
    let mut out = px;
    if preserve {
        let a = px[3] as u32;
        for i in 0..3 {
            let src = color[i] * a / ONE;
            out[i] = ((src * m + px[i] as u32 * inv + ONE / 2) / ONE) as u16;
        }
    } else {
        for i in 0..3 {
            out[i] = ((color[i] * m + px[i] as u32 * inv + ONE / 2) / ONE) as u16;
        }
        out[3] = (m + (px[3] as u32 * inv + ONE / 2) / ONE).min(ONE) as u16;
    }
    out
}

/// Real brushes: the pixels a stroke changed (`originals` holds them before) get the layer's next
/// stroke clock as their wet stamp. Returns the stamp tiles before (for undo). Every 64 strokes
/// the tiles whose paint is all dry are dropped: wetness costs memory only where paint is wet.
fn stamp_wet(layer: &mut Layer, originals: &HashMap<Key, Option<Tile<Px>>>, relief: &[(Key, Option<Tile<u8>>)], seconds: f64) -> Vec<(Key, Option<Tile<u16>>)> {
    let old = layer.wet_clock;
    let mut clock = wet_now(layer, seconds);
    if clock == 0 {
        clock = 1;
    }
    layer.wet_clock = clock;
    layer.wet_seconds = seconds;
    // wetness needs no pixel detail: one stamp per 4×4 pixels (`WET_BLOCK`), a 16th of the memory
    let mut before: HashMap<Key, Option<Tile<u16>>> = HashMap::new();
    for (key, old) in originals {
        let now = layer.pixels.tiles.get(key);
        let px = |t: Option<&Tile<Px>>, i: usize| t.map_or([0; 4], |t| t.0[i]);
        for i in 0..TILE_LEN {
            if px(now, i) != px(old.as_ref(), i) {
                let (x, y) = (key.0 * TILE + i as i32 % TILE, key.1 * TILE + i as i32 / TILE);
                let (bx, by) = (x.div_euclid(crate::stroke::WET_BLOCK), y.div_euclid(crate::stroke::WET_BLOCK));
                let wk = crate::tile::key_of(bx, by);
                before.entry(wk).or_insert_with(|| layer.wet.tiles.get(&wk).cloned());
                layer.wet.set(bx, by, clock);
            }
        }
    }
    // the paint's thickness reaches a little past the colour the hairs laid: wet too, or the
    // next stroke stacks more on it (it counts as dry) and the stroke's ends grow into towers
    for (key, old) in relief {
        let now = layer.height.tiles.get(key);
        let hv = |t: Option<&Tile<u8>>, i: usize| t.map_or(0, |t| t.0[i]);
        for i in 0..TILE_LEN {
            if hv(now, i) != hv(old.as_ref(), i) {
                let (x, y) = (key.0 * TILE + i as i32 % TILE, key.1 * TILE + i as i32 / TILE);
                let (bx, by) = (x.div_euclid(crate::stroke::WET_BLOCK), y.div_euclid(crate::stroke::WET_BLOCK));
                let wk = crate::tile::key_of(bx, by);
                before.entry(wk).or_insert_with(|| layer.wet.tiles.get(&wk).cloned());
                layer.wet.set(bx, by, clock);
            }
        }
    }
    let before: Vec<(Key, Option<Tile<u16>>)> = before.into_iter().collect();
    if clock / 64 != old / 64 {
        // over an hour is longer than any paint stays open; long before the clock wraps around
        layer.wet.tiles.retain(|_, t| t.0.iter().any(|&s| s != 0 && clock.wrapping_sub(s) < 4000));
    }
    before
}

/// The layer's wet clock now (seconds, wrapping): it moves on with the app's clock `seconds`,
/// and at least two seconds a stroke.
fn wet_now(layer: &Layer, seconds: f64) -> u16 {
    let passed = if seconds > 0.0 && layer.wet_seconds > 0.0 { (seconds - layer.wet_seconds).clamp(0.0, 3600.0) } else { 0.0 };
    layer.wet_clock.wrapping_add((passed.round() as u16).max(2))}

#[cfg(test)]
mod gather_tests {
    use super::*;
    use crate::stroke::{InputPoint, Stroke};

    #[test]
    fn gathered_strokes_are_one_step() {
        let mut doc = Document::new(256, 256);
        doc.layers[0].pixels.set(10, 10, crate::pixel::from_f32([0.0, 0.0, 1.0, 1.0]));
        let before = doc.flatten();
        let stroke = |doc: &mut Document, y: f32, rgb: [u8; 3]| {
            let mut st = Stroke::new(crate::brush::BrushParams { size: 20.0, ..Default::default() });
            for i in 0..20 {
                st.add_point(InputPoint { x: 5.0 + i as f32 * 10.0, y, pressure: 1.0 });
            }
            doc.live_finish(LiveStroke::new(vec![0], st, rgb));
        };
        stroke(&mut doc, 40.0, [0, 0, 0]);
        let after_first = doc.flatten();
        doc.gather(true);
        stroke(&mut doc, 12.0, [200, 0, 0]);
        stroke(&mut doc, 14.0, [0, 200, 0]);
        stroke(&mut doc, 100.0, [0, 0, 200]);
        doc.gather(false);
        assert_eq!(doc.undo_steps(), 2);
        doc.undo();
        assert!(doc.flatten() == after_first, "the gathered strokes go in one undo");
        doc.redo();
        doc.undo();
        doc.undo();
        assert!(doc.flatten() == before);
    }
}
