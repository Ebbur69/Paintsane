# Was SAI 2 nach 2017 bekommen hat: Analyse und Plan

[English](41-sai2-after-2017.en.md) | [Русский](41-sai2-after-2017.md) | [Українська](41-sai2-after-2017.uk.md) | **Deutsch** | [Français](41-sai2-after-2017.fr.md) | [Español](41-sai2-after-2017.es.md) | [Português](41-sai2-after-2017.pt.md) | [日本語](41-sai2-after-2017.ja.md) | [中文](41-sai2-after-2017.zh.md) | [한국어](41-sai2-after-2017.ko.md)

Zusammengestellt am 21.10.2026. Der Nutzer zeichnet in Build 2017-01-19; Neues aus neueren Builds —
„erst danach“. Dieses Dokument ist ein Plan: die Arbeit folgt ihm Schritt für Schritt, jeder
Schritt ist ein eigener Release.

## Quellen

| Quelle | Was sie liefert |
|---|---|
| Änderungshistorie der offiziellen Builds (`history.txt` 2026-07-02b und Alpha 2026-10-11) | was und wann es gab, in den eigenen Worten des Entwicklers |
| Offizielle Builds 2026-07-02b und Alpha 2026-10-11 (von der Website, `~/codex/refs/sai-official/builds/`) | Live-Abgleich: ohne Lizenz funktioniert alles außer Öffnen und Speichern von Dateien; das Ergebnis wird über die Zwischenablage abgefilmt (Bild) |
| Beschriftungen und Parameternamen in diesen Builds | der Aufbau der Parameter jedes Werkzeugs |
| Eigene Analyse des offiziellen 2026-07-02b in Ghidra (`~/.claude/skills/ghidra-re`), wenn eine Formel nötig ist | nur verstehen, schreiben — eigene |

Regeln (öffentliches Repository): in Dokumenten und Code gibt es keine SAI-Adressen, keinen ihrigen
Code und keine Screenshots; der lizenzierte Teil wird nicht analysiert; Live-Abgleich nur mit
offiziellen Builds, versteckter Bildschirm, eigener Wine-Präfix.

## Live geprüft (21.10.2026)

- **Builds.** 2026-07-02b: in der Liste der erstellbaren Werkzeuge — Effektpen, Streuung, Unschärfe,
  Verwischung, Füllkübel, Verlauf; Gruppen „Basic / Binary / Artistic (Öl, Gouache, Kreide) /
  Ver.1 Like (u. a. Canvas + Acrylic, Paper + Acrylic, Crayon)“. **„Lasso-Füllung“ ist darin nicht
  enthalten — sie gibt es nur in Alpha 2026-10-11.** **„Liquify“ ist in keinem** (nur der Name
  innerlich vorhanden) — Punkt 6 wandert ans Ende.
- In Alpha hat die Transformation neue Modi **Lattice** und **Mesh** (Netzteiler 2×2…, Überlagerung
  „Overwrite / Blend“) — Verformung per Netz; das kann man statt „Liquify“ nehmen.
- **Lasso-Füllung (Alpha):** Umrandung — von Hand / Vieleck / beides; Kantenglättung;
  „Abgeschlossenen Bereich wählen“ — transparent / transparent mit Toleranz / ähnliche Farbe /
  deckend, „Transparenzbereich“, „Lücken verringern“, **„Spalttoleranz“, px**, Quelle — aktuelle
  Ebene / angegebene / ganzes Bild, „Erweiterungsbreite“, px, „Gefülltes nicht anfassen“, „Durch
  Auswahl hindurch“. Ohne abgeschlossenen Bereich — füllt einfach das Umrandete (Kante um 1 px
  geglättet). Damit — füllt nur Bereiche, **die die Kante der Umrandung nicht berühren**: ein Ring
  mit 52 px Lücke bei Toleranz 0 wurde gar nicht gefüllt, bei Toleranz 60 füllte sich das Innere,
  die Lücke wurde durch **eine gerade Strecke zwischen den Enden der Linie** geschlossen, die
  Füllung reicht bis zum äußeren Rand der Linie.
