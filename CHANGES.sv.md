[English](CHANGES.md) · **Svenska**

# Allt nytt i Paintsane

Paintsane 1.0 bygger på [GrazySAI](https://github.com/grazyping/GrazySAI) 1.4.10 (MIT-licens).
Här står allt som Paintsane lägger till eller ändrar. Allt som GrazySAI redan hade finns kvar:
penslarna som känns som SAI, lager, markeringar, linjaler, 3D-referens, insticksprogram och mer.
Det står i [GrazySAI:s README](README.grazysai.md).

## Nytt i 1.3

- **Manga** i *Måla av referens* är omgjord: hela tuschlinjer som följer formerna, solida svarta
  ytor och svarta rasterprickar som tonar ut mjukt. Foton fungerar mycket bättre.
- **Linjegrafik** i *Måla av referens* ritar med samma nya linjer: hela och rena, inte uppdelade
  i korta streck.
- **Stilbild** i *Måla av referens*: formerna i din bild böjs inte längre (ett öga kunde växa och
  ett ansikte luta). Vitt (till exempel ögonvitor) förblir vitt, svarta linjer
  förblir svarta och jämna ytor blir inte längre fläckiga när färgerna tas från en annan bild.

![Två bilder och samma två i de nya stilarna Manga och Linjegrafik](docs/whats-new-manga.jpg)

## Nytt i 1.2

![Samma bilder målade i olika stilar](docs/whats-new-styles.jpg)

**Måla av referens** (*Filter → Måla av referens…*)
- Målar av en bild på din duk, drag för drag, med programmets egna penslar. Du kan titta på, pausa, stoppa och ångra allt i ett steg.
- **12 stilar:** olja, impressionism, akvarell, pointillism, blyerts, anime, oekaki, manga, pixelkonst, linjegrafik, kol och retro.
- **Anime** målas som i en animefilm: platta färger med rena kanter, skuggor och dagrar som egna former, lite airbrush där bilden är mjuk, konturer längs mitten av de tecknade linjerna och fina detaljer sist. Målningen följer bilden noga: ett foto blir inte anime.
- **Välj pensel för varje steg**, även riktiga penslar och retropenslar. Varje stil börjar med penslar som passar den.
- **Förhandsvisning** målar en liten version först.
- **Varje steg på eget lager**, så att du kan måla vidare mellan dem.
- **Stil från bild**, fokuspunkt, färgharmoni och retropaletter (CGA, EGA, C64, Game Boy).
- En tom duk får samma form som bilden.
- Den sparar var den är och erbjuder sig att fortsätta efter en omstart.

**Retuschering**
- **Innehållsmedveten fyllning** (Filter-menyn): fyller markeringen med hjälp av bilden runt omkring.
- **Läkpensel** (tar struktur från en plats du väljer) och **Fläckborttagning** (hittar den själv). Lägg till dem från menyn på en verktygsflik.

**Riktiga penslar**
- Nya: tusch (penna och pensel), blyerts (HB, 2B, 4B och färgpenna), rund och platt gouache och akryl.
- Drag kan börja och sluta i en spets. Pennans tryck pressar ner borsten i stället för att ändra penselns storlek.
- Tvätten efter varje drag går att stänga av, så att färgen stannar i penseln. Du kan också visa vilken färg som fortfarande är våt.
- Välj underlag: duk, linne eller papper. Spara en pensel med dina inställningar som din egen.
- Fliken finns med från början.

**Retro-fliken** (finns med från början), med över 40 penslar
- Former från Paintbrush, mönster från MacPaint, stämplar från Kid Pix, sprayburkar, oekakipenna och pixelpenna.
- Rastertoner, dithering och linjemönster, fartlinjer och sandkorn från manga.
- Mönster efter PC-98, MSX, C64, ZX Spectrum, CGA, text-tv och Apple II.

**Animering**
- **MP4-video i webbläsaren och på iPad**, med ljud. Inget extra program behövs.
- En **bildremsa** under duken att bläddra i med fingret eller pennan.
- **Rörelse med nycklar** för en hel teckning: läge, storlek, vridning och opacitet, med mjuk start och slut.
- Loop, fram och tillbaka eller spela en gång. Håll en teckning i flera bildrutor.
- **Ljudspår** för läppsynk, med vågen i tidslinjen (spelas upp i webbläsaren och på iPad).
- Bakgrund och förgrund som syns i varje bildruta, och förslag på **mellanbilder**.

**Färg, text och lager**
- **Tryckförhandsvisning (CMYK)** med pappers- och bläckfärg, och varning för färger som inte går att trycka.
- **Text:** justering, avstånd mellan bokstäver och rader, kerning, lagerstilar och egna typsnitt (TTF/OTF).
- **Nya justeringslager:** kurvor, färgbalans och livfullhet.

**Fart**
- I webbläsaren använder stora penslar alla processorkärnor från andra besöket. Ett oljedrag på 1000 px gick från 1,7 till 0,6 sekunder på vår testdator.
- Ångra fyller inte längre minnet på stora dukar i webbläsaren.
- Alla mätpunkter från Apple Pencil används, inte bara en per skärmbild: jämnare snabba linjer.
- Med mus beter sig penslarna som i SAI igen.

## Webbläsare och iPad

- **Hela programmet körs i webbläsaren** (WebAssembly och WebGL), på
  https://ebbur69.github.io/Paintsane/. Inget att installera, inget konto.
- **Fungerar som en app på iPad:** *Dela → Lägg till på hemskärmen* startar det i helskärm. Det
  **fungerar utan internet** efter första besöket.
- **Apple Pencil:** tryck och lutning.
- **Pennan svävar:** penselns kontur visar var pennan hamnar innan den rör skärmen (på iPads som
  klarar det).
- **Handflateskydd:** en hand som vilar på skärmen målar inte och flyttar inte duken.
- **Fingrar:** ett finger flyttar duken när pennan har använts, två fingrar zoomar och vrider.
- **Fingergester är avstängda från början** och kan slås på i Inställningar: tryck med två
  fingrar för att ångra, med tre för att göra om, och håll ett finger still för en
  **snabbmeny** med färger och penslar.
- **Spara och öppna** använder webbläsarens nedladdningar och filväljare. Bilderna stannar på
  din enhet och laddas aldrig upp.
- Om programmet inte kan starta förklarar en **ruta med felsökning** varför.
- Finns inte i webbversionen: 3D-modeller i FBX och Clip Studio-filer (`.clip`, `.sut`,
  `.bfps`). C-biblioteken de kräver byggs inte för webbläsaren. Allt annat fungerar.

## Penna och pekskärm

- **Kalibrering av pennan** (Hjälp → Pen calibration): rita några drag så ställer Paintsane in
  hur hårt du behöver trycka. En kurva du kan dra i, och *Minsta tryck* och *Känslighet*.
- Inställning för **storlek på beröring**, för att skilja ett finger från pennan.

## Nya penslar och verktyg

- **Retroverktyg:** sprayburk, Oekaki-penna, rastertoner (punkter), dither och pixelpennor.
- **Pixel perfect** för pixelpennor: inga dubbla pixlar i linjernas hörn, som i Aseprite.
- **Bandpenslar:** platta kalligrafispetsar vars band vrider sig när draget svänger.
- **Klonverktyg:** tryck (eller Alt+klick) där du vill kopiera från, och måla sedan någon
  annanstans.
- **Pensel från markering:** den markerade delen av ett lager blir en penselform.
- **QuickShape:** håll pennan still i slutet av ett drag, så blir det en ren linje, båge, cirkel,
  ellips, triangel, kvadrat eller annan form. Med *Edit Shape* kan du justera den efteråt.
- **ColorDrop:** dra en färg till ett område och släpp för att fylla det. Håll kvar pennan för
  att ändra tröskeln, som visas överst på duken. *Hela formen* färgar om hela den ritade formen,
  även om den inte är sluten.
- **Text som böjs** längs en cirkel (Textverktyget → Bend).
- **Liquify:** knuffa, snurra, nyp och blås upp delar av bilden som våt färg.

## Riktiga penslar

En egen verktygsflik, *Riktiga penslar*. Bara de här penslarna har färgfysiken nedan. Allt annat målar som förut.

- **Olja** med borst: rund, platt, filbert, kratta, solfjäder och torr pensel, plus en blandpensel och **gouache**. Penseln rymmer en mängd färg som tar slut längs draget, varje borststrå lämnar sitt eget spår, och förtunnad färg blir mer genomskinlig och plattare.
- **Palettknivar:** slät, oljig, torr, kornig och fläck, plus en **skrapa**. Kniven skjuter färgen åt sidorna och till slutet av draget i stället för att bara släta ut den.
- **Impasto från pennans tryck:** ju hårdare du trycker, desto tjockare färg. Reliefen syns genom lagereffekten Impasto, som ett drag slår på (och ångra slår av igen). Över våt färg jämnar penseln ut den, och färgen den flyttar hamnar i kanterna och i en hög där penseln lyfts. Över torr färg läggs ny färg ovanpå.
- **Våt färg:** varje lager minns var färgen är våt. Ett drag tar upp våt färg och blandar den; torr färg täcks bara över. *Torktid, s* ställer in tiden och *Torka lagret* torkar allt på en gång.
- **Akvarell:** rund och granulerande. Vattnet för pigmentet genom draget och in i våt färg bredvid (*Vattenflöde*), kanten som torkar sist blir mörkare (*Mörk kant*), och pigmentet lägger sig i pappersstrukturens gropar (*Granulering*). Torr färg behåller en skarp kant.
- **Pastell, kol och vaxkrita:** fastnar i pappersstrukturen, nöts ner och kan gnuggas ut.
- Penslarna och papperstexturerna görs i koden. Inget är kopierat från andra program.

## Filter och effekter

- **Gradient Map** (gradientkarta)
- **Brus:** Clouds, Billows och Ridges
- **Bloom** (glöd)
- **Glitch** (flera stilar)
- **Halvton** (tidningstryck, screentryck med mera)
- **Tilt-shift**
- **Färgtabeller** med `.cube`-filer (LUT), för en film- eller fotokänsla
- **Recolor:** byt en färg mot en annan, med tolerans och mjuka kanter

## Färger

- **Färgharmonier** på färghjulet: komplementfärger, analoga färger, triad, delade
  komplementfärger, tetrad och kvadrat.
- **Importera paletter** från Procreate (`.swatches`), Adobe (`.ase`), GIMP (`.gpl`) och Krita
  (`.kpl`).
- **Färger från en bild:** de viktigaste färgerna i en bild, eller på duken, blir en ny palett.
- En rad med dina **senaste färger** i verktygsfältet.

## Se bilden

- **Gråskalevy** (knappen B/W): kontrollera ljust och mörkt. Själva bilden ändras inte.
- **Referensfönster med hela duken:** ett flytande fönster med hela bilden, så att du ser den
  medan du har zoomat in.
- **Kalkeringsbild:** en bild ovanpå duken att rita efter. Den blir inte en del av målningen.

## Penslar och filer

- **Importera penslar** från Procreate (`.brushset`, `.brush`), Photoshop (`.abr`), Krita, GIMP,
  SAI och **MyPaint** (`.myb`).
- **Importera mönster** från Procreate och Photoshop (`.pat`) som papperstexturer för lager och
  penslar.
- **Öppnar `.procreate`-bilder** med lager, blandningslägen och bakgrundsfärg.
- En rad med dina **senaste penslar** i verktygsfältet.

## Timelapse

- **Ett tryck ger en timelapse** av hur bilden målades.
- **PC:** GIF eller MP4 (MP4 kräver ffmpeg). Den kan också spela in varje målning automatiskt.
  Inspelningen skrivs till en fil i stället för att ligga i minnet.
- **Webbläsare och iPad:** timelapsen sparas medan du målar och blir en GIF.

## Utseende

- **Storlek på gränssnittet:** gör menyer, ikoner och text större eller mindre, för en stor iPad
  eller en liten laptop.
- **Färgteman:** Standard, Light (SAI), Midnight blue, Neon magenta, Coffee, Forest, Ocean,
  Sakura, Pastel, High contrast, Paintsane (lila) och *Hot Dog Stand* (rött runt duken, gula
  menyer).
- **Ditt eget tema**, med en **temakod** som du kan kopiera och dela.
- **Runt duken:** välj färgen runt bilden, eller låt temat välja.
- En Paintsane-ikon för programmet och hemskärmen.

## Språk

- **Engelska är standard.** Fem nya språk: **svenska, italienska, polska, turkiska och
  indonesiska.** Med GrazySAI:s egna tio blir det 15: engelska, svenska, tyska, franska,
  spanska, portugisiska, italienska, polska, turkiska, indonesiska, ryska, ukrainska, japanska,
  kinesiska och koreanska.
- I webbläsaren laddas **japanska, kinesiska och koreanska typsnitt** ner först när du väljer
  ett av de språken.

## Minne och fart

- **Ångra-minnet anpassas efter datorn:** en åttondel av RAM-minnet, mellan 128 MB och 1 GB.
  Äldre steg flyttas till disken.
- **Lätt läge för gamla datorer** (Hjälp → Inställningar): håller mycket mindre av duken redo
  på skärmen, begränsar ångra till 128 MB och stänger av timelapsen.
- Timelapsen i webbläsaren sparar små packade bilder och växer aldrig utan gräns.
- Språken ligger packade i programmet. Bara det du använder packas upp.
- **Riktiga penslar drar lite minne:** impasto-reliefen lagras med 8 bitar per pixel, vätan en gång per 4×4 pixlar, och rutor som har samma värde överallt delas. Ångra för ett drag sparar bara rutorna som ändrades.

## Från GrazySAI 1.4.11 och 1.5.0

Paintsane har också tagit in GrazySAI:s senare uppdateringar, anpassade till Paintsane
(webbläsaren, iPad och riktiga penslar):
- **Återställning efter krasch** för varje öppen duk. Sparandet skriver först till en tillfällig
  fil, så en krasch lämnar aldrig en halvsparad bild.
- **Snabbare verktyg:** markering, fyllning, lasso, toning och transformering. Stora dukar läser
  bara in de delar som syns.
- **Mycket stora pensel- och akvarelldrag** ritas i delar, så programmet inte fryser.
- **Spritesheet-export** för animationer: alla bildrutor i en PNG.
- Snabbare sammanslagning av lager på nyare processorer (AVX2), och ett val mellan processor och
  grafikkort för den i Inställningar.
- En rak linje (Shift) visas som en lätt förhandsvisning medan du drar och ritas en gång när du
  släpper.
- Utjämningen går upp till 100, och inställningsfönstret går att rulla på små skärmar.

## Hjälp och feedback

- **Hjälp → Report a problem or suggest an idea** öppnar ett formulär på GitHub. Du får skriva
  på vilket språk som helst.
- Länkarna i Hjälp-menyn öppnas i en ny flik i webbversionen.
- Hjälp-menyn länkar till original-GrazySAI.

## För utvecklare

- Webbversionen byggs med [trunk](https://trunkrs.dev) från `crates/paint-app/index.html`.
- GitHub Actions bygger webbversionen och publicerar den vid varje ändring. De bygger också
  Windows-programmet och lägger det i nya releaser. Pull requests provbyggs bara.
