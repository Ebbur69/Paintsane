**English** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Русский](README.ru.md) · [Svenska](README.sv.md)

# Paintsane

**A free painting program for Windows, the browser and iPad (with Apple Pencil).**
Paintsane is a **modified version of [GrazySAI](https://github.com/grazyping/GrazySAI) 1.4.10**
(MIT licence), a painting program with a brush engine modelled on PaintTool SAI 2. It is not
made by or connected to the GrazySAI author or to SYSTEMAX (PaintTool SAI).

🌍 **The app speaks 15 languages:** English, Svenska, Deutsch, Français, Español, Português, Italiano, Polski, Türkçe, Bahasa Indonesia, Русский, Українська, 日本語, 简体中文, 한국어. It picks yours automatically.

[![Paintsane timelapse: a night sea painted step by step in the browser](docs/paintsane-timelapse.gif)](https://ebbur69.github.io/Paintsane/)

**[▶ Open Paintsane in your browser](https://ebbur69.github.io/Paintsane/)**. Nothing to install.

## Get it

- **In the browser / on iPad:** open **https://ebbur69.github.io/Paintsane/**. On iPad, tap
  *Share → Add to Home Screen* and it starts full screen like an app and works offline.
- **Windows:** download `Paintsane-windows.zip` from
  [Releases](https://github.com/Ebbur69/Paintsane/releases/latest), unpack it and run
  `Paintsane.exe`. Nothing needs to be installed.
  Two extra programs come with it: **Paintsane-Studio** (a brush workshop: edit a brush, try
  it on a test strip and send it straight to Paintsane) and **Paintsane-Convert** (converts many
  pictures or 3D models at once).
- **Android:** download `Paintsane-android.apk` from the same
  [Releases](https://github.com/Ebbur69/Paintsane/releases/latest) page and install it.

[![Paintsane in the browser: an anime portrait painted from a reference, with each step on its own layer](docs/paintsane-screenshot.jpg)](https://ebbur69.github.io/Paintsane/)

## After 1.2 (already in the browser version)

**Manga and Line Art, made anew:** whole, clean ink lines that follow the forms. Manga adds solid
blacks and screentone dots that fade out softly.

![Two pictures and the same two in the new Manga and Line Art styles](docs/whats-new-manga.jpg)

**A style picture that keeps the eyes:** when you borrow the colours of another picture, whites now
stay white, lines stay black, and flat areas stay clean.

*The Windows and Android downloads are still version 1.2 and do not have these changes yet.*

## New in 1.2

**Paint from a reference** (*Filter → Paint from a reference…*): give Paintsane a picture and it
paints it on your canvas, stroke by stroke, with the program's own brushes. There are 12 styles.
You can choose the brush of every step, preview the result first, and get each step on its own
layer to paint on yourself.

![The same two pictures painted by Paintsane in different styles: anime, oil, impressionism, pencil, manga, line art, pixel art, retro and watercolour](docs/whats-new-styles.jpg)

**Anime style, painted the way anime is made:** flat colours with clean edges, then shadows and
highlights as shapes of their own, a little airbrush, line art on top and fine details last.

![The anime style step by step: flat colour, shadows and highlights, line art, finished](docs/whats-new-anime-steps.jpg)

**Content-Aware Fill:** select something you want gone and the hole is filled from the picture
around it. There are also two **healing brushes** for painting away smaller marks.

![A sailing boat is selected and removed; the water behind it is filled in](docs/whats-new-fill.jpg)

**More real brushes:** ink, pencils and acrylics join the oils, watercolours, gouache, pastel,
charcoal and crayon.

![Strokes of 21 real brushes, from oil and watercolour to ink, pencil and acrylic](docs/whats-new-real-brushes.jpg)

**Also new**
- **Retro tab** with over 40 brushes: Paintbrush and MacPaint patterns, Kid Pix stamps, PC-98
  dithering, manga screentones and more.
- **Animation:** MP4 export in the browser and on iPad, a frame strip to flip through, keyed
  motion with easing, loop and ping-pong, in-betweens and a sound track for lip sync.
- **Print preview (CMYK)** with a warning for colours that cannot be printed.
- **Text:** alignment, letter and line spacing, layer styles and your own TTF/OTF fonts.
- **Adjustment layers:** curves, colour balance and vibrance.
- **Faster in the browser:** big brushes use all processor cores from the second visit.

## What Paintsane adds to GrazySAI

The highlights are below. **Everything that is new is listed in [CHANGES.md](CHANGES.md).**

**Runs in the browser and on iPad**
- The whole program is built for WebAssembly: same brushes, layers and files as on the PC.
- Apple Pencil pressure and tilt; finger panning and zooming.
- **Pen calibration**: set how hard you need to press for thin and thick lines.
- **Palm rejection**, so your hand on the screen does not paint.
- **Pen hover**: the brush outline follows the Pencil before it touches the screen
  (on iPads that support hover).
- Finger gestures (two-finger undo, hold for a quick menu) are **off by default** and can be
  turned on in Settings.
- Works offline once opened.

**Painting**
- Retro and oekaki brushes (pixel pen with **pixel perfect** lines, as in Aseprite).
- Ribbon brushes, a clone tool, and **your own brush from a selection on the canvas**.
- MyPaint `.myb` brush import, plus Procreate, Photoshop, Krita and GIMP brushes.
- ColorDrop fill of a **whole shape** in one tap.
- **QuickShape**: hold at the end of a stroke and a rough line or shape becomes a clean one.
- **Liquify**: push and pull parts of the picture like wet paint.
- Procreate and Photoshop **patterns** as paper textures for layers and brushes.
- Text that **bends along an arc**.
- Gradient Map filter and Clouds / Billows / Ridges noise.

**Real brushes**

A tool tab of brushes that behave like real paint, next to *Basic* and *Binary*. The other brushes are not changed.
- **Oil** with bristles (round, flat, filbert, rake, fan, dry brush), a blender and **gouache**.
  The brush holds a load of paint that runs out along the stroke, and each bristle leaves its
  own track.
- **Painting knives** (smooth, oily, dry, grainy, stain) and a **scraper**. The knife pushes
  paint to the sides and the end of the stroke.
- **Impasto from pen pressure:** press harder and the paint gets thicker and stands in relief.
  A knife levels wet paint into ridges and a heap where it lifts; on dry paint new paint stacks
  on top.
- **Wet and dry paint:** paint stays wet for a set time, and a new stroke picks up and mixes wet
  paint. *Dry the layer* dries it all at once.
- **Watercolour** (round, granulating): water carries the pigment and bleeds into wet paint
  nearby, dark edges form where it dries last, and pigment settles in the paper's grain.
- **Acrylic, ink and pencils** (HB, 2B, 4B and coloured).
- **Pastel, charcoal and wax crayon** that catch on the paper's grain and smudge.
- Sliders for paint load, drying time, thinners, paint push, dark edge, granulation and flow.

**Colour and effects**
- **Colour harmonies** on the colour wheel (complementary, triadic and more).
- **Recolor**: swap one colour for another across the layer.
- **Colour lookup** (`.cube` LUT files) for a film or photo look.
- **Tilt-shift** blur.

**Seeing your picture**
- **Grayscale view** (the B/W button) to check light and dark. The picture itself is not changed.
- A whole-canvas reference window, tracing images and a reworked colour wheel.
- A row of your **recent colours and brushes** in the toolbar.

**Timelapse**
- PC: one tap gives a GIF or MP4 of how the picture was drawn. It can also record
  every drawing automatically.
- Browser and iPad: a timelapse is kept while you draw and saved as a GIF with one tap.
  Animations can be saved as MP4 there too.

**Files**
- Opens **`.procreate`** pictures with their layers, plus PSD, PNG, JPEG and TIFF. That is
  what Procreate exports.
- All of GrazySAI's formats: `.sai2`, `.sai`, `.psd`, `.ora`, and `.clip` (Clip Studio files
  only in the Windows version).

**Looks and languages**
- English interface by default, **15 languages**: English, Swedish, German, French,
  Spanish, Portuguese, Italian, Polish, Turkish, Indonesian, Russian, Ukrainian, Japanese,
  Chinese and Korean.
- **Adjustable interface size** (menus, icons and text), useful on a big iPad or a small laptop.
- Colour themes, including your own. There is a theme code you can share, and *Hot Dog Stand*
  for fans of Windows 3.1.

**From GrazySAI 1.4.11 and 1.5.0**

- Crash recovery for each canvas, and safer saving through a temporary file.
- Faster selection, fill, lasso, gradient and transform; huge strokes no longer freeze the program.
- Sprite sheet export for animations.

## Why it is light on memory

Paintsane is built to run on old computers and on an iPad:

- **Undo memory follows your computer.** By default it uses an eighth of the RAM, between
  128 MB and 1 GB. Older steps move to disk.
- **Light mode for old computers** (Help → Settings) keeps much less of the canvas ready on
  screen: 64 MB instead of 384 MB. It also caps undo at 128 MB and turns the timelapse off.
- **The timelapse in the browser costs almost nothing.** It keeps a small copy of the picture
  (at most 480 px). It redraws only the parts a stroke changed, and stores each step packed,
  a few KB each. After 400 frames it drops every other one, so memory never grows without end.
  The GIF is made a few frames at a time, so drawing never freezes.
- **The PC timelapse** writes to a file on a separate thread instead of keeping frames in
  memory.
- **Languages are packed** inside the program. Only the one you use is unpacked.
- **Real brushes stay small:** the impasto relief is stored in 8 bits per pixel, wetness
  once per 4×4 pixels, and areas that are all the same are shared instead of copied.

## Building it yourself

You need Rust (stable). For the browser version you also need
[trunk](https://trunkrs.dev).

```
cargo build --release -p paint-app          # Windows / Linux program
cd crates/paint-app && trunk build --release # browser version (in dist/)
```

The rest of the build notes, the file format notes and the design documents are in
[`docs/`](docs) and in the original [GrazySAI README](README.grazysai.md).

## Licence and credits

- MIT licence. See [LICENSE](LICENSE).
- GrazySAI © 2026 grazyping, the original program this is built on.
- Changes in Paintsane are also under the MIT licence.
- Japanese, Chinese and Korean text in the browser uses Noto Sans CJK (SIL Open Font
  Licence, see `crates/paint-app/fonts/`). It is fetched only when one of those languages is chosen.
- PaintTool SAI is a trademark of SYSTEMAX. Paintsane is an independent program that reads
  its file format.

