//! Paintsane's painter: paints a picture from a reference image with the program's own brushes,
//! the way a painter works. It is a stroke-based painterly renderer after Hertzmann, "Painterly
//! Rendering with Curved Brush Strokes of Multiple Sizes" (SIGGRAPH 1998), with these steps:
//!
//! 1. A toned ground: the canvas covered in a mid, slightly warm tone, so that no white shows
//!    between strokes (an imprimatura).
//! 2. The block-in: big brush, big shapes, darks before lights, from a blurred reference (the
//!    painter squints).
//! 3. Smaller and smaller brushes. Each one paints only where the painting still differs from the
//!    reference seen at that size, so big areas keep their big strokes.
//! 4. Accents: a thin brush along the edges that still differ.
//!
//! Strokes follow the shapes: each one runs across the light change (along an edge or a
//! contour, as a painter's hand follows a form), bending as it goes. Where the picture is flat they
//! keep one slant, as a hand does.
//!
//! The painter only plans. It does not touch a document: the caller paints each pass's strokes
//! with the brush it names (the app with its own brushes, live, so it can be watched and recorded),
//! then hands back the canvas, from which the next pass is planned.

mod cel;

use paint_brush::ToolKind;
use paint_core::InputPoint;

/// How the painting is made: which brushes, and how.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Style {
    /// Oil: a toned ground, then mixing brushes, opaque, big to small.
    Oil,
    /// Watercolour: light glazes over white paper, layer on layer, pencil accents.
    Watercolor,
    /// Pencil: soft shading, then lines and hatching along the forms.
    Pencil,
    /// Pixel art: the picture on a coarse grid of square pixels, in a small palette, with darker
    /// pixels along the edges as outlines.
    Pixel,
    /// Anime (cel shading): flat areas of a few tones with hard edges, then clean dark lines.
    Anime,
    /// Impressionism: short thick dabs of brighter, broken colour on a light ground, side by
    /// side rather than blended.
    Impressionism,
    /// Pointillism: small round dots of colour, varied, that mix in the eye.
    Pointillism,
    /// Oekaki: as drawn on the old Japanese drawing boards of the web: a few flat colours,
    /// aliased pen (no smoothing), even black outlines.
    Oekaki,
    /// Manga: black and white: ink lines, solid blacks, and screentone dots for the greys.
    Manga,
    /// Line art: clean ink outlines only, no fill — like a manga inker or technical illustrator.
    LineArt,
    /// Charcoal: soft tonal shading with rough, granular strokes on tinted paper.
    Charcoal,
    /// Retro: painted with retro computer brushes (binary patterns, pixel pen, dither).
    Retro,
}

impl Style {
    pub const ALL: [Style; 12] = [Style::Oil, Style::Impressionism, Style::Watercolor, Style::Pointillism, Style::Pencil, Style::Anime, Style::Oekaki, Style::Manga, Style::Pixel, Style::LineArt, Style::Charcoal, Style::Retro];

    /// A painterly style: ground, brushes big to small, accents.
    fn painterly(self) -> bool {
        !matches!(self, Style::Pixel | Style::Anime | Style::Oekaki | Style::Manga | Style::LineArt | Style::Retro)
    }
}

/// The colours the picture is painted in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ColorMode {
    Full,
    Gray,
    Sepia,
}

/// A colour scheme laid over the picture's own colours.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Harmony {
    Original,
    /// Golden light, warm shadows.
    Warm,
    /// Blue-green light, cool shadows.
    Cool,
    /// Vivid colour, shadows in the complement of the light (as the Impressionists painted them).
    Vivid,
}

/// The paints on the palette: every stroke's colour is mixed from these, as pigments.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Palette {
    /// Any colour.
    Free,
    /// Anders Zorn's four: yellow ochre, vermilion, ivory black, white. Warm, earthy, skin.
    Zorn,
    /// Red, yellow, blue and white: every hue, mixed.
    Primaries,
    /// Earth colours: ochre, burnt sienna, raw umber, black, white.
    Earth,
    /// Light and clean, no black (as Monet's): cadmium yellow, vermilion, alizarin, cobalt,
    /// viridian, white.
    Impressionist,
    /// CGA palette 1: black, cyan, magenta, white.
    CGA,
    /// C64: the 16 colours of the Commodore 64.
    C64,
    /// Game Boy: four shades of green.
    GameBoy,
    /// EGA: the 16 standard EGA/VGA colours.
    EGA,
}

impl Palette {
    pub const ALL: [Palette; 9] = [Palette::Free, Palette::Zorn, Palette::Primaries, Palette::Earth, Palette::Impressionist, Palette::CGA, Palette::C64, Palette::GameBoy, Palette::EGA];

    /// The paints (sRGB 0..1).
    pub fn paints(self) -> &'static [[f32; 3]] {
        match self {
            Palette::Free => &[],
            Palette::Zorn => &[[0.80, 0.60, 0.26], [0.86, 0.22, 0.13], [0.07, 0.07, 0.07], [0.98, 0.97, 0.94]],
            Palette::Primaries => &[[0.80, 0.10, 0.12], [0.98, 0.80, 0.06], [0.10, 0.14, 0.58], [0.98, 0.97, 0.94]],
            Palette::Earth => &[[0.80, 0.60, 0.26], [0.56, 0.26, 0.13], [0.30, 0.22, 0.15], [0.07, 0.07, 0.07], [0.98, 0.97, 0.94]],
            Palette::Impressionist => &[[0.98, 0.80, 0.06], [0.86, 0.22, 0.13], [0.55, 0.06, 0.16], [0.13, 0.27, 0.66], [0.05, 0.45, 0.36], [0.98, 0.97, 0.94]],
            Palette::CGA => &[[0.0, 0.0, 0.0], [0.33, 1.0, 1.0], [1.0, 0.33, 1.0], [1.0, 1.0, 1.0]],
            Palette::C64 => &[
                [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.53, 0.14, 0.11], [0.42, 0.78, 0.82],
                [0.55, 0.18, 0.62], [0.27, 0.56, 0.21], [0.14, 0.11, 0.49], [0.84, 0.86, 0.47],
                [0.55, 0.30, 0.0], [0.33, 0.20, 0.0], [0.72, 0.36, 0.33], [0.25, 0.25, 0.25],
                [0.42, 0.42, 0.42], [0.55, 0.84, 0.49], [0.36, 0.33, 0.78], [0.59, 0.59, 0.59],
            ],
            Palette::GameBoy => &[[0.06, 0.22, 0.06], [0.19, 0.38, 0.19], [0.55, 0.67, 0.06], [0.61, 0.74, 0.06]],
            Palette::EGA => &[
                [0.0, 0.0, 0.0], [0.0, 0.0, 0.67], [0.0, 0.67, 0.0], [0.0, 0.67, 0.67],
                [0.67, 0.0, 0.0], [0.67, 0.0, 0.67], [0.67, 0.33, 0.0], [0.67, 0.67, 0.67],
                [0.33, 0.33, 0.33], [0.33, 0.33, 1.0], [0.33, 1.0, 0.33], [0.33, 1.0, 1.0],
                [1.0, 0.33, 0.33], [1.0, 0.33, 1.0], [1.0, 1.0, 0.33], [1.0, 1.0, 1.0],
            ],
        }
    }
}

/// Every colour the palette's paints make, mixed two or three at a time in eighths.
fn palette_mixes(paints: &[[f32; 3]]) -> Vec<[f32; 3]> {
    let p: Vec<[f64; 3]> = paints.iter().map(|c| c.map(|v| v as f64)).collect();
    let mut out: Vec<[f32; 3]> = paints.to_vec();
    let n = p.len();
    for i in 0..n {
        for j in i + 1..n {
            for a in 1..8 {
                out.push(paint_core::pigment::mix_many(&[(p[i], a as f64), (p[j], (8 - a) as f64)]).map(|v| v as f32));
            }
            for k in j + 1..n {
                for a in 1..7 {
                    for b in 1..(8 - a) {
                        let c = 8 - a - b;
                        out.push(paint_core::pigment::mix_many(&[(p[i], a as f64), (p[j], b as f64), (p[k], c as f64)]).map(|v| v as f32));
                    }
                }
            }
        }
    }
    out
}

/// The nearest mix, by a rough perceptual distance (lightness counts most).
fn nearest_mix(mixes: &[[f32; 3]], c: [f32; 3]) -> [f32; 3] {
    let lc = luma(c);
    let mut best = (f32::MAX, c);
    for m in mixes {
        let lm = luma(*m);
        let d = 3.0 * (lm - lc).powi(2) + (m[0] - c[0] - (lm - lc)).powi(2) + (m[1] - c[1] - (lm - lc)).powi(2) + (m[2] - c[2] - (lm - lc)).powi(2);
        if d < best.0 {
            best = (d, *m);
        }
    }
    best.1
}

/// What is painted first, under the picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    /// The style's own: a warm tone for oil, a light one for impressionism, paper for the rest.
    Auto,
    /// Nothing: the strokes on a clear layer.
    None,
    White,
    /// A warm mid tone (an imprimatura).
    Toned,
    Dark,
}

/// What a pass of the plan does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Ground,
    /// Painterly strokes with brush radius `radii[k]`.
    Paint(usize),
    Accents,
    /// Pixel art: the grid, row by row.
    Pixels,
    /// Anime: flat colour with brush radius `radii[k]`.
    Flat(usize),
    /// Anime: the line art.
    Lines,
    /// Blending away from the centre of interest.
    Soften,
    /// The finest brush, only at the centre of interest: eyes, a mouth, fingers.
    Detail,
    /// Manga: screentone dots for the greys.
    Tones,
    /// Watercolour: pigment settling in the paper's hollows.
    Granulate,
    /// The underdrawing (`Step::Sketch`).
    Sketch,
    /// Oil: a value study in a few browns (`Step::Values`).
    Values,
    /// Oil: the flat block-in blended, along the forms and inside each area, as a painter
    /// softens the joins of the first colours with a dry brush or a finger.
    Blend,
    /// Pencil: one layer of hatching (0: the lightest tones, at 45°; each next layer at another
    /// angle, only where it is darker still).
    Hatch(usize),
    /// Anime: the areas' flat colours, with the k-th brush of `cel::radii`.
    Cel(usize),
    /// Anime: the shadows and shines, with the k-th brush.
    Shade(usize),
    /// Anime: soft airbrush where the picture shades softly (0: the big brush).
    Glow(usize),
    /// Anime: the edges between areas made clean with a fine pen.
    Edges,
    /// Anime: the last fine touches, with the k-th pen (0: the widest).
    Touch(usize),
    /// Anime: the picture's own lines, inked.
    Ink,
}

#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub style: Style,
    /// 0 loose (few big strokes) … 1 detailed (down to small brushes, finer errors).
    pub detail: f32,
    pub seed: u64,
    /// Brush sizes (and pixel art's pixel), times this.
    pub brush_scale: f32,
    /// Stroke lengths, times this.
    pub stroke_length: f32,
    /// How much each stroke's colour varies from the picture's, times this (0: exact).
    pub color_jitter: f32,
    /// 0 grey … 1 as it is … 2 twice as vivid.
    pub saturation: f32,
    /// 0.5 flat … 1 as it is … 1.5 strong.
    pub contrast: f32,
    pub colors: ColorMode,
    pub ground: Ground,
    /// Accents along the edges; anime's line art; pixel art's outlines.
    pub edges: bool,
    /// Pixel art's and anime's number of colours; 0: by the detail.
    pub palette: usize,
    /// Anime's line width, times this.
    pub line_width: f32,
    /// 0 detail everywhere alike (a copy) … 1 detail only at the centre of interest, the rest
    /// left in big strokes, as a painter leaves it.
    pub focus: f32,
    /// 0 every tone as it is … 1 tones grouped into a few values and colours drawn toward a
    /// small palette (the painter squints, and mixes from a few paints).
    pub simplify: f32,
    /// How much mixing brushes blend with the paint already there, times the style's own.
    pub blend: f32,
    /// A pass that blends (smudges) the paint away from the centre of interest, softening the
    /// edges there, before the accents.
    pub soften: bool,
    /// 0 true to the reference … 1 free: shapes drift, colours are reinvented, strokes grow
    /// bigger and looser (an abstraction of the picture).
    pub freedom: f32,
    pub harmony: Harmony,
    /// The paints every colour is mixed from.
    pub palette_paints: Palette,
    /// The centre of interest, chosen (canvas pixels); `None`: found in the picture.
    pub focus_point: Option<(f32, f32)>,
    /// Each stroke is tried in a few variants (shorter, turned, its colour the mean under it),
    /// and the one that brings the painting nearest the picture is kept; a stroke that would
    /// make it worse is left out.
    pub search: bool,
    /// Paint the picture area by area (sky, then mountain, then water…), big background areas
    /// first, the centre of interest last, instead of strokes all over at once.
    pub by_region: bool,
    /// Draw the big shapes and outlines first, thin and light (an underdrawing that may show
    /// through the paint here and there).
    pub sketch: bool,
    /// Oil: a value study in four browns before the colour.
    pub values: bool,
    /// Each stroke decides beforehand: light, middle or shadow of its area (the area's own
    /// three tones), rather than the exact colour under it: clearer planes, less noise.
    pub planes: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            style: Style::Oil,
            detail: 0.5,
            seed: 1,
            brush_scale: 1.0,
            stroke_length: 1.0,
            color_jitter: 1.0,
            saturation: 1.0,
            contrast: 1.0,
            colors: ColorMode::Full,
            ground: Ground::Auto,
            edges: true,
            palette: 0,
            line_width: 1.0,
            focus: 0.7,
            simplify: 0.6,
            blend: 1.0,
            soften: false,
            freedom: 0.0,
            harmony: Harmony::Original,
            palette_paints: Palette::Free,
            focus_point: None,
            search: true,
            by_region: true,
            sketch: true,
            values: true,
            planes: true,
        }
    }
}

/// One planned stroke: points on the canvas (pixels) with pen pressure, and its colour.
#[derive(Clone, Debug)]
pub struct PlannedStroke {
    pub points: Vec<InputPoint>,
    pub rgb: [u8; 3],
}

/// Which step of the painting a pass is (for showing progress).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    Ground,
    BlockIn,
    Refine,
    Accents,
    Pixels,
    Flat,
    Lines,
    Soften,
    /// Manga: the screentone.
    Tones,
    /// The underdrawing: the big shapes and the figures' outlines, light and thin, before any
    /// colour.
    Sketch,
    /// A value study before colour: the picture in four tones of one brown (a brunaille), so
    /// that light and dark sit right before the colours go on.
    Values,
    /// Anime: the shadows and shines, as hard shapes over the flat colours.
    Shade,
    /// Anime: a little airbrush where the picture shades softly: cheeks, skies, a glow.
    Glow,
}

/// One pass: strokes of one brush at one size.
#[derive(Clone, Debug)]
pub struct Pass {
    /// A fine pen whose pressure is its width, not the step's usual brush.
    pub fine: bool,
    pub step: Step,
    /// The kind of brush: the caller paints with its own brush of this kind.
    pub kind: ToolKind,
    /// Brush diameter in canvas pixels at full pressure.
    pub size: f32,
    /// Paint density 0..1 (how covering a stroke is).
    pub density: f32,
    pub strokes: Vec<PlannedStroke>,
    /// How much a mixing brush picks up the paint under it, times its own (Options::blend).
    pub blend: f32,
}

/// An RGB picture, values 0..1.
#[derive(Clone)]
struct Img {
    w: usize,
    h: usize,
    px: Vec<[f32; 3]>,
}

impl Img {
    fn at(&self, x: f32, y: f32) -> [f32; 3] {
        let xi = (x as isize).clamp(0, self.w as isize - 1) as usize;
        let yi = (y as isize).clamp(0, self.h as isize - 1) as usize;
        self.px[yi * self.w + xi]
    }

    /// The reference fitted to the canvas (the whole canvas covered, centred, cropped), sampled
    /// with an average over the source pixels each canvas pixel covers.
    fn fit(rgba: &[u8], sw: usize, sh: usize, w: usize, h: usize) -> Img {
        let scale = (sw as f32 / w as f32).min(sh as f32 / h as f32);
        let ox = (sw as f32 - w as f32 * scale) / 2.0;
        let oy = (sh as f32 - h as f32 * scale) / 2.0;
        let n = scale.ceil().max(1.0) as usize;
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let mut sum = [0.0f32; 3];
                let mut cnt = 0.0;
                for j in 0..n {
                    for i in 0..n {
                        let sx = (ox + (x as f32 + (i as f32 + 0.5) / n as f32) * scale) as usize;
                        let sy = (oy + (y as f32 + (j as f32 + 0.5) / n as f32) * scale) as usize;
                        let o = (sy.min(sh - 1) * sw + sx.min(sw - 1)) * 4;
                        let a = rgba[o + 3] as f32 / 255.0;
                        // transparent parts of the reference count as white paper
                        for c in 0..3 {
                            sum[c] += (rgba[o + c] as f32 / 255.0) * a + (1.0 - a);
                        }
                        cnt += 1.0;
                    }
                }
                px.push(sum.map(|v| v / cnt));
            }
        }
        Img { w, h, px }
    }

    /// The picture made smaller, each pixel the mean of those it covers.
    fn shrink(&self, w: usize, h: usize) -> Img {
        if (w, h) == (self.w, self.h) {
            return self.clone();
        }
        let span = |i: usize, n: usize, of: usize| (i * of / n)..((i + 1) * of / n).max(i * of / n + 1).min(of);
        let mut px = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let (mut sum, mut n) = ([0.0f32; 3], 0.0f32);
                for yy in span(y, h, self.h) {
                    for c in &self.px[yy * self.w..][span(x, w, self.w)] {
                        (0..3).for_each(|k| sum[k] += c[k]);
                        n += 1.0;
                    }
                }
                px.push(sum.map(|v| v / n.max(1.0)));
            }
        }
        Img { w, h, px }
    }

    fn from_canvas(rgba: &[u8], w: usize, h: usize) -> Img {
        Img { w, h, px: rgba.chunks(4).map(|c| [c[0] as f32 / 255.0, c[1] as f32 / 255.0, c[2] as f32 / 255.0]).collect() }
    }

    /// Box blur of radius `r`, three times over (close to a Gaussian).
    fn blur(&self, r: usize) -> Img {
        if r == 0 {
            return self.clone();
        }
        let mut cur = self.px.clone();
        let mut tmp = vec![[0.0f32; 3]; cur.len()];
        let (w, h) = (self.w, self.h);
        for _ in 0..3 {
            // rows
            for y in 0..h {
                let row = &cur[y * w..(y + 1) * w];
                let mut acc = [0.0f32; 3];
                let get = |i: isize| row[i.clamp(0, w as isize - 1) as usize];
                for i in -(r as isize)..=(r as isize) {
                    let p = get(i);
                    for c in 0..3 {
                        acc[c] += p[c];
                    }
                }
                let k = 1.0 / (2 * r + 1) as f32;
                for x in 0..w {
                    tmp[y * w + x] = acc.map(|v| v * k);
                    let (add, sub) = (get(x as isize + r as isize + 1), get(x as isize - r as isize));
                    for c in 0..3 {
                        acc[c] += add[c] - sub[c];
                    }
                }
            }
            // columns
            for x in 0..w {
                let get = |i: isize| tmp[(i.clamp(0, h as isize - 1) as usize) * w + x];
                let mut acc = [0.0f32; 3];
                for i in -(r as isize)..=(r as isize) {
                    let p = get(i);
                    for c in 0..3 {
                        acc[c] += p[c];
                    }
                }
                let k = 1.0 / (2 * r + 1) as f32;
                for y in 0..h {
                    cur[y * w + x] = acc.map(|v| v * k);
                    let (add, sub) = (get(y as isize + r as isize + 1), get(y as isize - r as isize));
                    for c in 0..3 {
                        acc[c] += add[c] - sub[c];
                    }
                }
            }
        }
        Img { w, h, px: cur }
    }

    /// Gradient of the lightness (Sobel), per pixel.
    fn gradient(&self) -> Vec<[f32; 2]> {
        let (w, h) = (self.w, self.h);
        let lum: Vec<f32> = self.px.iter().map(|p| luma(*p)).collect();
        let l = |x: isize, y: isize| lum[(y.clamp(0, h as isize - 1) as usize) * w + x.clamp(0, w as isize - 1) as usize];
        let mut g = vec![[0.0f32; 2]; w * h];
        for y in 0..h as isize {
            for x in 0..w as isize {
                let gx = (l(x + 1, y - 1) + 2.0 * l(x + 1, y) + l(x + 1, y + 1)) - (l(x - 1, y - 1) + 2.0 * l(x - 1, y) + l(x - 1, y + 1));
                let gy = (l(x - 1, y + 1) + 2.0 * l(x, y + 1) + l(x + 1, y + 1)) - (l(x - 1, y - 1) + 2.0 * l(x, y - 1) + l(x + 1, y - 1));
                g[y as usize * w + x as usize] = [gx / 8.0, gy / 8.0];
            }
        }
        g
    }
}

