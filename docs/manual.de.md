# GrazySAI — Benutzerhandbuch

[English](manual.en.md) | [Русский](manual.md) | [Українська](manual.uk.md) | **Deutsch** | [Français](manual.fr.md) | [Español](manual.es.md) | [Português](manual.pt.md) | [日本語](manual.ja.md) | [中文](manual.zh.md) | [한국어](manual.ko.md)

GrazySAI ist ein Zeichenprogramm, das am PaintTool SAI 2 orientiert ist: Pinsel, die Farbe mit der Leinwand mischen, Ebenen, Auswahlen, Lineale und Grafiktablett-Stifte. Es bietet mehr: Animation, Marionetten-Verformung, 3D-Ebenen und Dock-Panelle wie in Clip Studio. Es läuft auf Windows und Linux (es existieren auch FreeBSD-Builds), öffnet und speichert `.sai2`-Dateien und liest PaintTool SAI 1 `.sai`-Dateien.

Wenn Sie bereits in SAI gezeichnet haben, ist das meiste, was Sie kennen, vorhanden: „wie in SAI" im Text bedeutet genau das. Falls nicht, kein Problem: „Die ersten zehn Minuten“ führt von einer leeren Leinwand zu einem gespeicherten Bild.

**So nutzen Sie dieses Handbuch**

- **Gerade installiert?** Lesen Sie „Installation und Start“ und „Die ersten zehn Minuten“.
- **Möchten Sie etwas Bestimmtes tun?** Öffnen Sie „Wie geht das?“: kurze Antworten, die zu den Details führen.
- **Wollen Sie die Details?** Die Kapitel folgen der Arbeitsabfolge: Fenster → Pinsel und Farbe → Ebenen → Leinwand und Ansicht → Animation und 3D → Dateien → persönliche Einstellungen.
- **Stoßen Sie auf ein unbekanntes Wort?** Es wird im „Glossar“ am Ende erklärt.

„Ebene → Neue Ebene“ ist ein Menüpfad: das „Ebene“-Menü, der „Neue Ebene“-Eintrag. Tastenkürzel sind auf Windows und Linux identisch; Strg ist die Strg-Taste.

**Inhalt**

