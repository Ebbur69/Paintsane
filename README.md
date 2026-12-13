# Paintsane

**A free painting program for Windows, the browser and iPad (with Apple Pencil).**
Paintsane is a **modified version of [GrazySAI](https://github.com/grazyping/GrazySAI) 1.4.10**
(MIT licence), a painting program with a brush engine modelled on PaintTool SAI 2. It is not
made by or connected to the GrazySAI author or to SYSTEMAX (PaintTool SAI).

[På svenska ↓](#på-svenska)

[![Paintsane in the browser: a painting with the brush, colour wheel, layers and tools](docs/paintsane-screenshot.jpg)](https://ebbur69.github.io/Paintsane/)

**[▶ Open Paintsane in your browser](https://ebbur69.github.io/Paintsane/)**. Nothing to install.

## Get it

- **In the browser / on iPad:** open **https://ebbur69.github.io/Paintsane/**. On iPad, tap
  *Share → Add to Home Screen* and it starts full screen like an app and works offline.
- **Windows:** download `Paintsane-windows.zip` from
  [Releases](https://github.com/Ebbur69/Paintsane/releases/latest), unpack it and run
  `Paintsane.exe`. Nothing needs to be installed.

## What Paintsane adds to GrazySAI

**Runs in the browser and on iPad**
- The whole program is built for WebAssembly: same brushes, layers and files as on the PC.
- Apple Pencil pressure and tilt; finger panning and zooming.
- Finger gestures (two-finger undo, hold for a quick menu) are **off by default** and can be
  turned on in Settings.
- Works offline once opened.

**Painting**
- Retro and oekaki brushes (pixel pen with **pixel perfect** lines, as in Aseprite).
- Ribbon brushes, a clone tool, and **your own brush from a selection on the canvas**.
- MyPaint `.myb` brush import, plus Procreate, Photoshop, Krita and GIMP brushes.
- ColorDrop fill of a **whole shape** in one tap.
- Text that **bends along an arc**.
- Gradient Map filter and Clouds / Billows / Ridges noise.

**Seeing your picture**
- **Grayscale view** (the B/W button) to check light and dark. The picture itself is not changed.
- A whole-canvas reference window, tracing images and a reworked colour wheel.
- A row of your **recent colours and brushes** in the toolbar.

**Timelapse**
- PC: one tap gives a GIF or MP4 of how the picture was drawn. It can also record
  every drawing automatically.
- Browser and iPad: a timelapse is kept while you draw and saved as a GIF with one tap.

**Files**
- Opens **`.procreate`** pictures with their layers, plus PSD, PNG, JPEG and TIFF. That is
  what Procreate exports.
- All of GrazySAI's formats: `.sai2`, `.sai`, `.clip`, `.psd`, `.ora`.

**Looks and languages**
- English interface by default, **15 languages**: English, Swedish, German, French,
  Spanish, Portuguese, Italian, Polish, Turkish, Indonesian, Russian, Ukrainian, Japanese,
  Chinese and Korean.
- Colour themes, including your own. There is a theme code you can share, and *Hot Dog Stand*
  for fans of Windows 3.1.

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
- PaintTool SAI is a trademark of SYSTEMAX. Paintsane is an independent program that reads
  its file format.

---

## På svenska

**Paintsane** är ett gratis ritprogram för Windows, webbläsaren och iPad med Apple Pencil. Det
är en **ändrad version av GrazySAI** (MIT-licens).

- **Webbläsare och iPad:** gå till https://ebbur69.github.io/Paintsane/. Välj *Dela → Lägg
  till på hemskärmen* på iPad, så startar det som en app och fungerar utan internet.
- **Windows:** ladda ner `Paintsane-windows.zip` under Releases, packa upp den och starta
  `Paintsane.exe`.

**Det nya:**
- Hela programmet körs i webbläsaren och på iPad.
- Timelapse med ett tryck.
- Gråskalevy.
- Pixel perfect för pixelpennan.
- Egna penslar från en markering.
- Text längs en båge.
- Fyllning av hela former.
- Raden med senaste färger och penslar.
- Öppnar `.procreate`-filer.
- 15 språk, inklusive svenska.
- Egna färgteman.

Programmet är byggt för att dra lite minne. Ångra-minnet anpassas efter datorns RAM. Det finns
ett lätt läge för gamla datorer, och timelapsen i webbläsaren sparar bara små packade bilder
av det som ändrats.