fn luma(p: [f32; 3]) -> f32 {
    0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]
}

fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// A small, fast random source (xorshift), the same on every platform for one seed.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    /// 0..1
    fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    /// -1..1
    fn s(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
}

/// Plans a painting of a reference, pass by pass.
/// How pixel art shades between two colours of its palette.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Dither {
    /// Ordered dithering, more of the second colour the nearer it is.
    #[default]
    Bayer,
    /// Flat areas only.
    None,
    /// A repeating pattern `w` cells wide: `true` takes the second colour.
    Pattern { w: usize, on: Vec<bool> },
}

pub struct Painter {
    reference: Img,
    opts: Options,
    /// Brush radii of the paint passes, biggest first.
    radii: Vec<f32>,
    /// The passes, in order.
    plan: Vec<Stage>,
    /// The next pass in `plan`.
    next: usize,
    /// Anime: the reference in flat tones (smoothed, a small palette, specks removed).
    poster: Option<Img>,
    /// The few tones, not tidied: every small shape kept (for the detail pass).
    poster_fine: Option<Img>,
    /// How much fine drawing each place has (eyes, hair strands, fingers), 0..1.
    fine: Vec<f32>,
    /// The picture's areas of one colour (`regions`): each pixel's area, and each area's turn.
    region: Vec<u32>,
    region_turn: Vec<f32>,
    /// How much fine drawing each area has on average (a flat sky needs no small brush).
    region_fine: Vec<f32>,
    /// Each area's three tones, shadow, middle and light (the mean colour of its darkest,
    /// middle and lightest third), and the lightness where each third begins.
    region_tones: Vec<([[f32; 3]; 3], [f32; 2])>,
    /// Half the width of the form at each pixel: the distance to the edge of its area (only
    /// edges between areas of some size count). A brush wider than the form does not go there.
    room: Vec<f32>,
    /// How much each place matters, 0..1: high at the centre of interest (detail, hard edges),
    /// low away from it (big strokes, lost edges).
    focus: Vec<f32>,
    /// The big forms' directions (the gradient of the picture seen from afar): where a place is
    /// flat at a brush's own size, strokes follow these, as a sky's or a lake's strokes run along
    /// the horizon rather than all in one slant.
    coarse: Vec<[f32; 2]>,
    /// Pixel art: the pattern two colours are dithered with (`set_dither`).
    dither: Dither,
    /// Anime: the picture taken apart, and the strokes planned for the step's smaller brushes.
    cels: Option<Box<(cel::Cels, Vec<Vec<PlannedStroke>>)>>,
    /// The colours the palette can mix (empty: any colour).
    mixes: Vec<[f32; 3]>,
    rng: Rng,
    /// The hand's slant for strokes where the picture is flat.
    slant: f32,
}