- Dialog „Neue Leinwand“ (Alpha): Vorlagen (ändern, hinzufügen), „Farbmodus“ (RGB u. a.).
- Über den Pinselparametern — eine Strichprobe (bestätigt Punkt 8).
- **Unschärfe (1.0.41):** dieselbe Unschärfe wie bei Aquarell, aber ohne Farbe; Abdruck 0,93 der
  Größe, Breite 50 % — 0,88 ihrer Größe; Profile bei 50 und 100 px — bis 4–7 Stufen in der Mitte,
  bis 16 am Rand.
- **Verwischung (1.0.42):** in SAI — Verschieben von Pixeln entlang des Pinselwegs (der Streifen
  wandert in der Mitte des Strichs um ~½ des zurückgelegten Wegs, um ~¼ in 10 px von der Mitte, am
  Rand kaum) mit Verwischung. Bei uns — Modell „Verschiebung unter dem Abdruck um einen Bruchteil
  des Schritts + Puffer, der mit dem Pinsel mitfährt“ (0,87 der Größe; 0,83 / 0,22 / 0,7), per
  Suche gefunden; bis ~30 Stufen am Rand des Flecks. „Einfärben“ nicht abgeglichen.
- **Runde Symmetrie:** „Teilung“ N mit „Linearer Symmetrie“ — N Achsen und 2N Kopien, ohne sie N
  Drehungen; die erste Achse ist die Vertikale durch die Mitte.
- **Streuung (Scatter):** standardmäßig 50 px, min. Größe 50 %, Härte 100 %, Schritt 25 %, Form —
  einfacher Kreis, eine Form pro Schritt. Blatt mit 8 Strichen per Maus (Größe 10, Schritt 201 %):
  „Verstreuung“ S — Verschiebung quer zum Strich gleichmäßig bis ±S·Größe (bei 201 % — ±20 px,
  σ 11,5–11,8); „In alle Richtungen“ — auch längs, unabhängig (Quadrat); „Nach Gauss“ bei 99 % —
  σ 4,4 (≈ 0,44·S, Ränder bis ±1,3·S); Größenstreuung 100 % — Faktor 1 − u (mittlerer Durchmesser
  nach Farbe 4,0 von 8,5); Zahl 2 mit Streuung 100 % — im Mittel 1,5 Formen, bei Zahl 1 wirkt die
  Streuung nicht; Tonstreuung 100 % — über den ganzen Kreis, Helligkeit 100 % — ±100 % mit
  Abschneidung (die Hälfte der Formen in Weiß bleibt weiß). Modus „Winkel nach“: keine / auto /
  Stiftrichtung.
- **Effektpen:** Modus aus der Liste der Ebenenmodi; „Multiplizieren“ mit Rot (252, 0, 0) auf
  dasselbe — 249, auf Transparentem — gewöhnliche Farbe. Bei uns — Formel des Ebenenmodus mit der
  Abdeckung des Strichs als Deckkraft.
- **Netzverformung (Alpha 2026-10-11):** in der Transformation — „Gitter“ und „Netz“, „Teilung“
  2×2, 3×3, 4×4, 5×5 oder eigene, „Überlagerung“ darüber / mischen. „Gitter“ — Linien zwischen den
  Knoten gerade, das Bild reicht nicht bis zum Knoten: bei 2×2 verschiebt die Verschiebung des
  mittleren Knotens um (60, 40) die Bildmitte genau um (15, 10), also um ¼ — das ist ein
  quadratischer Spline über die Knoten; bei 3×3 folgt das Bild dem Knoten etwa 0,4–0,5 und klingt
  zu den fernen Rändern ab (bei uns — eingeklemmter quadratischer B-Spline der
  Knotenverschiebungen, in Grenzen weniger Pixel). „Netz“ — Linien durch die Knoten, das Bild geht
  durch den Knoten hindurch (bei uns — Katmull-Rom-Spline über die Knotenverschiebungen; SAI teilt
  die Abschnitte wohl nach Sehnenlänge — linke und rechte Hälfte nicht gleichmäßig gekrümmt, bei uns
  symmetrisch).
