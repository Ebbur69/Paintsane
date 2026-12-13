# What SAI 2 gained after 2017: analysis and plan

**English** | [Русский](41-sai2-after-2017.md) | [Українська](41-sai2-after-2017.uk.md) | [Deutsch](41-sai2-after-2017.de.md) | [Français](41-sai2-after-2017.fr.md) | [Español](41-sai2-after-2017.es.md) | [Português](41-sai2-after-2017.pt.md) | [日本語](41-sai2-after-2017.ja.md) | [中文](41-sai2-after-2017.zh.md) | [한국어](41-sai2-after-2017.ko.md)

Collected 2026-10-21. The user paints in build 2017-01-19; features from later builds are welcome.
This is the plan: work follows it step by step, each step its own release. Russian version with the
same content: `41-sai2-after-2017.md`.

## Sources

| Source | Gives |
|---|---|
| Changelogs of the official builds (`history.txt` of 2026-07-02b and Alpha 2026-10-11) | what appeared and when, in the developer's words |
| Official builds 2026-07-02b and Alpha 2026-10-11 (from the vendor's site) | live comparison: without a licence everything works except opening and saving; results are taken through the clipboard (bitmap) |
| Labels and parameter names in those builds | the parameter set of each tool |
| Our own Ghidra pass over the official 2026-07-02b, if a formula is needed | understanding only; the code we write is our own |

Rules (public repository): no SAI addresses, code or screenshots in docs or code; the licence part is
not analysed; live checks only on official builds, hidden display, a separate Wine prefix.

## Checked live (2026-10-21)

- **Builds.** 2026-07-02b offers Effect Pen, Scatter, Blur, Smudge, Bucket, Gradation; groups “Basic /
  Binary / Artistic (oil, gouache, chalk) / Ver.1 Like (incl. Canvas + Acrylic, Paper + Acrylic,
  Crayon)”. **Lasso Fill is missing there — it exists only in Alpha 2026-10-11.** **Liquify is in
  neither** (only its name inside) — item 6 moves to the end.
- Alpha's transform has new **Lattice** and **Mesh** modes (grid division 2×2…, overlapping
  “Overwrite / Blend”) — grid deformation; a candidate instead of Liquify.
- **Lasso Fill (Alpha):** outline freeform / polygonal / both; antialiasing; “Select Enclosed Region” —
  transparent / transparent (fuzzy) / similar color / non-transparent, “Range of Transparency”, “Reduce
  Small Omissions”, **“Gap Tolerance”, px**, source current / specified layer / merged image, “Dilation
  Width”, px, “Ignore Painted Parts”, “Pass Through Selections”. Without the enclosed region it just
  fills the outlined area (1 px antialiased edge). With it, it fills only regions **not touching the
  outline's edge**: a ring with a 52 px gap was not filled at tolerance 0; at 60 the inside was filled,
  the gap closed by **a straight segment between the line ends**, the fill reaching the line's outer edge.
- “New Canvas” (Alpha): presets (edit, add), “Color Mode” (RGB etc.).
- A brush preview above the brush parameters (confirms item 8).
- **Blur (1.0.41):** the Watercolor blur without paint; dab 0.93 of the size, width 50 % = 0.88 of it;
  profiles at 50 and 100 px within 4–7 levels in the middle, 16 at the edge.
- **Smudge (1.0.42):** in SAI it transports pixels along the stroke (a bar moves ~½ of the travelled path at
  the stroke middle, ~¼ 10 px off, barely at the edge) with smearing. Ours: “shift under the dab by a share
  of the step + a carried reservoir” (0.87 of the size; 0.83 / 0.22 / 0.7), fitted by search; within ~30
  levels at the blob edge. “Coloring” not checked.
- **Radial symmetry:** Division N with Line Symmetry gives N axes and 2N copies, without it N
  rotations; the first axis is vertical through the centre.
- **Scatter:** defaults 50 px, min size 50 %, hardness 100 %, spacing 25 %, Simple Circle shape,
  one shape per step. Sheet of 8 mouse strokes (size 10, spacing 201 %): Scattering S shifts across
  the stroke uniformly up to ±S·size (201 % → ±20 px, σ 11.5–11.8); All Direction adds an
  independent shift along it (a square); Gaussian at 99 % gives σ 4.4 (≈ 0.44·S, tails to ±1.3·S);
  Size Jitter 100 % multiplies by 1 − u (mean ink diameter 4.0 of 8.5); Count 2 with Cnt Jitter
  100 % averages 1.5 shapes, at Count 1 the jitter does nothing; Hue Jitter 100 % covers the whole
  wheel, Brightness Jitter 100 % is ±100 % clamped (half of the shapes of a white colour stay
  white). Angle Control: None / Auto / Pen Direction.