impl Painter {
    /// `reference`: RGBA, `rw`×`rh`; the canvas is `cw`×`ch`.
    pub fn new(reference: &[u8], rw: usize, rh: usize, cw: usize, ch: usize, opts: Options) -> Painter {
        let mut reference = Img::fit(reference, rw, rh, cw.max(1), ch.max(1));
        let freedom = opts.freedom.clamp(0.0, 1.0);
        if freedom > 0.0 {
            reference = reinvent(&reference, freedom, opts.seed);
        }
        adjust(&mut reference, &opts);
        // faces and fine drawing, seen before the picture is simplified
        // (anime, manga and line art are taken apart into cels instead, and need none of what follows)
        let cels = matches!(opts.style, Style::Anime | Style::Manga | Style::LineArt);
        let (fine, focus) = if cels { (Vec::new(), Vec::new()) } else { (fine_map(&reference), focus_map(&reference, opts.focus.clamp(0.0, 1.0), opts.focus_point)) };
        if opts.style.painterly() && opts.style != Style::Pencil {
            simplify(&mut reference, opts.simplify.clamp(0.0, 1.0));
        }
        let detail = opts.detail.clamp(0.0, 1.0);
        // freedom paints with bigger brushes
        let scale = opts.brush_scale.clamp(0.2, 4.0) * (1.0 + freedom * 0.8);
        let big = match opts.style {
            // dots and dabs stay small: their size is the style
            Style::Pointillism => cw.max(ch) as f32 / 40.0,
            Style::Impressionism => cw.max(ch) as f32 / 20.0,
            _ => cw.max(ch) as f32 / 14.0,
        }
        .max(6.0)
            * scale;
        // the smallest brush: a few pixels when detailed, broader when loose
        let small = (match opts.style {
            Style::Pencil => 1.2 + (1.0 - detail) * 2.0,
            Style::Pointillism => 2.8 + (1.0 - detail) * 3.0,
            // a painting's smallest brush still shows as a stroke: never down to the photo's
            // own pixels
            _ => (cw.max(ch) as f32 / (110.0 + 220.0 * detail)).max(2.5),
        } * scale)
            .max(1.0)
            .max(big / 64.0);
        let mut radii = Vec::new();
        let mut r = big;
        while r >= small {
            radii.push(r);
            r /= 2.0;
        }
        if radii.last().is_none_or(|&l| l > small * 1.4) {
            radii.push(small);
        }
        let mut rng = Rng(opts.seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        // the hand's own slant: near level, as most strokes of a landscape or a sky go
        let slant = (rng.s() * 18.0f32).to_radians();
        let plan = match opts.style {
            Style::Pixel => vec![Stage::Pixels],
            Style::Pencil => {
                // a drawing, after Lu, Xu & Jia (2012) and tonal art maps (Praun et al. 2001):
                // tone built from layers of hatching on white paper, darker layers crossing the
                // lighter, then the contours drawn over it
                let mut p: Vec<Stage> = (0..4).map(Stage::Hatch).collect();
                if opts.edges {
                    p.push(Stage::Lines);
                }
                p
            }
            Style::Manga => {
                // the blacks filled, then the tones, then the ink on top
                let (sw, sh, _) = cel::small(cw.max(1), ch.max(1));
                let mut p: Vec<Stage> = (0..cel::radii(sw, sh, opts.brush_scale).len()).map(Stage::Cel).collect();
                p.extend([Stage::Edges, Stage::Tones]);
                if opts.edges {
                    p.push(Stage::Ink);
                }
                p
            }
            Style::Anime => {
                // as a cel is painted: flat colour, shadow shapes, a little soft light, the lines
                let (sw, sh, _) = cel::small(cw.max(1), ch.max(1));
                let n = cel::radii(sw, sh, opts.brush_scale).len();
                let mut p: Vec<Stage> = (0..n).map(Stage::Cel).chain((0..n).map(Stage::Shade)).chain([Stage::Edges]).collect();
                p.extend((0..4).map(Stage::Glow));
                if opts.edges {
                    p.push(Stage::Ink);
                }
                p.extend((0..4).map(Stage::Touch));
                p
            }
            Style::Oekaki => {
                // cels fill from big to a few pixels; no ground, no painterly refinement
                let mut p: Vec<Stage> = (0..radii.len()).filter(|&k| radii[k] >= 2.5).map(Stage::Flat).collect();
                if p.is_empty() {
                    p.push(Stage::Flat(0));
                }
                p.push(Stage::Detail);
                if opts.edges {
                    p.push(Stage::Lines);
                }
                p
            }
            Style::LineArt => {
                // only lines, found as manga's are; no fill at all
                vec![Stage::Ink]
            }
            Style::Charcoal => {
                // tonal shading with hatching on tinted paper, then soft accents
                let mut p = Vec::new();
                if ground_tone(&opts, &reference).is_some() {
                    p.push(Stage::Ground);
                }
                for k in 0..4usize.min(radii.len()) {
                    p.push(Stage::Hatch(k));
                }
                if opts.edges {
                    p.push(Stage::Accents);
                }
                p
            }
            Style::Retro => {
                // flat fills like oekaki, then optional outlines
                let mut p: Vec<Stage> = (0..radii.len()).filter(|&k| radii[k] >= 2.5).map(Stage::Flat).collect();
                if p.is_empty() {
                    p.push(Stage::Flat(0));
                }
                p.push(Stage::Detail);
                if opts.edges {
                    p.push(Stage::Lines);
                }
                p
            }
            _ => {
                let mut p = Vec::new();
                if ground_tone(&opts, &reference).is_some() {
                    p.push(Stage::Ground);
                }
                // the drawing first, on the toned ground, as a painter lays in the shapes
                if opts.sketch && opts.style != Style::Pointillism {
                    p.push(Stage::Sketch);
                }
                if opts.values && opts.style == Style::Oil {
                    p.push(Stage::Values);
                }
                for k in 0..radii.len() {
                    p.push(Stage::Paint(k));
                    // after the flat colours of the first two brushes: blend them (oil)
                    if k == 1 && opts.style == Style::Oil && radii.len() > 2 {
                        p.push(Stage::Blend);
                    }
                }
                if opts.style != Style::Pointillism {
                    p.push(Stage::Detail);
                }
                if opts.soften && opts.style != Style::Pencil {
                    p.push(Stage::Soften);
                }
                if opts.style == Style::Watercolor {
                    p.push(Stage::Granulate);
                    // the dark rims where each wash dried (Curtis et al. 1997)
                    p.push(Stage::Lines);
                } else if opts.edges && opts.style != Style::Pointillism {
                    p.push(Stage::Accents);
                }
                p
            }
        };
        let (poster, poster_fine) = match matches!(opts.style, Style::Oekaki | Style::Retro).then(|| {
            // oekaki: the few colours of a drawing board's palette
            let colours = if matches!(opts.style, Style::Oekaki | Style::Retro) && opts.palette == 0 { (9.0 + detail * 9.0) as usize } else { opts.palette };
            posterize(&reference, detail, colours)
        }) {
            Some((a, b)) => (Some(a), Some(b)),
            // watercolour, pencil, charcoal: the washes' shapes, for the rims/lines
            None if matches!(opts.style, Style::Watercolor | Style::Pencil | Style::Charcoal) => (Some(posterize(&reference, detail, 0).0), None),
            None => (None, None),
        };
        if cels {
            let none = Vec::new;
            return Painter { reference, opts, radii, plan, next: 0, poster, poster_fine, fine, region: Vec::new(), region_turn: none(), region_fine: none(), region_tones: Vec::new(), room: none(), focus, coarse: Vec::new(), dither: Dither::Bayer, cels: None, mixes: Vec::new(), rng, slant };
        }
        let mixes = if opts.style.painterly() { palette_mixes(opts.palette_paints.paints()) } else { Vec::new() };
        let (region, region_turn, region_size) = regions(&reference, &focus);
        let edge_soft = reference.blur((reference.w.max(reference.h) / 160).max(1));
        let room = room_map(&region, &region_size, &edge_soft, reference.w, reference.h);
        let mut region_fine = vec![0.0f32; region_size.len()];
        for (i, &id) in region.iter().enumerate() {
            region_fine[id as usize] += fine[i];
        }
        for (f, &n) in region_fine.iter_mut().zip(&region_size) {
            *f /= n.max(1) as f32;
        }
        let region_tones = region_tones(&reference, &region, region_size.len());
        let coarse = flow_field(&reference, &region, region_size.len(), slant);
        Painter { reference, opts, radii, plan, next: 0, poster, poster_fine, fine, region, region_turn, region_fine, region_tones, room, focus, coarse, dither: Dither::Bayer, cels: None, mixes, rng, slant }
    }

    /// Pixel art: how colours are dithered (set before the first pass).
    pub fn set_dither(&mut self, d: Dither) {
        self.dither = d;
    }

    /// The steps of the painting, pass by pass.
    pub fn steps(&self) -> Vec<Step> {
        self.plan
            .iter()
            .map(|s| match s {
                Stage::Ground => Step::Ground,
                Stage::Paint(0) => Step::BlockIn,
                Stage::Paint(_) => Step::Refine,
                Stage::Accents => Step::Accents,
                Stage::Pixels => Step::Pixels,
                Stage::Flat(_) => Step::Flat,
                Stage::Lines => Step::Lines,
                Stage::Soften => Step::Soften,
                Stage::Detail => Step::Refine,
                Stage::Tones => Step::Tones,
                Stage::Granulate => Step::Refine,
                Stage::Blend => Step::Soften,
                Stage::Sketch => Step::Sketch,
                Stage::Values => Step::Values,
                Stage::Cel(_) => Step::Flat,
                Stage::Shade(_) => Step::Shade,
                Stage::Glow(_) => Step::Glow,
                Stage::Edges => self.edge_step(),
                Stage::Touch(_) => Step::Accents,
                Stage::Ink => Step::Lines,
                Stage::Hatch(0) => Step::BlockIn,
                Stage::Hatch(_) => Step::Refine,
            })
            .collect()
    }

    /// The step the cels' edges are cleaned in: their last one.
    fn edge_step(&self) -> Step {
        if self.opts.style == Style::Manga { Step::Flat } else { Step::Shade }
    }

    /// A new centre of interest (canvas pixels): the passes from now on put their detail there.
    pub fn set_focus(&mut self, x: f32, y: f32) {
        self.opts.focus_point = Some((x, y));
        if matches!(self.opts.style, Style::Anime | Style::Manga | Style::LineArt) {
            return;
        }
        let strength = self.opts.focus.clamp(0.0, 1.0).max(0.5);
        self.focus = focus_map(&self.reference, strength, self.opts.focus_point);
    }

    /// How many passes the painting has.
    pub fn passes(&self) -> usize {
        self.plan.len()
    }

    /// How many passes are planned so far.
    pub fn done(&self) -> usize {
        self.next
    }

    /// The next pass, planned against the canvas as it is now (`canvas`: RGBA of the whole
    /// picture, as seen, `cw`×`ch`); `None` when the painting is finished.
    pub fn next_pass(&mut self, canvas: &[u8]) -> Option<Pass> {
        let (w, h) = (self.reference.w, self.reference.h);
        if canvas.len() < w * h * 4 {
            return None;
        }
        let stage = *self.plan.get(self.next)?;
        self.next += 1;
        let canvas = Img::from_canvas(canvas, w, h);
        let mut pass = match stage {
            Stage::Ground => self.ground(),
            Stage::Paint(k) => self.paint_pass(k, &canvas),
            Stage::Accents => self.accents(&canvas),
            Stage::Pixels => self.pixels(),
            Stage::Flat(k) => self.flat_pass(k, &canvas),
            Stage::Lines => self.lines(),
            Stage::Soften => self.soften(&canvas),
            Stage::Granulate => self.granulate(&canvas),
            Stage::Blend => self.blend(&canvas),
            Stage::Sketch => self.sketch(),
            Stage::Values => self.values(&canvas),
            Stage::Hatch(k) => self.hatch(k),
            Stage::Detail => self.detail_pass(&canvas),
            Stage::Tones => self.tones(),
            Stage::Cel(k) => self.cel_pass(k, Step::Flat),
            Stage::Shade(k) => self.cel_pass(k, Step::Shade),
            Stage::Glow(k) => self.glow(k, &canvas),
            Stage::Edges | Stage::Touch(_) | Stage::Ink => {
                let (w, h, _) = cel::small(self.reference.w, self.reference.h);
                let small = canvas.shrink(w, h);
                self.cels();
                let (strokes, size) = match (self.cels.as_deref(), stage) {
                    (Some(c), Stage::Touch(k)) => c.0.touches(k, &small, &self.opts),
                    (Some(c), Stage::Ink) if matches!(self.opts.style, Style::Manga | Style::LineArt) => c.0.outline(&self.opts),
                    (Some(c), Stage::Ink) => c.0.ink(&small, &self.opts),
                    (Some(c), _) => c.0.edges(&small),
                    _ => (Vec::new(), 1.0),
                };
                let step = match stage {
                    Stage::Edges => self.edge_step(),
                    Stage::Ink => Step::Lines,
                    _ => Step::Accents,
                };
                self.full_size(Pass { fine: true, blend: 1.0, step, kind: ToolKind::Pencil, size, density: 1.0, strokes })
            }
        };
        pass.blend = self.opts.blend.clamp(0.0, 4.0);
        Some(pass)
    }

    /// The picture taken apart into cels, when first asked for.
    fn cels(&mut self) -> &cel::Cels {
        let (reference, opts) = (&self.reference, &self.opts);
        &self
            .cels
            .get_or_insert_with(|| {
                let (w, h, _) = cel::small(reference.w, reference.h);
                let small = reference.shrink(w, h);
                Box::new((if matches!(opts.style, Style::Manga | Style::LineArt) { cel::Cels::manga(small, opts) } else { cel::Cels::new(small, opts) }, Vec::new()))
            })
            .0
    }

    /// Anime: one brush size of the flat colours or of the shadows.
    fn cel_pass(&mut self, k: usize, step: Step) -> Pass {
        self.cels();
        let mut pass = Pass { fine: false, blend: 1.0, step, kind: ToolKind::Pencil, size: 1.0, density: 1.0, strokes: Vec::new() };
        if let Some(c) = self.cels.as_deref_mut() {
            if k == 0 {
                c.1 = if step == Step::Flat { c.0.flats() } else { c.0.shades() };
            }
            pass.size = c.0.radii[k] * 2.0;
            pass.strokes = std::mem::take(&mut c.1[k]);
        }
        self.full_size(pass)
    }

    /// A pass planned on the smaller picture (`cel::small`), as big as the canvas.
    fn full_size(&self, mut pass: Pass) -> Pass {
        let f = cel::small(self.reference.w, self.reference.h).2;
        if f > 1.0 {
            pass.size *= f;
            for p in pass.strokes.iter_mut().flat_map(|s| &mut s.points) {
                p.x *= f;
                p.y *= f;
            }
        }
        pass
    }

    /// Anime: airbrush where the picture, seen softly, is not yet the flat colours: a blush, the
    /// light in hair, a sky's gradient. Only inside an area, clear of its edges, so they stay hard.
    fn glow(&mut self, k: usize, canvas: &Img) -> Pass {
        let (w, h, _) = cel::small(self.reference.w, self.reference.h);
        let r = (w.max(h) as f32 / [14.0, 28.0, 60.0, 130.0][k]).max(3.0);
        let mut pass = Pass { fine: false, blend: 1.0, step: Step::Glow, kind: ToolKind::AirBrush, size: r * 2.0, density: 0.3, strokes: Vec::new() };
        let gap = r * 0.4;
        let places = self.scatter(w as f32, h as f32, gap);
        let c = self.cels();
        let near = (r * 0.35).round().max(1.0) as usize;
        let (want, have) = (c.clean.blur(near), canvas.shrink(w, h).blur(near));
        let grad = want.gradient();
        for (x, y) in places {
            let i = (y as usize).min(h - 1) * w + (x as usize).min(w - 1);
            let off = dist(want.px[i], have.px[i]);
            // a flat colour stays flat but for what is plainly soft in it, as a blush
            let least = if c.soft(i) { 0.008 } else if k < 3 { 0.03 } else { 1.0 };
            if c.room[i] < r * 0.8 || !(least..0.3).contains(&off) {
                continue;
            }
            // a short stroke along the shading, not across it
            let [gx, gy] = grad[i];
            let g = gx.hypot(gy);
            let (dx, dy) = if g > 1e-5 { (-gy / g, gx / g) } else { (1.0, 0.0) };
            let points = [-1.0f32, 0.0, 1.0].iter().map(|t| InputPoint { x: x + dx * t * r * 0.5, y: y + dy * t * r * 0.5, pressure: 1.0 }).collect();
            pass.strokes.push(PlannedStroke { points, rgb: to_rgb(want.px[i]) });
        }
        self.full_size(pass)
    }

    /// Soften: a smudging brush drawn along the forms where the eye does not go, so edges
    /// there are lost in the paint and the centre of interest keeps its hard ones.
    /// Watercolour granulation: over every wash, a thin glaze of its own colour, deepened, that
    /// the paper's texture lets only into its hollows (the brush's grain, `Pass::stroke`).
    fn granulate(&mut self, canvas: &Img) -> Pass {
        let (w, h) = (canvas.w as f32, canvas.h as f32);
        let r = (w.max(h) / 45.0).max(4.0);
        let mut strokes = Vec::new();
        let mut y = r * 0.5;
        while y < h {
            let mut x = r * 0.5;
            while x < w {
                let (jx, jy) = ((x + self.rng.s() * r * 0.4).clamp(0.0, w - 1.0), (y + self.rng.s() * r * 0.4).clamp(0.0, h - 1.0));
                let c = canvas.at(jx, jy);
                // bare paper has no pigment to settle
                if luma(c) < 0.9 {
                    let c = [c[0] * 0.8, c[1] * 0.78, c[2] * 0.84];
                    let a = self.slant + self.rng.s() * 0.3;
                    let pts = [(jx, jy), (jx + a.cos() * r * 1.2, jy + a.sin() * r * 1.2)];
                    strokes.push(PlannedStroke { points: pressure_along(&pts, r), rgb: to_rgb(c) });
                }
                x += r * 1.3;
            }
            y += r * 1.3;
        }
        Pass { fine: false, blend: 1.0, step: Step::Refine, kind: ToolKind::Pencil, size: r * 2.4, density: 0.45, strokes }
    }

    /// Pencil hatching, layer `k`: parallel lines at the layer's angle, drawn only where the
    /// picture is darker than the layer's threshold; the darkest tones get all four layers
    /// crossing. A line breaks where the tone lightens and wobbles a little, as a hand's does.
    fn hatch(&mut self, k: usize) -> Pass {
        let (w, h) = (self.reference.w as f32, self.reference.h as f32);
        let detail = self.opts.detail.clamp(0.0, 1.0);
        let gap = (w.max(h) / (95.0 + 75.0 * detail) * self.opts.brush_scale.clamp(0.3, 3.0)).max(2.5);
        let seen = self.reference.blur((gap * 0.6).round() as usize);
        // Lu et al.'s tone: a pencil drawing is mostly bright paper; the picture's lightness is
        // pushed up, so only the real darks gather many layers
        let coloured = self.opts.colors == ColorMode::Full;
        let dark = |c: [f32; 3]| {
            let d = (1.0 - luma(c)).powf(1.35);
            // coloured pencils lay a light colour too: its strength counts as tone
            if coloured {
                let chroma = c.iter().copied().fold(0.0f32, f32::max) - c.iter().copied().fold(1.0f32, f32::min);
                d.max(chroma * 0.75)
            } else {
                d
            }
        };
        // the picture's own range of tone spread over the layers (Lu et al. match the tone's
        // histogram): a dark photograph still keeps its lights and only its darkest crossed
        let mut tones: Vec<f32> = seen.px.iter().step_by(7).map(|c| dark(*c)).collect();
        tones.sort_by(f32::total_cmp);
        let at = |q: f32| tones.get(((tones.len().max(1) - 1) as f32 * q) as usize).copied().unwrap_or(0.0);
        let (lo, hi) = (at(0.04), at(0.98).max(at(0.04) + 0.15));
        let dark = |c: [f32; 3]| ((dark(c) - lo) / (hi - lo)).clamp(0.0, 1.0) * 0.95;
        let thresholds = [0.12, 0.35, 0.58, 0.8];
        let angles = [45.0f32, -45.0, 0.0, 70.0];
        let th = thresholds[k.min(3)];
        let a = (angles[k.min(3)] + self.slant.to_degrees() * 0.5).to_radians();
        let (dx, dy) = (a.cos(), a.sin());
        let (nx, ny) = (-dy, dx);
        let colour = |c: [f32; 3]| -> [f32; 3] {
            if self.opts.colors == ColorMode::Full {
                // coloured pencils: the tone's own colour, each layer a little deeper
                let f = 0.92 - 0.1 * k as f32;
                [c[0] * f, c[1] * f, c[2] * f]
            } else {
                [0.3, 0.3, 0.32]
            }
        };
        let reach = w.hypot(h) * 0.5;
        let (cx, cy) = (w * 0.5, h * 0.5);
        let step = gap * 0.5;
        let mut strokes = Vec::new();
        let mut off = -reach + self.rng.f() * gap;
        while off < reach {
            let mut run: Vec<(f32, f32)> = Vec::new();
            let mut col = [0.0f32; 3];
            let mut t = -reach;
            let wobble = self.rng.s() * gap * 0.15;
            while t <= reach + step {
                let (x, y) = (cx + dx * t + nx * (off + wobble), cy + dy * t + ny * (off + wobble));
                let inside = x >= 0.0 && y >= 0.0 && x < w && y < h;
                let c = if inside { seen.at(x, y) } else { [1.0; 3] };
                // the threshold dithers a little along the line, so layers end raggedly
                // coloured pencils: a clear colour gets its first layer however light it is
                let tinted = k == 0 && coloured && c.iter().copied().fold(0.0f32, f32::max) - c.iter().copied().fold(1.0f32, f32::min) > 0.15;
                let on = inside && (tinted || dark(c) > th + self.rng.s() * 0.02);
                if on {
                    if run.is_empty() {
                        col = [0.0; 3];
                    }
                    run.push((x, y));
                    let cc = colour(c);
                    for i in 0..3 {
                        col[i] += cc[i];
                    }
                }
                // a hand lifts after a while, too
                if (!on || run.len() as f32 * step > gap * 18.0) && !run.is_empty() {
                    if run.len() >= 2 {
                        let n = run.len() as f32;
                        let rgb = to_rgb(col.map(|v| v / n));
                        strokes.push(PlannedStroke { points: pressure_along(&run, gap), rgb });
                    }
                    run.clear();
                }
                t += step;
            }
            off += gap * (1.0 + self.rng.s() * 0.12);
        }
        let step = if k == 0 { Step::BlockIn } else { Step::Refine };
        Pass { fine: false, blend: 1.0, step, kind: ToolKind::Pencil, size: gap * 0.5, density: 0.7, strokes }
    }

    /// Blending the block-in (after the stroke reconstruction work that models paint laid flat,
    /// then smudged): short drags along the forms, only in smooth places, never across an
    /// edge or out of the area they start in; the finest drawing and the centre of interest
    /// keep their crisp paint.
    fn blend(&mut self, canvas: &Img) -> Pass {
        let r = self.radii.get(1).copied().unwrap_or(8.0);
        let seen = self.reference.blur((r * 0.5).round() as usize);
        let grad = seen.gradient();
        let (w, h) = (seen.w, seen.h);
        let mut strokes = Vec::new();
        let grid = r * 1.3;
        let mut y = grid * 0.5;
        while y < h as f32 {
            let mut x = grid * 0.5;
            while x < w as f32 {
                let jx = (x + self.rng.s() * grid * 0.4).clamp(0.0, w as f32 - 1.0);
                let jy = (y + self.rng.s() * grid * 0.4).clamp(0.0, h as f32 - 1.0);
                let i = jy as usize * w + jx as usize;
                let edge = grad[i][0].hypot(grad[i][1]);
                if self.fine[i] < 0.35 && edge < 0.02 && self.focus_at(jx, jy) < 0.85 {
                    if let Some(mut s) = self.curved_stroke(jx, jy, r, &seen, &grad, canvas, 0.0) {
                        // cut where the drag would leave its area
                        let home = self.region_at(jx, jy).0;
                        if let Some(cut) = s.points.iter().position(|p| self.region_at(p.x, p.y).0 != home) {
                            s.points.truncate(cut);
                        }
                        if s.points.len() >= 2 {
                            strokes.push(s);
                        }
                    }
                }
                x += grid;
            }
            y += grid;
        }
        Pass { fine: false, blend: 1.0, step: Step::Soften, kind: ToolKind::Smudge, size: r * 1.8, density: 0.5, strokes }
    }

    fn soften(&mut self, canvas: &Img) -> Pass {
        let r = self.radii.get(1).or(self.radii.first()).copied().unwrap_or(8.0);
        let seen = self.reference.blur((r * 0.5).round() as usize);
        let grad = seen.gradient();
        let (w, h) = (seen.w as f32, seen.h as f32);
        let mut strokes = Vec::new();
        let mut y = r * 0.5;
        while y < h {
            let mut x = r * 0.5;
            while x < w {
                let f = self.focus_at(x, y);
                if f < 0.6 && self.rng.f() < 0.8 * (1.0 - f / 0.6) {
                    let jx = (x + self.rng.s() * r * 0.5).clamp(0.0, w - 1.0);
                    let jy = (y + self.rng.s() * r * 0.5).clamp(0.0, h - 1.0);
                    if let Some(s) = self.curved_stroke(jx, jy, r, &seen, &grad, canvas, 0.0) {
                        strokes.push(s);
                    }
                }
                x += r * 1.5;
            }
            y += r * 1.5;
        }
        Pass { fine: false, blend: 1.0, step: Step::Soften, kind: ToolKind::Smudge, size: r * 2.0, density: 0.55, strokes }
    }

    /// The finest brush, only at the centre of interest and where the picture has fine drawing:
    /// eyes, a mouth, fingers, as a painter puts the last small touches where the eye goes.
    fn detail_pass(&mut self, canvas: &Img) -> Pass {
        let smallest = self.radii.last().copied().unwrap_or(3.0);
        let flat = self.poster_fine.is_some();
        let r = if flat { 1.2 } else { (smallest * 0.5).max(1.2) };
        let seen = match &self.poster_fine {
            Some(p) => p.clone(),
            None => self.reference.blur((r * 0.5).round() as usize),
        };
        let grad = seen.gradient();
        let (w, h) = (seen.w, seen.h);
        let grid = (r * 1.5).max(2.0);
        let threshold = 0.07 - 0.03 * self.opts.detail.clamp(0.0, 1.0);
        let mut strokes = Vec::new();
        let mut y = 0.0;
        while y < h as f32 {
            let mut x = 0.0;
            while x < w as f32 {
                let (cx, cy) = ((x + grid * 0.5).min(w as f32 - 1.0), (y + grid * 0.5).min(h as f32 - 1.0));
                let i = cy as usize * w + cx as usize;
                if self.focus_at(cx, cy) > 0.75 && self.fine[i] > 0.3 {
                    let (mut worst, mut at) = (0.0f32, (cx, cy));
                    let step = (grid / 3.0).max(1.0);
                    let mut yy = y;
                    while yy < (y + grid).min(h as f32) {
                        let mut xx = x;
                        while xx < (x + grid).min(w as f32) {
                            let e = dist(seen.at(xx, yy), canvas.at(xx, yy));
                            if e > worst {
                                worst = e;
                                at = (xx, yy);
                            }
                            xx += step;
                        }
                        yy += step;
                    }
                    if worst > threshold {
                        if let Some(s) = self.curved_stroke(at.0, at.1, r, &seen, &grad, canvas, if flat { 0.0 } else { 0.5 }) {
                            strokes.push(s);
                        }
                    }
                }
                x += grid;
            }
            y += grid;
        }
        let kind = match self.opts.style {
            Style::Oekaki => ToolKind::Binary,
            Style::Retro => ToolKind::PixelPen,
            Style::Anime | Style::Pencil | Style::LineArt => ToolKind::Pencil,
            Style::Watercolor => ToolKind::Water,
            _ => ToolKind::Brush,
        };
        Pass { fine: false, blend: 1.0, step: Step::Refine, kind, size: (r * 2.0).max(1.0), density: 1.0, strokes }
    }

    /// Manga screentone: a grid of dots at 45°, each as big as the grey under it is dark; none
    /// where it is white or already black.
    fn tones(&mut self) -> Pass {
        let (w, h, _) = cel::small(self.reference.w, self.reference.h);
        let detail = self.opts.detail.clamp(0.0, 1.0);
        let step = (w.max(h) as f32 / (150.0 + 80.0 * detail) * self.opts.brush_scale.clamp(0.3, 3.0)).max(3.0);
        let size = step * 0.9;
        let strokes = self
            .cels()
            .dots(step)
            .into_iter()
            .map(|(x, y, r)| {
                let pressure = (r * 2.0 / size).clamp(0.05, 1.0);
                PlannedStroke { points: vec![InputPoint { x, y, pressure }, InputPoint { x: x + 0.05, y, pressure }], rgb: to_rgb(cel::INK) }
            })
            .collect();
        self.full_size(Pass { fine: false, blend: 1.0, step: Step::Tones, kind: ToolKind::Pencil, size, density: 1.0, strokes })
    }

    /// The toned ground: broad soft strokes of a mid tone over everything. Watercolour and pencil
    /// keep the white paper and get only a faint wash of the picture's main colour.
    fn ground(&mut self) -> Pass {
        let (w, h) = (self.reference.w as f32, self.reference.h as f32);
        let (tone, density) = ground_tone(&self.opts, &self.reference).unwrap_or(([1.0; 3], 0.0));
        let size = w.max(h) / 3.0;
        let mut strokes = Vec::new();
        if density > 0.0 {
            // back and forth across the canvas, rows overlapping
            let mut y = -size * 0.2;
            let mut row = 0;
            while y < h + size * 0.3 {
                let (a, b) = if row % 2 == 0 { (-size * 0.3, w + size * 0.3) } else { (w + size * 0.3, -size * 0.3) };
                let pts: Vec<InputPoint> = (0..=24)
                    .map(|k| {
                        let t = k as f32 / 24.0;
                        InputPoint { x: a + (b - a) * t, y: y + (t * 9.0).sin() * size * 0.08, pressure: 0.9 }
                    })
                    .collect();
                strokes.push(PlannedStroke { points: pts, rgb: to_rgb(tone) });
                y += size * 0.4;
                row += 1;
            }
        }
        Pass { fine: false, blend: 1.0, step: Step::Ground, kind: ToolKind::AirBrush, size, density, strokes }
    }

    /// One paint pass with brush radius `radii[k]`.
    fn paint_pass(&mut self, k: usize, canvas: &Img) -> Pass {
        let r = self.radii[k];
        let first = k == 0;
        let detail = self.opts.detail.clamp(0.0, 1.0);
        // the reference as seen at this brush size
        let seen = self.reference.blur((r * 0.5).round() as usize);
        let grad = seen.gradient();
        // how far the painting may differ before this brush corrects it
        // freedom leaves more as it is: only big differences are corrected
        let threshold = (0.11 - 0.06 * detail) * (1.0 + 2.5 * self.opts.freedom.clamp(0.0, 1.0));
        // dots sit side by side, not on top of each other
        let grid = if self.opts.style == Style::Pointillism { r * 1.4 } else { r }.max(1.0);
        let (w, h) = (seen.w, seen.h);
        let mut strokes = Vec::new();
        let last = k + 1 == self.radii.len();
        let painterly = !matches!(self.opts.style, Style::Pointillism) && self.opts.style.painterly();
        // each area's state at this pass: how far it still is from the picture. An area that is
        // right is left alone, as a painter leaves a finished passage (no repainting it for
        // nothing); an area with no fine drawing gets no small brush
        let settled: Vec<bool> = if painterly && !first {
            let n = self.region_turn.len();
            let (mut e, mut c) = (vec![0.0f32; n], vec![0.0f32; n]);
            let step = (r * 0.5).max(2.0) as usize;
            for y in (0..h).step_by(step) {
                for x in (0..w).step_by(step) {
                    let id = self.region[y * w + x] as usize;
                    e[id] += dist(seen.at(x as f32, y as f32), canvas.at(x as f32, y as f32));
                    c[id] += 1.0;
                }
            }
            let level = k as f32 / (self.radii.len().max(2) - 1) as f32;
            (0..n).map(|i| c[i] > 0.0 && (e[i] / c[i] < threshold * 0.7 || (level > 0.5 && self.region_fine[i] < 0.12))).collect()
        } else {
            Vec::new()
        };
        // the places to look at: spread evenly but without a grid (Poisson-disc sampling), as a
        // painter's touches fall
        let spots = self.scatter(w as f32, h as f32, grid * 0.85);
        for (cx, cy) in spots {
            {
                let x0 = (cx - grid * 0.5).max(0.0);
                let y0 = (cy - grid * 0.5).max(0.0);
                // the cell's error, and where it is greatest
                let step = (grid / 4.0).max(1.0);
                let (mut sum, mut cnt, mut worst, mut at) = (0.0f32, 0.0f32, -1.0f32, (x0, y0));
                let mut y = y0;
                while y < (y0 + grid).min(h as f32) {
                    let mut x = x0;
                    while x < (x0 + grid).min(w as f32) {
                        let e = dist(seen.at(x, y), canvas.at(x, y));
                        sum += e;
                        cnt += 1.0;
                        if e > worst {
                            worst = e;
                            at = (x, y);
                        }
                        x += step;
                    }
                    y += step;
                }
                if cnt == 0.0 {
                    continue;
                }
                if !first {
                    // the smaller the brush, the nearer the centre of interest it stays; away
                    // from it the big strokes are left alone, and differences allowed are larger
                    let f = self.focus_at(at.0, at.1);
                    let level = k as f32 / (self.radii.len().max(2) - 1) as f32;
                    let reach = f + 0.35 * detail - level * 0.9 * self.opts.focus.clamp(0.0, 1.0);
                    if reach < 0.0 || sum / cnt < threshold * (1.0 + (1.0 - f) * 1.5 * self.opts.focus.clamp(0.0, 1.0)) {
                        continue;
                    }
                }
                if painterly {
                    let (id, _) = self.region_at(at.0, at.1);
                    // a finished area, and the centre of interest is not part of it
                    if settled.get(id as usize).copied().unwrap_or(false) && self.focus_at(at.0, at.1) < 0.7 {
                        continue;
                    }
                    // the form is narrower than this brush: the smaller brush comes for it (the
                    // smallest goes everywhere)
                    if !last && self.room_at(at.0, at.1) < r * 0.45 {
                        continue;
                    }
                    // thin paint away from the subject: here and there the step before shows
                    // (the ground, the drawing, the block-in), as in a painting
                    let f = self.focus_at(at.0, at.1);
                    if self.rng.f() < 0.08 * (1.0 - f) * if first { 0.5 } else { 1.0 } {
                        continue;
                    }
                }
                // a little wander, so the strokes do not stand in a grid
                let wander = if self.opts.style == Style::Pointillism { 0.6 } else { 0.3 };
                let sx = (at.0 + self.rng.s() * grid * wander).clamp(0.0, w as f32 - 1.0);
                let sy = (at.1 + self.rng.s() * grid * wander).clamp(0.0, h as f32 - 1.0);
                if let Some(s) = self.curved_stroke(sx, sy, r, &seen, &grad, canvas, 1.0) {
                    if let Some(mut s) = self.best_variant(s, r, &seen, canvas) {
                        if painterly {
                            // one decision per stroke: light, middle or shadow of its area
                            // (the finest brushes at the subject keep the exact colour)
                            if self.opts.planes && (!last || self.focus_at(s.points[0].x, s.points[0].y) < 0.6) {
                                s.rgb = to_rgb(self.plane_colour(s.points[0].x, s.points[0].y, s.rgb.map(|v| v as f32 / 255.0)));
                            }
                            self.shape_to_form(&mut s, r);
                        }
                        if s.points.len() >= 2 {
                            strokes.push(s);
                        }
                    }
                }
            }
        }
        // random order, as a painter's hand goes; in the block-in, darks first, lights last
        let mut keyed: Vec<(f32, PlannedStroke)> = strokes
            .into_iter()
            .map(|s| {
                let l = luma(s.rgb.map(|v| v as f32 / 255.0));
                let key = if first { l + self.rng.f() * 0.35 } else { self.rng.f() };
                (key, s)
            })
            .collect();
        self.order_by_region(&mut keyed);
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        let strokes = keyed.into_iter().map(|(_, s)| s).collect();
        let (kind, density) = match self.opts.style {
            Style::Oil => (if r < 2.5 { ToolKind::Pencil } else { ToolKind::Brush }, 1.0),
            // glazes: big washes thin, smaller ones stronger
            Style::Watercolor => (if r < 2.5 { ToolKind::Pencil } else { ToolKind::Water }, if first { 0.55 } else { 0.75 }),
            Style::Impressionism => (if r < 2.5 { ToolKind::Pencil } else { ToolKind::Brush }, 1.0),
            Style::Pointillism => (ToolKind::Pencil, 1.0),
            Style::Charcoal => (ToolKind::Pencil, if first { 0.45 } else { 0.7 }),
            Style::Retro => (if r >= 8.0 { ToolKind::Scatter } else { ToolKind::Binary }, 1.0),
            Style::Pencil | Style::Pixel | Style::Anime | Style::Oekaki | Style::Manga | Style::LineArt => (if first { ToolKind::AirBrush } else { ToolKind::Pencil }, if first { 0.5 } else { 0.85 }),
        };
        let size = if self.opts.style == Style::Pointillism { (r * 1.7).max(1.0) } else { (r * 2.2).max(1.0) };
        Pass { fine: false, blend: 1.0, step: if first { Step::BlockIn } else { Step::Refine }, kind, size, density, strokes }
    }

    /// A stroke from (x, y), as Hertzmann's: across the light change, bending with the form,
    /// until the colour it paints is no longer right there.
    fn curved_stroke(&mut self, x: f32, y: f32, r: f32, seen: &Img, grad: &[[f32; 2]], canvas: &Img, jitter: f32) -> Option<PlannedStroke> {
        let (w, h) = (seen.w as f32, seen.h as f32);
        let mut color = seen.at(x, y);
        // a painter's mix is never quite the colour: a touch of variation
        let jitter = jitter * self.opts.color_jitter.max(0.0);
        let v = 1.0 + self.rng.s() * 0.035 * jitter;
        color = color.map(|c| (c * v + self.rng.s() * 0.012 * jitter).clamp(0.0, 1.0));
        if matches!(self.opts.style, Style::Impressionism | Style::Pointillism) {
            // broken colour: each touch a little warmer, cooler or brighter than the next
            let hue = [self.rng.s(), self.rng.s(), self.rng.s()];
            let amount = if self.opts.style == Style::Pointillism { 0.2 } else { 0.08 };
            color = [0, 1, 2].map(|i| (color[i] + hue[i] * amount * jitter).clamp(0.0, 1.0));
        }
        if !self.mixes.is_empty() {
            // the colour as the palette can mix it
            color = nearest_mix(&self.mixes, color);
        }
        if self.opts.style == Style::Pointillism && jitter > 0.0 {
            // Seurat's divisionism: not the colour itself but purer colours that the eye mixes
            // into it; most dots the colour made purer, some its neighbours on the colour wheel,
            // and in the shadows a few of its complement, in the lights a few near white
            let base = seen.at(x, y);
            let m = (base[0] + base[1] + base[2]) / 3.0;
            let pure = base.map(|v| (m + (v - m) * 1.7).clamp(0.0, 1.0));
            let r = self.rng.f();
            color = if r < 0.55 {
                pure
            } else if r < 0.85 {
                turn_hue(pure, self.rng.s().signum() * 0.45)
            } else if luma(base) < 0.5 {
                // the complement, dark: it greys and deepens the shadow as the eye mixes it
                turn_hue(pure, std::f32::consts::PI).map(|v| v * 0.6)
            } else {
                pure.map(|v| v * 0.4 + 0.6)
            };
            if !self.mixes.is_empty() {
                color = nearest_mix(&self.mixes, color);
            }
        }
        if self.opts.style == Style::Pointillism {
            // a dot
            return Some(PlannedStroke { points: vec![InputPoint { x, y, pressure: 1.0 }, InputPoint { x: x + 0.05, y, pressure: 1.0 }], rgb: to_rgb(color) });
        }
        let len = match self.opts.style {
            Style::Pencil => 10.0,
            Style::Impressionism => 3.0,
            _ => 8.0 + (r.min(24.0) / 3.0).floor(),
        } * self.opts.stroke_length.clamp(0.1, 4.0)
            * (1.0 + self.opts.freedom.clamp(0.0, 1.0) * 0.7);
        let max_len = (len.round() as usize).max(1);
        let min_len = 2.min(max_len);
        let mut pts = vec![(x, y)];
        let (mut px, mut py) = (x, y);
        let (mut lx, mut ly) = (0.0f32, 0.0f32);
        for i in 1..=max_len {
            let here = seen.at(px, py);
            if i > min_len && dist(here, canvas.at(px, py)) < dist(here, color) {
                break;
            }
            let gi = (py as usize).min(seen.h - 1) * seen.w + (px as usize).min(seen.w - 1);
            let [gx, gy] = grad[gi];
            let mag = (gx * gx + gy * gy).sqrt();
            // across the gradient: along the edge or the contour
            let (mut dx, mut dy) = if mag > 0.004 {
                (-gy / mag, gx / mag)
            } else {
                // flat at this size: along the big form around it, or else the hand's own slant;
                // each stroke a little different, as a hand never repeats itself
                let [cx, cy] = self.coarse[gi];
                // inside a narrow form (an arm, a strand of hair, a branch): along its length,
                // as the brush follows the form rather than the picture's slant
                let room = self.room_at(px, py);
                let (rx, ry) = (self.room_at(px + r, py) - self.room_at(px - r, py), self.room_at(px, py + r) - self.room_at(px, py - r));
                let rm = (rx * rx + ry * ry).sqrt();
                let narrow = (self.reference.w.max(self.reference.h) as f32 / 40.0).max(3.0);
                if self.opts.style.painterly() && room < (r * 1.5).min(narrow) && rm > r * 0.25 {
                    let a = (-ry).atan2(rx) + self.rng.s() * 0.2;
                    (a.cos(), a.sin())
                } else {
                    // the flow along the picture's edges, or the flat area's one direction
                    let a = cy.atan2(cx) + self.rng.s() * (0.2 + self.opts.freedom.clamp(0.0, 1.0) * 1.0);
                    (a.cos(), a.sin())
                }
            };
            if i > 1 && dx * lx + dy * ly < 0.0 {
                dx = -dx;
                dy = -dy;
            }
            if i > 1 {
                // the hand turns smoothly
                let f = 0.6;
                dx = f * dx + (1.0 - f) * lx;
                dy = f * dy + (1.0 - f) * ly;
                let n = (dx * dx + dy * dy).sqrt().max(1e-6);
                dx /= n;
                dy /= n;
            }
            let (nx, ny) = (px + dx * r, py + dy * r);
            // over the edge of the canvas a little, as a painter's stroke runs off it
            if nx < -r || ny < -r || nx >= w + r || ny >= h + r {
                break;
            }
            px = nx;
            py = ny;
            lx = dx;
            ly = dy;
            pts.push((px, py));
        }
        if pts.len() < 2 {
            // a dab: a short touch in the hand's slant
            let a = self.slant;
            pts.push((x + a.cos() * r * 0.8, y + a.sin() * r * 0.8));
        }
        Some(PlannedStroke { points: pressure_along(&pts, r), rgb: to_rgb(color) })
    }

    /// Stroke planning (after the search of stroke-based rendering, e.g. Hertzmann's painting by
    /// relaxation, and the stroke optimisers of recent work, done here without a network): the
    /// stroke and a few variants of it are scored by how much nearer the picture they bring the
    /// painting under them; the best is kept, none if all would make it worse.
    fn best_variant(&mut self, s: PlannedStroke, r: f32, seen: &Img, canvas: &Img) -> Option<PlannedStroke> {
        if !self.opts.search || s.points.len() < 2 || self.opts.style == Style::Pointillism {
            return Some(s);
        }
        let colour = s.rgb.map(|v| v as f32 / 255.0);
        let path: Vec<(f32, f32)> = s.points.iter().map(|p| (p.x, p.y)).collect();
        // samples under a path: along it every half radius, across it at three places
        let samples = |pts: &[(f32, f32)]| -> Vec<(f32, f32)> {
            let mut out = Vec::new();
            let mut since = f32::MAX;
            for w in pts.windows(2) {
                let (a, b) = (w[0], w[1]);
                let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt().max(1e-4);
                since += len;
                if since < r * 0.5 {
                    continue;
                }
                since = 0.0;
                let (nx, ny) = (-(b.1 - a.1) / len, (b.0 - a.0) / len);
                for k in [-0.55f32, 0.0, 0.55] {
                    out.push((a.0 + nx * r * k, a.1 + ny * r * k));
                }
            }
            out
        };
        let inside = |p: &(f32, f32)| p.0 >= 0.0 && p.1 >= 0.0 && p.0 < seen.w as f32 && p.1 < seen.h as f32;
        let gain = |pts: &[(f32, f32)], c: [f32; 3]| -> f32 {
            samples(pts).iter().filter(|p| inside(p)).map(|&(x, y)| {
                let want = seen.at(x, y);
                dist(want, canvas.at(x, y)) - dist(want, c)
            }).sum()
        };
        // the colour that suits the whole stroke: the mean of the picture under it, keeping the
        // touch of variation the stroke's own colour had
        let under: Vec<[f32; 3]> = samples(&path).iter().filter(|p| inside(p)).map(|&(x, y)| seen.at(x, y)).collect();
        let mean = if under.is_empty() { colour } else { [0, 1, 2].map(|i| under.iter().map(|c| c[i]).sum::<f32>() / under.len() as f32) };
        let start = seen.at(path[0].0, path[0].1);
        let mut mean_c = [0, 1, 2].map(|i| (mean[i] + colour[i] - start[i]).clamp(0.0, 1.0));
        if !self.mixes.is_empty() {
            mean_c = nearest_mix(&self.mixes, mean_c);
        }
        // shapes: as planned, cut to six tenths, and turned a little either way about its start
        let turn = |pts: &[(f32, f32)], a: f32| -> Vec<(f32, f32)> {
            let (sn, cs) = a.sin_cos();
            let o = pts[0];
            pts.iter().map(|&(x, y)| (o.0 + (x - o.0) * cs - (y - o.1) * sn, o.1 + (x - o.0) * sn + (y - o.1) * cs)).collect()
        };
        let cut = |f: f32| path[..((path.len() as f32 * f).ceil() as usize).clamp(2, path.len())].to_vec();
        let shapes = [path.clone(), cut(0.6), cut(0.35), turn(&path, 0.15), turn(&path, -0.15), turn(&path, 0.4), turn(&path, -0.4)];
        let mut best: Option<(f32, usize, [f32; 3])> = None;
        for (k, sh) in shapes.iter().enumerate() {
            for c in [colour, mean_c] {
                // a longer stroke is favoured a little: one sure stroke rather than many dabs
                let g = gain(sh, c) * if matches!(k, 1 | 2) { 0.92 } else { 1.0 };
                if best.is_none_or(|b| g > b.0) {
                    best = Some((g, k, c));
                }
            }
        }
        let (g, k, c) = best?;
        if g <= 0.0 {
            return None;
        }
        if k == 0 && c == colour {
            return Some(s);
        }
        // the chosen shape keeps the planned pressure along it (by index, the shape is the same
        // number of points or a prefix)
        let points = shapes[k].iter().zip(&s.points).map(|(&(x, y), p)| InputPoint { x, y, pressure: p.pressure }).collect::<Vec<_>>();
        // a cut stroke tapers at its new end, as a hand lifts
        let points = if matches!(k, 1 | 2) { let pts: Vec<(f32, f32)> = points.iter().map(|p| (p.x, p.y)).collect(); pressure_along(&thin_out(&pts, r), r) } else { points };
        Some(PlannedStroke { points, rgb: to_rgb(c) })
    }

    /// Anime: flat colour of the posterized reference, hard edged, big brushes first; each brush
    /// only where the cels are not yet right.
    fn flat_pass(&mut self, k: usize, canvas: &Img) -> Pass {
        let r = self.radii[k];
        let Some(poster) = self.poster.clone() else { return Pass { fine: false, blend: 1.0, step: Step::Flat, kind: ToolKind::Pencil, size: 1.0, density: 1.0, strokes: Vec::new() } };
        let grad = poster.blur((r * 0.25).round() as usize).gradient();
        let (w, h) = (poster.w, poster.h);
        let grid = r.max(1.0);
        let mut strokes = Vec::new();
        let mut gy = 0.0;
        while gy < h as f32 {
            let mut gx = 0.0;
            while gx < w as f32 {
                let (mut worst, mut at) = (0.0f32, None);
                let step = (grid / 3.0).max(1.0);
                let mut y = gy;
                while y < (gy + grid).min(h as f32) {
                    let mut x = gx;
                    while x < (gx + grid).min(w as f32) {
                        let e = dist(poster.at(x, y), canvas.at(x, y));
                        if e > worst {
                            worst = e;
                            at = Some((x, y));
                        }
                        x += step;
                    }
                    y += step;
                }
                if let Some((x, y)) = at.filter(|_| worst > 0.05) {
                    if let Some(s) = self.curved_stroke(x, y, r, &poster, &grad, canvas, 0.0) {
                        strokes.push(s);
                    }
                }
                gx += grid;
            }
            gy += grid;
        }
        let mut keyed: Vec<(f32, PlannedStroke)> = strokes.into_iter().map(|s| (self.rng.f(), s)).collect();
        self.order_by_region(&mut keyed);
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        let kind = if self.opts.style == Style::Oekaki { ToolKind::Binary } else { ToolKind::Pencil };
        Pass { fine: false, blend: 1.0, step: Step::Flat, kind, size: (r * 2.0).max(1.0), density: 1.0, strokes: keyed.into_iter().map(|(_, s)| s).collect() }
    }

    /// Anime: the line art. Lines run along the borders between the flat tones (where they differ
    /// enough), dark, tapering at both ends as an inked line does.
    fn lines(&mut self) -> Pass {
        let Some(poster) = self.poster.clone() else { return Pass { fine: false, blend: 1.0, step: Step::Lines, kind: ToolKind::Pencil, size: 1.0, density: 1.0, strokes: Vec::new() } };
        let (w, h) = (poster.w, poster.h);
        let detail = self.opts.detail.clamp(0.0, 1.0);
        let width = (w.max(h) as f32 / 650.0).clamp(1.4, 5.0) * (1.15 - 0.3 * detail) * self.opts.line_width.clamp(0.1, 5.0);
        // a border pixel: its right or lower neighbour has another tone, and the picture has a
        // real edge there (not a smooth shading that the few tones cut into bands)
        let reference = self.reference.clone();
        let ridges = self.opts.style != Style::Watercolor;
        // the edge's strength in colour, not only in lightness: red against a grey of the same
        // lightness is still an edge
        let soft = reference.blur(1);
        let grad: Vec<[f32; 2]> = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                let gx = dist(soft.at(x + 1.0, y), soft.at(x - 1.0, y)) * 0.5;
                let gy = dist(soft.at(x, y + 1.0), soft.at(x, y - 1.0)) * 0.5;
                [gx, gy]
            })
            .collect();
        let mut edge = vec![false; w * h];
        let mut other = vec![[0.0f32; 3]; w * h];
        for y in 0..h {
            for x in 0..w {
                let c = poster.px[y * w + x];
                let g = grad[y * w + x];
                if g[0].hypot(g[1]) < if ridges { 0.07 } else { 0.02 } {
                    continue;
                }
                for (nx, ny) in [(x + 1, y), (x, y + 1)] {
                    if nx < w && ny < h {
                        let o = poster.px[ny * w + nx];
                        if dist(c, o) > 0.12 {
                            edge[y * w + x] = true;
                            other[y * w + x] = o;
                        }
                    }
                }
            }
        }
        // the picture's own drawn lines: thin dark ridges, darker than around them (not for
        // watercolour, whose rims are only where washes meet)
        let lum: Vec<f32> = reference.px.iter().map(|p| luma(*p)).collect();
        let around: Vec<f32> = reference.blur(3).px.iter().map(|p| luma(*p)).collect();
        for y in 1..h.saturating_sub(1) {
            for x in 1..w.saturating_sub(1) {
                let i = y * w + x;
                let l = lum[i];
                if !ridges || l > around[i] - 0.09 {
                    continue;
                }
                // the middle of the line, across it
                let ridge = (l <= lum[i - 1] && l <= lum[i + 1]) || (l <= lum[i - w] && l <= lum[i + w]);
                if ridge {
                    edge[i] = true;
                    other[i] = reference.px[i];
                }
            }
        }
        let mut paths: Vec<(Vec<(f32, f32)>, [f32; 3])> = Vec::new();
        let mut seen = vec![false; w * h];
        let min_len = (6.0 + 10.0 * (1.0 - detail)) as usize;
        for start in 0..w * h {
            if !edge[start] || seen[start] {
                continue;
            }
            seen[start] = true;
            let mut path = vec![(start % w, start / w)];
            let mut dir: (i32, i32) = (0, 0);
            loop {
                let (cx, cy) = *path.last().unwrap_or(&(0, 0));
                // the next border pixel, keeping the line's direction where it can
                let mut best: Option<((usize, usize), (i32, i32), i32)> = None;
                for dy in -1i32..=1 {
                    for dx in -1i32..=1 {
                        if dx == 0 && dy == 0 {
                            continue;
                        }
                        let (nx, ny) = (cx as i32 + dx, cy as i32 + dy);
                        if nx < 0 || ny < 0 || nx >= w as i32 || ny >= h as i32 {
                            continue;
                        }
                        let i = ny as usize * w + nx as usize;
                        if edge[i] && !seen[i] {
                            let score = dx * dir.0 + dy * dir.1;
                            if best.is_none_or(|b| score > b.2) {
                                best = Some(((nx as usize, ny as usize), (dx, dy), score));
                            }
                        }
                    }
                }
                let Some((p, d, _)) = best else { break };
                seen[p.1 * w + p.0] = true;
                path.push(p);
                dir = d;
                if path.len() > 600 {
                    break;
                }
            }
            if path.len() < 3 {
                continue;
            }
            // the darker of the two tones, deepened: a coloured line, as anime inking often has
            let i = start;
            let (a, b) = (poster.px[i], other[i]);
            let base = if luma(a) < luma(b) { a } else { b };
            let ink = if self.opts.style == Style::Watercolor {
                // the wash's own colour, deepened: pigment gathered at its drying edge
                [base[0] * 0.72, base[1] * 0.7, base[2] * 0.76]
            } else if self.opts.style == Style::Pencil {
                // graphite, or for coloured pencils the colour, deep
                if self.opts.colors == ColorMode::Full { [base[0] * 0.45, base[1] * 0.42, base[2] * 0.45] } else { [0.22, 0.22, 0.24] }
            } else if self.opts.style == Style::Oekaki {
                // a plain black pen
                [0.06, 0.05, 0.07]
            } else {
                [base[0] * 0.28 + 0.03, base[1] * 0.25 + 0.02, base[2] * 0.28 + 0.04]
            };
            paths.push((path.iter().map(|&(x, y)| (x as f32 + 0.5, y as f32 + 0.5)).collect(), ink));
        }
        // the traced bits joined into whole lines, as one pen stroke would draw them
        let paths = join_lines(paths, (w.max(h) as f32 / 250.0).clamp(3.0, 8.0));
        let mut strokes = Vec::new();
        for (path, ink) in paths {
            if path.len() < min_len {
                continue;
            }
            let pts = smooth_line(&path);
            let points = pressure_along(&pts, width);
            strokes.push(PlannedStroke { points, rgb: to_rgb(ink) });
        }
        // oekaki: an even pen of a few pixels, aliased
        let (kind, width) = if self.opts.style == Style::Oekaki { (ToolKind::Binary, (w.max(h) as f32 / 450.0).clamp(2.0, 6.0).round() * self.opts.line_width.clamp(0.3, 4.0)) } else { (ToolKind::Pencil, width) };
        if self.opts.style == Style::Pencil {
            // a pencil line: thin, a little grey, pressing harder along its middle
            return Pass { fine: false, blend: 1.0, step: Step::Lines, kind: ToolKind::Pencil, size: width * 0.85, density: 0.8, strokes };
        }
        if self.opts.style == Style::Watercolor {
            // a soft, thin, see-through rim, not a drawn line
            return Pass { fine: false, blend: 1.0, step: Step::Lines, kind: ToolKind::Pencil, size: width * 1.6, density: 0.4, strokes };
        }
        Pass { fine: false, blend: 1.0, step: Step::Lines, kind, size: width, density: 1.0, strokes }
    }

    /// Pixel art: the picture on a coarse grid in a small palette; edges get a darker pixel, as
    /// pixel artists outline. Each row is painted in runs of one colour with a square brush.
    fn pixels(&mut self) -> Pass {
        let (w, h) = (self.reference.w, self.reference.h);
        let detail = self.opts.detail.clamp(0.0, 1.0);
        let across = (40.0 + detail * 120.0) / self.opts.brush_scale.clamp(0.2, 4.0);
        let cell = (w.max(h) as f32 / across).floor().max(2.0);
        let (gw, gh) = ((w as f32 / cell).ceil() as usize, (h as f32 / cell).ceil() as usize);
        // each cell's colour: the average of the reference under it
        let mut cells = vec![[0.0f32; 3]; gw * gh];
        for gy in 0..gh {
            for gx in 0..gw {
                let mut sum = [0.0f32; 3];
                let mut n = 0.0;
                for j in 0..4 {
                    for i in 0..4 {
                        let c = self.reference.at((gx as f32 + (i as f32 + 0.5) / 4.0) * cell, (gy as f32 + (j as f32 + 0.5) / 4.0) * cell);
                        for k in 0..3 {
                            sum[k] += c[k];
                        }
                        n += 1.0;
                    }
                }
                cells[gy * gw + gx] = sum.map(|v| v / n);
            }
        }
        let colours = if self.opts.palette > 0 { self.opts.palette } else { (6.0 + detail * 18.0) as usize };
        let palette = kmeans(&cells, colours);
        let mut idx: Vec<usize> = cells.iter().map(|c| nearest(&palette, *c)).collect();
        // outlines: the darker side of a strong edge takes a darker colour of the palette
        let lum: Vec<f32> = idx.iter().map(|&i| luma(palette[i])).collect();
        let mut out = idx.clone();
        for gy in 0..gh {
            for gx in 0..gw {
                let i = gy * gw + gx;
                let mut edge = false;
                for (dx, dy) in [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)] {
                    let (nx, ny) = (gx as i32 + dx, gy as i32 + dy);
                    if nx >= 0 && ny >= 0 && (nx as usize) < gw && (ny as usize) < gh {
                        let j = ny as usize * gw + nx as usize;
                        if lum[j] - lum[i] > 0.22 {
                            edge = true;
                        }
                    }
                }
                if edge && self.opts.edges {
                    out[i] = nearest(&palette, palette[idx[i]].map(|v| v * 0.55));
                }
            }
        }
        idx = out;
        // soft shades between two colours of the palette are dithered; edges stay clean
        if self.dither != Dither::None && palette.len() > 1 {
            const BAYER: [[f32; 4]; 4] = [[0.0, 8.0, 2.0, 10.0], [12.0, 4.0, 14.0, 6.0], [3.0, 11.0, 1.0, 9.0], [15.0, 7.0, 13.0, 5.0]];
            let flat = idx.clone();
            for gy in 0..gh {
                for gx in 0..gw {
                    let i = gy * gw + gx;
                    let c = cells[i];
                    // an outline, or a cell at the edge of a shape
                    let soft = nearest(&palette, c) == flat[i]
                        && [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].iter().all(|(dx, dy)| {
                            let (nx, ny) = (gx as i32 + dx, gy as i32 + dy);
                            nx < 0 || ny < 0 || nx as usize >= gw || ny as usize >= gh || dist(cells[ny as usize * gw + nx as usize], c) < 0.09
                        });
                    if !soft {
                        continue;
                    }
                    let a = palette[flat[i]];
                    // the colour on the other side: how far along the way to it the cell lies
                    let other = (0..palette.len()).filter(|&k| k != flat[i]).filter_map(|k| {
                        let d = [0, 1, 2].map(|n| palette[k][n] - a[n]);
                        let len = d.iter().map(|v| v * v).sum::<f32>();
                        // colours far apart make noise, not a shade
                        if !(1e-5..0.05).contains(&len) {
                            return None;
                        }
                        let t = (0..3).map(|n| (c[n] - a[n]) * d[n]).sum::<f32>() / len;
                        let off = dist([0, 1, 2].map(|n| a[n] + d[n] * t), c);
                        // a colour off to the side would speckle, not shade
                        (t > 0.12 && off < 0.35 * len.sqrt()).then_some((k, t, off))
                    });
                    let Some((k, t, _)) = other.min_by(|p, q| p.2.total_cmp(&q.2)) else { continue };
                    let on = match &self.dither {
                        Dither::Pattern { w, on } if *w > 0 && !on.is_empty() => t > 0.2 && on[(gy % (on.len() / w).max(1)) * w + gx % w],
                        _ => t > (BAYER[gy % 4][gx % 4] + 0.5) / 16.0,
                    };
                    if on {
                        idx[i] = k;
                    }
                }
            }
        }
        let mut strokes = Vec::new();
        for gy in 0..gh {
            let y = (gy as f32 + 0.5) * cell;
            let mut gx = 0;
            while gx < gw {
                let c = idx[gy * gw + gx];
                let mut end = gx;
                while end + 1 < gw && idx[gy * gw + end + 1] == c {
                    end += 1;
                }
                let (x0, x1) = ((gx as f32 + 0.5) * cell, (end as f32 + 0.5) * cell);
                let n = ((x1 - x0) / (cell * 0.5)).ceil().max(1.0) as usize;
                let points = (0..=n).map(|k| InputPoint { x: x0 + (x1 - x0) * k as f32 / n as f32, y, pressure: 1.0 }).collect();
                strokes.push(PlannedStroke { points, rgb: to_rgb(palette[c]) });
                gx = end + 1;
            }
        }
        Pass { fine: false, blend: 1.0, step: Step::Pixels, kind: ToolKind::Pencil, size: cell + 1.0, density: 1.0, strokes }
    }

    /// Half the form's width at a point (`room_map`).
    fn room_at(&self, x: f32, y: f32) -> f32 {
        let (w, h) = (self.reference.w, self.reference.h);
        self.room[(y.max(0.0) as usize).min(h - 1) * w + (x.max(0.0) as usize).min(w - 1)]
    }

    /// A stroke fitted to the form it is in: it narrows where the form narrows (the brush
    /// pressed less), and on the subject it stops at the edge of its area, so the subject's
    /// edges are found and sharp; away from it the stroke may run over and the edge is lost.
    fn shape_to_form(&self, s: &mut PlannedStroke, r: f32) {
        let start = s.points[0];
        let (home, _) = self.region_at(start.x, start.y);
        let found = self.focus_at(start.x, start.y) > 0.45;
        if found {
            if let Some(cut) = s.points.iter().position(|p| self.region_at(p.x, p.y).0 != home && self.room_at(p.x, p.y) < 1.5) {
                s.points.truncate(cut.max(1));
                if s.points.len() < 2 {
                    // a single touch: a short dab where it started
                    let p = s.points[0];
                    s.points.push(InputPoint { x: p.x + 0.3, y: p.y, pressure: p.pressure });
                }
            }
        }
        for p in s.points.iter_mut() {
            // the brush as wide as the form: pressure is its width
            let fit = (self.room_at(p.x, p.y) * 2.4 / r).clamp(0.5, 1.0);
            p.pressure = (p.pressure * fit).clamp(0.05, 1.0);
        }
    }

    /// Points spread evenly over w×h, none nearer than `gap` to another, no grid (Bridson's
    /// Poisson-disc sampling).
    fn scatter(&mut self, w: f32, h: f32, gap: f32) -> Vec<(f32, f32)> {
        let gap = gap.max(0.75);
        let cell = gap / std::f32::consts::SQRT_2;
        let (gw, gh) = ((w / cell).ceil() as usize + 1, (h / cell).ceil() as usize + 1);
        let mut grid = vec![u32::MAX; gw * gh];
        let mut pts: Vec<(f32, f32)> = Vec::new();
        let mut active: Vec<usize> = Vec::new();
        let at = |p: (f32, f32)| ((p.0 / cell) as usize).min(gw - 1) + ((p.1 / cell) as usize).min(gh - 1) * gw;
        let first = (self.rng.f() * w, self.rng.f() * h);
        grid[at(first)] = 0;
        pts.push(first);
        active.push(0);
        while !active.is_empty() {
            let k = ((self.rng.f() * active.len() as f32) as usize).min(active.len() - 1);
            let base = pts[active[k]];
            let mut placed = false;
            for _ in 0..12 {
                let a = self.rng.f() * std::f32::consts::TAU;
                let d = gap * (1.0 + self.rng.f());
                let q = (base.0 + a.cos() * d, base.1 + a.sin() * d);
                if q.0 < 0.0 || q.1 < 0.0 || q.0 >= w || q.1 >= h {
                    continue;
                }
                let (qx, qy) = ((q.0 / cell) as isize, (q.1 / cell) as isize);
                let mut ok = true;
                'near: for yy in (qy - 2).max(0)..=(qy + 2).min(gh as isize - 1) {
                    for xx in (qx - 2).max(0)..=(qx + 2).min(gw as isize - 1) {
                        let i = grid[yy as usize * gw + xx as usize];
                        if i != u32::MAX {
                            let o = pts[i as usize];
                            if (o.0 - q.0).powi(2) + (o.1 - q.1).powi(2) < gap * gap {
                                ok = false;
                                break 'near;
                            }
                        }
                    }
                }
                if ok {
                    grid[at(q)] = pts.len() as u32;
                    active.push(pts.len());
                    pts.push(q);
                    placed = true;
                    break;
                }
            }
            if !placed {
                active.swap_remove(k);
            }
        }
        pts
    }

    /// The lines of movement: for each main form (the biggest areas, the subject's first), one
    /// long line along its length through its middle, gently bowed, light and thin.
    fn gesture_lines(&mut self, size: f32) -> Vec<PlannedStroke> {
        let (w, h) = (self.reference.w, self.reference.h);
        let n = self.region_turn.len();
        // each area's moments: count, mean, spread, and how much it matters
        let mut m = vec![[0.0f64; 6]; n];
        for y in (0..h).step_by(2) {
            for x in (0..w).step_by(2) {
                let i = y * w + x;
                let a = &mut m[self.region[i] as usize];
                let (fx, fy) = (x as f64, y as f64);
                a[0] += 1.0;
                a[1] += fx;
                a[2] += fy;
                a[3] += fx * fx;
                a[4] += fy * fy;
                a[5] += fx * fy;
            }
        }
        let mut focus = vec![0.0f32; n];
        for (i, &id) in self.region.iter().enumerate().step_by(7) {
            focus[id as usize] += self.focus[i];
        }
        let total = (w * h) as f64 / 4.0;
        let mut forms: Vec<(f32, usize)> = (0..n)
            .filter(|&i| m[i][0] > total / 150.0 && m[i][0] < total * 0.45)
            .filter_map(|i| {
                // the subject's forms only: a sky or a wall has no pose
                let f = focus[i] / (m[i][0] as f32 * 4.0 / 7.0).max(1.0);
                (f > 0.35).then(|| ((m[i][0] as f32).sqrt() * f, i))
            })
            .collect();
        forms.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut out = Vec::new();
        for &(_, i) in forms.iter().take(5) {
            let c = m[i][0];
            let (mx, my) = (m[i][1] / c, m[i][2] / c);
            let (vxx, vyy, vxy) = (m[i][3] / c - mx * mx, m[i][4] / c - my * my, m[i][5] / c - mx * my);
            // the long axis and its spread
            let tr = vxx + vyy;
            let det = vxx * vyy - vxy * vxy;
            let l1 = tr / 2.0 + ((tr * tr / 4.0 - det).max(0.0)).sqrt();
            let l2 = (tr - l1).max(0.0);
            if l1 < l2 * 1.4 {
                // round: no clear direction of movement
                continue;
            }
            let a = (2.0 * vxy).atan2(vxx - vyy) / 2.0;
            let (dx, dy) = (a.cos() as f32, a.sin() as f32);
            // the line runs through the form, not past it: shortened until most of it is inside
            let mut half = ((l1.sqrt() * 1.5) as f32).min(w.max(h) as f32 * 0.22);
            let inside = |half: f32| {
                (0..=12)
                    .filter(|k| {
                        let t = *k as f32 / 12.0 * 2.0 - 1.0;
                        let (x, y) = (mx as f32 + dx * half * t, my as f32 + dy * half * t);
                        x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h && self.region[y as usize * w + x as usize] as usize == i
                    })
                    .count()
            };
            let mut tries = 0;
            while inside(half) < 10 && tries < 4 {
                half *= 0.7;
                tries += 1;
            }
            if inside(half) < 10 || half < 8.0 {
                continue;
            }
            let bow = self.rng.s() * 0.12 * half;
            let pts: Vec<(f32, f32)> = (0..=16)
                .map(|k| {
                    let t = k as f32 / 16.0 * 2.0 - 1.0;
                    let off = bow * (1.0 - t * t);
                    (mx as f32 + dx * half * t - dy * off, my as f32 + dy * half * t + dx * off)
                })
                .collect();
            let mut s = PlannedStroke { points: pressure_along(&pts, size.max(1.0)), rgb: [0; 3] };
            for p in s.points.iter_mut() {
                p.pressure = (p.pressure * 0.45).clamp(0.05, 1.0);
            }
            out.push(s);
        }
        out
    }

    /// The colour of a stroke decided as a painter decides it: the light, middle or shadow
    /// tone of its area, whichever its own colour is nearest in lightness, with a little of its
    /// own colour kept.
    fn plane_colour(&self, x: f32, y: f32, c: [f32; 3]) -> [f32; 3] {
        let (id, _) = self.region_at(x, y);
        let Some((tones, cut)) = self.region_tones.get(id as usize) else { return c };
        let l = luma(c);
        let t = if l < cut[0] { tones[0] } else if l < cut[1] { tones[1] } else { tones[2] };
        let out = [0, 1, 2].map(|i| (t[i] * 0.65 + c[i] * 0.35).clamp(0.0, 1.0));
        if self.mixes.is_empty() { out } else { nearest_mix(&self.mixes, out) }
    }

    /// The value study: the picture in four tones of one brown, laid thin with the biggest
    /// brush, darks first; the lightest tone is the ground's own (left as it is).
    fn values(&mut self, canvas: &Img) -> Pass {
        let r = self.radii[0];
        let seen = self.reference.blur((r * 0.5).round() as usize);
        let (w, h) = (seen.w, seen.h);
        let mut ls: Vec<f32> = seen.px.iter().step_by(5).map(|&p| luma(p)).collect();
        ls.sort_by(|a, b| a.total_cmp(b));
        let q = |f: f32| ls[((ls.len() - 1) as f32 * f) as usize];
        let cuts = [q(0.25), q(0.5), q(0.75)];
        let browns = [[0.2f32, 0.14, 0.1], [0.38, 0.28, 0.2], [0.58, 0.47, 0.36], [0.78, 0.69, 0.57]];
        let level = |p: [f32; 3]| cuts.iter().filter(|&&c| luma(p) >= c).count();
        let study = Img { w, h, px: seen.px.iter().map(|&p| browns[level(p)]).collect() };
        // directions from the picture's own light, not the study's flat steps
        let grad = seen.gradient();
        let grid = r.max(1.0);
        let mut keyed = Vec::new();
        let mut y = grid * 0.5;
        while y < h as f32 {
            let mut x = grid * 0.5;
            while x < w as f32 {
                let (sx, sy) = ((x + self.rng.s() * grid * 0.3).clamp(0.0, w as f32 - 1.0), (y + self.rng.s() * grid * 0.3).clamp(0.0, h as f32 - 1.0));
                let lv = level(seen.at(sx, sy));
                // the lightest tone: the ground stays
                if lv < 3 && dist(study.at(sx, sy), canvas.at(sx, sy)) > 0.05 {
                    if let Some(mut s) = self.curved_stroke(sx, sy, r, &study, &grad, canvas, 0.0) {
                        s.rgb = to_rgb(browns[lv]);
                        keyed.push((lv as f32 + self.rng.f() * 0.5, s));
                    }
                }
                x += grid;
            }
            y += grid;
        }
        keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
        // a broad soft brush, scrubbed in: masses, not strands
        Pass { fine: false, blend: 1.0, step: Step::Values, kind: ToolKind::AirBrush, size: r * 2.0, density: 0.7, strokes: keyed.into_iter().map(|(_, s)| s).collect() }
    }

    /// The underdrawing: the outlines of the big shapes (the picture posterized coarsely) and
    /// of the figures, light thin lines in a warm brown or graphite, a little firmer where the
    /// shape is clear; drawn on the toned ground, under all the paint.
    fn sketch(&mut self) -> Pass {
        let detail = self.opts.detail.clamp(0.0, 1.0);
        let coarse = posterize(&self.reference, (detail * 0.35).min(0.3), 0).0;
        // the line tracer, as for anime contours, on the coarse shapes
        let saved_style = self.opts.style;
        let saved_poster = self.poster.replace(coarse);
        self.opts.style = Style::Anime;
        let mut pass = self.lines();
        self.opts.style = saved_style;
        self.poster = saved_poster;
        let ink: [u8; 3] = if saved_style == Style::Watercolor { [112, 112, 120] } else { [108, 82, 64] };
        for s in pass.strokes.iter_mut() {
            s.rgb = ink;
            // a searching line: light, now and then pressed where the shape is sure
            let sure = 0.55 + 0.45 * self.rng.f();
            for p in s.points.iter_mut() {
                p.pressure = (p.pressure * sure).clamp(0.05, 1.0);
            }
        }
        // before the outlines, as a draughtsman starts: a few quick lines of movement along
        // each main form's length (its pose), long, light and gently curved
        let mut gesture = self.gesture_lines(pass.size);
        for s in gesture.iter_mut() {
            s.rgb = ink;
        }
        gesture.append(&mut pass.strokes);
        pass.strokes = gesture;
        pass.step = Step::Sketch;
        pass.kind = ToolKind::Pencil;
        pass.size = (pass.size * 0.8).max(1.0);
        pass.density = 0.55;
        pass
    }

    /// The area at a point and its turn (0 first … 1 last).
    fn region_at(&self, x: f32, y: f32) -> (u32, f32) {
        let (w, h) = (self.reference.w, self.reference.h);
        let id = self.region[(y.max(0.0) as usize).min(h - 1) * w + (x.max(0.0) as usize).min(w - 1)];
        (id, self.region_turn.get(id as usize).copied().unwrap_or(1.0))
    }

    /// A pass's strokes in the order areas are painted, each area's strokes keeping `key`'s
    /// order among themselves.
    fn order_by_region(&self, keyed: &mut [(f32, PlannedStroke)]) {
        if !self.opts.by_region {
            return;
        }
        for (k, s) in keyed.iter_mut() {
            let p = s.points[0];
            // turns step by whole numbers; the stroke's own key (0..~1.4) stays inside its area
            *k = (self.region_at(p.x, p.y).1 * 24.0).floor() + *k / 1.5;
        }
    }

    fn focus_at(&self, x: f32, y: f32) -> f32 {
        let (w, h) = (self.reference.w, self.reference.h);
        self.focus[(y.max(0.0) as usize).min(h - 1) * w + (x.max(0.0) as usize).min(w - 1)]
    }

    /// Accents: thin strokes along the strong edges where the painting still differs.
    fn accents(&mut self, canvas: &Img) -> Pass {
        let sharp = self.reference.blur(1);
        let grad = sharp.gradient();
        let (w, h) = (sharp.w, sharp.h);
        let r = match self.opts.style {
            Style::Pencil => 1.0,
            _ => 1.4,
        };
        let grid = 3.0f32;
        let threshold = 0.10 - 0.04 * self.opts.detail.clamp(0.0, 1.0);
        let mut strokes = Vec::new();
        let mut y = 0.0;
        while y < h as f32 {
            let mut x = 0.0;
            while x < w as f32 {
                let gi = (y as usize) * w + x as usize;
                let [gx, gy] = grad[gi];
                let edge = (gx * gx + gy * gy).sqrt();
                // found edges only where the eye goes; elsewhere they stay lost in the paint
                let f = self.focus_at(x, y);
                let wanted = 1.0 - self.opts.focus.clamp(0.0, 1.0) * (1.0 - f).powf(0.7) * 1.1;
                if edge > 0.06 && dist(sharp.at(x, y), canvas.at(x, y)) > threshold && self.rng.f() < 0.6 * wanted.max(0.0) {
                    if let Some(s) = self.curved_stroke(x, y, r * 2.0, &sharp, &grad, canvas, 1.0) {
                        strokes.push(s);
                    }
                }
                x += grid;
            }
            y += grid;
        }
        // oil and impressionism touch their accents in with a small brush, not a drawn line
        let (kind, size) = match self.opts.style {
            Style::Oil | Style::Impressionism => (ToolKind::Brush, (r * 2.0).max(self.radii.last().copied().unwrap_or(3.0) * 1.6)),
            _ => (ToolKind::Pencil, r * 2.0),
        };
        Pass { fine: false, blend: 1.0, step: Step::Accents, kind, size, density: 0.9, strokes }
    }
}