- **Binary-Register (2026-07-02b):** „BinPen“, „PixArt Pen“, binäre „Eraser“, „SelPen“, „SelErs“,
  „Bucket“. Beim Pixelpen — 1 px, min. Größe 0 %, „Opacity“ 255, Algorithmus „Simple (ohne
  Druck)“, Pipette „Normal / Layer ARGB“; beim binären Radiergummi — 50 px, „Simple“. Die Punkte
  des Pixelpens bei Größen 1…20 — ein Kreispunkt, dessen Zentrum innerhalb des Größenkreises
  liegt, Größe auf ganzzahlig gerundet (2,3 → 2, 2,6 → 3, 3,5 → 4; 9 → 69 Punkte, 20 → 316) —
  deckt sich mit unserem binären Pen Punkt für Punkt. Pipette „Layer ARGB“ ist bei uns nicht
  gemacht.
- **Pinsel-Kleinigkeiten (nach den SAI-Zeilen 2024):** „Minimum Pressure for Brush Stroke“ in den
  Einstellungen („dämpft die Empfindlichkeit auf den Druckaufbau“); „Anti-Hook“ bei „Verschieden“
  des Pinsels („Länge der abgeschnittenen Haken an beiden Enden des Strichs“, in Bildschirmpunkten);
  „Anti-Ripple for Flatten Brush“ („dämpft die Welle direkt an der flächsten großen Pinsel“) —
  abgeglichen mit lebendiger SAI 2026 (1.4.0): das Häkchen ist standardmäßig eingeschaltet;
  Airbrush 100 px der flächsten Stufe, Strich schräg — ohne Häkchen randbreit ~4 px wellig
  (Streuung entlang des Strichs 6 Stufen von 240), mit Häkchen Rand steiler und fast eben (0,8).
  Unser Rand (Strichmaske direkt an der härtesten Stufe ab 20 px) deckt sich mit „eingeschaltet“
  bis 1–2 Stufen (Streuung 2,5), deshalb gibt es kein eigenes Häkchen: ausgeschaltet würde es nur
  die Welle zurückbringen.
- **Leinwandvorlagen und „Einstellungen merken“:** Dialog „Neue Leinwand“ SAI 2026 — Liste der
  Vorlagen („512 × 512 - 72ppi“ u. a.) mit Tasten „ändern“ und „hinzufügen“; bei den Werkzeugen
  SAI 2020+ — „Reserve Current Settings“ / „Restore Reserved Settings“ (bei uns — im Menü der
  Werkzeugzelle, mit Rückgängigmachung der Rückkehr).
- **Lineale (2017-11-24):** Menü „Ruler“ SAI 2026 — Straight, Ellipse, Parallel Lines, Concentric
  Ellipse, Vanishing Point. Ein Lineal unter Wine zu zeigen misslang (Fehler „Windows function
  call failed“), deshalb das Verhalten nach dem Sinn der Namen: parallele — der Strich geht einfach
  parallel zum Lineal vom Startpunkt, konzentrische — auf einem Ellipsen mit demselben Zentrum und
  derselben Form durch den Startpunkt, Fluchtpunkt — auf einem Strahl zum Punkt. Auf echtem Windows
  abgleichen.
- **Asset-Manager (nach den SAI-Zeilen 2024):** „Asset Manager“ — Probensätze, Skizzen, Papier der
  Ebene, Pinselformen, Streuungsformen, Pinseltexturen, eigene Werkzeuge für Ebenen; Gruppen mit
  „[ Unorganized ]“; neue Ressource — „Black on White BG“, „White on Black BG“, „Layer Image (A
  only)“, „Layer Image (ARGB)“. Bei uns — alles außer eigenen Werkzeugen nach Ebenentypen; ARGB —
  seit 1.4.0 (der Abdruck legt eigene Farben ab).