- **Effect Pen:** the mode comes from the layer blend mode list; Multiply red (252, 0, 0) over the
  same red gives 249, over transparent pixels it paints normally. We use the layer blend formula
  with the stroke coverage as opacity.
- **Grid deformation (Alpha 2026-10-11):** the transform panel has Lattice and Mesh, Division
  2×2, 3×3, 4×4, 5×5 or Manual Input, Overlapping Overwrite / Blend. Lattice draws straight lines
  between nodes and the image does not reach the node: at 2×2, moving the middle node by (60, 40)
  moves the image centre by exactly (15, 10), a quarter, i.e. a quadratic spline over the nodes; at
  3×3 the image follows the node by about 0.4–0.5 and fades towards the far edges (we use a clamped
  quadratic B-spline of node shifts, within a few pixels). Mesh draws curves through the nodes and
  the image passes through the node (we use a Catmull–Rom spline of node shifts; SAI seems to
  parametrize by chord length, so its left and right halves bend differently, ours are symmetric).
- **Binary tab (2026-07-02b):** BinPen, PixArt Pen, binary Eraser, SelPen, SelErs, Bucket. The
  Pixel Art Pen has 1 px, min size 0 %, Opacity 255, algorithm Simple (no pressure), color picker
  Normal / Layer ARGB; the binary eraser has 50 px, Simple. Pixel Art Pen dots at sizes 1…20 are
  the pixels whose centres lie inside the size circle, with the size rounded to an integer
  (2.3 → 2, 2.6 → 3, 3.5 → 4; 9 → 69 pixels, 20 → 316) — identical to our binary pen pixel for
  pixel. The Layer ARGB picker is not done here.