impl Pass {
    /// The brush for this pass, set up as a painter would hold it: the kind's own brush with the
    /// pass's size and density; for oil a flat brush whose edge turns with the stroke, mixing a
    /// little with the paint already on the canvas.
    pub fn brush(&self, style: Style) -> paint_brush::Brush {
        let mut b = self.kind.new_brush();
        b.params.size = self.size;
        b.params.density = self.density;
        b.params.size_by_pressure = true;
        match (style, self.kind) {
            (Style::Oil, ToolKind::Brush) => {
                // pressure is the stroke's width (fitted to the form, `shape_to_form`)
                b.params.min_size = 0.3;
                b.params.hardness = 0.75;
                b.grain.tip_ratio = 0.42;
                b.grain.tip_follow = true;
                // a flat tip's dabs close together, or its edge shows each one
                b.params.spacing = 0.06;
                if let Some(m) = b.params.mix.as_mut() {
                    m.blending = (0.15 * self.blend).min(1.0);
                    m.persistence = 0.6;
                    m.pigment = true;
                }
            }
            (Style::Impressionism, ToolKind::Brush) => {
                // a loaded flat brush: short thick touches, little blending
                b.params.min_size = 0.35;
                b.params.hardness = 0.85;
                b.grain.tip_ratio = 0.55;
                b.grain.tip_follow = true;
                b.params.spacing = 0.06;
                if let Some(m) = b.params.mix.as_mut() {
                    m.blending = (0.05 * self.blend).min(1.0);
                    m.persistence = 0.8;
                    m.pigment = true;
                }
            }
            (Style::Pointillism, _) => {
                b.params.size_by_pressure = false;
                b.params.density_by_pressure = false;
                b.params.hardness = 0.85;
                b.params.min_size = 1.0;
            }
            (Style::Watercolor, ToolKind::Water) => {
                b.params.min_size = 0.3;
                b.params.hardness = 0.5;
                // glazes over glazes mix as pigment do
                if let Some(m) = b.params.mix.as_mut() {
                    m.pigment = true;
                }
            }
            (Style::Watercolor, ToolKind::Pencil) if self.step == Step::Lines => {
                b.params.hardness = 0.3;
                b.params.min_size = 0.5;
                b.params.density_by_pressure = true;
                b.params.min_density = 0.3;
            }
            (Style::Anime, ToolKind::AirBrush) => {
                b.params.size_by_pressure = false;
                b.params.density_by_pressure = false;
                b.params.hardness = 0.0;
                b.params.min_size = 1.0;
            }
            (_, ToolKind::AirBrush) => {
                b.params.hardness = 0.0;
                b.params.min_size = 0.8;
            }
            (Style::Pixel, _) => {
                // a square of one colour, the same size everywhere
                b.params.size_by_pressure = false;
                b.params.density_by_pressure = false;
                b.params.hardness = 1.0;
                b.params.min_size = 1.0;
                b.params.spacing = 0.1;
            }
            (Style::Manga, _) if self.step == Step::Tones => {
                // screentone: a round dot whose size is the pen's pressure, black at one touch
                b.params.sharpness = 1.0;
                b.params.amplify = 1.0;
                b.params.size_by_pressure = true;
                b.params.density_by_pressure = false;
                b.params.hardness = 1.0;
                b.params.min_size = 0.0;
            }
            (Style::Anime | Style::Manga | Style::LineArt, _) if self.step == Step::Lines || self.fine => {
                // an inking pen: thin at both ends, full in the middle
                b.params.min_size = 0.15;
                b.params.hardness = 1.0;
                b.params.density_by_pressure = false;
            }
            (Style::Oekaki, _) => {
                // a drawing board's pen: even, hard, the same size all along
                b.params.size_by_pressure = false;
                b.params.density_by_pressure = false;
                b.params.hardness = 1.0;
                b.params.min_size = 1.0;
            }
            (Style::Retro, ToolKind::Scatter) => {
                // spray can: random hard dots inside the brush circle
                b.params.min_size = 1.0;
                b.params.spacing = 0.05;
                b.params.binary = true;
                b.params.size_by_pressure = false;
                if let Some(sc) = b.params.scatter.as_mut() {
                    sc.scaling = 0.06;
                    sc.absolute_size = true;
                    sc.scattering = 1.0;
                    sc.count = 10;
                    sc.count_jitter = 0.4;
                    sc.int_position = true;
                }
            }
            (Style::Retro, ToolKind::PixelPen) => {
                b.params.size_by_pressure = false;
                b.params.hardness = 1.0;
                b.params.min_size = 1.0;
                b.pixel_perfect = true;
            }
            (Style::Retro, _) => {
                // hard aliased binary pen
                b.params.size_by_pressure = false;
                b.params.density_by_pressure = false;
                b.params.hardness = 1.0;
                b.params.min_size = 1.0;
            }
            (Style::Anime | Style::Manga, _) => {
                // cels: hard edge, even colour, no taper
                if matches!(self.step, Step::Flat | Step::Shade) {
                    // covering at once, as cel paint does: a short dab leaves nothing bare
                    b.params.sharpness = 1.0;
                    b.params.amplify = 1.0;
                }
                b.params.size_by_pressure = false;
                b.params.density_by_pressure = false;
                b.params.hardness = 1.0;
                b.params.min_size = 1.0;
            }
            (_, ToolKind::Pencil) => {
                b.params.min_size = 0.4;
                b.params.density_by_pressure = true;
                b.params.min_density = 0.5;
            }
            _ => {}
        }
        b
    }

