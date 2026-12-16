//! Параметры кисти и форма одного отпечатка.

#[derive(Clone, Copy, Debug)]
pub struct BrushParams {
    /// Диаметр в пикселях при полном давлении.
    pub size: f32,
    /// Доля диаметра при нулевом давлении (0..=1).
    pub min_size: f32,
    /// Плотность краски при полном давлении (0..=1).
    pub density: f32,
    /// Доля плотности при нулевом давлении (0..=1).
    pub min_density: f32,
    /// Жёсткость края: 1 — резкий край, 0 — самый мягкий. Ступени образца — [`HARDNESS_STEPS`].
    pub hardness: f32,
    /// Шаг между отпечатками в долях диаметра; 0 — по правилу образца (зависит от жёсткости).
    pub spacing: f32,
    pub size_by_pressure: bool,
    pub density_by_pressure: bool,
    /// Ластик: штрих не красит, а стирает.
    pub erase: bool,
    /// Штрих слоя контура: отпечатки строго с шагом образца, без поправки «не реже 0,85 px», и без
    /// отдельной ветки самой жёсткой ступени — её образец включает только у обычных инструментов
    /// (проверено по `пинг5.sai2`: на концах толстых штрихов видны отдельные отпечатки).
    pub linework: bool,
    /// Sharpness из раздела Miscellaneous, 0..=1 (у карандаша по умолчанию 0): от неё зависит
    /// ширина края тонкой кисти.
    pub sharpness: f32,
    /// «Ver1 Prs Spec.»: нажим на плотность по правилу версии 1 (`DabInput::ver1`).
    pub ver1_density: bool,
    /// «Amplify Density», 0..=1 (`DabInput::amplify`).
    pub amplify: f32,
    /// Смешивание с холстом (Кисть, Акварель, Маркер); `None` — краска не смешивается.
    pub mix: Option<crate::mix::MixParams>,
    /// Двоичное перо: отпечатки без сглаживания, плотность ровная (как Binary Pen в SAI;
    /// точное правило линий SAI не повторено, docs/31-gradient-selection.md).
    pub binary: bool,
    /// Кисть-разброс (SAI 2 2018+): несколько форм на шаг со случайностями.
    pub scatter: Option<crate::scatter::ScatterParams>,
    /// Перо эффектов (SAI 2 2019+): мазок ложится режимом наложения, а не обычной краской.
    pub effect: Option<crate::blend::BlendMode>,
    /// Impasto: how thick the paint lies (0: flat, 1: very thick); with the pen's pressure it
    /// builds the layer's height (`Layer::height`), shown by the Impasto layer effect.
    pub thickness: f32,
    /// A real brush's paint (`real.rs`): how it runs out and differs from hair to hair.
    pub real: Option<RealParams>,
}

/// How a real brush holds its paint.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct RealParams {
    /// How far the paint lasts, in brush sizes (0: it never runs out).
    pub load: f32,
    /// How much each hair's paint differs from the next (0..1): streaks of lighter and darker,
    /// warmer and cooler along the stroke.
    pub tint: f32,
    /// How ragged the stroke's end gets as the paint runs out (0..1): the hairs drop out one by
    /// one into dry-brush streaks.
    pub dry: f32,
    /// How long the paint stays wet, in seconds (0: the default, 120). Wet paint is picked up
    /// and mixed by the next stroke; dry paint is only painted over. Each stroke counts as at
    /// least two seconds.
    pub open: f32,
    /// Thinners (0..1): thinner paint is more transparent and lies flatter.
    pub thin: f32,
    /// How much paint the tool pushes ahead and aside instead of levelling it (0..1): a painting
    /// knife's ridges at its sides and the end of the stroke.
    pub push: f32,
    /// A stick's tip wears flat along the stroke (0..1): pastel and crayon get broader.
    pub wear: f32,
    /// Watercolour's dark edge (0..1): pigment carried to where the wet stroke dried last.
    pub edge: f32,
    /// Granulation (0..1): pigment settling into the paper's valleys.
    pub granulation: f32,
    /// Watercolour's flow (0..1): pigment spreading in the wet stroke, feathering into the
    /// paper and running into watercolour that is still wet.
    pub flow: f32,
    /// A painting knife (`push > 0`): how much of the chosen colour is on the blade when the
    /// stroke starts (0..1). A bare knife (0) only moves the paint it meets: it smears it along
    /// and does nothing on an empty canvas, as a real knife does.
    pub fill: f32,
    /// Soft start and end, in brush widths (0: none): the stroke swells in from a point and
    /// flicks out to one, as a brush laid down and lifted off in one motion.
    pub taper: f32,
}

impl RealParams {
    /// Seconds the paint stays wet.
    pub fn open_seconds(&self) -> f32 {
        if self.open > 0.0 { self.open.min(3600.0) } else { 120.0 }
    }
}

impl Default for BrushParams {
    fn default() -> Self {
        Self {
            size: 12.0,
            min_size: 0.0,
            density: 1.0,
            min_density: 0.0,
            hardness: 1.0,
            spacing: 0.0,
            size_by_pressure: true,
            density_by_pressure: false,
            erase: false,
            linework: false,
            sharpness: 0.0,
            ver1_density: false,
            amplify: 0.0,
            mix: None,
            binary: false,
            scatter: None,
            effect: None,
            thickness: 0.0,
            real: None,
        }
    }
}

impl BrushParams {
    pub fn diameter_at(&self, pressure: f32) -> f32 {
        // «Размытие» — инструмент SAI 2020+, отпечатки там на ~7 % меньше (сверено с живой SAI
        // 2026, paint-brush/tests/blur_tool_live.rs); остальные виды — как в SAI 2017
        let size = if self.mix.is_some_and(|m| m.blur_only) { self.size * 0.93 } else { self.size };
        if !self.size_by_pressure {
            return size;
        }
        let p = pressure.clamp(0.0, 1.0);
        size * (self.min_size + (1.0 - self.min_size) * p)
    }

    pub fn density_at(&self, pressure: f32) -> f32 {
        if !self.density_by_pressure {
            return self.density;
        }
        let p = pressure.clamp(0.0, 1.0);
        self.density * (self.min_density + (1.0 - self.min_density) * p)
    }
}

/// Пять ступеней жёсткости образца, от самой мягкой к самой жёсткой: значения `hardness`.
pub const HARDNESS_STEPS: [f32; 5] = [0.0, 0.5, 0.75, 0.9, 1.0];