- [Installation und Start](#chapter-1)
- [Die ersten zehn Minuten](#chapter-2)
- [Wie geht das?](#chapter-3)
- [Das Programmfenster](#chapter-4)
- [Grafiktablett und Stift](#chapter-5)
- [Pinsel und Malwerkzeuge](#chapter-6)
- [Farbe](#chapter-7)
- [Füllung und Farbverlauf](#chapter-8)
- [Textebenen](#chapter-9)
- [Ebenen](#chapter-10)
- [Auswählen und Verschieben](#chapter-11)
- [Leinwand und Ansicht](#chapter-12)
- [Lineale und Symmetrie](#chapter-13)
- [Filter](#chapter-14)
- [Animation und Marionettenwerkzeug](#chapter-15)
- [3D-Ebene](#chapter-16)
- [Pinselbibliothek](#chapter-17)
- [Pinselwerkstatt (GrazySAI Studio)](#chapter-18)
- [Plugins](#chapter-19)
- [Dateien und Formate](#chapter-20)
- [Konverter (GrazySAI Convert)](#chapter-21)
- [Programm anpassen](#chapter-22)
- [Glossar](#chapter-23)
- [Unterschiede zu SAI](#chapter-24)
- [Fehlerbehebung](#chapter-25)


<a id="chapter-1"></a>

## Installation und Start

Ready-Builds finden Sie auf der [Releases](https://github.com/grazyping/GrazySAI/releases)-Seite.

- **Windows**: laden Sie `GrazySAI-…-windows-x86_64.zip` herunter, entpacken Sie es und starten Sie `GrazySAI.exe`. Eine Installation ist nicht erforderlich.
- **Linux**: laden Sie `GrazySAI-…-linux-x86_64.tar.gz` herunter, entpacken Sie es und starten Sie `./GrazySAI` (Sie können eine Datei übergeben: `./GrazySAI drawing.sai2`).

Windows 7, Windows 8 und FreeBSD haben ihre eigenen Builds auf derselben Seite.

Eine Datei kann auch durch Ziehen auf das Fenster geöffnet werden.

### Aktualisierung

Beim Start prüft das Programm GitHub auf eine neuere Version. Falls eine verfügbar ist, erscheint rechts in der Menüleiste „⬆ Version … ist erschienen“. Klicken Sie darauf, um die Änderungen zu sehen, und drücken Sie „Laden und installieren“: Das Programm lädt das Archiv herunter, überprüft es und installiert die neue Version anstelle der alten. Die neue Version startet nach einem Neustart („Jetzt neu starten“ – sobald die Leinwand gespeichert ist). Fällt das Update aus (kein Netzwerk, keine Schreibrechte im Programmordner), bietet das Fenster die Release-Seite an, sodass Sie es manuell herunterladen können.

Der Start-Check kann deaktiviert werden: „Hilfe → Beim Start nach Updates suchen“. Zum manuellen Check: „Hilfe → Nach Updates suchen…“. Die Projektseite ist „GitHub“ rechts in der Menüleiste oder „Hilfe → GrazySAI auf GitHub“. Auf Windows wird Windows 10 (1803) oder neuer benötigt.

### Sprache

Die Benutzeroberfläche ist in 10 Sprachen übersetzt: English, Русский, Українська, Deutsch, Français, Español, Português (Brasil), 日本語, 简体中文, 한국어. Beim ersten Start verwendet GrazySAI die System-Sprache (Englisch, falls diese nicht in der Liste steht). Um sie zu ändern: „Fenster → Sprache (Language)“ – die Sprache wechselt sofort, ohne Neustart, und die Auswahl wird gespeichert. Für Japanisch, Chinesisch und Koreanisch wird eine System-Schriftart mit CJK-Zeichen benötigt (immer auf Windows vorhanden; auf Linux das Noto CJK-Paket).

<a id="chapter-2"></a>

## Die ersten zehn Minuten

Eine kurze Lektion: Von einer leeren Leinwand bis zum gespeicherten Bild. Alles kann rückgängig gemacht werden – **Ctrl+Z** wiederholt einen Schritt, **Ctrl+Y** bringt ihn zurück.

1. **Leinwand erstellen.** „Datei → Neue Leinwand“ (Ctrl+N): Wählen Sie eine Größen-Voreinstellung, z. B. 1200×900, und drücken Sie OK. Die Leinwand öffnet sich in einem Tab unter dem Arbeitsbereich. Beim ersten Start ist bereits eine leere Leinwand vorhanden.
2. **Pinsel wählen.** Im Pinselraster, in der Werkzeug-Spalte neben der Leinwand, klicken Sie auf **Bleistift** für Linien oder **Pinsel** für weiche Striche und Farbmischung. Die Tasten `[` und `]` oder der „Größe“-Schieberegler unter dem Raster ändern die Größe; „Härte“ reicht von weicher Kante bis scharf.
3. **Farbe wählen.** Der Ring des Farbrades ist der Farbton, das Quadrat darin ist die Sättigung (rechts) und die Helligkeit (oben). Eine Farbe, die bereits im Bild vorkommt, wird mit **Alt + Klick** ausgewählt.
4. **Malen.** Der Druck auf den Stift verändert die Dicke und Dichte. Eine Maus funktioniert ebenfalls: der Druck ist dann konstant, und sein Wert wird in der Statusleiste angezeigt. Für eine gleichmäßigere Linie aktivieren Sie „Stabilisator“ in der oberen Leiste (Standardwert 3): die Linie verzögert sich leicht hinter dem Stift, erscheint aber glatt.
5. **Einen Fehler korrigieren.** Strg+Z; der **Radierer** ist die E-Taste. Bei vielen Fehlern öffnen Sie „Fenster → Verlauf“ und klicken auf den gewünschten Schritt, zu dem Sie zurückkehren möchten.
6. **Auf separaten Ebenen malen.** Der Button „Neue Ebene“ befindet sich unter der Ebenenliste links. Ein Bild auf seiner eigenen Ebene kann mit dem Auge ausgeblendet, halbtransparent („Deckkraft“) gemacht und durch Ziehen der Ebene in der Liste neu angeordnet werden. Das „Deckkraft erhalten“-Symbol ermöglicht es, das Gemalte neu zu färben, ohne seine Kanten zu verlassen.
7. **Einen Bereich füllen.** Das **Füllen**-Werkzeug (in der Werkzeugspalte oberhalb des Pinselrasters): klicken Sie auf einen geschlossenen Bereich. Wenn die Farbe durch Lücken im Umriss sickert, aktivieren Sie in den Werkzeugoptionen „Lücken schließen“.
8. **Ansicht verschieben.** Mausrad — Zoom am Cursor; Leertaste + Ziehen (oder mittlere Maustaste) — Verschieben; Umschalt+PageUp und Umschalt+PageDown — Rotation um 15°; H — Spiegeln. Nur die Anzeige ändert sich, nicht das Bild. Eine gespiegelte Ansicht ist ein schneller Weg, um schief gezeichnete Linien zu erkennen.
9. **Speichern.** Strg+S schreibt eine `.sai2`-Datei mit allen Ebenen (SAI 2 öffnet sie ebenfalls). Um das Bild anzuzeigen oder zu senden, verwenden Sie „Datei → Exportieren…“ (PNG, JPEG, …); für Photoshop nutzen Sie „Speichern unter“ und wählen PSD.
10. **Was als Nächstes?** „Wie geht das?“ hat fertige Antworten; „Ebenen“ behandelt Masken, Zuschneiden und Effekte; „Animation und Marionettenwerkzeug“ sowie „3D-Ebene“ sind Funktionen, die SAI nicht bietet.

<a id="chapter-3"></a>

## Wie geht das?

Kurze Antworten auf häufige Fragen. Die Details finden sich in den in Klammern genannten Kapiteln.

### Malen

- **Ich brauche eine gerade Linie.** Erhöhen Sie den Wert für „Stabilisator“ in der oberen Leiste. Der Button „Gerade Linie“ daneben zeichnet eine gerade Linie ab dem Punkt, an dem Sie klicken, und Umschalt gedrückt während eines Strichs führt ihn streng horizontal oder vertikal weiter. Für linienähnliche Linien verwenden Sie „Lineal → Lineal anzeigen“ (Strg+R). („Pinsel und Malwerkzeuge“, „Lineale und Symmetrie“)
- **Ich möchte Farben, die sich wie echte mischen.** Wählen Sie Pinsel, Wasser oder Marker und erhöhen Sie in den Pinsel-Einstellungen „Mischen“ und „Beständigkeit“. („Pinsel und Malwerkzeuge“)
- **Ich benötige eine Farbe aus einem Bild.** Alt + Klick entnimmt eine Farbe aus der Leinwand. Platzieren Sie die Probe daneben: „Fenster → Referenzbild…“ oder ziehen Sie das Bild auf das Fenster, während Sie Ctrl gedrückt halten. („Leinwand und Ansicht“)
- **Malen Sie symmetrisch.** „Lineal → Symmetrie“: spiegeln horizontal, vertikal, auf beiden Achsen oder „Radial“. („Lineale und Symmetrie“)
- **Malen Sie eine nahtlose Textur.** „Ansicht → Endlosmodus (Leinwand wiederholt sich)“: die Leinwand wiederholt sich als Kacheln und ein Strich, der die Kante verlässt, kommt auf der anderen Seite wieder zurück. („Leinwand und Ansicht“)
- **Füllen Sie Bereiche unter Linienkunst.** Der Eimer mit „Lücken schließen“. Oder platzieren Sie Farbflecken in den Bereichen auf einer neuen Ebene und wählen Sie „Ebene → Nach Linien einfärben“. Wenn die Linienkunst auf einer separaten Ebene liegt, markieren Sie sie als „Auswahlquelle“. („Füllen“, „Ebenen“)

### Ebenen und Auswahl

- **Probieren Sie Farben aus, ohne das Bild zu verderben.** Malen Sie auf einer separaten Ebene oder setzen Sie „Ebene → Neue Korrekturebene“ darüber. („Ebenen“)
- **Malen Sie innerhalb der Linien.** Schalten Sie für die Ebene „Schnittmaske“ ein (sie zeigt nur innerhalb der darunterliegenden Ebene) oder das „Deckkraft erhalten“-Sperre. („Ebenen“)
- **Verstecken Sie einen Teil einer Ebene, ohne zu löschen.** Der Button „Neue Ebenenmaske“ unter der Ebenenliste: Schwarz in der Maske versteckt, Weiß bringt zurück. („Ebenen“)
- **Verschieben, drehen oder strecken Sie ein Stück.** Wählen Sie es aus (M — Rechteck, L — Lasso, W — Zauberstab), dann Ctrl+T; Enter wendet an, Esc abbricht. Um es nur zu verschieben, Ctrl + ziehen. („Auswählen und Verschieben“)
- **Verschieben Sie eine Ebene nach oben oder unten.** Ziehen Sie sie in der Ebenenliste oder drücken Sie Ctrl+`[` und Ctrl+`]`. („Ebenen“)

### Dateien

- **Öffnen Sie ein SAI-Bild.** Ziehen Sie die `.sai2`-Datei auf das Fenster oder verwenden Sie „Datei → Öffnen“ (Ctrl+O). Ebenen, Modi, Masken und Kurven werden erhalten. („Dateien und Formate“)
- **Reichen Sie ein Bild an Photoshop oder Krita weiter.** „Datei → Speichern unter“ und wählen Sie PSD (für Krita und GIMP funktioniert OpenRaster auch): Ebenen, Ordner und Modi werden übernommen. („Dateien und Formate“)
- **Bild senden.** „Datei → Exportieren…“ → PNG, JPEG, WebP und andere (abgeflacht). Ein Wasserzeichen — „Datei → Wasserzeichen…“. („Dateien und Formate“)
- **Viele Dateien auf einmal konvertieren.** Das GrazySAI Convert-Programm. („Konverter”)
- **Arbeit nach einem Absturz wiederherstellen.** Programm erneut starten: es bietet die Wiederherstellung der letzten Kopie an (bei Änderungen wird jede 3 Minuten eine Kopie geschrieben). („Einstellungen und Wiederherstellung“)
- **Kunden zeigen, dass ich es gemalt habe.** „Datei → Prozessaufnahme → Aufnahme starten“, dann „Video exportieren…“. („Dateien und Formate“)

### Weitere Möglichkeiten

- **Pinsel von Clip Studio, Krita, Photoshop, GIMP hinzufügen.** Die Pinsel-Dateien auf das Fenster ziehen — sie landen in der „Pinselbibliothek“. („Pinselbibliothek“)
- **Eigene Pinsel erstellen.** Die Pinsel-Einstellungen im Raster ändern; um ihn als Datei zu speichern: Rechtsklick auf den Pinsel → „Pinsel speichern…“. Für feine Arbeiten und Ausprobieren gibt es die Pinselwerkstatt. („Pinsel und Malwerkzeuge“, „Pinselwerkstatt”)
- **GIF-Animation erstellen.** „Animation → Neuer Animationsordner“, die Frames (Cels) zeichnen, dann „Animation → Animation exportieren“. („Animation und Marionettenwerkzeug“)
- **Bild animieren, ohne neu zu zeichnen.** „Ebene → Puppet…“: Nadeln platzieren und ziehen. („Animation und Marionettenwerkzeug“)
- **Über eine Pose einer Figur malen.** „Ebene → Neue 3D-Ebene…“: Modell laden, Pose einstellen, darüber malen oder in Linien umwandeln. („3D-Ebene“)
- **Panels wie in Clip Studio anordnen.** „Fenster → Andockbare Bedienfelder“. („Das Programmfenster“)
- **Taste zuweisen oder eigene Buttons bauen.** „Fenster → Tastenkürzel…“ und „Fenster → Schnellzugriff“; Strg+Umschalt+P findet jeden Befehl nach Name. („Programm anpassen“)
- **Eine Reihe von Aktionen wiederholen.** „Fenster → Automatische Aktionen…“: einmal aufnehmen, mit einer Taste abspielen. („Programm anpassen“)

<a id="chapter-4"></a>

## Das Programmfenster

Das Fenster besteht aus fünf Bereichen:

- **Die Menüleiste und die Schnellleiste** oben. Unter der Menüleiste befinden sich Buttons für Rückgängig, Auswahl, Zoom, Ansichtsdrehung und Spiegelung, „Stabilisator“ und das Lineal.
- **Die linke Spalte**: der Navigator (die gesamte Leinwand als kleine Kopie), Ebeneneigenschaften (Mischmodus, Deckkraft, Sperren, „Schnittmaske“, „Auswahlquelle“), Ebenen-Buttons und die Ebenenliste mit Vorschauen.
- **Die Werkzeugspalte** neben der Leinwand: Farbrad, Registerkarten für Werkzeuggruppen, gängige Werkzeuge (Auswählen, Lasso, Zauberstab, Füllung und Farbverlauf, Verschieben, Zoom, Hand, Farbwähler), Haupt- und Hintergrundfarbe, Pinselraster, Vorschau des Strichs und Einstellungen des aktuellen Pinsels.
- **Die Leinwand** in der Mitte, mit Registerkarten der geöffneten Bilder darunter.
- **Die Statusleiste** unten: Nachrichten, woher der Druck kommt (Stift oder Maus), „Laufwerk belegt“ (die Festplatte, die die Rückgängig-Historie speichert) und „Speicher belegt“.

Die Panels können neu angeordnet werden: **Tab** versteckt alle Panels und lässt nur die Leinwand, „Fenster → anzeigen“ schaltet jedes Panel einzeln ein, jede Spalte kann nach rechts verschoben werden („Navigator- und Ebenenpanel rechts“, „Farb- und Werkzeugpanel rechts“), und „Andockbare Bedienfelder“ (unten) ermöglicht eine beliebige Anordnung.

### Navigator

Der **Navigator**, wie in SAI: die gesamte Leinwand als kleine Kopie, ein dunkler Rahmen für den im Fenster gezeigten Bereich, mit einer Linie von seinem Zentrum zur oberen Ansichtsgrenze (sie dreht sich mit der Ansicht). Ziehen von einem beliebigen Punkt verschiebt die Ansicht um den gleichen Betrag; ein Klick springt die Ansicht nicht.

### Häufig verwendete Werkzeuge

Die gängigen Werkzeuge — Auswählen, Lasso, Zauberstab, Füllung und Farbverlauf, Verschieben, Zoom, Hand, Farbwähler — stehen über dem Pinselraster. Jedes hat eigene Buttons im Panel. Auswählen hat den Modus (ersetzen, hinzufügen, subtrahieren, schneiden; Shift und Alt funktionieren weiterhin), „Alle“, „Auswahl aufheben“, „Umkehren“; Verschieben hat Ebenen-Spiegelung und Rotation; Zoom, Hand und Rotate haben Zoom, „An Fenster anpassen“, Rotation, Spiegelung und Zurücksetzen der Position.

### Freie und andockbare Bedienfelder

„Fenster → Getrennte Bedienfelder“ (wie in SAI): Werkzeuge, Farbe, Ebenen oder Navigator — jedes Panel in eigenem Fenster, das auf einen anderen Monitor gehen kann; Schließen dieses Fensters setzt das Panel zurück.

„Fenster → Andockbare Bedienfelder“ bietet ein Layout im Stil von Clip Studio: Navigator, Ebenen, Farbe, Werkzeuge, Zeitleiste und die Leinwand selbst werden zu Tabs. Ziehen Sie einen Tab und der Zielpunkt leuchtet auf – eine Kante eines anderen Panels, ein Tab daneben oder ein schwebendes Fenster über der Leinwand (loslassen, weg von den Markierungen). Das Kreuz auf einem Tab versteckt das Panel, ähnlich wie „Fenster → anzeigen“. Das Layout und die Positionen der schwebenden Fenster werden in Arbeitsbereichen gespeichert; „Bedienfeld-Anordnung zurücksetzen“ bringt die SAI-Spalten zurück. Mit der Option deaktiviert bleiben die Panels in zwei Spalten wie in SAI.

### Verlauf und dunkles Design

„Fenster → Verlauf“ listet die Schritte auf: Klicken Sie auf einen Schritt, um das Bild in den Zustand nach diesem Schritt zurückzusetzen (abgebrochene Schritte werden gedimmt angezeigt und können ebenfalls angeklickt werden); „Ausgangszustand“ geht zum Anfang zurück.

Im Menü „Fenster“ gibt es „Dunkles Design“: dunkle Panels und Menüs; Leinwand, Papier und Zeichnungsfarben bleiben unverändert.

### Weitere Befehle in den Menüs „Fenster“ und „Ansicht“

Tastenkürzel in Menüpunkten und Tooltips können ausgeblendet werden: „Fenster → Tastenkürzel anzeigen“.

Das Menü „Fenster“ wie in SAI: UI-Skala (100–200%), Farb- und Werkzeugpanel sowie Navigator und Ebenenpanel rechts oder links, Vollbild (F11, Shift+Tab), „Alle Panels anzeigen“ (Tab lässt nur die Leinwand), „anzeigen“ für jedes Panel einzeln (Navigator, Ebenen, Farbe, Werkzeuge, Schnellleiste, Ansichtstabs, Statusleiste), Punktzeiger für Pinsel, Pinselgrößenkreis. Das Farbpanel hat einen **Kreidestift** (letzte Taste): Malen Sie damit mit dem aktuellen Pinsel (mit Stiftdruck, in Bildschirmpixeln), um eine Farbe zu mischen; Alt + Klicken oder Rechtsklick wählt eine Farbe, „×“ löscht sie. Das Menü „Ansicht“: Ansicht drehen und spiegeln, „Ansichtsposition zurücksetzen“ (Home), „Ansichtswinkel zurücksetzen“ (Shift+Home), 100% (Ctrl+Alt+0). Zoom-Prozente wie in SAI sind in Bildschirmpixeln: Bei Windows-Skalierung 125–150% zeigt 100% ein Bildschirmpixel pro Bildschirmpixel, ohne Unschärfe.

<a id="chapter-5"></a>

## Grafiktablett und Stift

- **Windows**: der Stift wird über Windows Ink durchgereicht (aktivieren Sie es im Treiber; bei XPPen: „Windows Ink“). WinTab kann für Druckempfindlichkeit, Neigung und Rotation aktiviert werden: „Einstellungen → Windows: Stift über WinTab“ (eine neue Option, nicht mit einem echten Tablet geprüft; falls kein Druck empfangen wird, deaktivieren Sie es).
- **Linux**: Druckempfindlichkeit, Neigung und Rotation werden direkt ausgelesen (XInput 2), nichts muss eingerichtet werden.
- Die Neigung und Rotation des Stifts sind Eingaben für Pinseldynamik („Stiftneigung“, „Neigungsrichtung“, „Stiftdrehung“). Marken, Treiber und geprüfte Modelle: `docs/42-tablets.de.md`.
- Die Rückseite des Stifts ist ein Radierer.
- Die Tasten am Stift entsprechen den mittleren und rechten Maustasten: „Optionen → Untere Stifttaste / Obere Stifttaste“ — Hand, Picker, Palette am Cursor, Rückgängig oder nichts. Die Express-Tasten des Tablets werden vom Treiber zu Tastaturtasten umgewandelt — weisen Sie GrazySAI-Verknüpfungen ihnen im Treiber zu.
- Die Statusleiste unten zeigt, woher der Druck aktuell kommt („Stift“ oder „Maus“) und seinen Wert.

<a id="chapter-6"></a>

## Pinsel und Malwerkzeuge

Alle Pinsel befinden sich im **Raster** in der Werkzeugspalte. Wählen Sie eine Zelle: die Einstellungen dieses Pinsels erscheinen darunter, und darüber eine Vorschau des Strichs, die sich mit ihnen ändert. Im Folgenden wird erklärt, was jede Einstellung bedeutet, danach die speziellen Pinsel (Streuer, Pixelstift, Verunreinigen, Weichzeichner).

Im Raster: **Bleistift**, **Airbrush**, **Pinsel**, **Wasser**, **Marker**, **Radierer**, **Auswahlstift** (Auswahlstift), **Auswahlradierer** (Auswahlradierer), **Verlauf**. Die Standards entsprechen einem neuen Werkzeug in SAI.

Wie in SAI kann das Raster geändert werden: Rechtsklick auf eine leere Zelle für ein neues Werkzeug der benötigten Art (einschließlich des **Binärstift** — Linien ohne Antialiasing — und des **Füllen**); Rechtsklick auf ein Werkzeug für „Duplizieren“, „Löschen…“, „Eigenschaften…“ (seiner eigene Name und eine zweite Zeile darunter) und „In Gruppe“. Die Liste der neuen Werkzeuge zeigt Symbole. Das Raster wird zwischen Durchläufen beibehalten.

**Werkzeuggruppen** sind Registerkarten über den allgemeinen Werkzeugen, wie in SAI 2: „Basis“ und „Binär“ (binäre und Pixelkunst-Stifte, binäre Radierer, Eimer). Rechtsklick auf eine Registerkarte für „Neue Gruppe“, „Umbenennen…“, „Gruppe löschen“ (die Werkzeuge dieser Gruppe werden in die erste Gruppe verschoben). Die Auswahl eines Werkzeugs über dessen Tastenkürzel öffnet dessen Gruppe.

| Einstellung | Wirkung |
|---|---|
| Härte | Fünf Kantenstufen, vom weichsten bis zum härtesten |
| Größe | Durchmesser in Pixel; `[` und `]` — vorherige oder nächste Größe aus dem Größenraster. Die Liste links der Leiste ist der Leistenbereich, wie in SAI: ×0,1 (0,1–10), ×1 (1–100), ×5 (5–500), ×10 (10–1000), ×50 (50–5000) |
| Minimum | Größe bei der hellsten Druckstärke; das Stift-Symbol in der Zeile schaltet Druck auf Größe ein |
| Dichte, Min. Dichte | Strich-Deckkraft und ihr Wert bei leichter Druckstärke; das Stift-Symbol — Druck auf Dichte |
| „Druck auf Mischen“ | Mischpinsel: Druck verändert das Mischen |
| Form, Textur | Die Liste und die Stärke werden stets angezeigt; das Dreieck links öffnet den Rest |
| Mischen, Verdünnung, Persistenz | Nur Pinsel, Wasser und Marker (siehe unten) |
| Erweiterte Einstellungen: Schärfe, Verstärkte Dichte, „Druck auf Dichte wie in Version 1“ | Feinjustierung von Kante und Dichte, wie in SAI; die Symbole rechts im Header sind „Gespeicherte Einstellungen wiederherstellen“ und „Aktuelle Einstellungen merken“ |

Das Größenraster kann nur Zahlen anzeigen und über den Pinsel-Einstellungen platziert werden: „Fenster → Größenliste nur als Zahlen“ und „Größenliste oberhalb der Pinseleinstellungen“. Der untere Bereich des Ansicht-Menüs listet die offenen Leinwände mit ihrem Zoom, wie in SAI.

**Stabilisator** (Schnell-Leiste): 0–100 und S-1…S-7 — je höher, desto glatter die Linie und desto stärker verzögert sie sich hinter dem Stift. (Die Referenz SAI beschränkte einfache Ebenen auf 15; nach Nutzerfeedback wurde der Bereich auf 100 erweitert — gleicher Algorithmus.)

**Gerade Linie** (Schnell-Leiste-Button, wie in SAI): Jeder Strich ist eine gerade Linie von dort, wo er beginnt. Mit Shift gedrückt wird eine Linie vom Ende des letzten Strichs gezeichnet.

**Mischen mit der Leinwand** (Pinsel, Wasser, Marker):

- „Mischen“ — wie viel Leinwandfarbe in die Farbe gemischt wird;
- „Verdünnung“ — wie viel Leinwand-Transparenz die Farbe aufnimmt;
- „Beständigkeit“ — wie lange die Farbe beim Ziehen mitgezogen wird;
- „Weichz.-Druck“ — unter diesem Druck wischt der Pinsel nur.

Wasser verwischt auch die darunterliegende Ebene.

**Dynamik** (der Abschnitt „Dynamik“): Die Links „Eingabe → Kurve → Parameter“ oben in SAI-Druck. Eingaben: Druck, Geschwindigkeit, Strichrichtung, Abstand vom Strichstart, Zufall (Geschwindigkeit und Abstand haben eine „Skala“ – wie viele Pixel den vollen Bereich ausmachen). Parameter: Größe, Dichte (Multiplikatoren), Spitzenrotation und Dicke, Streuung über den Strich. Die Kurve hat 4 Punkte: Die Endpunkte bewegen sich hoch und runter, die mittleren beliebig; die Kurve kann auch fallen. Beispiele: „Abstand → Größe“ mit einer fallenden Kurve verjüngt den Strich; „Zufall → Streuung“ erzeugt Spritzer; „Geschwindigkeit → Dichte“ fallend macht schnelle Striche leichter. Mehrere Links zu einem Parameter multiplizieren sich (Rotation und Streuung addieren sich). „Aus Plugin“ – benutzerdefinierte Dynamik von einem installierten Plugin (eine Funktion pro Tupfer, siehe docs/36-plugins.de.md). Dynamik wird im Pinsel gespeichert.

**Form und Textur** (die Abschnitte „Form“ und „Textur“ wie in SAI 2):

- „Form“ – ein einfacher Kreis oder ein Fleck aus dem `blotmap`-Ordner: die Kante des Strichs wird unregelmäßig, gefolgt vom Muster. „Stärke“ setzt, wie viel davon wirkt, „Zoom“ die Mustergröße (10–500 %). Pinselhärte ändert, wie scharf der Fleck ist. Nach den Flecken folgt die Liste mit den Borsten aus dem `bristle`-Ordner: jedes Haar zieht seine eigene Linie entlang des Strichs; „Haargröße“, „Haar min.“, „Zufall“, „Richtung“ (Keine, Automatisch, Stift-Richtung).
- „Textur“ – ein Muster aus dem `brushtex`-Ordner oder das Papier der aktuellen Ebene: in einem Muster halten die dunklen Bereiche Farbe zurück, bei Papieren der Ebene die hellen (wie in SAI). „Stärke“, „Zoom“, „Von Min. Deckkraft abh.“ (das Muster wirkt bei dünnen Pinseln und leichtem Druck schwächer).
- „Spitze“ (im Abschnitt „Form“) — ein Kreis oder ein Bild: jeder Tupfer des Strichs wird mit diesem Bild gezeichnet (die längere Seite ist die Pinselgröße), „Drehen“ setzt den Winkel. „Bild hinzufügen…“ in der Liste, ein Bild mit Shift in das Fenster ziehen oder ein GIMP-Pinsel `.gbr` öffnen verwandelt ein Bild in die Spitze des aktuellen Werkzeugs: dunkel auf weiß oder opak auf transparent ist Farbe. Spitzen werden im Einstellungen-Ordner unter `tips` gespeichert. Der Standardabstand der Tupfer beträgt 10 % der Größe. Mit einer Spitze ist der Pinselcursor der Bildrahmen mit seiner Rotation.
- „Spitzendicke“ quetscht die Spitze entlang ihrer zweiten Achse (ein runder Pinsel wird zu einer Ellipse), „Drehen“ setzt den Winkel, „entlang des Strichs“ dreht die Spitze mit der Strichrichtung: das erzeugt einen Kalligraphiestift (beispielsweise Dicke 20 %, Rotation 45°).
- Ein Bildset (GIMP `.gih`-Pinsel, Sets in Krita und CSP-Pinsel) — die Tupfer ändern sich entlang des Strichs: in der Reihenfolge oder „zufällig“ (die Zeile „Satz“ im Abschnitt „Form“).
- Photoshop-Pinsel `.abr` („Datei → Öffnen“, Drag & Drop oder „Bild hinzufügen…“): jeder Pinsel im Datei wird zu einer separaten Spitze in der „Spitze“-Liste, der erste geht zum aktuellen Pinsel. Nur die Pinselbilder werden übernommen; Photoshop-Einstellungen (Abstand, Streuung usw.) werden nicht mitübertragen.
- Muster sind an die Leinwand gebunden, nicht an den Strich. Die Musterdateien stammen von SAI: wenn die Listen leer sind, geben Sie direkt im Abschnitt den SAI-Ordner (mit `blotmap` und `brushtex`) ein; der Papierordner funktioniert ebenfalls.

### Streuung und Effektstift

Das Rasterwerkzeug „Streuung“ (Scatter aus SAI 2 2018+): Jeder Schritt eines Strichs platziert eine oder mehrere Formen (die Spitze aus „Form → Spitze“ oder ein Kreis). Der Bereich „Streuung“: „Winkel nach“ (keine, automatisch, Stift-Richtung), Winkel und dessen Jitter, Formskalierung und Größenjitter, „Streuweite“ — eine Verschiebung quer zum Strich bis zu zwei Pinselgrößen („Alle Richtungen“ fügt eine Verschiebung entlang hinzu, „Gauß“ hält die Formen näher an der Linie), „B:H“ und dessen Jitter, „Anzahl“ pro Schritt und dessen Jitter, „Absolute Größe“, „Ganzzahlige Pos.“. Farbe: „Vordergrund → Hintergrund“, Farbton, Sättigung und Helligkeitsjitter — für den gesamten Strich oder „Auf jede Form“. Die Verteilungen wurden gegen live SAI 2026 geprüft.

Der „Effektstift“ ist ein einfacher Stift, dessen Strich mit dem im „Modus“-Liste gewählten Mischmodus (multiply, screen, overlay, shade, shine und andere) weitergeht: über Farbe gemäß der Modusformel, über transparente Pixel wie normaler Pinsel. Die „Modus“-Liste funktioniert auch für Scatter.

### Pixel-Art-Stift und binäre Werkzeuge

Der „Pixel-Art-Stift“ (Registerkarte „Binary“ in SAI 2) malt Punkte ohne Antialiasing und ohne Druckempfindlichkeit: Die Größe wird auf eine ganze Zahl gerundet und ein Punkt ist ein Kreis aus Pixeln genau wie in SAI (geprüft bei Größen 1–20). Es gibt auch einen binären Radiergummi, einen binären Auswahlstift und Radiergummi. „Pipette → Ebenenfarbe (ARGB)“ (Pixel Art Pen): Alt-Klick nimmt die Farbe und Opazität des aktuellen Pixels der aktuellen Ebene; ein transparentes Pixel lässt den Stift radieren.

Fertige SAI 2-Gruppen: Rechtsklick auf ein Werkzeuggruppen-Tab → „Gruppe wie in SAI 2“ → „Ver.1“ (SAI 1-Stil-Werkzeuge: Bleistift, Pinsel, Wasser, „Leinwand“, „Paper“, „Crayon“ etc.) oder „Künstlerisch“ (Bleistift, Wasser, Öl, Gouache, Kreide). Formen und Texturen kommen aus dem SAI 2-Ordner, falls dieser eingestellt ist; ohne ihn malen die Werkzeuge ohne diese.

### Wischfinger

Das Rasterwerkzeug „Wischfinger“ (ab SAI 2 2017-11+): Zieht Leinwandfarbe mit dem Pinsel, wie ein Finger; legt keinen eigenen Pinsel auf. Stärke folgt Dichte und Druck. „Einfärben“ (standardmäßig aus) mischt die Pinsel-Farbe ein; unter „Druck ohne Farbe“ zieht der Pinsel nur. Verhalten angepasst an live SAI 2026 (eigenes Modell, nicht SAI-Code).

### Weichzeichnen

Das Rasterwerkzeug „Weichzeichnen“ (ab SAI 2 2020; Rechtsklick auf eine leere Zelle): Ein Pinsel, der nur das darunterliegende Bild verschwächt und keine Farbe aufträgt. „Weichzeichnerbreite“ legt fest, wie weit die Unschärfe reicht; die Dichte folgt dem Druck (leichter Druck – eine leichte Unschärfe). Gegenübergestellt mit dem offiziellen Live-Test von SAI 2 2026.

### Pinseleinstellungen

- Oberhalb der Pinselparameter – eine Vorschau des Strichs dieses Pinsels; sie folgt den Einstellungen.
- „Erweitert → Anti-Haken“ kürzt die Biegungen an den Strichenden, die kürzer sind als die angegebene Länge (in Bildschirmpixeln), wenn der Stift angehoben wird; während der Stift bewegt wird, verzögert sich das Strichende um diese Länge.
- Drückt man Shift während eines Strichs, bleibt dieser gerade – horizontal oder vertikal (nach der ersten Bewegung); Shift loslassen und der Strich ist wieder frei.
- „Optionen… → Mindestdruck für Pinselstrich“ – geringerer Druck malt nicht (schützt vor versehentlichen Berührungen), und der Pinseldruck wird vom Schwellenwert abgezählt; der Cursor zeigt den kleinsten Kreisdurchmesser an.
- Rechtsklick auf eine Werkzeugzelle: „Aktuelle Einstellungen merken“, „Gespeicherte Einstellungen wiederherstellen“, „Wiederherstellung rückgängig“.

<a id="chapter-7"></a>

## Farbe

Die Hauptfarben malen, die Hintergrundfarbe sitzt daneben (tauschen sie mit dem Pfeil oder der Taste X). Eine Farbe kann am Rad, mit Schiebereglern, am Mischer, aus Farbkacheln oder mit dem Farbwähler gewählt werden.

- Farbrad: Der Ring ist der Farbton, das Quadrat ist die Sättigung (nach rechts) und der Wert (nach oben).
- Die Knöpfe oberhalb des Rads zeigen und verbergen die Ansichten des Farbpanels: das Rad, RGB-Schiebereglern (rot, grün, blau, 0–255), HSV-Schiebereglern (Farbton 0–359, Sättigung und Wert 0–100; „Fenster → HSV/HSL-Modus“: V-HSV als Standard von SAI, HSL oder HSV). Mehrere können gleichzeitig angezeigt werden; die Auswahl wird gespeichert.
- Color Mixer (vierter Knopf): vier Balken. Ein Klick auf ein Ende eines Balkens setzt die aktuelle Farbe dort; ein Klick oder Ziehen in der Mitte nimmt die gemischte Farbe – ein Marker zeigt, wo.
- Farbkacheln (fünfter Knopf): Klick auf eine Zelle nimmt ihre Farbe; Rechtsklick – „Farbe speichern“ (die aktuelle speichern) oder „Farbe löschen“. Zwei Reihen sind sichtbar, scrollen für den Rest. Der Mixer und die Kacheln bleiben zwischen den Starts erhalten.
- Eine mit dem Pinsel aufgetragene Farbe wird in die erste leere Farbkachel eingeblendet (befüllte Kacheln bleiben erhalten). Eine GIMP- (`.gpl`) oder Krita- (`.kpl`) Farbpalette kann mit „Datei → Öffnen“ geöffnet oder per Drag & Drop auf das Fenster abgelegt werden; ihre Farben füllen die Kacheln nacheinander (und ersetzen die alten).
- Der Pfeil neben den Haupt- und Hintergrundfarbquadraten (oder die Taste X) tauscht diese beiden Farben.
- Farbwähler: Alt + Klick (oder das Werkzeug Farbwähler; sein Panel hat den Eintrag „Nur aktuelle Ebene“).

<a id="chapter-8"></a>

## Füllung und Farbverlauf

Drei Füllmethoden: Eimer (ein Bereich einer Farbe), Lasso-Füllung (ein umrissener Bereich) und Farbverlauf (ein sanfter Übergang).

### Füllen

- Der **Eimer** füllt einen zusammenhängenden Bereich ähnlicher Farbe mit der Hauptfarbe. Die Toleranz funktioniert wie beim Zauberstab.
- **Lücken schließen** (Eimer und Zauberstab): Die Füllung sickert nicht durch Unterbrechungen in der Linienzeichnung bis zu doppelt so großer Breite; **Unter die Linie** — die Füllung geht so viele Pixel unter den Linienrand, sodass kein heller Rand bleibt. Bei sehr großen Leinwänden ist das Füllen mit diesen Optionen langsamer.
- **Kleine Auslassungen verringern** (zusammen mit „Lücken schließen“, wie in SAI 2026): Die Füllung dringt bis in die allerfeinsten Spitzen sich verjüngender Linien und schwacher Strichschwänze vor, wo sonst unbedeckte Pixel verbleiben.
- **Alt+Entf** füllt die Auswahl (ohne Auswahl — die gesamte Ebene).

### Farbverlauf

Die Zelle „Farbverlauf“ im Pinselraster (wie in SAI). Über die Leinwand ziehen — die Farbe ändert sich gleichmäßig von Start bis Ende; die Endpunkte können verschoben und die Einstellungen angepasst werden, bis „Anwenden“ (Enter) gedrückt wird; Esc abbricht.

- „Form“: „Linear“ oder „Kreis“ (vom Start nach außen).
- „Farbe“: „Vordergrund → Hintergrund“ oder „Vordergrund → Transparenz“.
- „Umkehren“ tauscht die Enden, „S-Kurve“ macht ihn in den Endbereichen weicher.
- Bei einer Auswahl landet der Verlauf nur innerhalb dieser; die Transparenzsperrung bewahrt die Deckkraft.

### Lasso-Füllung

Das Rasterwerkzeug „Lasso-Füllung“ (Rechtsklick auf eine leere Zelle; in SAI 2 seit 2026): Einen Bereich umrissen und dieser wird mit der Hauptfarbe gefüllt. Freiform, polygonal (Klicks; Doppelklick oder Enter beendet, Esc abbricht) oder beides (freiform, solange die Taste gedrückt ist).

„Nur geschlossene Bereiche“ füllt nicht den gesamten Umriss, sondern nur das, was von Linien nach innen eingeschlossen ist (praktisch zum Füllen mehrerer Stellen auf einmal): „transparent“, „transparent (unscharf)“, „ähnliche Farbe“ (die Farbe, an der der Umriss beginnt), „nicht transparent“ und deren Toleranz. **„Lückentoleranz“** schließt Lücken in den Linien – ein Ring mit einer Lücke wird gefüllt, wenn die Toleranz mehr als die Hälfte der Lücke beträgt. „Erweitern“ wächst die Füllung um die angegebene Pixelzahl; „Gemaltes nicht füllen“ füllt nur leere Pixel; „Suchen in“ – aktuelle Ebene, Ebenen mit der Markierung „Auswahlquelle“ oder das zusammengeführte Bild. Die Füllung bleibt innerhalb der Auswahl, es sei denn, „Auswahl ignorieren“ ist aktiviert.

<a id="chapter-9"></a>

## Textebenen

Textebenen aus `.sai2` werden mit der im SAI gewählten Schriftart angezeigt (falls installiert) und so gespeichert, wie sie waren. Das Textwerkzeug („T“-Taste) funktioniert wie in SAI: Ein Klick auf die Leinwand erstellt sofort eine Textebene, und Sie tippen direkt auf die Leinwand (Enter für eine neue Zeile, Pfeiltasten, Home/End, Rücktaste/Entf. Esc oder ein Werkzeugwechsel beendet die Eingabe; klicken Sie auf den ausgewählten Text, um ihn zu bearbeiten). Die Einstellungen befinden sich auf dem Werkzeugpanel: Vertikal, Farbe (die Hauptfarbe), Größe, Fett, Kursiv und eine Schriftartliste mit Suche; sie ändern den Text sofort. Die gesamte Bearbeitung ist ein einziger Rückgängig-Schritt. Pinsel malen nicht auf Text – rasterisieren Sie es zuerst („Ebene → Ebene rastern“). Perspektivische Lineale aus neueren SAI-Versionen werden nicht angezeigt, sind aber ebenfalls gespeichert.

<a id="chapter-10"></a>

## Ebenen

Eine Ebene ist ein transparentes Blatt zum Malen. Ein Bild besteht meist aus mehreren Ebenen: Linien, Farbe, Schatten, Hintergrund. So kann jeder Teil ausgeblendet, verschoben, umgefärbt oder korrigiert werden, ohne den Rest zu berühren. Ebenen sind in der Liste links gestapelt; obere liegen über unteren, und Ebenen können in Ordner gruppiert werden.

- Buttons und das „Ebene“-Menü: neue Ebene, neuer Ordner, neue Linienebene, neue Formebene, kopieren, löschen, leeren (Delete), nach unten übertragen (F), mit darunterliegender Ebene zusammenführen (Ctrl+E), Reihenfolge, spiegeln, Ebene um 90° drehen (um die Mitte des gemalten Inhalts), „Kontur“, „Helligkeit zu Deckkraft“, „Ebene rastern“, „Sichtbare zusammenführen“ (sichtbare Ebenen in eine neue Ebene, unsichtbare bleiben erhalten), „Auf eine Ebene reduzieren“, „Ebeneneigenschaften“ (Name; auch ein Doppelklick auf die Ebene).
- **„Kontur“** — wie in SAI: umrandet das Gemälte der Ebene mit der Hauptfarbe, 1–25 px innen, zentriert oder außen; „Auch an den Leinwandrändern“ umrandet zudem, wo das Gemälte die Leinwandkante erreicht.
- **Reihenfolge**: ziehe eine Ebene in der Liste mit der Maus oder dem Stift. Die gezogene Ebene verblasst an Ort und Stelle und ein Label folgt dem Cursor. Eine blaue Leiste mit Endmarkern zeigt, wo sie platziert wird (der Anfang einer Reihe — oberhalb dieser Ebene, das Ende — unterhalb, oberhalb oder unterhalb der gesamten Liste — ganz nach oben oder unten); über dem mittleren Bereich eines Ordners führt der Umriss — die Ebene geht hinein und der Ordner öffnet sich. Ein „nicht erlaubt"-Cursor bedeutet, dass sie dort nicht abgelegt werden kann (gleicher Ort oder ein Ordner in sich selbst). Die Liste scrollt an ihren Rändern, Esc hebt die Ziehbewegung auf, Ctrl+Z ruft eine abgeschlossene Bewegung zurück.
- **Eigenschaften**: Mischmodus (SAIs 28 Modi), Deckkraft, Sichtbarkeit (das Auge in der Liste), „Schnittmaske“ (nur innerhalb der darunterliegenden Ebene sichtbar), Ordner „Hindurchwirken“.
- **Sperrungen**: „Deckkraft erhalten“ (der Pinsel ändert nur die Farbe), vor dem Malen schützen, vor dem Verschieben schützen, vor Änderungen schützen.
- **„Auswahlquelle“**: der Zauberstab und der Eimer lesen die Farbe von allen markierten Ebenen zusammen. Praktisch zum Einfärben unter Linienkunst, die auf einer separaten Ebene liegt.
- **Strg + Klick auf ein Vorschaubild** — Auswahl nach der Deckkraft der Ebene. Mit Umschalt — hinzufügen, mit Alt — subtrahieren.

### Papier (Ebenentextur)

In den Ebeneneigenschaften, Abschnitt „Textur“: wähle eine Textur, Skalierung (10–500 %) und Stärke (0–100). Das Gemälte der Ebene wird uneben, wie auf Papier; funktioniert auch für Ordner.

Texturen werden aus SAI's `papertex`-Ordner entnommen (GrazySAI liefert sie nicht). Ist die Liste leer, gib im Feld oberhalb der Liste den Pfad zu diesem Ordner ein und drücke OK; der Pfad wird gespeichert. `.sai2`-Dateien mit Papier öffnen und speichern mit ihm.

### Linienzeichnungen kolorieren

Auf einer neuen Ebene platzieren Sie Farbflecken in den zu füllenden Bereichen (ein Fleck — ein Bereich, verschiedene Farben — verschiedene Bereiche) und wählen „Ebene → Nach Linien einfärben“. Die Farben breiten sich bis zu den Linien aller anderen sichtbaren Ebenen aus; kleine Lücken im Umriss (bis zu ca. 6 px) lassen die Farbe nicht durch, wenn beide Seiten eigene Flecken haben. Das Ergebnis ist eine neue „färben“-Ebene im Multiplizieren-Modus unter dem Fleckenlayer als reine Pixel, die Sie mit einem Pinsel nachbearbeiten können. Der Fleckenlayer bleibt erhalten — Sie können ihn ausblenden, wenn Sie möchten.

### Ebenenmasken

- **Erstellen**: Der Button „Neue Ebenenmaske“ unter der Ebenenliste oder „Ebene → Neue Ebenenmaske“. Ein Masken-Vorschaubild erscheint rechts neben dem Ebenen-Vorschaubild, und der Pinsel malt sofort in die Maske.
- **In der Maske malen**: Klicken Sie auf das Masken-Vorschaubild (es wird umrandet). Schwarz versteckt die Ebene, Weiß zeigt sie an, Grau zeigt sie teilweise; der Radiergummi löscht. Klicken Sie auf das Ebenen-Vorschaubild, um wieder in der Ebene zu malen.
- „Ebene → Maske anwenden“ löscht den versteckten Teil aus der Ebene und entfernt die Maske; „Maske löschen“ entfernt die Maske, ohne die Ebene zu verändern.
- Die Maske bewegt, transformiert und spiegelt sich gemeinsam mit ihrer Ebene. „Nach unten mergen“ funktioniert auch mit maskierten Ebenen: Die Maske der unteren Ebene wird auf diese angewendet.
- Masken aus SAI-Dateien öffnen und speichern.

### Ebeneneffekte

Ebeneneigenschaften, Abschnitt „Ebeneneffekte“:
- **Saum** — Die Farbe verdickt sich entlang des Randes, wie Aquarell; Breite 1–15, Stärke 0–100;
- **Zweifarbig** — Jeder Farbkanal ist entweder voll oder leer; Schwellenwert 0–100.

Nur normale Ebenen (nicht Ordner).

### Ebenenstile

„Ebene → Ebenenstil und Korrektur…“ (ähnlich wie Clip Studio's „Ebeneneigenschaften“ und Photoshop's „Layer Styles"): ein **Außenstrich** (Breite 1–64, Farbe, Deckkraft), ein **Schlagschatten** (Versatz, Unschärfe), ein äußerer **Glow** und ein **Farboverlay**. Die Pixel der Ebene bleiben unverändert — der Stil wird nur zur Anzeige und beim Abflachen berechnet; eine gestylte Ebene zeigt „fx" in der Liste. Nur normale Ebenen (keine Ordner, Linien- oder 3D-Ebenen). SAI und PSD kennen diese Stile nicht: bevor Sie die Datei übergeben, drücken Sie „Stil auf Pixel anwenden“ — der Stil wird zum Bild der Ebene (rückgängig machbar).

### Korrekturebenen

„Ebene → Neue Korrekturebene“: **Farbverlauf** (Helligkeit → Farbe über Stopps; Voreinstellungen, „Umkehren“), **Levels**, **Farbton/Sättigung**, **Helligkeit/Kontrast**, **Invertieren**, **Posterisieren**, **Schwellenwert**. Eine solche Ebene hat keine Pixel: sie färbt alles darunter in ihrem Ordner neu (auf der obersten Ebene auch das weiße Leinwandpapier, wie in Clip Studio); mit Clipping — nur die Ebene darunter. Deckkraft, Mischmodus und Maske funktionieren wie bei einer normalen Ebene; man kann nur in ihrer Maske malen. Die Einstellungen befinden sich im selben „Ebenenstil und Korrektur…“-Fenster. „Mit unterer zusammenfügen“ wendet die Korrektur auf die Pixel der darunterliegenden Ebene an. In `.sai2` bleiben Korrektur-Ebenen und Stile in GrazySAIs eigenen Blöcken erhalten: SAI zeigt eine leere Ebene und das Bild ohne Stil, das abgeflachte Bild der Datei enthält sie jedoch.

### Linien- und Formebenen

- **Linien-Ebene**:
  - der Stift zeichnet Kurven, keine Pixel;
  - wenn der Stift abhebt, wird der Strich zu einem Pfad mit Kontrollpunkten und Druckempfindlichkeit, wie in SAI.
- **Linienwerkzeuge** (im Panel, wenn eine Linien-Ebene ausgewählt ist):
  - Stift (N);
  - Linie und Kurve — Klicks platzieren Punkte und der Pfad verläuft gerade oder glatt durch sie: Doppelklick oder Enter beendet, Esc abbricht, Strg+Z entfernt den letzten Punkt;
  - Radiergummi (E) — löscht einen ganzen Pfad;
  - Stärke — setzt die Pinselgröße;
  - Farbe — färbt mit der Hauptfarbe neu;
  - Bearbeiten (I) — ziehen Sie einen Kontrollpunkt; ein Klick auf einen Punkt wählt ihn aus (oder hebt die Auswahl auf). Ziehen Sie einen ausgewählten Punkt, werden alle ausgewählten Punkte verschoben. Kurven und Punkte werden wie in SAI über die Leinwand gezeichnet: Punkte sind grüne Punkte, Enden gelbe Rauten, ausgewählte Punkte große Kreise. „Auswählen → Kontrollpunkte in Auswahl auswählen / Striche mit Auswahl auswählen“ übernehmen die Punkte (bzw. ganzen Pfade) unter dem Auswahlrahmen und lassen den Rahmen fallen; „Alle Kontrollpunkte abwählen“ löscht sie;
  - Druckempfindlichkeit (P) — ziehen Sie einen Kontrollpunkt nach oben oder unten.
- **Formebene**: „Kurve“ erstellt aus geklickten Punkten eine Form, wie die Linienführungslinie und die Kurve; „Farbe“ färbt die geklickte Form mit der Hauptfarbe um; „Bearbeiten“ zieht Knoten. Oder wählen Sie im Panel ein Rechteck, eine Ellipse oder ein Dreieck aus und ziehen Sie auf der Leinwand.
- **Rasterwerkzeuge**: Pinsel, Füllung und Filter bearbeiten diese Ebenen nicht. „Ebene → Ebene rastern“ macht die Ebene normal.
- **Speichern**: Kurven werden als Kurven in `.sai2` gespeichert.

<a id="chapter-11"></a>

## Auswählen und Verschieben

Eine Auswahl begrenzt, wo Pinsel, Füllungen und Filter wirken. Das Ausgewählte kann kopiert, verschoben und transformiert werden.

### Auswahl

| Werkzeug | Bedienung |
|---|---|
| Rechteck (M) | Ziehen; ein Klick ohne Ziehen hebt die Auswahl auf |
| Lasso (L) | Umranden. Mit „Polygon“ in den Werkzeugoptionen platzieren Klicks Ecken, Enter oder ein Doppelklick schließt, Esc abbricht; „Kantenglättung“ gibt einen weichen oder gestuften Rand |
| Zauberstab (W) | Klicken; die Toleranz ist im Panel eingestellt |
| SelPen und SelErs | Malen Sie die Auswahl mit einem Pinsel |

- Umschalttaste — zur Auswahl hinzufügen, Alt-Taste — von der Auswahl subtrahieren, Umschalttaste+Alt-Taste — den Schnitt behalten.
- Strg+A — alles auswählen, Strg+D — Auswahl aufheben, Strg+H — Rahmen verstecken oder anzeigen.
- Das Menü „Auswahl“ hat Invertieren; „Auswahl erweitern“ und „Auswahl verkleinern“ um 1–25 px mit Vorschau (Ecken werden wie in SAI in 45° abgeschnitten); vergrößern und verkleinern um 1 px.
- Pinsel, Füllung, Filter und Löschen wirken nur innerhalb der Auswahl.

### Zwischenablage

- **Strg+C** kopiert das Gemälte der Ebene innerhalb der Auswahl (ohne diese — das gesamte Gemälte), **Strg+X** schneidet aus, **Strg+V** fügt als neue Ebene oberhalb der aktuellen ein (unser eigener Kopie landet an derselben Stelle, ein Bild von einem anderen Programm in der Mitte der Leinwand); Verschieben ist nach dem Einfügen aktiviert. Wie in SAI.
- „Bearbeiten → Nach Auswahlgrenzen kopieren“ kopiert das gesamte Auswahlrechteck, ohne den weichen Rand.
- „Datei → Leinwand aus Zwischenablage“ (Strg+B) erstellt eine neue Leinwand in der Größe des Bildes in der Zwischenablage.

### Verschieben und Transformieren

- **Verschieben**: das Verschieben-Tool, Strg + Ziehen mit einem beliebigen Werkzeug oder die Pfeiltasten, wie in SAI: Strg+Pfeiltasten schneiden den ausgewählten Teil aus und verschieben ihn mit dem Umriss, Alt+Pfeiltasten verschieben nur den Auswahlumriss; ohne Auswahl verschieben beide die Ebene (um 1 px; mit Shift — um 10).
- **Transformieren (Ctrl+T)**:
  - Ecken und Seitenmittelpunkte — Größe;
  - Strg + Ecke — freie Verzerrung (jede Ecke separat);
  - das Panel hat SAIs Modi: „frei“, „Größe ändern“, „Verformen“ (Ecken ohne Strg), „Drehen“; „Perspektive“ 0–100 — 0 streckt gleichmäßig (bilinear), 100 fügt Perspektive hinzu;
  - innerhalb des Rahmens ziehen — verschieben, außerhalb — drehen;
  - die Resampling-Methode befindet sich im Panel;
  - **Gitter und Netz** (Gitterverzerrung aus SAI 2 2026): ein Gitter aus Knoten liegt über dem Bild — Unterteilung 2×2…5×5 oder eigene bis 32×32. Mit Gitter ziehen die Knoten das Bild weich (das Bild erreicht den Knoten nicht), mit Netz geht das Bild durch die Knoten hindurch. Ziehen Sie die Knoten; innerhalb — verschieben das gesamte Gitter. Überlappung: wo sich das Bild überlagert — Überschreiben oder Mischen. Wenn der Rahmen bereits verschoben wurde, wird dies zuerst angewendet und das Gitter liegt auf dem Ergebnis;
  - Enter — anwenden, Esc — abbrechen.

<a id="chapter-12"></a>

## Leinwand und Ansicht

Die **Leinwand** ist der Arbeitsbereich eines Bildes. Die **Ansicht** ist, wie Sie es sehen: Zoom, Rotation, Spiegelung. Die Ansicht kann auf jede Weise geändert werden, ohne das Bild zu verändern.

### Zoomen, Verschieben und Drehen

- **Ansicht**:
  - Mausrad — Zoom am Cursor; Leertaste oder mittlere Taste + Ziehen — Pan;
  - Zoom-Werkzeug: Klicken zum Heranzoomen, Alt + Klicken zum Herunterskalieren; aktivieren Sie in den Optionen das Links- und Rechtsziehen für ein sanftes Zoomen um den Startpunkt des Ziehvorgangs;
  - Shift+PageUp / Shift+PageDown — Rotation um 15°, Shift+Home — Winkel zurücksetzen;
  - H — Ansicht spiegeln.

Ansichtsdrehung und -spiegelung ändern nur die Darstellung, nicht das Bild.
- **Ansicht drehen** ist ein Werkzeug: Ziehen auf der Leinwand, Doppelklick zum Zurücksetzen; der Winkel und die Dreh-Buttons sind auch im Navigator vorhanden.
- „Ansicht → Pixelraster (ab 800 %)“ — feine Linien zwischen den Leinwandpixeln bei 800% Zoom und höher.
- „Ansicht → Endlosmodus (Leinwand wiederholt sich)“ — die Leinwand wird als 3×3-Fliesenmuster angezeigt, und ein Strich, der eine Kante verlässt, setzt sich an der gegenüberliegenden Kante fort: praktisch für nahtlose Texturen. Füllung, Auswahl und Filter funktionieren wie gewohnt.

### Eine zweite Ansicht des Bildes

- „Ansicht → Neue Ansicht“ fügt einen weiteren Tab desselben Leinwands hinzu mit eigenem Zoom, Position, Rotation und Spiegelung (der Tab zeigt die Ansichtnummer an). Schließen einer Ansicht behält die Leinwand bei, solange noch eine weitere Ansicht davon offen ist. Eine Taste kann in den Hotkeys zugewiesen werden.
- „Ansicht → Neue schwebende Ansicht“ öffnet ein zweites Fenster auf dieselbe Leinwand mit eigenem Zoom, Position, Rotation und Spiegelung; Sie können darin malen.
- „Fenster → Referenzbild…“ (oder ziehen Sie ein Bild mit Ctrl in das Fenster) — ein Referenzbild in einem eigenen kleinen Fenster über der Leinwand. Der „Deckkraft“-Schieberegler macht das Fenster durchsichtig, sodass die Leinwand darunter sichtbar ist; „Zoom“ oder das Rad über dem Bild vergrößern/es verkleinern es; der Farbpipette oder Alt + Klicken wählt eine Farbe aus; ziehen Sie das Fenster, um es zu verschieben. Mehrere können gleichzeitig offen sein.
- Der untere Bereich des Ansicht-Menüs listet die offenen Leinwände zum Umschalten auf. „Datei → Zuletzt verwendet → Liste leeren“.

### Größe und Hintergrund der Leinwand

Die größte Leinwand im Programmfenster beträgt 30000×30000 Punkte. Größere `.sai2`-Dateien (bis zu 100000×100000, wie in SAI 2) können mit GrazySAI Convert konvertiert werden. Bei starkem Herunterskalieren werden große Leinwände als verkleinerte Kopien angezeigt, was wenig Speicher benötigt.

- Das „Leinwand“-Menü:
  - Auflösung ändern (das Bild wird neu abgetastet);
  - Leinwandgröße ändern (das Bild wird nicht skaliert, 3×3-Anker);
  - spiegeln;
  - um 90° drehen;
  - „In Graustufen umwandeln…“ — alle Ebenen werden grau (mit Warnung; nur Rückgängig bringt die Farbe zurück).
- „Datei → Neu“ bietet Größen-Vorlagen: eine aus der Liste auswählen, „+“ fügt die aktuelle Größe hinzu, „Bearbeiten“ setzt der Vorlage die aktuelle Größe, ↑ ↓ neu anordnen, „Löschen…“; der Vorlagenname wird unten bearbeitet.
- „Leinwand → Leinwand auf Auswahl zuschneiden“ macht die Leinwand aus dem Auswahlrechteck.
- „Leinwand → Hintergrund“, wie in SAI: transparent (dargestellt als helles oder dunkles Schachbrett, weiß, schwarz oder Ihre Farbe) oder undurchsichtig weiß, schwarz oder Ihre Farbe; „Hintergrundfarbe der Leinwand“. Der Hintergrund wird in `.sai2` gespeichert, genau wie SAI.
- „Leinwand → Farbe der Ebeneneffekte“ legt fest, wie Randeffekte und Papierstrukturen eine Ebene färben: Normal, Lebendig, Tief, Multiplizieren, Ver.1 Like. Es wirkt auf die gesamte Leinwand und wird in `.sai2` gespeichert.

<a id="chapter-13"></a>

## Lineale und Symmetrie

Ein Lineal führt einen Strich. Symmetrie spiegelt ihn als Abbild.

### Lineal

„Lineal → Lineal anzeigen“ (Strg+R). Solange das Lineal angezeigt wird, liegt jeder Strich vollständig darauf, egal wo er beginnt.

- **Linear**: ein durchscheinender Streifen, die Linie ist sein Rand. Strg + Streifen ziehen zum Verschieben; mit „Drehpunkt sperren“ — zum Drehen um den Pivot (das Kreuz).
- **Ellipse**: ein Ring; Striche liegen auf seinem äußeren Rand. Strg gedrückt zeigt einen Rahmen: innen — verschieben, außen — drehen, eine Seite oder eine Ecke — dehnen.
- **Perspektive: 1, 2 oder 3 Punkte**: der Horizont, Strahlen von den Fluchtpunkten (grün, blau, rot) und Leitlinien durch den Cursor. Ein Strich verläuft gerade von seinem Startpunkt in Richtung des Fluchtpunkts, auf den seine erste Bewegung zeigt (ein Punkt gibt auch Horizontale und Vertikale, zwei Punkte geben Vertikale). Strg + Fluchtpunkt ziehen zum Verschieben. Unsere eigene Version: wird nicht im Datei gespeichert.
- **Parallele Linien**: derselbe Streifen wie Gerade, aber der Strich verläuft gerade, parallel dazu, von seinem Startpunkt aus.
- **Konzentrische Ellipsen**: derselbe Ring wie Ellipse, aber der Strich folgt der Ellipse mit gleichem Mittelpunkt, Form und Neigung durch den Startpunkt.
- **Fluchtpunkt (Strahlen)**: der Strich verläuft direkt vom Startpunkt zum Fluchtpunkt; mit gedrückter Strg-Taste und Ziehen wird der Punkt verschoben. Ein Hilfslinien-Indikator am Cursor zeigt, wohin der Strich führt.
- „Lineal ignorieren“ (im Menü oder über den Schnellzugriff-Button) — zeichnen Sie frei, ohne die Leinwand zu verbergen; „Lineal zurücksetzen“ — platziert die Leinwand wieder in der Mitte des Bildschirms.

### Symmetrie

„Lineal → Symmetrie“ spiegelt jeden Strich: „Links ↔ rechts“, „Oben ↔ unten“ oder „Beide Achsen“ (die Achse verläuft durch die Mitte der Leinwand und wird gestrichelt angezeigt). Funktioniert für alle Pinsel, den Auswahlstift und Masken. **Radial** — 1–20 Segmente um einen Mittelpunkt: „Gespiegelt“ erzeugt so viele Achsen wie Segmente (2N Kopien), ohne diese Option N rotierte Kopien; „Winkel“ dreht die erste Achse, „Mittelpunkt“ ist ein Punkt auf der Leinwand. Diese Einstellungen werden vom Programm gespeichert, nicht in `.sai2`.

<a id="chapter-14"></a>

## Filter

Das „Filter“-Menü; bei einer Auswahl wirkt der Filter nur auf den ausgewählten Bereich. Das Filter-Fenster öffnet sich mit den Einstellungen des letzten Mal (auch nach „Abbrechen“); „Zurücksetzen“ stellt die Standards wieder her. Die Vorschau wird im Hintergrund berechnet, sodass das Fenster nicht einfriert.

- **Farbton und Sättigung** (Strg+U), mit einem „färben“-Modus.
- **Helligkeit und Kontrast** (und Farbe „Tiefe“).
- **Stufen** (Eingabe- und Ausgabe-Schwarz- und Weißpunkte, Gamma) und **Gradationskurven** (Ton über eine Kurve mit zwei Punkten, ähnlich der Druckkurve).
- **Gaußscher Weichzeichner** (Radius 0,1–40) im Weichzeichner-Untermenü; daneben, wie in Clip Studio Paint: Mittelwert, Weichzeichnen und Mehrfachweichzeichnen, Objektivunschärfe (Bokeh), Bewegung, Radial und Spin-Weichzeichnen, Glätten.
- **Schärfen**, **Stärker schärfen**, **Unscharf maskieren** (Radius, Stärke, Schwellenwert) im Schärfen-Untermenü.
- **Staub entfernen** (kleine Punkte oder Löcher bis zu einer Größe) und **Linienbreite anpassen** (dünn oder dick machen um 1–20 px) im Korrektur-Untermenü.
- **Median** (Korrektur, Radius 1–5): entfernt isolierte Punkte ohne Kantenunschärfe.
- Effekt: chromatische Aberration, Rauschen, Mosaik, Kristallisieren, Retro-Film; Rendern: Perlin-Rauschen (das Muster ersetzt den Ebeneninhalt).
- Bleistift-Zeichnen (Dicke, Dunkelheit, Schraffur, Farbe behalten) und Künstlerisch (Strich, Helligkeitsstufen, Umrisse) im Effekt-Untermenü.
- Verzerrung: Pinch, Ripple, Fischaugenobjektiv, Polarkoordinaten, Welle, Drehen; Mittelpunkt und Radius werden mit Schiebereglern eingestellt.

Änderungen werden sofort auf der Leinwand angezeigt. OK wendet an, „Abbrechen“ kehrt zurück.

<a id="chapter-15"></a>

## Animation und Marionettenwerkzeug

Animation ist ein Animationsordner mit Ebenen als Frames (Cels) und einer Zeitleiste, die bestimmt, welcher Frame angezeigt wird. Marionette verformt ein Bild mit Pinseln; Schlüssel auf der Zeitleiste verwandeln das in Bewegung.

### Animation und Zeitleiste

Wie in Clip Studio Paint. „Animation → Neuer Animationsordner“ erstellt einen Ordnertrack mit dem ersten Cel „1“ und öffnet das „Zeitleiste“-Fenster. Die Ebenen innerhalb des Ordners sind Cels; „Neue Cel“ fügt das nächste hinzu und platziert es auf dem aktuellen Frame. Ein Cel bleibt erhalten, bis der nächste Schlüssel kommt; Rechtsklick auf eine Zeitleistenzelle, um zu wählen, welches Cel ab diesem Frame angezeigt wird: „Leeres Bild“, „Markierung entfernen“, „Cel kopieren“ und „Cel einfügen“ (eine Kopie der Ebene als neues Cel auf diesem Frame); alles rückgängig machbar. Ein Schlüssel kann auf einen anderen Frame gezogen werden; mit **Alt** wird er kopiert. Klick auf den Lineal oder eine Zelle springt zu diesem Frame (sein Cel wird ausgewählt). Malen ist nur im auf dem aktuellen Frame gezeigten Cel möglich. Eine Ebene, die aus dem Ordner herausbewegt oder gelöscht wird, hinterlässt leere Frames an ihren Schlüsseln.

Das Fenster hat springen zum Anfang, vorheriger, abspielen/pausieren, nächster, springen zum Ende, „Schleife“, **Zwiebelschalen** (benachbarte Cels halbtransparent und eingefärbt: frühere rot, spätere blau; Anzahl, Deckkraft und Farben in „Animation → Onion-Skin-Einstellungen…“), „Zeitleiste“ (aus – alle Cels des Ordners sind sichtbar), Bildfrequenz, Frame-Anzahl und den Wiedergabebereich.

„Animation → Animation exportieren“: **GIF**, **APNG** (animiertes PNG in voller Farbe), **PNG-Einzelbilder…** (eine Datei pro Frame) und **MP4-Video** – nur wenn ffmpeg installiert ist (sonst ist der Punkt ausgegraut). Der Wiedergabebereich wird exportiert, ohne Zwiebelschalen. In `.sai2` leben die Schlüssel und Zeitleisten-Einstellungen im eigenen Block von GrazySAI am Animationsordner; SAI zeigt den Ordner mit allen seinen Cels.

### Puppet

Wie Puppet in After Effects. „Ebene → Puppet…“ → „Zur Puppet machen“: Ein Dreiecksnetz wird entlang des Umrisses des Ebenenbildes aufgebaut (**Expansion** — Rand um den Umriss, **Dichte** — Feinheit des Netzes). Pins ziehen das Netz und das Bild verformt sich „so starr wie möglich“ (Teile dehnen sich unnötig nicht). Ein Klick auf das Bild platziert einen Pin der gewählten Art:
- **Position** — ein Punkt, den Sie ziehen;
- **Starch** — bewegt sich nicht, versteift den Bereich (**Amount**, **Extent** — Radius);
- **Bend** — Rotation und Skalierung des Bereichs um sich herum (ziehen zum Rotieren), die Position folgt von selbst;
- **Advanced** — Punkt, Rotation und Skalierung;
- **Overlap** — was vorn liegt, wenn Teile sich überlappen (**In Front**, **Extent**).

Ein Pin bewegt das gesamte Netz, der zweite rotiert (und dehnt) es um den ersten herum, ab dem dritten biegt sich das Netz. Ziehen eines Pins setzt einen Schlüssel auf dem aktuellen Timeline-Rahmen; zwischen den Schlüsseln ist die Bewegung flüssig. Ein Puppet besitzt einen eigenen Timeline-Track: Rauten markieren Rahmen mit Schlüsseln; Rechtsklick für „Schlüssel setzen“, „Markierung entfernen“, „Schlüssel kopieren“, „Schlüssel einfügen“; eine Raute kann mit Alt kopiert werden. **Strg + Ziehen** zeichnet die Bewegung frame für frame in Echtzeit auf (Rahmen wechseln im Takt der Timeline). Auf ein Puppet kann nicht gemalt werden — „Puppet entfernen“ bringt das ursprüngliche Bild zurück. Beim Export der Animation wird das Puppet für jeden Frame neu berechnet. In `.sai2` werden das Quellbild und die Pins in GrazySAIs eigenem Block gespeichert; SAI sieht das Bild des aktuellen Frames.

<a id="chapter-16"></a>

## 3D-Ebene

„Ebene → Neue 3D-Ebene…“ (oder „Datei → Öffnen“, oder die Datei in das Fenster ziehen) wandelt ein glTF-Modell (`.glb`, `.gltf`), VRM (VRoid), OBJ, FBX, PMX (MikuMikuDance) oder COLLADA-Modell (`.dae`, SketchUp) in eine Ebene um: eine Figur für Proportionen, ein Objekt, ein Raum, eine Straße. Es sind keine Modelle im Lieferumfang enthalten – bringen Sie Ihre eigenen mit. FBX stammt aus Cinema 4D, Maya, 3ds Max, Blender, Daz, Mixamo: das Skelett, Morphs (Blend Shapes), Materialien und Texturen werden gelesen – eingebettet oder neben der Datei liegend (auch im Ordner `<name>.fbm`); Achsen und Einheiten werden automatisch konvertiert. PMX bringt Knochen, Vertex-Morphs und Texturen aus den nebenstehenden Ordnern durch die Pfade in der Datei mit (Physik und Knochen-Morphs werden nicht gelesen; speichern Sie ein altes `.pmd` im PMX Editor neu als PMX). COLLADA bringt Knoten, Meshes, Materialfarben und Texturen mit; skinnierte Meshes kommen in ihrer Bind-Pose ohne Knochen an. Aus Cinema 4D verwenden Sie „File → Export → FBX“ (oder glTF). Komprimierte glTF-Meshes (Draco, meshopt) werden nicht gelesen – speichern Sie das Modell ohne Kompression.

Das „3D“-Fenster öffnet sich automatisch, wenn eine 3D-Ebene ausgewählt ist (erneut: „Ebene → 3D-Fenster“):

- „Maus auf der Leinwand“: **Kamera** – ziehen zum Orbitieren, mit Shift zum Verschieben, mit Ctrl zum Zoomen; **Pose** – die Gelenke zeigen als Punkte; ein Gelenk ergreifen und ziehen: das folgende Knochenstück dreht sich zum Zeiger hin (der Ellbogen biegt den Unterarm, die Schulter den gesamten Arm); **Malen** – die Maus funktioniert wie gewohnt.
- „Kamera“: Orbitieren, Neigen, Abstand, Bildwinkel (kleiner – flache „Teleobjektiv“-Perspektive, größer – „Weitwinkel“), Horizont, „Ins Bild einpassen“.
- „Anzeige“: Farbe und Licht (die Farben und Texturen des Modells), Tonfigur (gut zum Abzeichnen von Formen), Silhouette, Umriss; Lichtrichtung, Linienfarbe und -breite.
- „Objekte“: eine Szene kann mehrere Modelle aufnehmen („Hinzufügen…“), jedes mit eigener Position, Rotation und Größe.
- „Gelenke und Teile“: der Modellbaum; das Häkchen verbirgt ein Teil; das ausgewählte Gelenk hat exakte X, Y, Z-Winkel, „Zurücksetzen“, „Ganze Pose zurücksetzen“; Szenenteile ohne Skelett können verschoben werden.
- „Morphs (Form)“: in das Modell eingebaute Formen (Gewichtung, Gesichtsausdrücke usw.).
- **Posen**: „Pose spiegeln“ tauscht die linke und rechte Seite (Gelenke mit „Left/Right“, \".L/.R\" oder \"_L/_R\" im Namen); „Pose speichern…“ behält die Pose unter einem Namen (im `poses`-Ordner der Einstellungen; funktioniert mit einem anderen Modell, das dieselben Gelenknamen hat); „Pose übernehmen“ listet die gespeicherten auf (✕ löscht).
- **am Ende ziehen**: im „Pose“-Modus zwischen „Gelenk drehen / Ende ziehen“ umschalten. Im zweiten Modus ein Hand-, Fuß- oder anderes Gelenk ergreifen: es folgt dem Zeiger, und die beiden Gelenke darüber (Unterarm und Oberarm, Schienbein und Oberschenkel) drehen sich von selbst.
- **Kamera aus dem Perspektiv-Lineal**: „Lineal → Perspektive: 2 Punkte“ (oder 1 Punkt) anzeigen, die Fluchtpunkte auf das Bild setzen und „Nach Perspektivlineal“ drücken — Horizontneigung, Kameraneigung, Drehung und Bildwinkel folgen (bei zwei Punkten sind dies die X- und Z-Achsen des Modells, bei einem Punkt die Z-Achse).
- **In Linien**: im „3D“-Fenster, Abschnitt „Ansicht“ → „In Linien“ erstellt eine neue Linien-Schicht über der 3D-Schicht: die Kontur des Modells, Kanten und Falten (Flächen, die einen Winkel über „Knick ab“ bilden) als Kurven; verdeckte Linien werden entfernt. Farbe und Dicke wie bei der Kontur. Die Kurven können mit Linienwerkzeugen bearbeitet werden.

Jede Änderung ist ein einziger Rückgängig-Schritt (Strg+Z). Auf einer normalen Schicht darüber malen; „Ebene → Ebene rastern“ verwandelt die 3D-Schicht in eine normale Bilddatei. Das Modell ist im `.sai2`-Dateiformat enthalten; SAI 2 öffnet solche Dateien und zeigt das letzte Bild der Schicht an. Eine 3D-Schicht kann wie jede andere Schicht vom Aufnahmeprozess ausgeschlossen werden.

<a id="chapter-17"></a>

## Pinselbibliothek

Pinsel aus anderen Programmen werden in der **Bibliothek** gesammelt — dem eigenen Ordner des Programms (`library/` im Einstellungen-Ordner; die Originaldateien werden ebenfalls dort kopiert, in `originals/`).

- **Hinzufügen…**: Ziehen Sie Pinsel-Dateien in das Programmfenster — `.saitdat`, `.saitgrp` und `.ini` + `.bmp` für Streifformen (SAI 2), `.sut`, `.bfps` (Clip Studio Paint), `.kpp`, `.bundle` (Krita), `.abr` (Photoshop), `.gbr`, `.gih` (GIMP), `.gsbrush`, `.gsbrushes` (GrazySAI) — **mehrere auf einmal oder ein ganzes Verzeichnis** (Unterverzeichnisse werden ebenfalls durchsucht). Gleiches gilt für „Datei → Öffnen“ oder die „Hinzufügen…“-Schaltfläche im Bibliotheksfenster (mehrere Dateien können ausgewählt werden). Ein Pinsel desselben Sets, der bereits vorhanden ist, wird nicht doppelt hinzugefügt. Mit Shift wird ein GIMP- oder Photoshop-Bildpinsel weiterhin zur Spitze des aktuellen Pinsels.
- **Das Fenster** „Fenster → Pinselbibliothek…“ (verfügbar, wenn die Bibliothek Pinsel enthält; öffnet sich automatisch nach dem Hinzufügen bei „Neu“). Wie Krita's Preset-Docker, Clip Studio's Materialpalette und Photoshop's Pinsel-Panel: Abschnitte links — „Alle“, „Favoriten“, „Neu“, „Herkunft“ (Clip Studio, Krita, Photoshop, GIMP, GrazySAI), „Sätze“ (nach Originaldatei), „Schlagwörter“; oben Suche nach Name, Set und Tag, Kartenformat, „Karten“- oder „Liste“-Ansicht; eine Karte zeigt eine Pinselprobe, den Namen, die Quelle und das Set (ein Punkt — neu, ein Stern — Liebling).
- **Eigenes Fenster** (Standard) — eigenes Systemfenster: verschieben Sie es auf einen anderen Monitor und aktivieren Sie „Immer im Vordergrund“; deaktiviert — ein schwebendes Fenster innerhalb des Programms.
- Klicken Sie auf eine Karte, um sie auszuwählen (darunter — Name und durch Komma getrennte Tags); **Doppelklick** oder „In das Raster“ fügt den Pinsel in das Raster im Reiter „Bibliothek“ ein und wählt ihn aus (wiederum — er wird nur ausgewählt). Rechtsklick — „Zu Favoriten“, „Aus der Bibliothek entfernen“.
- Um ein **gesamtes Set** zu entfernen, klicken Sie auf „×" neben seinem Namen in „Sätze“ und bestätigen. Seine Pinsel werden aus der Bibliothek entfernt; Sicherungskopien der importierten Dateien in `originals/` bleiben erhalten.

Die benutzerdefinierten Werkzeuge von SAI 2 (ab 2020) befinden sich in „Documents\SYSTEMAX Software Development\SAIv2\settings\ custool": `nrm` für normale Ebenen, `ink` für Linienführung, `shp` für Formen. Eine `.saitdat`-Datei ist ein Werkzeug, ein `_N.saitgrp` eine Gruppe (Registerkarte); Sie können den gesamten `custool`-Ordner oder einen Registerkartenordner ablegen. Mitgenommen werden: die Art (Stift, Pinsel, Wasser, Marker, Streuen usw.), Größe, Mindestgröße, Dichte, Härte-Schritt, Druck, „Ver.1"-Druck- und Dichteverstärkung, Mischmodus, Verdünnung, Persistenz, Unschärfe-Schwelle, Form (Flecken, Borsten) und Textur – per Name aus dem SAI 2-Ordner (`brushfom`, `brushtex`). Das Linienführung-Pen, die Linie und die Kurve werden zu einem Pinsel mit denselben Einstellungen und schalten auf einer Linienführungsebene ihr Werkzeug ein; Radierer, Stärke, Farbe, Bearbeiten, Druck und die Formkurve sind hier Panel-Buttons. Binäre Linienführungswerkzeuge werden nicht konvertiert. SAI 2-Streufenformen (`settings\scatter\name.ini` und `name.bmp`) werden zu Streu-Pinseln mit dieser Form und diesen Einstellungen.

Photoshop `.abr`-Pinsel (Version 6 und höher) kommen mit ihren Einstellungen: Größe, Abstand, Rundpinsel-Härte, Spitzenwinkel und Rundheit, Druck auf Größe und Deckkraft, Streuen, Anzahl, Größen-/Winkel-/Rundheits-Jitter, Farbdynamik (Pinsel mit Streuen oder Jitter werden zu Streu-Pinseln). Textur, Dual-Pinsel, Rauschen und nasse Kanten werden übersprungen.

`.svg`-Spitzen (Krita und jedes SVG-Bild) werden als Spitzen gelesen: Schwarz ist Farbe.

Krita-Pinsel: Ein `.kpp`-Voreinstellung oder ein `.bundle`-Pack öffnen sich auf dieselbe Weise – „Datei → Öffnen“ oder per Drag & Drop; die Pinsel landen am Ende des Rasters (alle aus einem Pack). Mitgenommen werden: Größe, Deckkraft und Durchfluss, Rundpinsel-Härte („Fade"), Abstand, Druck auf Größe und Deckkraft (der untere Wert aus der Kurve), Radierer, Smudging und eine Bildspitze (`.png`, `.gbr`, `.gih`) mit ihrer Rotation. Die Spitze wird im Pack, neben der Voreinstellung, in einem `brushes`-Ordner und in den Krita-Packs auf diesem Computer gesucht. Maskierter Pinsel, Textur, Streuen und andere Krita-Sensoren werden übersprungen; die Statusleiste listet, was übersprungen wurde.

CSP-Pinsel: ein exportierter Pinsel `.sut` (in CSP: Sub tool palette → menu → „Export sub tool“) oder die `BrushPreset.bfps`-Palette, die mit „Datei → Öffnen“ oder per Drag & Drop geöffnet wird. Übertragen werden: Größe (Millimeter bei 350 dpi), Opazität und Flow (in Dichte), Härte (auf den nächsten Schritt), fester Abstand, Druck auf Größe und Opazität, Farbmischung sowie die Papierstruktur aus einem `.sut` (gespeichert im Einstellungen-Ordner unter `brushtex`). Der Pinselkopf wird aus dem CSP-Materialien-Thumbnail entnommen (eine Annäherung). Was GrazySAI vermisst — Spray, Dual Brush, Pinselkopfdicke, Aquarellrand — wird übersprungen, und die Statusleiste listet dies auf. Der Strich sieht aus wie CSP, ist aber nicht identisch: die Engines unterscheiden sich. Eine `.bfps`-Palette enthält keine Bilder (sie verweist auf CSP-Materialien), daher werden nur die Einstellungen übernommen.

### Eigene Pinsel als Dateien

Eigene Pinsel: Rechtsklick auf ein Rasterfeld → „Pinsel speichern…“ (eine `.gsbrush`-Datei) oder „Datei → Pinselsatz speichern…“ (alle Rasterwerkzeuge — `.gsbrushes`). Die Datei enthält alle Einstellungen, den Pinselkopf, die Textur und einen Beispielstrich; öffnen mit „Datei → Öffnen“ oder per Drag & Drop — die Pinsel werden ans Ende des Rasters gelegt. Flecken und Borsten aus dem SAI-Ordner wandern nur nach Namen. Dateistruktur: `docs/35-gsbrush-format.md`.

<a id="chapter-18"></a>

## Pinselwerkstatt (GrazySAI Studio)

Die Werkstatt ist ein separates Programm, in dem ein Pinsel oder ein Plugin erstellt und getestet wird, ohne ein Bild zu berühren.

Schritt für Schritt: Erstellen und Teilen eines Pinsels — [docs/37-brushes-guide.de.md](37-brushes-guide.de.md).

Ein separates Programm neben GrazySAI: `GrazySAI-Studio` (`GrazySAI-Studio.exe` auf Windows). Dort wird ein Pinsel erstellt und sofort getestet, ohne das Malprogramm zu berühren.

- Links — Einstellungen: Name, Art (Stift, Pinsel, Aquarell…), Größe und Dichte mit Druck, Härte, Abstand, Mischung, Kopf (ein Bild, GIMP-Pinsel oder „Erstellen“: Kreis, Quadrat, Spray, Kreide), Rotation und Dicke, Textur, „input → curve → parameter“-Dynamik.
- In der Mitte — der Teststreifen: Der Beispielstrich wird bei jeder Änderung neu gezeichnet, und auf dem Rest des Streifens kann mit der Maus (Druck vom „Mausdruck“-Regler) oder einem Stift gezeichnet werden. „Leeren“ wischt ihn.
- „Speichern“ / „Speichern unter“ — eine `.gsbrush`-Pinseldatei, die Sie teilen können.
- **„Export nach GrazySAI“** — der Pinsel erscheint sofort im laufenden GrazySAI (am Ende des Rasters, mit der Bezeichnung „Studio“); ein erneutes Exportieren ersetzt ihn, statt einen neuen hinzuzufügen. Es ist nicht nötig, eines der Programme zu schließen. Der Pinsel wird im Einstellungsverzeichnis unter `brushes/dev/` gespeichert.
- Sie können ein Bild oder eine Pinseldatei per Drag & Drop in das Werkstattfenster ziehen.

Der Tab **„Plugin“** ist für Plugins vorgesehen: `plugin.txt` und `main.lua` im linken Editor, „Test“ rechts — wählen Sie einen Befehl, setzen Sie dessen Felder und drücken Sie „▶ Test am Beispielbild", um „vorher" und „nachher", das Protokoll sowie einen Fehler mit seiner Zeilennummer zu sehen. „Neu aus Beispiel“ (Invertieren, Raster, Rauschen), „Speichern“ (`.gsplugin`) und **„Export nach GrazySAI“** — das Plugin erscheint sofort im „Plugins“-Menü des laufenden GrazySAI (`plugins/dev/`-Verzeichnis).

<a id="chapter-19"></a>

## Plugins

Ein Plugin fügt Befehle zum „Plugins“-Menü hinzu (eine `.gsplugin`-Datei). Zur Installation: „Datei → Öffnen“ oder die Datei per Drag & Drop in das Fenster ziehen → ein Fenster mit der Beschreibung → „Installieren“. Ein Befehl mit Parametern öffnet ein kleines Fenster (Reglertasten, Kontrollkästchen, Auswahl) → „OK“. Das Plugin verändert die aktuelle Ebene (oder erstellt neue) und läuft in einer Sandbox: kein Zugriff auf Dateien, Netzwerk oder das System, mit Speicher- und Zeitlimits; alles kann rückgängig gemacht werden. „Plugins → Plugins verwalten…“ — die Liste, Entfernung, Fehler und das Protokoll; „Plugin-Ordner öffnen“ — `plugins/` im Einstellungsverzeichnis. Wie Sie Ihr eigenes schreiben — [docs/36-plugins.de.md](36-plugins.de.md), Beispiele — `plugins/examples/` im Repository.

<a id="chapter-20"></a>

## Dateien und Formate

Das Arbeitsformat ist `.sai2`: es enthält alle Ebenen, Masken, Effekte und (für unsere Animation, Marionetten- und 3D-Ebenen sowie Stile) eigene Blöcke, die SAI 2 überspringt und den Rest des Bildes anzeigt. PSD und OpenRaster mit Ebenen dienen dem Austausch, PNG, JPEG und andere Bilder dem Veröffentlichen.

### Registerkarten und zuletzt geöffnete Dateien

Jede Leinwand hat einen eigenen Tab am unteren Rand des Fensters, wie in SAI: „Neu“, „Öffnen“ und „Leinwand aus Zwischenablage“ öffnen einen neuen Tab (ein unberührter, leerer Tab wird ersetzt). Klicken Sie auf einen Tab, um zu wechseln; das Kreuz, die mittlere Taste oder Strg+W („Datei → Schließen“) schließt ihn und fragt zunächst nach unbelegten Änderungen. Crash Recovery bewahrt eine Kopie der aktiven Leinwand. Das „Neu“-Fenster merkt sich die letzte Größe, auch nach einem Neustart.

„Datei → Zuletzt verwendet“ listet die letzten 10 Dateien auf, die geöffnet oder gespeichert wurden.

### Dialoge zum Öffnen und Speichern

**Dateianzeiger**, wie in SAI: „Datei → Öffnen/Speichern mit Dateianzeiger…“, und mit „Immer den Dateibrowser verwenden“ aktiviert auch das übliche Öffnen und Speichern unter. Der Pfad als Kette von Ordnern, Explorer und Lesezeichen links, Bildvorschauen rechts (`.sai2`, `.clip`, `.psd`, `.ora` und Bilder; zwischengespeichert im Einstellungen-Ordner). Buttons: hoch (Rücktaste), aktualisieren, neuer Ordner, umbenennen, löschen (auf Linux in den Papierkorb), aktuellen Ordner als Lesezeichen; Ansicht (Vorschau oder Liste), Sortierung (Name, Datum, Größe), Typ. Doppelklick öffnet; Enter ist OK, Esc abbricht.

„Öffnen“, „Speichern unter“ und „Exportieren…“ zeigen das Systemfenster: Datei-Explorer auf Windows, den eigenen Dialog des Desktops auf Linux (KDE, GNOME). Ohne diesen erscheint ein einfaches Fenster mit dem Dateipfad.

### Unterstützte Formate beim Öffnen und Speichern

| Format | Öffnen | Speichern |
|---|---|---|
| `.sai` (PaintTool SAI 1) | Ja: Raster-Ebenen, Ordner, Opazität und Mischmodi; Linien-Ebenen und Masken werden übersprungen | „Speichern unter“ zu `.sai2`, PSD oder OpenRaster; das ursprüngliche `.sai` wird nicht überschrieben |
| `.sai2` | Ja (Strg+O) | Strg+S, Umschalt+Strg+S (im selben Format wie SAI 2) |
| `.psd` | Ja (RGB und Graustufen, 8 und 16 Bit, Ebenenmasken) | „Speichern unter“ oder „Exportieren → PSD“: mit Ebenen, Ordnern, Modi |
| `.psb` | Ja (wie `.psd`) | „Speichern unter“ oder „Exportieren → PSB“: Photoshop-Dokument großer Größe, Seiten bis 300.000 px |
| `.ora` (OpenRaster — Krita, GIMP, MyPaint) | Ja, mit Ebenen und Ordnern | „Speichern unter“ oder „Exportieren → OpenRaster“: Ebenen, Ordnern, Modi, Opazität |
| `.png`, `.jpg`, `.bmp`, `.tga`, `.tiff`, `.webp`, `.qoi` | Ja, als eine Ebene | „Datei → Exportieren…“ (abgeflachtes Bild; JPEG bei Qualität 92, WebP verlustfrei) |
| `.gsbrush`, `.gsbrushes` (eigene Pinsel) | Ja: in die Pinselbibliothek | Rechtsklick auf eine Zelle → „Pinsel speichern…“, „Datei → Pinselsatz speichern…“ |
| `.sut`, `.bfps` (Clip Studio Paint-Pinsel) | Ja: in die Pinselbibliothek | — |
| `.kpp`, `.bundle` (Krita-Pinsel), `.gbr`, `.gih` (GIMP-Pinsel), `.abr` (Photoshop-Pinsel) | Ja: in die Pinselbibliothek | — |

### Speichern für andere Programme

„Datei → Mit Nummer speichern“ speichert neben dem Datei unter der nächsten freien Nummer: `picture.sai2` → `picture_001.sai2`, `picture_009.sai2` → `picture_010.sai2`.

„Hilfe → Optionen…“ hat „PSD und PSB — 16 Bit pro Kanal": GrazySAI arbeitet intern mit 15 Bit pro Kanal, und eine 16-Bit-Datei behält glatte Farbverläufe ohne 8-Bit-Schritte; ein sRGB-Profil wird eingebettet, sodass andere Programme das Bild nicht als linear interpretieren (in Krita geprüft). Die Datei ist deutlich größer.

SAI’s Shine, Shade, Shade/Shine, Burn, Dodge und Burn/Dodge-Modi existieren in PSD nicht — normalerweise werden sie durch die nächstgelegenen Photoshop-Modi ersetzt, und das Aussehen verschiebt sich leicht. „PSD und PSB: exaktes Aussehen bewahren" schreibt solche Ebenen als normale Ebenen mit dem fertigen Ergebnis (was unter der Ebene zusammen mit ihr) aus: das Aussehen ist identisch, aber der Modus kann in einem anderen Programm nicht mehr geändert werden. Ebenen innerhalb nicht-Through-Folder werden wie gewohnt geschrieben.

Ebenenmasken werden in `.psd`/`.psb` geschrieben (nicht in `.ora`). Papier, Ebeneneffekte, Ebenenstile und Kurven gehen nicht in `.psd` und `.ora` (die Ebene wird als Pixel geschrieben); andere Programme zeigen eine in `.ora` abgeschnittene Ebene als normale Ebene an.

### Wasserzeichen

„Datei → Wasserzeichen…“ — Text (Ihre Schriftart und Farbe) oder ein Bild (PNG mit Transparenz etc.), Position (eine Ecke, die Mitte oder über das gesamte Bild), Größe, Deckkraft, Rand; eine Vorschau auf dem Bild. Mit „Hinzufügen beim Bild-Export…" geht das Wasserzeichen in Bild-Exporte (PNG, JPEG, WebP, BMP, TGA, TIFF, QOI); es wird niemals in das Bild selbst, `.sai2`, `.psd` oder `.ora` geschrieben.

### Malvorgang aufzeichnen

Manche Kunden verlangen einen Nachweis, dass Sie das Bild selbst gemalt haben. „Datei → Prozessaufnahme → Aufnahme starten“ schreibt jeden Schritt (Strich, Füllung, Ebenenänderung, Rückgängig) in eine Datei neben dem Bild: `picture.sai2` → `picture.sai2.gsrec`. Bis das Bild gespeichert wird, befindet sich die Aufzeichnung im Einstellungen-Ordner (`recordings`) und wird beim ersten Speichern neben das Bild verschoben. In der Statusleiste erscheint ein rotes „● REC“ sowie die Größe der Aufzeichnung. Das Öffnen eines Bildes mit einer Aufzeichnung setzt diese automatisch fort (es sei denn, sie wurde über das Menü gestoppt).

„Video exportieren…“ erstellt eine beschleunigte Wiedergabe des gesamten Vorgangs als animiertes PNG (öffnet sich in einem Webbrowser): Dauer, Bilder pro Sekunde, Bildgröße, wie lange das fertige Bild am Ende angezeigt wird. Bei „Ebenen ausblenden“ können Ebenen markiert werden, die im Video nicht erscheinen sollen (Referenzbilder, Hilfslinien) — dies funktioniert auch für während des Prozesses gelöschte Ebenen (wenn eine ausgeschlossene Ebene jedoch in eine sichtbare Ebene verschmolzen wurde, erscheint ihr Inhalt im Video mit dieser). „Wasserzeichen“ fügt das Markenzeichen aus „Datei → Wasserzeichen…“ in jedes Bild ein. Mit einem Passwort wird das Video in ein ZIP-Archiv mit AES-256-Verschlüsselung gepackt: Öffnen Sie es mit 7-Zip, WinRAR oder Keka (der Windows-Explorer kann ein solches ZIP nicht öffnen).

Die `.gsrec`-Datei selbst enthält alle Ebenen, einschließlich ausgeblendeter — geben Sie den Kunden nur den Export. Dateistruktur — `docs/40-recording.de.md`.

<a id="chapter-21"></a>

## Konverter (GrazySAI Convert)

Ein separates Programm neben GrazySAI: `GrazySAI-Convert` (`GrazySAI-Convert.exe` auf Windows). Es konvertiert eine Reihe von Dateien: Dateien in das Fenster ziehen (oder „Dateien hinzufügen…“ verwenden), Zielformat für Bilder, 3D-Modelle und `.clip` auswählen und auf „Umwandeln“ klicken. Die Ergebnisse werden neben den Originalen oder in einen gewählten Ordner gelegt; das Original wird niemals überschrieben (bei Namenskonflikten wird „-converted“ angehängt, bei gleichen Namen innerhalb eines Batches „-2“, „-3“).

- **Bilder**: liest SAI 2, Clip Studio Paint `.clip`, PSD, PSB, OpenRaster, PNG, JPEG, BMP, TGA, TIFF, WebP, QOI; schreibt SAI 2, PSD, PSB, OpenRaster (mit Ebenen) und PNG, JPEG, WebP, TIFF, BMP, TGA, QOI (abgeflacht). PSD und OpenRaster können keine Ebenenstile (Strich, Schatten, Leuchten) enthalten, daher werden sie als Pixel geschrieben, ähnlich „Stil anwenden“; der Maler selbst speichert sie nun auf dieselbe Weise. CLIP-Raster-Ebenen, Ordner und gängige Ebeneneigenschaften werden importiert. Ein eingebettetes 3D-Modell wird als separate, ausgeblendete, bearbeitbare Ebene hinzugefügt: blende die obere Vorschau-Ebene aus und zeige die 3D-Ebene an, um das Modell und die Kamera zu bearbeiten. Die ursprüngliche Kameraperspektive und andere Objekte ohne decodierte Raster verwenden die eingebettete Vorschau. Die Quelldatei `.clip` bleibt unverändert; speichere deine Arbeit als `.sai2`.
- **3D aus `.clip`**: wähle `obj` oder `glb` im „.clip →“-Auswähler. Der Konverter extrahiert echte Meshes, Knoten, Teiltransformationen und Materialfarben; OBJ schreibt auch eine `.mtl`-Datei. Die eingebettete `catalog_object`-Version 2 wurde geprüft. Posierung und Kameraperspektive von Clip Studio sowie Texturen aus anderen 3D-Objektvarianten werden noch nicht übertragen.
- **3D-Modelle**: liest glTF/GLB, VRM, OBJ, FBX, PMX, COLLADA; schreibt GLB (Knoten, Skelett, Morphs, Texturen, Materialfarben) und OBJ mit MTL und PNG-Texturen (nur das Mesh in der Ruhestellung: OBJ hat kein Skelett oder Morphs). Animationen werden nicht übernommen – das Modell kommt in seiner Ruhestellung heraus. Materialien behalten Farbe, Textur, Alphacutoff und Zweiseitigkeit. `.blend`-Dateien können nicht gelesen werden: exportiere glTF, FBX oder OBJ aus Blender, konvertiere dann (z. B. zu GLB für Cinema 4D, das glTF und OBJ liest). Die Ausgabe wurde durch Import in Blender 5.2 geprüft; in Cinema 4D wurde sie nicht getestet.

Ohne Fenster: `GrazySAI-Convert --to psd [--out FOLDER] FILES…` (für Modelle und eingebettete CLIP 3D: `--to glb` oder `--to obj`); Exit-Code 1 bei Fehlern.

<a id="chapter-22"></a>

## Programm anpassen

Alles, was das Programm zu deinem macht: Optionen, Tastaturkürzel, Befehlsuche, Schnellzugriff, Autoaktionen, Assets, Grafikkarte und Wiederherstellung.

### Optionen

„Hilfe → Optionen…“: Ebenen-Eigenschaften beim Doppelklick, umgekehrtes Mausrad-Zoom, Pinselgröße-Tasten um ein Viertel, temporäres Werkzeug, Farb- und Funktionswechsel bei gedrückter Taste (Schwellenwert in ms), Rückkehr zum vorherigen Werkzeug durch erneutes Drücken seiner Taste, Schutz vor versehentlichen Ebenenverschiebungen nach Ctrl/Alt-Kürzeln, Verlaufsspeicher und Wiederherstellungs-Intervall. „Rechtsklick auf die Leinwand öffnet eine Palette“ (standardmäßig deaktiviert): zuletzt genutzte Farben, Farbkacheln und Gitter-Pinsel erscheinen am Cursor – Klick zum Auswählen, Esc oder Klick anderswo schließt sie. Zudem gibt es die „Druckkurve des Stifts“: zwei Punkte auf dem Diagramm steuern, wie der Pinsel auf Druck reagiert (oberhalb der Linie – weicher, unterhalb – härter); „Linear“ stellt den Druck unverändert wieder her. Dies betrifft den Stift, nicht die Maus.

### Tastenkürzel

Tasten können neu zugewiesen werden: „Fenster → Tastenkürzel…“ oder „Hilfe → Tasten…“ (95 Aktionen: Dateien, Bearbeiten, Zwischenablage, Ansicht, Panels, Werkzeuge; Suche nach Name) – klicken Sie auf die Taste einer Aktion, dann drücken Sie die neue Kombination (Esc – abbrechen; die Taste wird von einer anderen Aktion übernommen, falls sie belegt war); „Wie in SAI“ stellt alle Standards zurück. Zuweisungen werden in den Einstellungen gespeichert. Jedes Gitter-Werkzeug kann zudem eine eigene Taste in seinen „Eigenschaften…“ (Rechtsklick auf das Werkzeug) erhalten, ähnlich SAI’s Shortcut Key; diese hat Vorrang vor der allgemeinen. Die Standards sind unten aufgeführt.

| Tasten | Aktion |
|---|---|
| Ctrl+Z / Ctrl+Y (Shift+Ctrl+Z) | Rückgängig / wiederherstellen |
| Ctrl+S / Shift+Ctrl+S | Speichern / speichern unter |
| Ctrl+C / Ctrl+X / Ctrl+V | Kopieren / ausschneiden / als neue Ebene einfügen |
| Ctrl+B | Leinwand aus Zwischenablage erstellen |
| `[` / `]` | Pinselgröße verkleinern / vergrößern |
| Ctrl+`+` / Ctrl+`−` | Zoom |
| N, B, V, C, E | Bleistift, Luftpinsel, Pinsel, Wasser, Radierer (auf einer Linien-Ebene: N – Stift, E – Linien-Radierer) |
| I, P | Auf einer Linien-Ebene: bearbeiten, Druck |
| M, L, W | Rechteck, Lasso, Zauberstab |
| Ctrl+A / Ctrl+D / Ctrl+H | Alles auswählen / abwählen / Kontur ausblenden |
| Delete / Alt+Delete | Löschen / füllen (innerhalb der Auswahl) |
| F / Ctrl+E | Nach unten übertragen / mit unten verschmelzen |
| Ctrl+T, Enter, Esc | Transfomieren, anwenden, abbrechen |
| Pfeiltasten mit Strg (mit Umschalt — um 10) | Auswahl ausschneiden und verschieben (keine Auswahl — die Ebene) |
| Pfeiltasten mit Alt (mit Umschalt — um 10) | Auswahlrahmen verschieben (keine Auswahl — die Ebene) |
| Ctrl+`[` / Ctrl+`]` | Ebene nach vorne bringen / nach hinten senden |
| Shift+Ctrl+`[` / Shift+Ctrl+`]` | Ebene nach vorne bringen / nach hinten senden |
| Alt+`[` / Alt+`]` | Ebene darüber / darunter auswählen |
| Alt+`\` | Ebenenordner öffnen oder schließen |
| Strg + Klick auf das Auge eines Ordners | Ordner markieren: „Markierten Ordner ein-/ausblenden“ und „Nur markierten Ordner zeigen“ (zuweisbare Tasten) wirken auf ihn, wo immer sich die aktuelle Ebene darin befindet |
| Strg + Ziehen | Ebene oder Auswahl verschieben |
| Ctrl+U | Farbton und Sättigung |
| Ctrl+R | Lineal anzeigen oder ausblenden |
| Shift+PageUp / Shift+PageDown / Shift+Home / H | Ansicht drehen / zurücksetzen / spiegeln |
| X | Vordergrund- und Hintergrundfarbe tauschen |
| Alt + Klick | Farbwähler |
| Leertaste + Ziehen | Ansicht verschieben |

### Befehlssuche, Schnellzugriff und Arbeitsbereiche

- **Befehlssuche…** — Strg+Umschalt+P oder „Fenster → Befehlssuche…“: Teil eines Namens eingeben (Tastaturkürzel-Befehle, Filter, Korrekturschichten, Fenster, Ihre automatischen Aktionen), Enter oder ein Klick führt ihn aus, Pfeile wählen aus.
- **Schnellzugriff** — „Fenster → Schnellzugriff“: ein schwebendes Panel mit Knöpfen für beliebige Befehle. „+“ fügt einen Befehl über die Suche hinzu, ein Rechtsklick auf einen Knopf gibt „Nach links“, „Nach rechts“, „Entfernen“; „…" — neuer Satz, löschen, Satzname. Es können mehrere Sätze existieren, aus der Liste ausgewählt.
- **Arbeitsbereich** — „Fenster → Arbeitsbereich → Aktuellen speichern…“ merkt sich das Layout: welche Panels angezeigt sind und wo, getrennte Panels, Interface-Skala, dunkles Theme, schneller Zugriff; Auswahl eines Arbeitsbereichs im selben Menü stellt ihn wieder her.
- Ihre eigenen Tastaturkürzel — „Fenster → Tastaturkürzel…"; Stiftknöpfe — in den Einstellungen („Tablets").

### Automatische Aktionen

„Fenster → Automatische Aktionen…“ (ähnlich wie Clip Studios Auto-Aktionen und Photoshop Aktionen): „Neue Aktion“ beginnt sofort mit der Aufzeichnung — verwenden Sie Menübefehle (Filter mit ihren Einstellungen, Ebenen-, Leinwand- und Auswahlbefehle, neue Ebenen und Korrektur Ebenen, Füllung), dann „Stopp“. „Abspielen“ (oder ein Doppelklick auf die Aktion) wiederholt die Schritte — vom ausgewählten Schritt oder vom Anfang; die gesamte Aktion wird in einem Schritt rückgängig gemacht. Schritte können mit ihrem Kontrollkästchen deaktiviert, verschoben, dupliziert oder gelöscht werden; Aktionen können dupliziert und umbenannt werden. Malen, Werkzeugwechsel und Rückgängig machen werden nicht aufgezeichnet. Aktionssets sind `.gsact`-Dateien im `actions`-Ordner der Programmeinstellungen — Sie können sie an andere weitergeben.

### Ressourcenverwaltung

„Fenster → Ressourcenverwaltung…“ (ab SAI 2 2020+):
- **Farbfeldsätze** — mehrere Farbpaletten; wechseln Sie sie auch mit der Liste über den Farbpaletten.
- **Notizblöcke** — speichern Sie die aktuelle Entwurfsfläche unter einem Namen, öffnen Sie eine gespeicherte.
- **Ebenenpapier, Pinselformen, Pinseltexturen, Spitzen und Streuformen** — Ihre eigenen Dateien dieser Art: umbenennen, löschen, in Gruppen einfügen. „Neu aus aktueller Ebene“ erstellt ein Asset aus dem ausgewählten Teil der Ebene oder allem Gezeichneten: Schwarz auf Weiß, Weiß auf Schwarz oder nach Transparenz; eine Spitze oder Streuform kann auch als „In Farbe (ARGB)“ erstellt werden: ein solcher Pinsel malt die Farben des Bildes anstelle der Hauptfarbe (eine leere Markerdatei `<name>.argb` liegt neben dem Bild).

### Grafikkarte

Bei Laptops mit zwei GPUs wählt Windows für neue Programme die integrierte aus. GrazySAI fordert die diskrete (NVIDIA oder AMD) an, damit Leinwand und große Pinsel schneller sind. Sie können dies in den Treibereinstellungen oder in „Einstellungen → Anzeige → Grafik“ überschreiben. Unter Linux wählen Sie die diskrete GPU beim Start aus: `DRI_PRIME=1 GrazySAI` (Intel/AMD), `__NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia GrazySAI` (NVIDIA).

### Einstellungen und Wiederherstellung

- **Optionen** werden beim Beenden gespeichert und beim Start wiederhergestellt: Pinsel, Farben, Stabilisator, Magischer-Wand-Toleranz, Schnittstellensprache. Wo sie liegen:
  - Windows: `%APPDATA%\GrazySAI\`;
  - Linux: `~/.config/GrazySAI/`.
- **Wiederherstellung**:
  - alle 3 Minuten speichert GrazySAI im Hintergrund eine Kopie der Leinwand, sofern Änderungen vorgenommen wurden;
  - schließt das Programm abnorm, so bietet es beim nächsten Start die Wiederherstellung der Arbeit an;
  - die Ursache eines Absturzes wird in `crash.log` im selben Ordner protokolliert — fügen Sie es einem Fehlerbericht auf GitHub bei.

<a id="chapter-23"></a>

## Glossar

| Begriff | Bedeutung |
|---|---|
| `.sai2` | Eine Bilddatei mit Ebenen; identisches Format wie bei SAI 2 |
| Cel | Ein Animationsframe — eine Ebene innerhalb eines Animationsordners |
| Onion skin | Nachbarrahmen, die halbtransparent unter dem aktuellen Frame angezeigt werden: Sie sehen, wohin die Zeichnung sich bewegt |
| Pin | Ein Punkt auf einer Marionette, an dem Sie das Bild verschieben |
| Pixel-Art-Stift | Ein Stift ohne Glättung oder weiche Kanten: ein Punkt ist entweder da oder nicht |
| Toleranz | Wie stark eine Farbe von der ausgewählten abweichen darf, um als „gleich“ zu gelten (Wand, Eimer) |
| Auswahlquelle | Eine Ebene, deren Farben die Wand und der Eimer zusätzlich zur aktuellen Ebene berücksichtigen |
| Saum | Ein Ebeneneffekt: die Farbe verdickt sich entlang des Randes, ähnlich Aquarell |
| Key, Markierung | Ein Frame, an dem eine Position oder ein Cel fixiert ist; zwischen Keys ist die Bewegung flüssig |
| Ebenenmaske | Ein unsichtbarer „Stempel“ einer Ebene: Schwarz in der Maske verdeckt das Bild, Weiß zeigt es an |
| Druckempfindlichkeit | Wie stark der Stift gedrückt wird; steuert die Größe und Dichte eines Strichs |
| Spitze | Das Bild, aus dem ein Pinsel einen Strich aufbaut |
| Durchsichtiger Ordner | Ein Ordner, dessen Ebenen sich mit dem darunterliegenden Inhalt mischen, als wäre der Ordner unsichtbar |
| Schnittmaske | Eine Ebene zeigt nur innerhalb der darunterliegenden Ebene (Clipping-Mask in anderen Programmen) |
| Rasterisieren | Wandelt Linien, Formen, Text oder 3D-Ebenen in normale Pixel um |
| Arbeitsbereich | Eine gespeicherte Anordnung von Panels, die mit einem Klick wiederhergestellt werden kann |
| Streuung | Ein Pinsel, der viele Formen entlang eines Strichs verteilt |
| Pinselraster | Die Zellen mit Werkzeugen in der Werkzeugspalte |
| Stabilisator | Glättung: je höher die Zahl, desto glatter die Linie und desto stärker die Verzögerung hinter dem Stift |
| Korrekturschicht | Eine schicht ohne Pixel, die alles darunter neu einfärbt (Levels, Farbton, Farbverlaufskarte, …) |
| Linienwerkzeug-Schicht | Eine Schicht, in der der Stift Kurven mit Knoten statt mit Pixeln zeichnet |
| Schichtstil | Strich, Schatten, Leuchten, Farboverlay: wird beim Anzeigen berechnet, die Pixel der Schicht ändern sich nicht |
| Leinwand | Der Arbeitsbereich eines Bildes; jedes Bild hat seine eigene Leinwand und sein eigenes Tab |

<a id="chapter-24"></a>

## Unterschiede zu SAI

Ein Feature-gegen-Feature-Vergleich befindet sich in [docs/32-sai-comparison.md](32-sai-comparison.md). Die wichtigsten Punkte:
- das Perspektiv-Lineal ist unser eigenes (1–3 Fluchtpunkte, keine Schicht, kein Raster) und wird nicht gespeichert;
- Wasserfarben mit „Amplify Density“ sind an Messwerte angepasst, nicht aus dem Code von SAI übernommen;
- Ordnermarkierungen für die Sichtbarkeit werden nicht im Dateiinhalt gespeichert;
- Filter jenseits der drei aktiven von SAI 2017 sind unsere eigenen, wie in Clip Studio Paint.

<a id="chapter-25"></a>

## Fehlerbehebung

Melden Sie einen Fehler auf der [Issues](https://github.com/grazyping/GrazySAI/issues)-Seite (auf Englisch oder Russisch):
- was Sie getan haben;
- was Sie erwartet haben und was tatsächlich passiert ist;
- die GrazySAI-Version (im Fenstertitel) und das System (Windows oder Linux).

Wenn möglich, fügen Sie die Datei oder einen Screenshot bei.

**Selbsttest.** `GrazySAI --self-test report.txt` (auf Windows: `Start-Process -Wait .\GrazySAI.exe "--self-test report.txt"` in PowerShell) prüft ohne Fenster, was vom System abhängt: die temporären und Einstellungsordner, das Schreiben und Lesen jedes Formats (mit nicht-lateinischen Dateinamen), SQLite für CSP-Pinsel, Pinselspitzen und System-Schriftarten. Das Ergebnis sind OK/FAIL-Zeilen im Bericht (ohne Dateinamen — `self-test.txt` im Einstellungsordner); Ihre Dateien werden nicht verändert. Fügen Sie den Bericht einem Fehlerbericht bei.

### Häufige Fragen

- **Das Fenster rendert mit Artefakten, flackert oder das Programm startet aufgrund des Grafiktreibers ab.** Die Einstellungen können die Zeichnung umschalten: „Zeichnen mit Vulkan / DirectX 12 (Neustart nötig)“. Auf Windows ist OpenGL Standard, da Vulkan / DirectX 12 bei manchen Treibern die Stift-Latenz erhöhen können; das Kontrollkästchen aktiviert den alternativen Renderer. Es bleibt auf anderen Systemen standardmäßig aktiviert. Das Bild sieht gleich aus, nur der Weg, wie das Fenster den Bildschirm erreicht, ändert sich; die Leinwand selbst wird nicht schneller, aber die Vorschau der Gaußschen Unschärfe und des Schärfefilters läuft auf der Grafikkarte (bei 4K mit großem Radius deutlich schneller); das Ergebnis von „OK“ wird weiterhin vom CPU berechnet und ist daher unabhängig von der Karte. Fällt ein solcher Start fehl, kehrt das Programm von selbst zu OpenGL zurück. Die Windows 7- und 8-Builds haben kein DirectX 12, nur Vulkan, falls der Treiber es unterstützt.
- **Keine Stift-Druckempfindlichkeit.** Die Statusleiste zeigt, woher der Druck stammt: „Stift“ oder „Maus“. Auf Windows in den Treibereinstellungen des Grafiktablett Windows Ink aktivieren (oder WinTab in den Programmeinstellungen); auf Linux wird der Druck direkt ausgelesen.
- **Der Pinsel malt nichts.** Prüfen Sie in dieser Reihenfolge: die Ebene ist nicht ausgeblendet oder gesperrt; eine normale Ebene ist ausgewählt (auf Linien-, Form-, Text- und 3D-Ebenen kann man mit einem Pinsel nicht malen – zuerst „Ebene → Ebene rastern“); es gibt keine Auswahl an anderer Stelle (der Pinsel malt nur innerhalb der Auswahl); auf einer Ebene mit Maske malt man nicht in der Maske; der Druck liegt nicht unter „Mindestdruck“ in den Optionen.
- **Ein Panel fehlt.** Vielleicht wurde Tab gedrückt (es verbirgt alle Panels) – drücken Sie es erneut. Ansonsten „Fenster → anzeigen“; bei dockbaren Panels: „Fenster → Bedienfeld-Anordnung zurücksetzen“.
- **Das Programm ist auf einer großen Leinwand langsam.** Prüfen Sie die Grafikkarte (Kapitel „Grafikkarte“: Laptops benötigen die dedizierte Karte) und den Verlaufsspeicher in „Hilfe → Optionen…“.
- **Eine Datei öffnet sich nicht.** Die lesbaren Formate sind in „Dateien und Formate“ aufgeführt. Eine beschädigte Datei lässt das Programm nicht abstürzen, sondern gibt eine Meldung aus; hängen Sie eine solche Datei an einen Bericht an.