    /// A stroke of this pass's brush, ready for points (`paint_core::Stroke::add_point`). Pixel
    /// art's brush has a square tip.
    /// The stroke for one planned stroke: as `stroke`, and for oil and impressionism the old
    /// rule "thin to thick" — darks thin and see-through, lights thick and covering; with
    /// `impasto`, the light strokes also lie thick (their height, pressed by the pen).
    pub fn stroke_for(&self, style: Style, s: &PlannedStroke, impasto: bool) -> paint_core::Stroke {
        let mut st = self.stroke(style);
        if matches!(style, Style::Oil | Style::Impressionism) && self.kind == ToolKind::Brush && matches!(self.step, Step::BlockIn | Step::Refine | Step::Accents) {
            let l = luma(s.rgb.map(|v| v as f32 / 255.0));
            st.params.density = (st.params.density * (0.7 + 0.3 * l)).clamp(0.05, 1.0);
            if impasto {
                let layer = if self.step == Step::BlockIn { 0.5 } else { 1.0 };
                st.params.thickness = ((0.06 + 0.8 * l.powf(1.6)) * layer).clamp(0.0, 1.0);
            }
        }
        st
    }

    pub fn stroke(&self, style: Style) -> paint_core::Stroke {
        let mut brush = self.brush(style);
        if matches!(style, Style::Oil | Style::Impressionism) && self.kind == ToolKind::Brush {
            // the hairs draw streaks themselves: the dabs can stand further apart
            brush.params.spacing = 0.15;
        }
        let mut st = brush.stroke(None);
        if style == Style::Pixel {
            let square = paint_core::Stamp { width: 8, height: 8, alpha: vec![255; 64], color: None };
            st.set_grain(Some(paint_core::stroke::Grain {
                blot: None,
                texture: None,
                paper: false,
                by_min_density: false,
                bristle: None,
                tip: Some(paint_core::Tip { stamp: std::sync::Arc::new(square), angle: 0.0, ratio: 1.0, follow: false, more: Vec::new(), random: false }),
            }));
        }
        if style == Style::Watercolor && self.kind == ToolKind::Pencil && self.step == Step::Refine && self.size >= 8.0 {
            // granulation: pigment only in the hollows (the texture turned over)
            st.set_grain(Some(paint_core::stroke::Grain {
                blot: None,
                texture: Some((cold_press(), 1.0, 100)),
                paper: true,
                by_min_density: false,
                bristle: None,
                tip: None,
            }));
        }
        if style == Style::Pencil && self.kind == ToolKind::Pencil {
            // graphite catches on the paper's tooth and skips its hollows
            st.set_grain(Some(paint_core::stroke::Grain {
                blot: None,
                texture: Some((cold_press(), 0.35, 50)),
                paper: false,
                by_min_density: false,
                bristle: None,
                tip: None,
            }));
        }
        if style == Style::Watercolor && self.kind == ToolKind::Water {
            // the paper's tooth: pigment settles in its hollows (granulation)
            st.set_grain(Some(paint_core::stroke::Grain {
                blot: None,
                texture: Some((cold_press(), 0.8, 100)),
                paper: false,
                by_min_density: false,
                bristle: None,
                tip: None,
            }));
        }
        if matches!(style, Style::Oil | Style::Impressionism) && self.kind == ToolKind::Brush {
            // a hog-hair brush: its hairs leave streaks in each stroke, the mark of real paint
            st.set_grain(Some(paint_core::stroke::Grain {
                blot: None,
                texture: None,
                paper: false,
                by_min_density: false,
                bristle: Some(paint_core::stroke::Bristle { hairs: hog_hairs(), hair_size: 0.45, hair_min: 0.6, randomize: 0.15, direction: 1 }),
                tip: None,
            }));
        }
        if style == Style::Retro && self.kind == ToolKind::Binary && matches!(self.step, Step::BlockIn | Step::Refine) {
            st.set_grain(Some(paint_core::stroke::Grain {
                blot: None,
                texture: Some((retro_dither(), 1.0, 50)),
                paper: false,
                by_min_density: false,
                bristle: None,
                tip: None,
            }));
        }
        st
    }
}