- **Kleinigkeiten 2026 (Punkt 13):** gemacht Glättung beim Lasso, Umwandlung der Leinwand in
  Grautöne mit Warnung, Liste der Leinwände im Menü „Ansicht“, Leeren der „Letzten“; der Modus der
  Auswahloperation war auf der Leiste schon früher. „Lücken in den Spitzen verringern“ bei Stäbchen
  und Füllung in 1.4.0 nach lebendigem Abgleich gemacht: arbeitet zusammen mit „Spalttoleranz“ und
  füllt die Spitzen sich verjüngender Linien nach.
- **Kontrollschritt (Punkt 1) gemacht.** Das Bleistiftblatt (5 Härten × Größen 1–100, Linie 20,
  Dichte 100, Maus) in 2026-07-02b gegen dasselbe Blatt 2017: bei mittleren Härten tragen die
  Abdrücke 2026 20–35 % weniger Farbe und sind 10–15 % kleiner im Durchmesser (Stufe 50 %); Linien
  20 px fast dieselben (21 = 21 px, beim weichen 23 gegen 27). Die Größliste ist anders:
  1 → 1,5 → 2 → 2,3 → 2,6 → 3 (2017: 1 → 1,3 → 1,6 → 2 → 2,5 → 3). Schlussfolgerung: neue
  Werkzeuge werden am Strich 2026 gemessen; vorhandene Pinsel bleiben. Das Blatt wird außerhalb des
  Repository gelagert.
- Vorsicht: ein neuer Wine-Präfix verweist auf die echten „Dokumente“ des Nutzers — die Verweise
  werden gleich nach dem Erstellen des Präfix durch eigene Ordner ersetzt.

## Hauptbeschränkungen

1. **Dateien müssen in SAI 2017 öffnbar bleiben.** Neues wird nicht in SAI'e eigene Blöcke
   geschrieben. In 2026 ist das symmetrische Lineal eine eigene Ebenart, binäre Striche der
   Konturebene — innerlich in `liwk`; nichts von beiden schreiben wir so. Werkzeuge — in den
   Einstellungen und `.gsbrush`; Zustand des Bildes — in eigenen Blöcken (wie `gs3d`/`gs3a` der
   3D-Ebene, geprüft in SAI des Nutzers).
2. **Die Pinsel-Engine 2026 ist nicht die 2017.** Sie wurde neu abgestimmt (Standardeinstellungen
   „Pinsel“ 2026-07-12, Verjüngung der Pinsel Ver.1 2026-09-20 u. a.). Neue Werkzeuge — **eigene
   Arten**; vorhandene (Bleistift, Pinsel, Aquarell, Marker…), mit 2017 abgeglichen, bleiben
   unverändert. Vor jedem Abgleich — Kontrollschritt: dieselben Bleistift-, Pinsel- und
   Aquarellstriche in 2026-07-02b gegen unsere Blätter 2017; neue Werkzeuge werden am Basisstrich
   2026 gemessen.
3. **Abgleich per Skript, nicht per Klick.** Probestriche werden mit dem virtuellen Stift gezeichnet
   (`crates/virtual-tablet`), das Ergebnis wird aus der Zwischenablage geholt; Screenshots nur für
   Fenster und Standardeinstellungen.

## Was es schon gibt

