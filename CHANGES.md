**English** · [Svenska](CHANGES.sv.md)

# Everything new in Paintsane

Paintsane 1.0 is based on [GrazySAI](https://github.com/grazyping/GrazySAI) 1.4.10 (MIT licence).
This page lists everything Paintsane adds or changes. Everything GrazySAI already had (the SAI-like
brushes, layers, selections, rulers, 3D reference, plugins and so on) is still there. See the
[GrazySAI README](README.grazysai.md) for that.

## New in 1.3

- **Manga** in *Paint from a reference* is made anew: whole ink lines that follow the forms, solid
  blacks, and black screentone dots that fade out softly. Photos work much better.
- **Line Art** in *Paint from a reference* draws with the same new lines: whole and clean, not
  broken into short dashes.
- **Style picture** in *Paint from a reference*: the shapes of your picture are no longer bent
  (an eye could grow, a face lean). Whites (such as the whites of eyes) stay white,
  black lines stay black and flat areas no longer turn speckled when the colours come from another
  picture.

![Two pictures and the same two in the new Manga and Line Art styles](docs/whats-new-manga.jpg)

## New in 1.2

![The same pictures painted in different styles](docs/whats-new-styles.jpg)

**Paint from a reference** (*Filter → Paint from a reference…*)
- Paints a picture on your canvas, stroke by stroke, with the program's own brushes. You can
  watch, pause, stop, and undo it all in one step.
- **12 styles:** oil, impressionism, watercolour, pointillism, pencil, anime, oekaki, manga,
  pixel art, line art, charcoal and retro.
- **Anime** is painted as cels: flat colours with clean edges, shadows and highlights as shapes
  of their own, a little airbrush where the picture is soft, line art along the middle of the
  drawn lines, and fine details last. It stays close to the picture: a photo does not turn into
  anime.
- **Choose the brush of every step**, also real brushes and retro brushes. Each style starts with
  brushes that suit it.
- **Preview** paints a small version first.
- **Each step on its own layer**, so you can paint on between them.
- **Style from a picture**, focus point, colour harmony, and retro palettes (CGA, EGA, C64, Game
  Boy).
- An empty canvas takes the shape of the picture.
- It saves where it is, and offers to go on after a restart.

**Retouching**
- **Content-Aware Fill** (Filter menu): fills the selection from the picture around it.
- **Healing brush** (takes texture from a place you choose) and **spot healing brush** (finds it
  itself). Add them from the menu of a tool tab.

**Real brushes**
- New: ink (pen and brush), pencils (HB, 2B, 4B and coloured), round and flat gouache and acrylic.
- Strokes can start and end in a point (*Soft ends*). Pen pressure presses the bristles down
  instead of changing the brush size.
- *Wash after each stroke* can be turned off, so that the paint stays in the brush. *Show wet
  paint* shows what is still wet.
- *Surface*: canvas, linen or paper. *Save as my own brush* keeps your settings.
- The tab is there from the start.

**Retro tab** (there from the start), with over 40 brushes
- Paintbrush shapes, MacPaint patterns, Kid Pix stamps, spray cans, oekaki pen and pixel pen.
- Screentones, dithering and line patterns, manga speed lines and sand grain.
- Patterns after the PC-98, MSX, C64, ZX Spectrum, CGA, Teletext and Apple II.

**Animation**
- **MP4 video in the browser and on iPad**, with sound. No extra program is needed.
- A **frame strip** under the canvas to flip through the frames with a finger or the pencil.
- **Keyed motion** for a whole drawing: position, size, turn and opacity, with easing.
- Loop, ping-pong or play once. Hold a drawing for several frames.
- **Sound track** for lip sync, with its wave in the timeline (it plays in the browser and on
  iPad).
- Background and foreground drawings that show in every frame, and suggested **in-betweens**.

**Colour, text and layers**
- **Print preview (CMYK)** with paper and ink colour, and a warning for colours that cannot be
  printed.
- **Text:** alignment, letter and line spacing, kerning, layer styles and your own TTF/OTF fonts.
- **New adjustment layers:** curves, colour balance and vibrance.

**Speed**
- In the browser, big brushes use all processor cores from the second visit on. A 1000 px oil
  stroke went from 1.7 to 0.6 seconds on our test computer.
- Undo no longer fills the memory on big canvases in the browser.
- The Apple Pencil's every sample is used, not one per screen frame: smoother fast lines.
- With a mouse the brushes behave as in SAI again.

## Browser and iPad

- **The whole program runs in the browser** (WebAssembly and WebGL), at
  https://ebbur69.github.io/Paintsane/. Nothing to install, no account.
- **Works like an app on iPad:** *Share → Add to Home Screen* starts it full screen. It
  **works offline** after the first visit.
- **Apple Pencil:** pressure and tilt.
- **Pen hover:** the brush outline shows where the Pencil will land before it touches the
  screen (on iPads that support hover).
- **Palm rejection:** a hand resting on the screen does not paint or move the canvas.
- **Fingers:** one finger moves the canvas once the Pencil has been used, two fingers zoom and
  turn it.
- **Finger gestures are off by default** and can be turned on in Settings: two-finger tap to
  undo, three-finger tap to redo, and holding one finger still for a **quick menu** with colours
  and brushes.
- **Saving and opening** use the browser's downloads and file picker. Pictures stay on your
  device and are never uploaded.
- If the program cannot start, a **diagnostics box** explains why.
- Not in the browser version: FBX 3D models and Clip Studio files (`.clip`, `.sut`, `.bfps`),
  because the C libraries they need are not built for the browser. Everything else works.

## Pen and touch

- **Pen calibration** (Help → Pen calibration): draw a few strokes and Paintsane sets how hard you
  need to press. A curve you can drag, plus *Minimum pressure* and *Sensitivity*.
- **Touch size** setting for telling a finger from the pen.

## New brushes and tools

- **Retro tools:** spray can, Oekaki pen, screentones (tone dots), dither, and pixel pens.
- **Pixel perfect** for pixel pens: no double pixels in the corners of lines, as in Aseprite.
- **Ribbon brushes:** flat calligraphy nibs whose band twists as the stroke turns.
- **Clone tool:** tap (or Alt+click) the place to copy from, then paint it somewhere else.
- **Brush from selection:** the selected part of a layer becomes a brush shape.
- **QuickShape:** hold the pen still at the end of a stroke and it snaps to a clean line, arc,
  circle, ellipse, triangle, square or other shape. *Edit Shape* lets you adjust it after.
- **ColorDrop:** drag a colour onto an area and let go to fill it. Keep the pen down to change
  the threshold, shown at the top of the canvas.
  *Whole shape* recolours the whole drawn shape it lands on, even when it is not closed.
- **Text that bends** along a circle (Text tool → Bend).
- **Liquify:** push, twirl, pinch and bloat parts of the picture like wet paint.

## Real brushes

A tool tab of its own, *Real brushes*. Only these brushes
have the paint physics below. Everything else paints as before.

- **Oil** with bristles: round, flat, filbert, rake, fan and dry brush, plus a blender and
  **gouache**. The brush holds a load of paint that runs out along the stroke, each bristle
  leaves its own track, and thinned paint is more transparent and flatter.
- **Painting knives:** smooth, oily, dry, grainy and stain, plus a **scraper**. The knife pushes
  paint to the sides and the end of the stroke instead of only smoothing it.
- **Impasto from pen pressure:** the harder you press, the thicker the paint. The relief shows
  through the Impasto layer effect, which a stroke switches on (and undo switches off again).
  Over wet paint the brush levels it, and the paint it moves goes to the ridges and to a heap
  where the brush lifts. Over dry paint new paint stacks on top.
- **Wet paint:** each layer remembers where paint is wet. A stroke picks up wet paint and mixes
  it; dry paint is only covered. *Drying, s* sets the time and *Dry the layer* dries it all.
- **Watercolour:** round and granulating. Water carries the pigment through the stroke and into
  wet paint nearby (*Flow*), the edge that dries last turns darker (*Dark edge*), and pigment
  settles in the paper's valleys (*Granulation*). Dry paint keeps a sharp edge.
- **Pastel, charcoal and wax crayon:** they catch on the paper's grain, wear down and smudge.
- The brushes and paper textures are made in code. No assets are copied from other programs.

## Filters and effects

- **Gradient Map**
- **Noise:** Clouds, Billows and Ridges
- **Bloom**
- **Glitch** (several styles)
- **Halftone** (newspaper, screen print and more)
- **Tilt-shift** blur
- **Colour lookup** with `.cube` LUT files, for a film or photo look
- **Recolor:** swap one colour for another, with tolerance and soft edges

## Colours

- **Colour harmonies** on the colour wheel: complementary, analogous, triadic, split
  complementary, tetradic and square.
- **Import palettes** from Procreate (`.swatches`), Adobe (`.ase`), GIMP (`.gpl`) and Krita
  (`.kpl`).
- **Colours from a picture:** the main colours of a picture, or of the canvas, become a new
  swatch set.
- A row of your **recent colours** in the toolbar.

## Seeing your picture

- **Grayscale view** (the B/W button): check light and dark. The picture itself is not changed.
- **Whole-canvas reference window:** a floating window with the whole picture, to check it while
  zoomed in.
- **Tracing image:** a picture laid over the canvas to draw over, which is not part of the
  painting.

## Brushes and files

- **Import brushes** from Procreate (`.brushset`, `.brush`), Photoshop (`.abr`), Krita, GIMP,
  SAI and **MyPaint** (`.myb`).
- **Import patterns** from Procreate and Photoshop (`.pat`) as paper textures for layers and
  brushes.
- **Opens `.procreate` pictures** with their layers, blend modes and background colour.
- A row of your **recent brushes** in the toolbar.

## Timelapse

- **One tap gives a timelapse** of how the picture was drawn.
- **PC:** GIF or MP4 (MP4 needs ffmpeg). It can also record every drawing automatically. The
  recording goes to a file, not memory.
- **Browser and iPad:** the timelapse is kept while you draw and saved as a GIF.

## Looks

- **Interface size:** make menus, icons and text bigger or smaller, for a big iPad or a small
  laptop.
- **Colour themes:** Standard, Light (SAI), Midnight blue, Neon magenta, Coffee, Forest, Ocean, Sakura,
  Pastel, High contrast, Paintsane purple, and *Hot Dog Stand* (red around the canvas, yellow
  menus).
- **Your own theme**, with a **theme code** you can copy and share.
- **Around the canvas:** choose the colour around the picture, or let the theme choose.
- A Paintsane icon for the program and the Home Screen.

## Languages

- **English is the default.** Five new languages: **Swedish, Italian, Polish, Turkish and
  Indonesian.** With GrazySAI's own ten, that is 15: English, Swedish, German, French, Spanish,
  Portuguese, Italian, Polish, Turkish, Indonesian, Russian, Ukrainian, Japanese, Chinese and
  Korean.
- In the browser, **Japanese, Chinese and Korean fonts** are downloaded only when you pick one of
  those languages.

## Memory and speed

- **Undo memory follows your computer:** an eighth of the RAM, between 128 MB and 1 GB. Older
  steps move to disk.
- **Light mode for old computers** (Help → Settings): keeps far less of the canvas ready on
  screen, caps undo at 128 MB and turns the timelapse off.
- The browser timelapse stores small packed frames and never grows without end.
- Languages are packed inside the program. Only the one you use is unpacked.
- **Real brushes use little memory:** the impasto relief is 8 bits per pixel, wetness is kept
  once per 4×4 pixels, and tiles that are all one value are shared. Undo for a stroke stores only
  the tiles it changed.

## From GrazySAI 1.4.11 and 1.5.0

Paintsane also takes in the later GrazySAI updates, adapted to Paintsane (the browser, the iPad
and the real brushes):
- **Recovery after a crash** for each open canvas. Saving writes to a temporary file first, so a
  crash never leaves a half-saved picture.
- **Faster tools:** selection, fill, lasso, gradient and transform. Large canvases load only the
  parts that are visible.
- **Very large brush and watercolour strokes** are drawn in parts, so the program does not freeze.
- **Sprite sheet export** for animations: all frames in one PNG.
- Faster layer blending on newer processors (AVX2), and a choice of processor or graphics card for
  it in Settings.
- A straight line (Shift) shows a light preview while you drag and is drawn once when you let go.
- Smoothing goes up to 100, and the Settings window scrolls on small screens.

## Help and feedback

- **Help → Report a problem or suggest an idea** opens a form on GitHub. You can write in any
  language.
- Links in the Help menu open in a new tab in the browser version.
- The Help menu credits the original GrazySAI.

## For developers

- The web version is built with [trunk](https://trunkrs.dev) from `crates/paint-app/index.html`.
- GitHub Actions build the web version and publish it on every change. They also build the
  Windows program and attach it to new releases. Pull requests are test-built only.