/// The hairs of a flat hog-hair brush: a band across the stroke, unevenly spaced, as a worn
/// brush's are (positions in -1..1 of the brush, the band across x).
fn hog_hairs() -> std::sync::Arc<Vec<(f32, f32)>> {
    static HAIRS: std::sync::OnceLock<std::sync::Arc<Vec<(f32, f32)>>> = std::sync::OnceLock::new();
    HAIRS
        .get_or_init(|| {
            let mut rng = Rng(0x5eed_b1a5_7e11_0001);
            let hairs = (0..14)
                .map(|i| {
                    let x = (i as f32 / 13.0) * 1.9 - 0.95 + rng.s() * 0.05;
                    (x, rng.s() * 0.28)
                })
                .collect();
            std::sync::Arc::new(hairs)
        })
        .clone()
}

/// The reference as the options want it: contrast, saturation (impressionism a little more
/// vivid of its own), grey or sepia.
fn adjust(img: &mut Img, opts: &Options) {
    let n = img.px.len().max(1) as f32;
    let mean = img.px.iter().fold([0.0f32; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]).map(|v| v / n);
    for p in &mut img.px {
        let l = luma(*p);
        *p = match opts.harmony {
            Harmony::Original => *p,
            Harmony::Warm => [p[0] * 1.07 + 0.03 * l, p[1] * 1.0 + 0.01, p[2] * 0.86],
            Harmony::Cool => [p[0] * 0.88, p[1] * 0.98 + 0.01, p[2] * 1.08 + 0.03 * (1.0 - l)],
            Harmony::Vivid => {
                // lights a little warmer, shadows toward the complement of the picture's colour
                let lp = l - 0.5;
                let comp = [1.0 - mean[0], 1.0 - mean[1], 1.0 - mean[2]];
                let shade = (0.5 - l).max(0.0) * 0.5;
                let c = [p[0] + lp.max(0.0) * 0.08, p[1], p[2] - lp.max(0.0) * 0.05];
                let c = [0, 1, 2].map(|i| c[i] + (comp[i] * l.max(0.08) - c[i]) * shade);
                let lc = luma(c);
                c.map(|v| lc + (v - lc) * 1.35)
            }
        }
        .map(|v| v.clamp(0.0, 1.0));
    }
    let contrast = opts.contrast.clamp(0.2, 3.0);
    let sat = opts.saturation.clamp(0.0, 3.0) * if opts.style == Style::Impressionism { 1.25 } else { 1.0 };
    for p in &mut img.px {
        let mut c = p.map(|v| (v - 0.5) * contrast + 0.5);
        let l = luma(c);
        c = c.map(|v| l + (v - l) * sat);
        let l = luma(c).clamp(0.0, 1.0);
        c = match opts.colors {
            ColorMode::Full => c,
            ColorMode::Gray => [l; 3],
            ColorMode::Sepia => [l * 1.07 + 0.03, l * 0.92 + 0.02, l * 0.72],
        };
        *p = c.map(|v| v.clamp(0.0, 1.0));
    }
}

/// The reference reinvented by `freedom` 0..1: its shapes drift (a slow, smooth warp), its
/// colours are taken to a small palette whose colours are each turned around the colour wheel a
/// little and made more vivid, as an artist free with the motif paints it.
fn reinvent(img: &Img, freedom: f32, seed: u64) -> Img {
    let (w, h) = (img.w, img.h);
    let mut rng = Rng(seed.wrapping_mul(0xA24B_AED4_963E_E407) | 1);
    // a smooth warp: random offsets on a coarse grid, interpolated
    let cells = 5usize;
    let amp = w.max(h) as f32 * 0.06 * freedom;
    let grid: Vec<[f32; 2]> = (0..(cells + 1) * (cells + 1)).map(|_| [rng.s() * amp, rng.s() * amp]).collect();
    let at = |gx: usize, gy: usize| grid[gy.min(cells) * (cells + 1) + gx.min(cells)];
    let mut px = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32 * cells as f32, y as f32 / h as f32 * cells as f32);
            let (gx, gy) = (u.floor() as usize, v.floor() as usize);
            let (fx, fy) = (u.fract(), v.fract());
            let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
            let mut d = [0.0f32; 2];
            for k in 0..2 {
                let top = at(gx, gy)[k] * (1.0 - sx) + at(gx + 1, gy)[k] * sx;
                let bottom = at(gx, gy + 1)[k] * (1.0 - sx) + at(gx + 1, gy + 1)[k] * sx;
                d[k] = top * (1.0 - sy) + bottom * sy;
            }
            px.push(img.at(x as f32 + d[0], y as f32 + d[1]));
        }
    }
    let mut out = Img { w, h, px };
    // colours: a palette, each entry turned on the wheel and made more vivid
    let palette = kmeans(&out.px, 10);
    let turned: Vec<[f32; 3]> = palette
        .iter()
        .map(|c| {
            let c = rotate_hue(*c, rng.s() * 70.0f32.to_radians() * freedom);
            let l = luma(c);
            c.map(|v| (l + (v - l) * (1.0 + 0.6 * freedom)).clamp(0.0, 1.0))
        })
        .collect();
    for p in &mut out.px {
        let i = nearest(&palette, *p);
        // the shift of its palette colour, applied to the pixel (it keeps its own shading)
        let shift = [0, 1, 2].map(|k| turned[i][k] - palette[i][k]);
        *p = [0, 1, 2].map(|k| (p[k] + shift[k] * freedom.sqrt()).clamp(0.0, 1.0));
    }
    out
}

/// `c` turned by `a` radians around the grey axis of the RGB cube.
fn rotate_hue(c: [f32; 3], a: f32) -> [f32; 3] {
    let (s, co) = a.sin_cos();
    let k = 1.0 / 3.0f32;
    let sq = k.sqrt();
    let m = [
        [co + (1.0 - co) * k, k * (1.0 - co) - sq * s, k * (1.0 - co) + sq * s],
        [k * (1.0 - co) + sq * s, co + k * (1.0 - co), k * (1.0 - co) - sq * s],
        [k * (1.0 - co) - sq * s, k * (1.0 - co) + sq * s, co + k * (1.0 - co)],
    ];
    [0, 1, 2].map(|i| (m[i][0] * c[0] + m[i][1] * c[1] + m[i][2] * c[2]).clamp(0.0, 1.0))
}

/// The ground's tone and density, or `None` when there is none.
fn ground_tone(opts: &Options, reference: &Img) -> Option<([f32; 3], f32)> {
    if !opts.style.painterly() {
        return None;
    }
    let n = reference.px.len().max(1) as f32;
    let mean = reference.px.iter().fold([0.0f32; 3], |a, p| [a[0] + p[0], a[1] + p[1], a[2] + p[2]]).map(|v| v / n);
    // an earthy mid tone, a little toward the picture's own colour
    let toned = [mean[0] * 0.45 + 0.30, mean[1] * 0.45 + 0.25, mean[2] * 0.45 + 0.19];
    match opts.ground {
        Ground::None => None,
        Ground::White => Some(([1.0; 3], 1.0)),
        Ground::Toned => Some((toned, 0.9)),
        Ground::Dark => Some(([mean[0] * 0.25 + 0.06, mean[1] * 0.25 + 0.05, mean[2] * 0.25 + 0.06], 1.0)),
        Ground::Auto => match opts.style {
            Style::Oil => Some((toned, 0.85)),
            Style::Impressionism => Some(([mean[0] * 0.2 + 0.78, mean[1] * 0.2 + 0.74, mean[2] * 0.2 + 0.64], 0.9)),
            // the gaps between dots in the picture's own average colour
            Style::Pointillism => Some((mean.map(|v| v * 0.85 + 0.08), 1.0)),
            Style::Watercolor => Some(([mean[0] * 0.3 + 0.7, mean[1] * 0.3 + 0.7, mean[2] * 0.3 + 0.7], 0.25)),
            _ => None,
        },
    }
}

/// The painter's squint: values grouped (lightness pulled toward a few steps) and colours drawn
/// toward a small palette of the picture's own, by `amount` 0..1.
fn simplify(img: &mut Img, amount: f32) {
    if amount <= 0.0 {
        return;
    }
    let steps = 9.0 - amount * 4.0;
    let palette = kmeans(&img.px, (24.0 - amount * 12.0) as usize);
    for p in &mut img.px {
        let l = luma(*p);
        let q = ((l * steps).round() / steps).clamp(0.0, 1.0);
        let lt = l + (q - l) * amount * 0.7;
        let scale = if l > 0.004 { lt / l } else { 1.0 };
        let c = p.map(|v| (v * scale).clamp(0.0, 1.0));
        let n = palette[nearest(&palette, c)];
        *p = [0, 1, 2].map(|i| c[i] + (n[i] - c[i]) * amount * 0.5);
    }
}

/// Where the eye goes: the place of most contrast and colour (found on a blurred picture),
/// falling off around it, mixed with how busy each place is. `strength` 0 makes it even.
fn focus_map(img: &Img, strength: f32, chosen: Option<(f32, f32)>) -> Vec<f32> {
    let (w, h) = (img.w, img.h);
    if strength <= 0.0 {
        return vec![1.0; w * h];
    }
    let small = img.blur((w.max(h) / 200).max(1));
    let grad = small.gradient();
    // interest: edges and saturated colour, seen from afar
    let raw: Vec<f32> = small
        .px
        .iter()
        .zip(&grad)
        .map(|(c, g)| {
            let mx = c[0].max(c[1]).max(c[2]);
            let mn = c[0].min(c[1]).min(c[2]);
            (g[0] * g[0] + g[1] * g[1]).sqrt() * 4.0 + (mx - mn) * 0.6
        })
        .collect();
    let interest = Img { w, h, px: raw.iter().map(|&v| [v; 3]).collect() }.blur((w.max(h) / 30).max(2));
    let mut busy: Vec<f32> = interest.px.iter().map(|p| p[0]).collect();
    // a face draws the eye before anything: fine drawing inside skin
    let fine = fine_map(img);
    let face_r = (w.max(h) / 25).max(3);
    let skinny = Img { w, h, px: img.px.iter().map(|c| [if skin(*c) { 1.0 } else { 0.0 }; 3]).collect() }.blur(face_r);
    let drawn = Img { w, h, px: fine.iter().map(|&v| [v; 3]).collect() }.blur(face_r);
    let face: Vec<f32> = skinny.px.iter().zip(&drawn.px).map(|(s, d)| s[0] * d[0]).collect();
    let face_top = face.iter().copied().fold(0.0f32, f32::max);
    let busy_top = busy.iter().copied().fold(1e-6f32, f32::max);
    if face_top > 0.02 {
        for (b, f) in busy.iter_mut().zip(&face) {
            *b += 1.2 * busy_top * f / face_top;
        }
    }
    let top = busy.iter().copied().fold(1e-6f32, f32::max);
    // the centre of interest: the busiest place, a little drawn toward the thirds of the picture
    let mut best = (0.0f32, w / 2, h / 2);
    for y in (0..h).step_by(4) {
        for x in (0..w).step_by(4) {
            let (fx, fy) = (x as f32 / w as f32, y as f32 / h as f32);
            let centre = 1.0 - ((fx - 0.5).powi(2) + (fy - 0.5).powi(2)).sqrt() * 0.6;
            let v = busy[y * w + x] / top * centre;
            if v > best.0 {
                best = (v, x, y);
            }
        }
    }
    if let Some((x, y)) = chosen {
        best = (1.0, (x.max(0.0) as usize).min(w - 1), (y.max(0.0) as usize).min(h - 1));
    }
    let sigma = w.max(h) as f32 * 0.28;
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let d2 = (x as f32 - best.1 as f32).powi(2) + (y as f32 - best.2 as f32).powi(2);
            let near = (-d2 / (2.0 * sigma * sigma)).exp();
            let f = (0.7 * near + 0.45 * busy[y * w + x] / top).min(1.0);
            out.push(1.0 - strength + strength * f);
        }
    }
    out
}