| Was | Wo bei uns | Zustand |
|---|---|---|
| Binärer Pen (2016) | `crates/paint-brush/src/lib.rs:100` | vorhanden |
| Pen und Radiergummi der Auswahl (2020) | `crates/paint-brush/src/lib.rs:103` | vorhanden |
| Schnitt der Auswahlen Alt+Shift (2019-07-28) | `crates/paint-core/src/selection.rs:17` | vorhanden |
| Farbhistorie (2020-01-07) | `crates/paint-app/src/main.rs:1142` | vorhanden |
| Skizze (2017-08-15) | `crates/paint-app/src/main.rs:590` | vorhanden |
| Modi Linear Burn/Dodge/Light | `crates/paint-core/src/blend.rs:18` | vorhanden |
| Shift + Druck — Gerade vom Ende des letzten Strichs | `crates/paint-app/src/main.rs:4167` | vorhanden; Shift **nach** Anfang des Strichs (2026-09-15) — fehlt |
| Symmetrie | `crates/paint-app/src/main.rs:1361`, `crates/paint-core/src/stroke.rs:14` | nur 2 Achsen durch die Mitte; in SAI — Linie/Punkt, bis 20 Teile |
| Lineale | `crates/paint-app/src/ruler.rs:28` | Gerade, Ellipse, Perspektive; parallele Linien, konzentrische Ellipsen, Fluchtpunkt — fehlen |
| Wiederherstellung nach Ausfall, Historie auf Platte | vorhanden | vorhanden |
| Abschneiden der „Haken“ | `crates/paint-core/src/vectorize.rs:127` | nur fest, beim Konturpen; Einstellung (2018-04-28) fehlt |
| Strichprobe | nur in der Werkstatt (`paint-studio`) | im Programm selbst fehlt (in SAI seit 2018-09-17) |
| Unschärfe | Filter `crates/paint-core/src/filters.rs:219`, Aquarell-Unschärfe | Werkzeug „Unschärfe“ fehlt |
| Mischen ohne Farbe bei leichtem Druck | `crates/paint-core/src/mix.rs:331` | Grundlage für „Verwischung“ |
| Vorlagen der Leinwandgrößen (2018-04-28) | Dialog „Neue Leinwand“ — nur Breite und Höhe | fehlt |

## Was fehlt: Analyse nach Punkten

Für jeden: was SAI tut (Datum nach Historie), was wir haben, wie machen, wo gespeichert, was zu
messen, Abnahme, Aufwand (T ≈ ein Tag Arbeit, ungefähr).

### 1. Lasso-Füllung (Lasso Fill)
- SAI: einen Bereich umranden — er wird mit Farbe gefüllt (erwähnt in der Historie 2026-08-13; wird
  als Werkzeug angelegt). **Zuerst prüfen** in 2026-07-02b, ob es ihn erstellen lässt und welche
  Einstellungen er hat.
- Bei uns: Lasso-Auswahl und Füllung gibt es — vereinigen: Lasso-Kontur → Maske → Füllung mit Rand.
- Speicherung: Werkzeug in den Einstellungen. Messen: Rand (Glättung), Füllung über Transparentem.
- Abnahme: Probestriche decken sich mit SAI 2026 am Rand (±2/255). Aufwand: 1 T.

### 2. Werkzeug „Unschärfe“ (Blur, 2020-01-07)
- SAI: ein Pinsel, der unter sich unscharf macht; Parameter „Unschärfestärke vom Druck“,
  „Unschärfebreite“.
- Bei uns: Aquarell-Unschärfe (`blur_pressure`) und Gaußfilter — als Grundlage nehmen.
- Speicherung: neue Werkzeugart in `.gsbrush` (Formatversion +1). Messen: Unschärfeprofil einer
  Stufe bei verschiedenen Druck und Breite. Abnahme: Profil ±3/255. Aufwand: 2 T.

### 3. „Verwischung“ (Smudge, 2017-11-22)
- SAI: zieht die Farbe der Leinwand; Parameter „Einfärben“ und „Druck ohne Färbung“ (Druckbereich,
  in dem nur verwischt wird).
- Bei uns: Mischen in `mix.rs` (schon „leichter Druck — nur verwischen“).
- Speicherung: neue Art in `.gsbrush`. Messen: Strich über farbige Streifen bei 3 Drücken.
- Abnahme: Länge des „Schwanzes“ und Farbe ±5/255. Aufwand: 2–3 T.

### 4. Symmetrie: Linie und Punkt, bis 20 Teile (2019-07-28)
- SAI: Symmetrie-Lineal — Zentrum und Winkel, gespiegelt an der Linie oder Drehung um den Punkt,
  2–20 Teile; wirkt auf alle Pinsel (seit 2024-02-22 — auch auf Kurven, Geraden).