- **Brush details (from SAI 2024 strings):** Minimum Pressure for Brush Stroke in Options ("suppresses
  the sensitiveness of the pen pressure rising"); Anti-Hook in the brush Miscellaneous ("the removal
  range of hooks at both ends of a stroke", in screen pixels); Anti-Ripple for Flatten Brush
  ("suppress ripple like artifacts of a flattest large brush") — checked against live SAI 2026 (1.4.0): the box is
  on by default; with a 100 px flattest AirBrush drawn diagonally the ~4 px edge ripples without it
  (6 levels of 240 along the stroke) and is steeper and almost even with it (0.8). Our edge (the
  stroke mask of the hardest step from 20 px) matches the “on” state within 1–2 levels (2.5), so
  there is no separate box: turning it off would only bring the ripple back.
- **Canvas presets and reserved settings:** the SAI 2026 New Canvas window has a preset list
  ("512 × 512 - 72ppi" etc.) with edit and add buttons; SAI 2020+ tools have Reserve Current
  Settings / Restore Reserved Settings (here — in the tool cell menu, with Undo Restore).
- **Rulers (2017-11-24):** the SAI 2026 Ruler menu has Straight, Ellipse, Parallel Lines, Concentric
  Ellipse, Vanishing Point. Showing the ruler under Wine failed ("Windows function call failed"
  errors), so the behaviour follows the names: Parallel Lines — the stroke goes straight, parallel
  to the ruler, from its start point; Concentric Ellipse — along the ellipse with the same centre
  and shape through the start point; Vanishing Point — along the ray to the point. To be checked on
  real Windows.
- **Asset Manager (from SAI 2024 strings):** swatch sets, scratch pads, layer paper, brush forms,
  scattering shapes, brush textures, custom tools per layer type; groups with "[ Unorganized ]"; a
  new asset is made from Black on White BG, White on Black BG, Layer Image (A only) or Layer Image
  (ARGB). We have all of it except per-layer-type custom tools; ARGB since 1.4.0 (the tip paints its own colours).
- **2026 details (item 13):** done — lasso stabilizer, converting the canvas to grayscale with a
  warning, the canvas list in the View menu, clearing Recent; the selection operation mode was on the
  panel already. "Reduce gaps at tips" for the wand and bucket is done in 1.4.0 after a live check: it
  works together with gap closing and fills the tips of tapering lines.
- **Control step (item 1) done.** The Pencil sheet (5 hardness steps × sizes 1–100, a size-20 line,
  density 100, mouse) in 2026-07-02b against the same 2017 sheet: at mid hardness 2026 dabs carry
  20–35 % less paint and are 10–15 % smaller in diameter (50 % level); size-20 lines are nearly the same
  (21 = 21 px, the softest 23 vs 27). The size list differs: 1 → 1.5 → 2 → 2.3 → 2.6 → 3 (2017: 1 → 1.3 →
  1.6 → 2 → 2.5 → 3). Conclusion: new tools are measured against the 2026 stroke; existing brushes stay.
  The sheet is kept outside the repository.
- Caution: a new Wine prefix links to the user's real Documents — replace the links with own folders
  right after creating the prefix.

## Main constraints

1. **Files must keep opening in SAI 2017.** Nothing new goes into SAI's own blocks. In 2026 the
   symmetric ruler is its own layer type and binary linework strokes live inside `liwk`; neither is
   written that way. Tools live in settings and `.gsbrush`; document state in our own blocks (like
   `gs3d`/`gs3a` of the 3D layer, verified in the user's SAI).
2. **The 2026 brush engine is not the 2017 one** (retuned: Brush defaults 2026-07-12, Ver.1 tapering
   2026-09-20, …). New tools are **separate kinds**; existing kinds calibrated against 2017 stay
   unchanged. Before any calibration — a control step: the same Pencil, Brush and Water strokes in
   2026-07-02b against our 2017 sheets; new tools are measured relative to the 2026 base stroke.
3. **Checks by script, not by clicking.** Test sheets are drawn with the virtual pen
   (`crates/virtual-tablet`), the result is taken from the clipboard; screenshots only for windows
   and defaults.

## What we already have

| Feature | Where | State |
|---|---|---|
| Binary pen (2016) | `crates/paint-brush/src/lib.rs:100` | done |
| Selection pen and eraser (2020) | `crates/paint-brush/src/lib.rs:103` | done |
| Intersect selection Alt+Shift (2019-07-28) | `crates/paint-core/src/selection.rs:17` | done |
| Color history (2020-01-07) | `crates/paint-app/src/main.rs:1142` | done |
| Scratch pad (2017-08-15) | `crates/paint-app/src/main.rs:590` | done |
| Linear Burn/Dodge/Light modes | `crates/paint-core/src/blend.rs:18` | done |
| Shift + press — line from the previous stroke's end | `crates/paint-app/src/main.rs:4167` | done; Shift **after** starting a stroke (2026-09-15) — missing |
| Symmetry | `crates/paint-app/src/main.rs:1361`, `crates/paint-core/src/stroke.rs:14` | two axes through the center only; SAI — line/point, up to 20 parts |
| Rulers | `crates/paint-app/src/ruler.rs:28` | straight, ellipse, perspective; parallel lines, concentric ellipses, vanishing point — missing |
| Crash recovery, history on disk | — | done |
| Hook trimming | `crates/paint-core/src/vectorize.rs:127` | fixed, linework pen only; the 2018-04-28 setting — missing |
| Brush preview | only in the workshop (`paint-studio`) | missing in the program (SAI since 2018-09-17) |
| Blur | filter `crates/paint-core/src/filters.rs:219`, watercolor blur | no Blur tool |
| Smudging without paint at light pressure | `crates/paint-core/src/mix.rs:331` | basis for Smudge |
| Canvas size presets (2018-04-28) | “New canvas” has width and height only | missing |

## What is missing: item by item

For each: what SAI does (changelog date), what we have, design, where the data lives, what to measure,
acceptance, effort (D ≈ a day of work).

1. **Lasso Fill** — circle an area, it is filled (mentioned 2026-08-13). **First confirm** in
   2026-07-02b that the tool can be created and what it has. We: lasso + fill exist → lasso outline →
   mask → fill with edge. Settings. Measure: edge antialiasing, fill over transparency. Accept:
   ±2/255 edge. 1 D.
2. **Blur tool** (2020-01-07) — a brush blurring under itself; “Blur pressure”, “Blur width”. Basis:
   watercolor blur and the Gaussian filter. New kind in `.gsbrush` (format version +1). Measure: blur
   profile of a step edge at several pressures and widths. Accept: ±3/255. 2 D.
3. **Smudge** (2017-11-22) — drags canvas paint; “Coloring” and “Uncolor pressure” (the pressure range
   that only smudges). Basis: `mix.rs`. New kind. Measure: a stroke across colored bars at 3 pressures.
   Accept: tail length and color ±5/255. 2–3 D.
4. **Symmetry: line and point, up to 20 parts** (2019-07-28) — center and angle, mirrored or rotated,
   2–20 parts, applies to all brushes (curves and lines since 2024-02-22). We: two center axes. Design:
   generalize `Mirror` to center, angle, N, mirror flag; on-canvas handles like the ruler. Stored in our
   own document block, **not** as a SAI layer. Measure geometry only. Accept: 20 parts within 0.5 px;
   wrap-around mode intact. 2 D.
5. **Scattering brush** (2018-09-17, 2019-05-18) and **Effect Pen** (2019-05-18) — shapes scattered
   around the stroke; size, angle, aspect and their jitters, count and jitter, spacing, density,
   hardness, scattering, Gaussian, all directions, integer positions, hue/saturation/brightness and
   FG→BG jitters, per shape or per stroke, blend mode as paint mode; Effect Pen paints with a layer
   blend mode. Basis: picture tips, random dynamics, blend modes. New kinds in `.gsbrush`, parameters
   named after SAI's. Measure: distributions (hundreds of dabs, histograms of distance and angle), color
   jitters. Accept: mean and spread within ±10 %; Effect Pen ±3/255. 4–5 D.
6. **Liquify** — **not** among the changelog's new features; only the tool name exists. **First step**:
   check in 2026-07-02b whether it can be created and what modes it has. If hidden or unfinished, it
   moves to the end; no modes promised until seen. If present: displacement grid, brush modes as found
   in SAI, preview outside history, the result is one step. 3–4 D after the check.
7. **Pixel Art Pen, binary eraser, binary selection pen and eraser** (2020-01-07) — no antialiasing,
   exact pixels. We have the binary pen. `.gsbrush`. Measure: small sizes 1–10 px. Accept: pixel-exact.
   1–2 D.
8. **Brush details** — minimum pressure for a stroke (with the minimum-size circle, 2024-08-14), the
   hook trimming setting of the linework pen (2018-04-28), Anti-Ripple for flat large brushes
   (2017-11-22), Shift after starting a stroke — horizontal/vertical (2026-09-15), brush preview in the
   program (2018-09-17). Settings and `.gsbrush`. 2–3 D.
9. **Canvas size presets** (2018-04-28), **reserve and restore tool settings** (2020-01-07). Settings.
   1–2 D.
10. **Rulers: parallel lines, concentric ellipses, vanishing point** (2017-11-24) — three kinds in
    `ruler.rs`; stored in our own block (SAI 2026 rulers are layers — not written). 2 D.
11. **Groups and Asset Manager** (2020-01-07), swatch sets — groups for tools, forms, textures, swatches,
    scratch pads; a window for ordering and moving. Settings. 3 D. Lower value — later.
12. **Binary linework tools** (2020-01-07) — pen, eraser, curve, weight for binary strokes. In SAI 2026
    files they live inside `liwk`, which SAI 2017 probably cannot read. Only if we store them ourselves
    and write a compatible `liwk`. Last.
13. **From 2026, as time allows** — wand/bucket “Reduce small omissions” (2026-08-31), selection operation
    in tool settings (2026-07-27), lasso stabilizer (2026-10-11), grayscale conversion with a warning,
    the view list in the View menu, clearing Recent files.

**Not doing:** settings import from SAI Ver.1, the “Ver.1-like” WinTab mode, Intel P-core scheduling —
not relevant (we have our own pen input and thread pool).

## Order

Daily-use, file-safe, easy-to-verify items go first; therefore the cheap frequent ones come before the
scattering brush, Liquify and rulers mentioned earlier:

1. Control step: 2026-07-02b base strokes against the 2017 sheets.
2. Lasso Fill (after confirming the tool exists). 3. Blur. 4. Smudge. 5. Line/point symmetry, up to 20
parts. 6. Scattering brush and Effect Pen. 7. Liquify (after the check). 8. Pixel Art Pen and binary
erasers. 9. Brush details. 10. Canvas presets; reserve/restore tool settings. 11. New rulers. 12. Groups
and Asset Manager. 13. 2026 details. 14. Binary linework — if compatible storage is found.

## Checklist for every painting tool

- History (one stroke — one step) and the process recording journal.
- Symmetry, wrap-around, stabilizer, rulers.
- Blocked on 3D, linework, shape and text layers.
- Translations into 9 languages; manual ru/en; roadmap ru/en.
- A self-test line (`--self-test`) so it is checked on Windows.
- Saving and reading `.gsbrush`, old brush files still open.