/// The palette entry nearest to `c`.
fn nearest(palette: &[[f32; 3]], c: [f32; 3]) -> usize {
    let mut best = (0, f32::MAX);
    for (i, p) in palette.iter().enumerate() {
        let d = (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2);
        if d < best.1 {
            best = (i, d);
        }
    }
    best.0
}

/// A palette of `k` colours for `px` (k-means; starting from colours spread over the lightness).
fn kmeans(px: &[[f32; 3]], k: usize) -> Vec<[f32; 3]> {
    let step = (px.len() / 6000).max(1);
    let sample: Vec<[f32; 3]> = px.iter().step_by(step).copied().collect();
    if sample.is_empty() {
        return vec![[0.5; 3]];
    }
    let mut sorted = sample.clone();
    sorted.sort_by(|a, b| luma(*a).total_cmp(&luma(*b)));
    let k = k.clamp(1, sorted.len());
    let mut centers: Vec<[f32; 3]> = (0..k).map(|i| sorted[(i * (sorted.len() - 1)) / (k - 1).max(1)]).collect();
    for _ in 0..12 {
        let mut sum = vec![[0.0f32; 4]; k];
        for c in &sample {
            let i = nearest(&centers, *c);
            for j in 0..3 {
                sum[i][j] += c[j];
            }
            sum[i][3] += 1.0;
        }
        for (i, s) in sum.iter().enumerate() {
            if s[3] > 0.0 {
                centers[i] = [s[0] / s[3], s[1] / s[3], s[2] / s[3]];
            }
        }
    }
    centers
}

fn posterize(reference: &Img, detail: f32, colours: usize) -> (Img, Img) {
    let (w, h) = (reference.w, reference.h);
    let smooth = reference.blur(((w.max(h) as f32) / 500.0).round().max(1.0) as usize);
    // colour counts more than lightness: a yellow and a white of the same lightness stay apart
    const CHROMA: f32 = 2.2;
    let lift = |c: [f32; 3]| {
        let l = luma(c);
        c.map(|v| l + (v - l) * CHROMA)
    };
    let drop = |c: [f32; 3]| {
        let l = luma(c);
        c.map(|v| (l + (v - l) / CHROMA).clamp(0.0, 1.0))
    };
    let lifted: Vec<[f32; 3]> = smooth.px.iter().map(|c| lift(*c)).collect();
    let centres = kmeans(&lifted, if colours > 0 { colours.min(32) } else { (7.0 + detail * 13.0) as usize });
    let idx: Vec<u8> = lifted.iter().map(|c| nearest(&centres, *c) as u8).collect();
    let palette: Vec<[f32; 3]> = centres.iter().map(|c| drop(*c)).collect();
    // the most common tone around each pixel (5×5)
    let mut out = idx.clone();
    let r = 2i32;
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut count = [0u8; 32];
            for dy in -r..=r {
                for dx in -r..=r {
                    let (nx, ny) = ((x + dx).clamp(0, w as i32 - 1), (y + dy).clamp(0, h as i32 - 1));
                    let v = idx[ny as usize * w + nx as usize] as usize;
                    count[v.min(31)] += 1;
                }
            }
            let best = count.iter().enumerate().max_by_key(|(_, c)| **c).map_or(0, |(i, _)| i);
            out[y as usize * w + x as usize] = best as u8;
        }
    }
    let shade = |tones: &[u8]| Img { w, h, px: tones.iter().map(|&k| palette[k as usize]).collect() };
    (shade(&out), shade(&idx))
}

/// One's own sketch, coloured: the dark lines stay, and the colours scribbled between them
/// spread out until they meet a line or another colour (after LazyBrush, Sýkora et al. 2009:
/// the boundary between colours goes along the lines). A small gap in a line does not let a
/// colour run out: crossing near a line costs nearly as much as crossing it. Where no colour
/// reaches without crossing a line, it stays paper white. RGBA in, RGBA out, the same size.
pub fn colour_sketch(rgba: &[u8], w: usize, h: usize) -> Vec<u8> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let n = w * h;
    if rgba.len() < n * 4 || n == 0 {
        return rgba.to_vec();
    }
    let px: Vec<[f32; 3]> = (0..n)
        .map(|i| {
            let a = rgba[i * 4 + 3] as f32 / 255.0;
            // transparent is paper
            [0, 1, 2].map(|k| rgba[i * 4 + k] as f32 / 255.0 * a + (1.0 - a))
        })
        .collect();
    let chroma = |c: [f32; 3]| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
    // how much each pixel is line: dark and uncoloured
    let ink: Vec<f32> = px.iter().map(|c| if chroma(*c) < 0.2 { ((0.6 - luma(*c)) / 0.4).clamp(0.0, 1.0) } else { 0.0 }).collect();
    // ... and near a line: the ink spread a few pixels, so a gap of up to twice that still counts
    let reach = (w.max(h) / 120).clamp(3, 10) as i32;
    let mut wall = ink.clone();
    for (r, keep) in [(1i32, 0.95f32), (reach, 0.8)] {
        let src = wall.clone();
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let mut m = src[(y * w as i32 + x) as usize];
                for dy in -r..=r {
                    for dx in -r..=r {
                        let (nx, ny) = (x + dx, y + dy);
                        if nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32 {
                            m = m.max(src[(ny * w as i32 + nx) as usize] * keep);
                        }
                    }
                }
                wall[(y * w as i32 + x) as usize] = m;
            }
        }
    }
    // the scribbles: coloured, or a grey that is neither paper nor line
    let mut colour: Vec<Option<[f32; 3]>> = vec![None; n];
    // cost: walls crossed first (×1000), then distance
    let mut cost = vec![u32::MAX; n];
    // how much real line the cheapest way here crosses (paper beyond a line stays paper)
    let mut crossed = vec![0.0f32; n];
    let mut heap = BinaryHeap::new();
    for i in 0..n {
        let c = px[i];
        if ink[i] < 0.3 && (chroma(c) > 0.1 || luma(c) < 0.88) {
            colour[i] = Some(c);
            cost[i] = 0;
            heap.push(Reverse((0u32, i as u32)));
        }
    }
    while let Some(Reverse((d, i))) = heap.pop() {
        let i = i as usize;
        if d > cost[i] {
            continue;
        }
        let (x, y) = (i % w, i / w);
        for (nx, ny) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
            if nx < w && ny < h {
                let j = ny * w + nx;
                let nd = d + 1 + (wall[j] * 1000.0) as u32;
                if nd < cost[j] {
                    cost[j] = nd;
                    colour[j] = colour[i];
                    crossed[j] = crossed[i] + ink[j];
                    heap.push(Reverse((nd, j as u32)));
                }
            }
        }
    }
    let mut out = vec![255u8; n * 4];
    for i in 0..n {
        // a line keeps its own colour; a place reached only over a line stays paper
        let c = if ink[i] > 0.5 {
            px[i]
        } else if crossed[i] > 2.0 || colour[i].is_none() {
            [1.0; 3]
        } else {
            let f = colour[i].unwrap_or([1.0; 3]);
            // the line's soft edge over the fill
            let k = ink[i];
            [0, 1, 2].map(|j| f[j] + (px[i][j] - f[j]) * k)
        };
        out[i * 4..i * 4 + 3].copy_from_slice(&to_rgb(c));
    }
    out
}

/// Cold-pressed watercolour paper: a tileable, bumpy grey texture (value noise, three octaves),
/// made once.
fn cold_press() -> std::sync::Arc<paint_core::paper::PaperTexture> {
    static PAPER: std::sync::OnceLock<std::sync::Arc<paint_core::paper::PaperTexture>> = std::sync::OnceLock::new();
    PAPER
        .get_or_init(|| {
            const N: usize = 256;
            let mut rng = Rng(0x5EED_0F_FA9E5);
            let mut v = vec![0.0f32; N * N];
            for (cell, amp) in [(32usize, 0.55f32), (12, 0.3), (5, 0.15)] {
                let g = N / cell;
                let grid: Vec<f32> = (0..g * g).map(|_| rng.f()).collect();
                let at = |x: usize, y: usize| grid[(y % g) * g + (x % g)];
                for y in 0..N {
                    for x in 0..N {
                        let (fx, fy) = (x as f32 / cell as f32, y as f32 / cell as f32);
                        let (x0, y0) = (fx as usize, fy as usize);
                        let (tx, ty) = (fx - x0 as f32, fy - y0 as f32);
                        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
                        let a = at(x0, y0) + (at(x0 + 1, y0) - at(x0, y0)) * sx;
                        let b = at(x0, y0 + 1) + (at(x0 + 1, y0 + 1) - at(x0, y0 + 1)) * sx;
                        v[y * N + x] += (a + (b - a) * sy) * amp;
                    }
                }
            }
            // mostly the paper's top (white: paint stays), its hollows darker (less paint takes)
            let gray = v.iter().map(|x| ((0.78 + (x - 0.5) * 1.9).clamp(0.0, 1.0) * 255.0) as u8).collect();
            std::sync::Arc::new(paint_core::paper::PaperTexture { width: N, height: N, gray })
        })
        .clone()
}

/// A Bayer 4×4 ordered dither pattern, tiled, for retro screentone.
fn retro_dither() -> std::sync::Arc<paint_core::paper::PaperTexture> {
    static DITHER: std::sync::OnceLock<std::sync::Arc<paint_core::paper::PaperTexture>> = std::sync::OnceLock::new();
    DITHER
        .get_or_init(|| {
            const BAYER: [[u8; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
            const N: usize = 64;
            let gray: Vec<u8> = (0..N * N)
                .map(|i| {
                    let (x, y) = (i % N, i / N);
                    let threshold = BAYER[y % 4][x % 4];
                    if threshold < 8 { 255 } else { 0 }
                })
                .collect();
            std::sync::Arc::new(paint_core::paper::PaperTexture { width: N, height: N, gray })
        })
        .clone()
}

/// Where the picture has fine drawing (eyes, a mouth, strands of hair, fingers), 0..1, and
/// most of all where that drawing sits in skin: a face.
fn fine_map(img: &Img) -> Vec<f32> {
    let (w, h) = (img.w, img.h);
    let near = img.blur(1);
    let r = (w.max(h) / 150).max(2);
    let small: Vec<f32> = img.px.iter().zip(&near.px).map(|(a, b)| (luma(*a) - luma(*b)).abs()).collect();
    let fine = Img { w, h, px: small.iter().map(|&v| [v; 3]).collect() }.blur(r);
    let top = fine.px.iter().map(|p| p[0]).fold(1e-6f32, f32::max);
    fine.px.iter().map(|p| (p[0] / top).min(1.0)).collect()
}

/// Skin, roughly: warm, light to mid, not too saturated (anime skin is pale, photo skin deeper).
fn skin(c: [f32; 3]) -> bool {
    let l = luma(c);
    c[0] >= c[1] && c[1] >= c[2] * 0.85 && c[0] - c[2] > 0.04 && c[0] - c[2] < 0.5 && (0.3..0.97).contains(&l)
}

/// Joins lines whose ends meet (within `gap` pixels) and run on in the same direction, into one.
fn join_lines(mut paths: Vec<(Vec<(f32, f32)>, [f32; 3])>, gap: f32) -> Vec<(Vec<(f32, f32)>, [f32; 3])> {
    // the direction a line leaves at its end, looking a few points back
    fn heading(p: &[(f32, f32)]) -> (f32, f32) {
        let n = p.len();
        let a = p[n.saturating_sub(6)];
        let b = p[n - 1];
        let l = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt().max(1e-3);
        ((b.0 - a.0) / l, (b.1 - a.1) / l)
    }
    loop {
        let mut joined = false;
        let mut i = 0;
        while i < paths.len() {
            let mut best: Option<(usize, bool, f32)> = None;
            let end = *paths[i].0.last().unwrap_or(&(0.0, 0.0));
            let dir = heading(&paths[i].0);
            for j in 0..paths.len() {
                if j == i {
                    continue;
                }
                let q = &paths[j].0;
                // join to j's start (as is) or to its end (j reversed)
                for (rev, at, next) in [(false, q[0], q[q.len().min(6) - 1]), (true, q[q.len() - 1], q[q.len().saturating_sub(6)])] {
                    let d = ((at.0 - end.0).powi(2) + (at.1 - end.1).powi(2)).sqrt();
                    if d > gap {
                        continue;
                    }
                    let l = ((next.0 - at.0).powi(2) + (next.1 - at.1).powi(2)).sqrt().max(1e-3);
                    let on = ((next.0 - at.0) / l * dir.0 + (next.1 - at.1) / l * dir.1).max(-1.0);
                    if on < 0.4 {
                        continue;
                    }
                    let score = d - on * gap;
                    if best.is_none_or(|b| score < b.2) {
                        best = Some((j, rev, score));
                    }
                }
            }
            if let Some((j, rev, _)) = best {
                let (mut other, _) = paths.remove(j);
                if rev {
                    other.reverse();
                }
                let i2 = if j < i { i - 1 } else { i };
                paths[i2].0.extend(other);
                joined = true;
                i = i2;
            } else {
                i += 1;
            }
        }
        if !joined {
            break;
        }
    }
    paths
}

/// A traced pixel path made smooth: its stair steps averaged away, then thinned to every third
/// point.
fn smooth_line(path: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let n = path.len();
    let mut out: Vec<(f32, f32)> = (0..n)
        .map(|i| {
            let (a, b) = (i.saturating_sub(2), (i + 2).min(n - 1));
            let k = (b - a + 1) as f32;
            let (sx, sy) = path[a..=b].iter().fold((0.0, 0.0), |s, p| (s.0 + p.0, s.1 + p.1));
            (sx / k, sy / k)
        })
        .step_by(3)
        .collect();
    if let Some(l) = path.last() {
        out.push(*l);
    }
    out
}

/// The picture's areas, as a painter sees them: colours found by k-means on the softened
/// picture, each connected patch of one colour an area. Each area's turn (0..1): big areas
/// first, and those far from the centre of interest before those near it (background before
/// subject, after region-by-region painting order as in recent stroke-ordering work).
/// The directions strokes take where the brush finds no edge of its own: the edge tangent flow
/// (Kang, Lee and Chui, 2007), the tangent to the light's edges carried smoothly from the
/// strong edges into the flat places, the stronger edge leading; in a flat area (a sky, a
/// wall) one direction for the whole area, its own if it has one, else the hand's slant, as a
/// painter lays a sky with strokes all one way rather than in rings around each cloud.
fn flow_field(reference: &Img, region: &[u32], n: usize, slant: f32) -> Vec<[f32; 2]> {
    let (w, h) = (reference.w, reference.h);
    // worked out small (at most 256 across), then read at each pixel
    let s = (w.max(h) as f32 / 256.0).max(1.0);
    let (sw, sh) = (((w as f32 / s).ceil() as usize).max(2), ((h as f32 / s).ceil() as usize).max(2));
    let soft = reference.blur((s * 1.5).round().max(1.0) as usize);
    let small = Img { w: sw, h: sh, px: (0..sw * sh).map(|i| soft.at((i % sw) as f32 * s, (i / sw) as f32 * s)).collect() };
    let grad = small.gradient();
    let mag: Vec<f32> = grad.iter().map(|g| (g[0] * g[0] + g[1] * g[1]).sqrt()).collect();
    let top = mag.iter().cloned().fold(1e-6f32, f32::max);
    let gm: Vec<f32> = mag.iter().map(|m| m / top).collect();
    let mut t: Vec<[f32; 2]> = grad.iter().zip(&mag).map(|(g, &m)| if m > 1e-6 { [-g[1] / m, g[0] / m] } else { [slant.cos(), slant.sin()] }).collect();
    let rad = 4isize;
    for _ in 0..3 {
        let mut next = t.clone();
        for y in 0..sh as isize {
            for x in 0..sw as isize {
                let i = y as usize * sw + x as usize;
                let (tx, ty) = (t[i][0], t[i][1]);
                let mut acc = [0.0f32; 2];
                for dy in -rad..=rad {
                    for dx in -rad..=rad {
                        if dx * dx + dy * dy > rad * rad {
                            continue;
                        }
                        let (xx, yy) = (x + dx, y + dy);
                        if xx < 0 || yy < 0 || xx >= sw as isize || yy >= sh as isize {
                            continue;
                        }
                        let j = yy as usize * sw + xx as usize;
                        let dot = tx * t[j][0] + ty * t[j][1];
                        let wm = (1.0 + (gm[j] - gm[i]).tanh()) * 0.5;
                        let k = dot.signum() * wm * dot.abs();
                        acc[0] += k * t[j][0];
                        acc[1] += k * t[j][1];
                    }
                }
                let l = (acc[0] * acc[0] + acc[1] * acc[1]).sqrt();
                if l > 1e-6 {
                    next[i] = [acc[0] / l, acc[1] / l];
                }
            }
        }
        t = next;
    }
    // each area's own direction (the edge strength weighted mean of its doubled angles) and
    // how much edge it has
    let mut acc = vec![[0.0f32; 4]; n];
    for y in 0..h {
        for x in 0..w {
            let id = region[y * w + x] as usize;
            let i = ((y as f32 / s) as usize).min(sh - 1) * sw + ((x as f32 / s) as usize).min(sw - 1);
            let (c, sn) = (t[i][0] * t[i][0] - t[i][1] * t[i][1], 2.0 * t[i][0] * t[i][1]);
            let a = &mut acc[id];
            a[0] += gm[i] * c;
            a[1] += gm[i] * sn;
            a[2] += gm[i];
            a[3] += 1.0;
        }
    }
    let area: Vec<Option<[f32; 2]>> = acc
        .iter()
        .map(|a| {
            let mean = a[2] / a[3].max(1.0);
            if mean > 0.06 {
                return None;
            }
            // flat: its own direction if it has a clear one, else the hand's slant
            let coherent = (a[0] * a[0] + a[1] * a[1]).sqrt() / a[2].max(1e-6);
            let ang = if coherent > 0.3 { a[1].atan2(a[0]) / 2.0 } else { slant };
            Some([ang.cos(), ang.sin()])
        })
        .collect();
    (0..w * h)
        .map(|p| {
            let (x, y) = (p % w, p / w);
            let i = ((y as f32 / s) as usize).min(sh - 1) * sw + ((x as f32 / s) as usize).min(sw - 1);
            match area[region[p] as usize] {
                // on a real edge the edge still leads, even in a flat area
                Some(d) if gm[i] < 0.15 => d,
                _ => t[i],
            }
        })
        .collect()
}

/// Each area's shadow, middle and light: the mean colour of its darkest, middle and lightest
/// third, and the lightness where the middle and the light begin.
fn region_tones(reference: &Img, region: &[u32], n: usize) -> Vec<([[f32; 3]; 3], [f32; 2])> {
    let mut hist = vec![[0u32; 32]; n];
    for (p, &id) in reference.px.iter().zip(region) {
        hist[id as usize][((luma(*p) * 31.99) as usize).min(31)] += 1;
    }
    let cuts: Vec<[f32; 2]> = hist
        .iter()
        .map(|hg| {
            let total: u32 = hg.iter().sum();
            let mut acc = 0;
            let mut out = [1.0f32, 1.0];
            for (b, &c) in hg.iter().enumerate() {
                acc += c;
                let v = (b + 1) as f32 / 32.0;
                if out[0] == 1.0 && acc * 3 >= total {
                    out[0] = v;
                }
                if out[1] == 1.0 && acc * 3 >= total * 2 {
                    out[1] = v;
                }
            }
            out
        })
        .collect();
    let mut sum = vec![[[0.0f32; 4]; 3]; n];
    for (p, &id) in reference.px.iter().zip(region) {
        let c = cuts[id as usize];
        let l = luma(*p);
        let t = if l < c[0] { 0 } else if l < c[1] { 1 } else { 2 };
        let s = &mut sum[id as usize][t];
        s[0] += p[0];
        s[1] += p[1];
        s[2] += p[2];
        s[3] += 1.0;
    }
    sum.iter()
        .zip(&cuts)
        .map(|(s, c)| {
            // an empty third takes its neighbour's colour
            let all = [0, 1, 2].map(|i| s.iter().map(|t| t[i]).sum::<f32>() / s.iter().map(|t| t[3]).sum::<f32>().max(1.0));
            let tones = [0, 1, 2].map(|t| if s[t][3] > 0.0 { [0, 1, 2].map(|i| s[t][i] / s[t][3]) } else { all });
            (tones, *c)
        })
        .collect()
}

fn regions(reference: &Img, focus: &[f32]) -> (Vec<u32>, Vec<f32>, Vec<usize>) {
    let (w, h) = (reference.w, reference.h);
    let soft = reference.blur((w.max(h) / 160).max(1));
    let centres = kmeans(&soft.px, 8);
    let label: Vec<u8> = soft
        .px
        .iter()
        .map(|c| centres.iter().enumerate().min_by(|a, b| dist(*c, *a.1).total_cmp(&dist(*c, *b.1))).map_or(0, |(i, _)| i as u8))
        .collect();
    let mut id = vec![u32::MAX; w * h];
    let mut sizes: Vec<usize> = Vec::new();
    let mut focus_sum: Vec<f32> = Vec::new();
    let mut stack = Vec::new();
    for start in 0..w * h {
        if id[start] != u32::MAX {
            continue;
        }
        let n = sizes.len() as u32;
        let (mut size, mut f) = (0usize, 0.0f32);
        id[start] = n;
        stack.push(start);
        while let Some(i) = stack.pop() {
            size += 1;
            f += focus[i];
            let (x, y) = (i % w, i / w);
            let mut visit = |j: usize| {
                if id[j] == u32::MAX && label[j] == label[i] {
                    id[j] = n;
                    stack.push(j);
                }
            };
            if x > 0 {
                visit(i - 1);
            }
            if x + 1 < w {
                visit(i + 1);
            }
            if y > 0 {
                visit(i - w);
            }
            if y + 1 < h {
                visit(i + w);
            }
        }
        sizes.push(size);
        focus_sum.push(f / size as f32);
    }
    // the order: big and far from the focus first; specks last
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    let score = |i: usize| (sizes[i] as f32).sqrt() * (1.3 - focus_sum[i]);
    order.sort_by(|&a, &b| score(b).total_cmp(&score(a)));
    let mut turn = vec![1.0f32; sizes.len()];
    let n = order.len().max(2) as f32 - 1.0;
    for (rank, &i) in order.iter().enumerate() {
        turn[i] = rank as f32 / n;
    }
    (id, turn, sizes)
}

/// Half the form's width at each pixel: the distance (chamfer, 3-4) to the nearest edge between
/// two areas that are both bigger than a speck. Small areas (texture, noise) are no edge.
fn room_map(region: &[u32], sizes: &[usize], soft: &Img, w: usize, h: usize) -> Vec<f32> {
    let big = (w * h / 2500).max(16);
    // an edge: two big areas, and a real step in colour between them (k-means also cuts a
    // smooth gradient into bands, and those borders are no edge of a form)
    let is_big = |i: usize| sizes[region[i] as usize] >= big;
    let differ = |i: usize, j: usize| region[i] != region[j] && is_big(j) && dist(soft.px[i], soft.px[j]) > 0.06;
    const FAR: f32 = 1.0e6;
    let mut d = vec![FAR; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if !is_big(i) {
                continue;
            }
            let edge = (x + 1 < w && differ(i, i + 1)) || (y + 1 < h && differ(i, i + w)) || (x > 0 && differ(i, i - 1)) || (y > 0 && differ(i, i - w));
            if edge {
                d[i] = 0.0;
            }
        }
    }
    // two passes of the 3-4 chamfer
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut v = d[i];
            if x > 0 {
                v = v.min(d[i - 1] + 1.0);
            }
            if y > 0 {
                v = v.min(d[i - w] + 1.0);
                if x > 0 {
                    v = v.min(d[i - w - 1] + 1.414);
                }
                if x + 1 < w {
                    v = v.min(d[i - w + 1] + 1.414);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = d[i];
            if x + 1 < w {
                v = v.min(d[i + 1] + 1.0);
            }
            if y + 1 < h {
                v = v.min(d[i + w] + 1.0);
                if x + 1 < w {
                    v = v.min(d[i + w + 1] + 1.414);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + 1.414);
                }
            }
            d[i] = v;
        }
    }
    d
}