- Bei uns: zwei Achsen durch die Leinwandmitte (`Mirror`).
- Wie: `Mirror` verallgemeinern auf „Zentrum, Winkel, N, Spiegel ja/nee“; Griffe auf der Leinwand
  wie beim Lineal.
- Speicherung: im eigenen Bildblock (SAI 2017 sieht ihn nicht); **nicht** als SAI-Ebene. Messen:
  nur Geometrie (Drehung/Spiegelung der Punkte). Abnahme: 20 Teile, Abdrücke decken sich mit der
  Drehung bis 0,5 px; nahtloser Modus bricht nicht. Aufwand: 2 T.

### 5. Streuungs-Pinsel (Scattering, 2018-09-17 und 2019-05-18) und Effektpen (Effect Pen, 2019-05-18)
- SAI: eigener Streuungs-Pinsel — Formen werden um den Strich gestreut; Parameter: Größe und
  Größenstreuung, Winkel und seine Streuung, Seitenverhältnis und Streuung, Zahl pro Mal und ihre
  Streuung, Schritt, Dichte, Härte, Zerstreuung, „nach Gauss“, „in alle Richtungen“, ganzzahlige
  Koordinaten, Streuung von Ton, Sättigung, Helligkeit und „Haupt- → Hintergrundfarbe“, „zu jeder
  Form oder zum Strich“, Überlagerungsmodus als Zeichenmodus. Effektpen — der Strich wird im
  Ebenenmodus überlagert.
- Bei uns: Bildformen (`Tip`), Dynamik mit Zufall, Überlagerungsmodi — Grundlage ist da.
- Speicherung: neue Arten in `.gsbrush`; Parameter — nach SAI-Namen. Messen: Verteilung (Hunderte
  Abdrücke auf dem Blatt, Histogramme der Abstände und Winkel), Farbstreuungen.
- Abnahme: Verteilungen decken sich nach Mittel und Streuung (±10 %); Effektpen — pixelweise mit
  Modi ±3/255. Aufwand: 4–5 T.

### 6. „Liquify“ (Liquify)
- In der Historie **nicht** unter dem Neuen; nur der Name des Werkzeugs. **Erster Schritt** — in
  2026-07-02b prüfen, ob es erstellt wird und welche Modi es hat. Wenn versteckt oder nicht
  fertig — der Punkt wandert ans Ende; Modi versprechen wir nicht, solange wir sie nicht gesehen
  haben.
- Wie (wenn es gibt): Netz von Verschiebungen, Pinsel „stoßen / drehen / pressen / aufblasen /
  wiederherstellen“ — nach dem, was sich in SAI als herausstellt; Vorschau ohne Schreiben in die
  Historie, Ergebnis — ein Schritt.
- Aufwand: 3–4 T nach der Prüfung.

### 7. Pixelpen und binäre Radiergummis, Pen und Radiergummi der Auswahl (2020-01-07)
- SAI: „Pixelpen“ (früher „Binärer Pen“), binärer Radiergummi, binäre Pen und Radiergummi der
  Auswahl — ohne Glättung, genau nach Pixeln.
- Bei uns: binärer Pen ist da; der Rest — dieselben Arten mit binärer Form.
- Speicherung: `.gsbrush`. Messen: Formen kleiner Größen 1–10 px. Abnahme: pixelweise.
  Aufwand: 1–2 T.

### 8. Pinsel-Kleinigkeiten
- Minimaldruck für den Strich (mit Kreis der minimalen Größe, 2024-08-14), Einstellung des
  Abschneidens der Haken beim Konturpen (2018-04-28), „Gegen Welle“ bei flachen großen Pinseln
  (2017-11-22), Shift nach Anfang des Strichs — gerade nach Horizontal/Vertikal (2026-09-15),
  Strichprobe im Programm selbst (2018-09-17).
- Speicherung: Einstellungen und `.gsbrush`. Abnahme — bei jedem einzelne Probe. Aufwand: 2–3 T.

### 9. Vorlagen der Leinwandgrößen (2018-04-28), Einstellungen merken und zurückholen (2020-01-07)
- Dialog „Neue Leinwand“: Liste der Vorlagen (hinzufügen, ändern, löschen, Reihenfolge); beim
  Werkzeug — „merken“ und „zurückholen“ (mit Rückgängigmachung der Rückkehr).
- Speicherung: Programmeinstellungen. Aufwand: 1–2 T.

### 10. Lineale: parallele Linien, konzentrische Ellipsen, Fluchtpunkt (2017-11-24)
- Drei Arten in `ruler.rs` hinzufügen; Bearbeitung mit Griffen wie bei den vorhandenen.
- Speicherung: im eigenen Block (Lineale SAI 2026 — Ebenen, die schreiben wir nicht). Aufwand: 2 T.

### 11. Gruppen und „Asset-Manager“ (2020-01-07), Probensätze der Farbe
- Gruppen für Werkzeuge, Formen, Texturen, Proben, Skizzen; Fenster für Reihenfolge und Verschieben.
- Speicherung: Einstellungen. Aufwand: 3 T. Weniger Nutzen — später.

### 12. Binäre Werkzeuge der Konturebene (2020-01-07)
- Pen, Radiergummi, Kurve, Dicke für binäre Striche. In der SAI-Datei 2026 sind sie innerlich in
  `liwk` — SAI 2017 liest eine solche Ebene wohl nicht. Machen nur, wenn die Striche bei uns
  getrennt gespeichert werden und in `liwk` Kompatibles geschrieben wird. Letzter Punkt.

### 13. Aus 2026 — nach Kräften
- Stäbchen und Füllung: „Lücken verringern“ in den Spitzen (2026-08-31); Modus der Auswahloperation
  in den Werkzeugeinstellungen (2026-07-27); Stabilisator beim Lasso (2026-10-11); Umwandlung des
  Bildes in Grautöne mit Warnung; Liste der Arten im Menü „Ansicht“; Leeren der „Letzten“.

### Nicht machen
- Übernehmen der Einstellungen aus SAI Ver.1, Tabellenmodus „wie Ver.1“ (WinTab), Verteilung über
  P-Kerne Intel — bei uns hat das mit dem Zeichnen nichts zu tun (wir haben eigene Stifteingabe
  und eigenen Thread-Pool).

## Reihenfolge der Arbeiten

Zuerst das, womit man täglich arbeitet und was die Dateien nicht anrührt und leicht prüfbar ist.
Deshalb gehen die billigen und häufigen Punkte den früher versprochenen Streuung, „Liquify“ und
Linealen voraus:

1. Kontrollschritt: Basisstriche 2026-07-02b gegen Blätter 2017 (ohne das nicht kalibrieren).
2. Lasso-Füllung — nach Prüfung, dass das Werkzeug da ist.
3. Unschärfe.
4. Verwischung.
5. Symmetrie mit Linie und Punkt bis 20 Teile.
6. Streuungs-Pinsel und Effektpen.
7. „Liquify“ — nach Prüfung, dass das Werkzeug da ist und welche Modi.
8. Pixelpen und binäre Radiergummis.
9. Pinsel-Kleinigkeiten (Minimaldruck, Haken, gegen Welle, Shift nach Anfang, Strichprobe).
10. Leinwandvorlagen; Einstellungen merken/zurückholen.
11. Neue Lineale.
12. Gruppen und Asset-Manager.
13. Kleinigkeiten 2026.
14. Binäre Kontur — wenn sich kompatible Speicherung findet.

## Bei jedem Zeichenwerkzeug — bei der Abgabe prüfen

- Historie (ein Strich — ein Schritt) und Protokoll der Prozessaufzeichnung.
- Symmetrie, nahtloser Modus, Stabilisator, Lineale.
- Verbot auf 3D-, Kontur-, Figuren- und Textebenen.
- Übersetzungen in 9 Sprachen; Handbuch ru/en; Roadmap ru/en.
- Zeile in der Selbstprüfung (`--self-test`) — um unter Windows zu prüfen.
- Speichern und Lesen von `.gsbrush`, Kompatibilität alter Pinseldateien.