/// The colour turned `a` radians about the grey axis (its hue rotated, lightness kept).
fn turn_hue(c: [f32; 3], a: f32) -> [f32; 3] {
    let (sn, cs) = a.sin_cos();
    let k = 1.0 / 3.0f32.sqrt();
    // Rodrigues' rotation about (1,1,1)/√3
    let dot = (c[0] + c[1] + c[2]) * k;
    let cross = [k * (c[2] - c[1]), k * (c[0] - c[2]), k * (c[1] - c[0])];
    [0, 1, 2].map(|i| (c[i] * cs + cross[i] * sn + k * dot * (1.0 - cs)).clamp(0.0, 1.0))
}

/// Points of a dense path, every half radius (so `pressure_along` can lay them out again).
fn thin_out(pts: &[(f32, f32)], r: f32) -> Vec<(f32, f32)> {
    let mut out = vec![pts[0]];
    for &p in &pts[1..] {
        let l = *out.last().unwrap_or(&p);
        if ((p.0 - l.0).powi(2) + (p.1 - l.1).powi(2)).sqrt() >= r * 0.5 {
            out.push(p);
        }
    }
    if out.len() < 2 {
        out.push(*pts.last().unwrap_or(&pts[0]));
    }
    out
}

fn to_rgb(c: [f32; 3]) -> [u8; 3] {
    c.map(|v| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
}

/// Points every half radius along the path, with a pen pressure that swells in and tapers out
/// like a hand's.
fn pressure_along(pts: &[(f32, f32)], r: f32) -> Vec<InputPoint> {
    let mut dense = vec![pts[0]];
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let n = (len / (r * 0.5).max(0.75)).ceil().max(1.0) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            dense.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    let n = dense.len().max(2) as f32 - 1.0;
    dense
        .iter()
        .enumerate()
        .map(|(i, &(x, y))| {
            let t = i as f32 / n;
            let swell = (t * std::f32::consts::PI).sin();
            InputPoint { x, y, pressure: (0.55 + 0.45 * swell).clamp(0.0, 1.0) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A painting of a two-colour picture ends close to it, in the planned number of passes.
    #[test]
    fn plans_all_passes() {
        let (w, h) = (64usize, 48usize);
        let mut img = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let o = (y * w + x) * 4;
                let c = if x < w / 2 { [200, 40, 40, 255] } else { [30, 60, 200, 255] };
                img[o..o + 4].copy_from_slice(&c);
            }
        }
        let mut p = Painter::new(&img, w, h, w, h, Options::default());
        let canvas = vec![255u8; w * h * 4];
        let mut n = 0;
        while let Some(pass) = p.next_pass(&canvas) {
            n += 1;
            for s in &pass.strokes {
                assert!(s.points.len() >= 2);
            }
        }
        assert_eq!(n, p.passes());
    }

    /// Line Art is one pass of lines along a shape's edge, with nothing painted inside it, and a
    /// black shape gets its outline too.
    #[test]
    fn line_art_is_only_outlines() {
        let (w, h) = (400usize, 300usize);
        for shape in [[30u8, 160, 60, 255], [0, 0, 0, 255]] {
            let img: Vec<u8> = (0..w * h).flat_map(|i| if ((i % w) as f32 - 200.0).hypot((i / w) as f32 - 150.0) < 80.0 { shape } else { [240, 240, 240, 255] }).collect();
            let mut p = Painter::new(&img, w, h, w, h, Options { style: Style::LineArt, ..Options::default() });
            let canvas = vec![255u8; w * h * 4];
            let pass = p.next_pass(&canvas).unwrap();
            assert!(p.next_pass(&canvas).is_none());
            let points: Vec<_> = pass.strokes.iter().flat_map(|s| s.points.iter()).collect();
            assert!(!points.is_empty());
            for q in &points {
                let r = (q.x - 200.0).hypot(q.y - 150.0);
                assert!((r - 80.0).abs() < 6.0, "a line {r} px from the middle");
            }
            for k in 0..36 {
                let (s, c) = (k as f32 * 10.0).to_radians().sin_cos();
                let (x, y) = (200.0 + c * 80.0, 150.0 + s * 80.0);
                assert!(points.iter().any(|q| (q.x - x).hypot(q.y - y) < 15.0), "no line at {}°", k * 10);
            }
        }
    }

    /// Colours borrowed from a style picture leave the whites white, the lines black and flat
    /// areas flat, or an eye would melt into the skin around it.
    #[test]
    fn borrowed_colours_keep_eyes() {
        let (w, h) = (120usize, 90usize);
        let mut pic = vec![255u8; w * h * 4];
        let mut style = pic.clone();
        for y in 0..h {
            for x in 0..w {
                let o = (y * w + x) * 4;
                // skin; an eye of near-white with a black pupil; a shirt
                let eye = (30..50).contains(&x) && (20..32).contains(&y);
                let c = if eye && (38..42).contains(&x) {
                    [12, 10, 14]
                } else if eye {
                    [246 + (x % 3) as u8, 245, 247 + (y % 2) as u8]
                } else if y < 55 {
                    [236, 188, 160]
                } else {
                    [70, 110, 180]
                };
                pic[o..o + 3].copy_from_slice(&c);
                let c = if x < 50 { [190, 150, 40] } else if x < 90 { [30, 110, 90] } else { [90, 60, 30] };
                style[o..o + 3].copy_from_slice(&c);
            }
        }
        let out = borrow_colours(&pic, w, h, &style, w, h, 1.0);
        let at = |x: usize, y: usize| std::array::from_fn::<f32, 3, _>(|j| out[(y * w + x) * 4 + j] as f32 / 255.0);
        let (white, pupil, skin) = (at(33, 25), at(40, 25), at(80, 10));
        assert!(white.iter().all(|&v| v > 0.9), "white of the eye {white:?}");
        assert!(luma(pupil) < 0.12, "pupil {pupil:?}");
        assert!(luma(white) - luma(skin) > 0.15, "skin {skin:?} against white {white:?}");
        for y in 20..32 {
            for x in 30..38 {
                assert!(dist(at(x, y), white) < 0.04, "speckle at {x},{y}");
            }
        }
        // the style does show: the skin leaves its pink for the style's yellows and greens
        assert!(dist(skin, [236.0 / 255.0, 188.0 / 255.0, 160.0 / 255.0]) > 0.1, "skin {skin:?}");
    }
}

/// The look of a style picture, read as a painter would: how much fine drawing it has, how far
/// its strokes run one way, how broken its colour is. Settings to start from, not rules.
#[derive(Clone, Copy, Debug)]
pub struct StyleHints {
    pub detail: f32,
    pub stroke_length: f32,
    pub color_jitter: f32,
    pub freedom: f32,
}

/// Reads `StyleHints` from a picture (RGBA, `w`×`h`), at about 256 px across.
pub fn style_hints(rgba: &[u8], w: usize, h: usize) -> StyleHints {
    let img = Img::fit(rgba, w, h, 256.min(w).max(1), (256 * h / w.max(1)).min(h).max(1));
    let (w, h) = (img.w, img.h);
    let grad = img.gradient();
    // the structure tensor, smoothed: how much the strokes nearby run the same way (coherence)
    let mut t = Img { w, h, px: grad.iter().map(|g| [g[0] * g[0], g[0] * g[1], g[1] * g[1]]).collect() };
    t = t.blur(3);
    let (mut m_sum, mut c_sum, mut wsum) = (0.0f32, 0.0f32, 0.0f32);
    for (g, j) in grad.iter().zip(&t.px) {
        let m = g[0].hypot(g[1]);
        m_sum += m;
        let (a, b, c) = (j[0], j[1], j[2]);
        let tr = a + c;
        if tr > 1e-6 {
            let d = ((a - c).powi(2) + 4.0 * b * b).sqrt();
            c_sum += d / tr * m;
            wsum += m;
        }
    }
    let n = (w * h).max(1) as f32;
    let mean_grad = m_sum / n;
    let coherence = if wsum > 0.0 { c_sum / wsum } else { 0.5 };
    // broken colour: how far each pixel's colour strays from its neighbours' mean
    let soft = img.blur(1);
    let noise = img.px.iter().zip(&soft.px).map(|(a, b)| dist(*a, *b)).sum::<f32>() / n;
    StyleHints {
        // (calibrated on photographs, flat art and paintings: mean gradient 0.015–0.03,
        // coherence 0.65–0.9)
        detail: ((mean_grad - 0.012) / 0.025).clamp(0.2, 1.0),
        stroke_length: (0.7 + (coherence - 0.65) / 0.25 * 0.9).clamp(0.6, 1.7),
        color_jitter: (noise / 0.025).clamp(0.5, 1.6),
        freedom: ((0.85 - coherence) * 2.0).clamp(0.0, 0.5),
    }
}

/// How much of a style's colour a colour may take, 0..1: white paper, the whites of eyes and
/// highlights stay white, and black lines stay black, whatever the style picture is made of.
fn takes_colour(c: [f32; 3]) -> f32 {
    let ramp = |t: f32, a: f32, b: f32| {
        let u = ((t - a) / (b - a)).clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    let (lo, hi) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
    let white = ramp(lo, 0.68, 0.84) * (1.0 - ramp(hi - lo, 0.05, 0.12));
    (1.0 - white) * ramp(hi, 0.10, 0.28)
}

/// The reference recoloured with a style picture's colours, after Pitié, Kokaram & Dahyot's
/// iterative distribution transfer (2005, the sliced optimal transport of colour): the colours
/// are seen along a few random directions in turn, and along each one the reference's spread
/// is matched to the style's, quantile for quantile, until the whole colour distribution is
/// the style's.
///
/// Only the hue and saturation come from that. Matched as well, the lightness would turn the
/// whites of eyes as dark as the skin around them and break flat areas into speckle, so it
/// follows one gentle curve instead, and whites and blacks are left out (`takes_colour`). The
/// moves are worked out on small samples and read from a smooth table, so neighbouring colours
/// stay neighbours. `strength` blends back toward the original. RGBA in, RGBA out.
pub fn borrow_colours(reference: &[u8], rw: usize, rh: usize, style: &[u8], sw: usize, sh: usize, strength: f32) -> Vec<u8> {
    let small = |rgba: &[u8], w: usize, h: usize| {
        let all = Img::fit(rgba, w, h, 240.min(w).max(1), (240 * h / w.max(1)).min(h).max(1)).px;
        let coloured: Vec<[f32; 3]> = all.iter().copied().filter(|&c| takes_colour(c) > 0.5).collect();
        // an almost purely black and white picture: all of it counts
        if coloured.len() * 50 >= all.len() { coloured } else { all }
    };
    let from = small(reference, rw, rh);
    let dst = small(style, sw, sh);
    if from.is_empty() || dst.is_empty() {
        return reference.to_vec();
    }
    let mut src = from.clone();
    let mut rng = Rng(0xC0105_7AA5);
    const Q: usize = 64;
    let quantiles = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        (0..=Q).map(|i| v[(i * (v.len() - 1)) / Q]).collect::<Vec<f32>>()
    };
    for _ in 0..12 {
        // a random orthonormal frame (Gram–Schmidt)
        let mut axes: Vec<[f32; 3]> = Vec::new();
        while axes.len() < 3 {
            let mut v = [rng.s(), rng.s(), rng.s()];
            for a in &axes {
                let d = v[0] * a[0] + v[1] * a[1] + v[2] * a[2];
                v = [v[0] - d * a[0], v[1] - d * a[1], v[2] - d * a[2]];
            }
            let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            if n > 0.1 {
                axes.push(v.map(|x| x / n));
            }
        }
        for a in &axes {
            let proj = |c: &[f32; 3]| c[0] * a[0] + c[1] * a[1] + c[2] * a[2];
            let qs = quantiles(src.iter().map(proj).collect());
            let qd = quantiles(dst.iter().map(proj).collect());
            // the move along this axis for a projection t: from its place among the reference's
            // quantiles to the same place among the style's (piecewise linear)
            let shift = |t: f32| -> f32 {
                let i = qs.partition_point(|&q| q < t).clamp(1, Q);
                let (a0, a1) = (qs[i - 1], qs[i]);
                let f = if a1 > a0 { ((t - a0) / (a1 - a0)).clamp(0.0, 1.0) } else { 0.5 };
                qd[i - 1] + (qd[i] - qd[i - 1]) * f - t
            };
            for c in src.iter_mut() {
                let d = shift(proj(c));
                for j in 0..3 {
                    c[j] += d * a[j];
                }
            }
        }
    }

    // the moves as a table over the colour cube: [move r, g, b, weight] in every node
    const N: usize = 17;
    let corners = |c: [f32; 3]| {
        let g = c.map(|v| v.clamp(0.0, 1.0) * (N - 1) as f32);
        let i = g.map(|v| (v as usize).min(N - 2));
        std::array::from_fn::<(usize, f32), 8, _>(|k| {
            let (mut at, mut w) = (0, 1.0);
            for j in 0..3 {
                let up = (k >> j) & 1;
                let f = g[j] - i[j] as f32;
                at = at * N + i[j] + up;
                w *= if up == 1 { f } else { 1.0 - f };
            }
            (at, w)
        })
    };
    let mut layer = vec![[0f64; 4]; N * N * N];
    for (c0, c) in from.iter().zip(&src) {
        for (at, w) in corners(*c0) {
            for j in 0..3 {
                layer[at][j] += (w * (c[j] - c0[j])) as f64;
            }
            layer[at][3] += w as f64;
        }
    }
    // Spread over the neighbours again and again, each time counting for less: a node the
    // reference has colours at keeps a local mean, an empty one takes after the nearest.
    let mut sum = vec![[0f64; 4]; N * N * N];
    let mut weight = 1.0;
    for _ in 0..2 * N {
        for step in [1, N, N * N] {
            let old = layer.clone();
            for (at, v) in layer.iter_mut().enumerate() {
                let p = at / step % N;
                let (lo, hi) = (if p > 0 { at - step } else { at }, if p + 1 < N { at + step } else { at });
                for j in 0..4 {
                    v[j] = 0.5 * old[at][j] + 0.25 * (old[lo][j] + old[hi][j]);
                }
            }
        }
        for (s, v) in sum.iter_mut().zip(&layer) {
            for j in 0..4 {
                s[j] += weight * v[j];
            }
        }
        weight *= 0.1;
    }
    let table: Vec<[f32; 3]> = sum.iter().map(|s| std::array::from_fn(|j| (s[j] / s[3].max(1e-300)) as f32)).collect();

    // the lightness curve: the middle tone goes toward the style's, black and white stay
    let middle = |px: &[[f32; 3]]| {
        let mut v: Vec<f32> = px.iter().map(|&c| luma(c)).collect();
        v.sort_by(f32::total_cmp);
        v[v.len() / 2].clamp(0.05, 0.95)
    };
    let gamma = (middle(&dst).ln() / middle(&from).ln()).clamp(0.6, 1.6);

    let s = strength.clamp(0.0, 1.0);
    let mut out = reference.to_vec();
    for o in out.chunks_exact_mut(4).take(rw * rh) {
        let c0 = [o[0] as f32 / 255.0, o[1] as f32 / 255.0, o[2] as f32 / 255.0];
        let mut c = c0;
        for (at, w) in corners(c0) {
            for j in 0..3 {
                c[j] += w * table[at][j];
            }
        }
        let (l0, l1, k) = (luma(c0), luma(c), takes_colour(c0));
        let l = l0.powf(gamma);
        let tint: [f32; 3] = std::array::from_fn(|j| (c0[j] - l0) * (1.0 - k) + (c[j] - l1) * k);
        // a colour too strong for its lightness gives up saturation, not lightness
        let fit = tint.iter().fold(1f32, |m, &d| if d > 1e-6 { m.min((1.0 - l) / d) } else if d < -1e-6 { m.min(l / -d) } else { m });
        for j in 0..3 {
            let v = l + tint[j] * fit;
            o[j] = ((c0[j] + (v - c0[j]) * s).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
    out
}
