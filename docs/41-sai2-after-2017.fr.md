# Ce que SAI 2 a gagné après 2017 : analyse et plan

[English](41-sai2-after-2017.en.md) | [Русский](41-sai2-after-2017.md) | [Українська](41-sai2-after-2017.uk.md) | [Deutsch](41-sai2-after-2017.de.md) | **Français** | [Español](41-sai2-after-2017.es.md) | [Português](41-sai2-after-2017.pt.md) | [日本語](41-sai2-after-2017.ja.md) | [中文](41-sai2-after-2017.zh.md) | [한국어](41-sai2-after-2017.ko.md)

Réuni le 21.10.2026. L'utilisateur dessine dans la build 2017-01-19 ; le nouveau des builds plus
récents — « juste après ». Ce document est un plan : le travail suit ses étapes, chaque étape est
une version distincte.

## Sources

| Source | Ce qu'elle donne |
|---|---|
| Journal des modifications des builds officiels (`history.txt` 2026-07-02b et Alpha 2026-10-11) | ce qui est apparu et quand, dans les mots de l'auteur |
| Builds officiels 2026-07-02b et Alpha 2026-10-11 (du site, `~/codex/refs/sai-official/builds/`) | vérification en direct : sans licence tout fonctionne sauf ouvrir et enregistrer les fichiers ; le résultat est capturé via le presse-papiers (image) |
| Inscriptions et noms des paramètres dans ces builds | la composition des paramètres de chaque outil |
| Propre analyse de l'officielle 2026-07-02b dans Ghidra (`~/.claude/skills/ghidra-re`), si une formule est nécessaire | seulement comprendre, écrire — le nôtre |

Règles (dépôt public) : dans les documents et le code il n'y a pas d'adresses de SAI, pas son code
et pas de captures ; la partie sous licence n'est pas analysée ; la vérification en direct —
seulement avec les builds officiels, écran caché, préfixe Wine à soi.

## Vérifié en direct (21.10.2026)

- **Builds.** 2026-07-02b : dans la liste des outils créables — stylo d'effets, dispersion, flou,
  estompage, pot de peinture, dégradé ; groupes « Basic / Binary / Artistic (huile, gouache,
  craie) / Ver.1 Like (dont Canvas + Acrylic, Paper + Acrylic, Crayon) ». **« Remplissage lasso »
  n'y est pas — il n'est que dans Alpha 2026-10-11.** **« Liquify » n'y est dans aucune** (seulement
  le nom à l'intérieur) — le point 6 part à la fin.
- Dans Alpha, la transformation a de nouveaux modes **Lattice** et **Mesh** (division de grille
  2×2…, superposition « Overwrite / Blend ») — déformation par grille ; on peut prendre ça au lieu
  de « Liquify ».
- **Remplissage lasso (Alpha)** : contour — à la main / par polygone / les deux ; lissage du bord ;
  « Sélectionner une zone fermée » — transparente / transparente avec tolérance / couleur
  semblable / opaque, « Plage de transparence », « Réduire les trous », **« Tolérance des
  espaces », px**, source — calque courant / indiqué / toute l'image, « Largeur d'extension », px,
  « Ne pas toucher le rempli », « À travers la sélection ». Sans zone fermée — remplit simplement
  le contour (bord lissé de 1 px). Avec elle — remplit seulement les zones **qui ne touchent pas le
  bord du contour** : un anneau avec une rupture de 52 px à la tolérance 0 n'a pas été rempli du
  tout, à la tolérance 60 — l'intérieur s'est rempli, la rupture a été fermée par **un segment
  droit entre les extrémités de la ligne**, le remplissage atteint le bord extérieur de la ligne.
- Fenêtre « Nouvelle toile » (Alpha) : modèles (modifier, ajouter), « Mode couleur » (RGB et
  autres).
- Au-dessus des paramètres du pinceau — un échantillon de trait (confirme le point 8).
- **Flou (1.0.41)** : le même flou que l'Aquarelle, mais sans peinture ; empreinte 0,93 de la
  taille, largeur 50 % — 0,88 de sa taille ; profils à 50 et 100 px — jusqu'à 4–7 niveaux au milieu,
  jusqu'à 16 près du bord.
- **Estompage (1.0.42)** : dans SAI — déplacement de pixels le long du trajet du pinceau (la bande
  glisse d'environ ½ du chemin parcouru au milieu du trait, d'environ ¼ à 10 px du milieu, presque
  pas au bord) avec étalage. Chez nous — modèle « décalage sous l'empreinte d'une fraction du pas +
  réserve, qui suit le pinceau » (0,87 de la taille ; 0,83 / 0,22 / 0,7), choisi par recherche ;
  jusqu'à ~30 niveaux près du bord de la tache. « Teinting » non vérifié.
- **Symétrie circulaire** : « Division » N avec « Symétrie linéaire » — N axes et 2N copies, sans
  elle N rotations ; le premier axe est la verticale par le centre.
- **Dispersion (Scatter)** : par défaut 50 px, taille min. 50 %, dureté 100 %, pas 25 %, forme —
  rond simple, une forme par pas. Feuille de 8 traits à la souris (taille 10, pas 201 %) :
  « Éparpillement » S — décalage transversal au trait uniformément jusqu'à ±S·taille (à 201 % —
  ±20 px, σ 11,5–11,8) ; « Dans toutes les directions » — aussi longitudinalement, indépendamment
  (carré) ; « Par Gauss » à 99 % — σ 4,4 (≈ 0,44·S, bords jusqu'à ±1,3·S) ; dispersion de taille
  100 % — facteur 1 − u (diamètre moyen par peinture 4,0 sur 8,5) ; nombre 2 avec dispersion 100 %
  — en moyenne 1,5 formes, à 1 la dispersion n'agit pas ; dispersion de teinte 100 % — sur tout le
  cercle, de luminosité 100 % — ±100 % avec écrêtage (la moitié des formes blanches reste
  blanche). Mode « Angle selon » : aucun / auto / direction du stylet.
- **Stylo d'effets** : mode depuis la liste des modes de calque ; « Multiplication » en rouge
  (252, 0, 0) sur le même — 249, sur transparent — peinture ordinaire. Chez nous — formule du mode
  de calque avec la couverture du trait comme opacité.
- **Déformation par grille (Alpha 2026-10-11)** : dans la transformation — « Grille » (Lattice) et
  « Maillage » (Mesh), « Division » 2×2, 3×3, 4×4, 5×5 ou sa propre, « Superposition » par-dessus /
  mélanger. « Grille » (Lattice) — les lignes entre les nœuds sont droites, l'image n'atteint pas
  le nœud : à 2×2 le décalage du nœud central de (60, 40) emmène le milieu de l'image exactement de
  (15, 10), soit d'¼ — c'est un spline quadratique par les nœuds ; à 3×3 l'image suit le nœud
  d'environ 0,4–0,5 et s'atténue vers les bords lointains (chez nous — spline B quadratique à
  bornes serrées des décalages des nœuds, à quelques pixels près). « Maillage » (Mesh) — lignes à
  travers les nœuds, l'image passe par le nœud (chez nous — spline Catmull-Rom sur les décalages des
  nœuds ; SAI, semble-t-il, divise les segments selon la longueur des cordes — les moitiés gauche
  et droite ne sont pas courbées de façon identique, chez nous symétriquement).
- **Onglet Binary (2026-07-02b)** : « BinPen », « PixArt Pen », « Eraser », « SelPen », « SelErs »,
  « Bucket » binaires. Au stylo pixel — 1 px, taille min. 0 %, « Opacity » 255, algorithme « Simple
  (sans pression) », pipette « Normal / Layer ARGB » ; à la gomme binaire — 50 px, « Simple ». Les
  points du stylo pixel aux tailles 1…20 — un cercle de points dont les centres sont dans le cercle
  de la taille, la taille arrondie à l'entier (2,3 → 2, 2,6 → 3, 3,5 → 4 ; 9 → 69 points, 20 → 316)
  — coïncide avec notre stylo binaire point pour point. La pipette « Layer ARGB » n'est pas faite
  chez nous.
- **Petites choses des pinceaux (d'après les lignes SAI 2024)** : « Minimum Pressure for Brush
  Stroke » dans les réglages (« amortit la sensibilité à la montée en pression ») ; « Anti-Hook »
  dans le « Divers » du pinceau (« longueur des crochets coupés aux deux extrémités du trait », en
  points d'écran) ; « Anti-Ripple for Flatten Brush » (« amortit l'ondulation près du pinceau plat
  le plus grand ») — vérifié avec SAI 2026 en direct (1.4.0) : la case est cochée par défaut ;
  Aérographe 100 px du cran le plus plat, trait en biais — sans la case le bord large de ~4 px
  ondule (dispersion le long du trait 6 niveaux sur 240), avec la case le bord est plus raide et
  presque plat (0,8). Notre bord (masque du trait près du cran le plus rigide dès 20 px) coïncide
  avec « activé » à 1–2 niveaux près (dispersion 2,5), donc il n'y a pas de case distincte :
  désactivée elle ne ferait que rendre l'ondulation.
- **Modèles de toile et « mémoriser les réglages »** : fenêtre « Nouvelle toile » de SAI 2026 —
  liste de modèles (« 512 × 512 - 72ppi » et autres) avec les boutons « modifier » et « ajouter » ;
  chez les outils SAI 2020+ — « Reserve Current Settings » / « Restore Reserved Settings » (chez
  nous — dans le menu de la cellule d'outil, avec annulation du retour).
- **Règles (2017-11-24)** : menu « Ruler » de SAI 2026 — Straight, Ellipse, Parallel Lines,
  Concentric Ellipse, Vanishing Point. Montrer une règle sous Wine n'a pas réussi (erreurs
  « Windows function call failed »), donc le comportement — selon le sens des noms : parallèles —
  le trait va droit parallèlement à la règle depuis le point de départ, concentriques — selon une
  ellipse avec le même centre et la même forme par le point de départ, point de fuite — selon un
  rayon vers le point. À vérifier sur un vrai Windows.
- **Gestionnaire de ressources (d'après les lignes SAI 2024)** : « Asset Manager » — jeux
  d'échantillons, croquis, papier du calque, formes de pinceau, formes de dispersion, textures de
  pinceau, outils à soi pour les calques ; groupes avec « [ Unorganized ] » ; nouvelle ressource —
  « Black on White BG », « White on Black BG », « Layer Image (A only) », « Layer Image (ARGB) ».
  Chez nous — tout sauf les outils à soi par types de calque ; ARGB — depuis 1.4.0 (l'empreinte pose
  ses propres couleurs).
- **Petites choses 2026 (point 13)** : fait le lissage au lasso, la conversion de la toile en
  nuances de gris avec avertissement, la liste des toiles dans le menu « Affichage », la purge des
  « Récents » ; le mode d'opération de sélection était déjà sur la barre. « Réduire les trous aux
  extrémités » à la baguette et au remplissage fait en 1.4.0 d'après la vérification en direct :
  fonctionne avec la « Tolérance des espaces » et complète les extrémités des lignes rétrécies.
- **Étape de contrôle (point 1) faite.** La feuille de crayon (5 duretés × tailles 1–100, trait
  20, densité 100, souris) dans 2026-07-02b contre la même feuille 2017 : aux duretés moyennes les
  empreintes 2026 portent 20–35 % de peinture de moins et sont 10–15 % plus petites en diamètre
  (niveau 50 %) ; les traits 20 px sont presque les mêmes (21 = 21 px, le plus mou 23 contre 27).
  La liste des tailles est autre : 1 → 1,5 → 2 → 2,3 → 2,6 → 3 (en 2017 : 1 → 1,3 → 1,6 → 2 →
  2,5 → 3). Conclusion : les nouveaux outils se mesurent relativement au trait 2026 ; les pinceaux
  existants ne touchent pas. La feuille est conservée hors du dépôt.
- Attention : un nouveau préfixe Wine pointe vers les vrais « Documents » de l'utilisateur — les
  liens sont remplacés par des dossiers à soi juste après la création du préfixe.

## Grandes contraintes

1. **Les fichiers doivent continuer à s'ouvrir dans SAI 2017.** Le nouveau ne s'écrit pas dans les
   blocs propres de SAI. En 2026 la règle symétrique est un type de calque à part, les traits
   binaires du calque de contour — à l'intérieur de `liwk` ; ni l'un ni l'autre on ne les écrit
   ainsi. Les outils — dans les réglages et `.gsbrush` ; l'état du dessin — dans ses propres blocs
   (comme `gs3d`/`gs3a` du calque 3D, vérifié dans SAI de l'utilisateur).
2. **Le moteur de pinceaux 2026 n'est pas celui de 2017.** Il a été réajusté (valeurs par défaut
   « Pinceaux » 2026-07-12, rétrécissement des pinceaux Ver.1 2026-09-20 et autres). Les nouveaux
   outils — **des types distincts** ; les existants (crayon, pinceau, aquarelle, marqueur…),
   vérifiés contre 2017, ne changent pas. Avant toute vérification — étape de contrôle : les mêmes
   traits de crayon, de pinceau et d'aquarelle dans 2026-07-02b contre nos feuilles 2017 ; les
   nouveaux outils se mesurent relativement au trait de base 2026.
3. **La vérification — par scénario, pas par clics.** Les feuilles d'essais sont dessinées au
   stylet virtuel (`crates/virtual-tablet`), le résultat est pris depuis le presse-papiers ; les
   captures d'écran — seulement pour les fenêtres et les valeurs par défaut.

## Ce qu'on a déjà

| Quoi | Où chez nous | État |
|---|---|---|
| Stylo binaire (2016) | `crates/paint-brush/src/lib.rs:100` | présent |
| Stylo et gomme de sélection (2020) | `crates/paint-brush/src/lib.rs:103` | présent |
| Intersection des sélections Alt+Shift (2019-07-28) | `crates/paint-core/src/selection.rs:17` | présent |
| Historique des couleurs (2020-01-07) | `crates/paint-app/src/main.rs:1142` | présent |
| Croquis (2017-08-15) | `crates/paint-app/src/main.rs:590` | présent |
| Modes Linear Burn/Dodge/Light | `crates/paint-core/src/blend.rs:18` | présent |
| Shift + appui — droite depuis la fin du trait précédent | `crates/paint-app/src/main.rs:4167` | présent ; Shift **après** le début du trait (2026-09-15) — non |
| Symétrie | `crates/paint-app/src/main.rs:1361`, `crates/paint-core/src/stroke.rs:14` | seulement 2 axes par le milieu ; dans SAI — ligne/point, jusqu'à 20 parties |
| Règles | `crates/paint-app/src/ruler.rs:28` | droite, ellipse, perspective ; lignes parallèles, ellipses concentriques, point de fuite — non |
| Restauration après panne, historique sur disque | présent | présent |
| Coupe des « crochets » | `crates/paint-core/src/vectorize.rs:127` | seulement constante, au stylo de contour ; le réglage (2018-04-28) non |
| Échantillon de trait | seulement dans l'atelier (`paint-studio`) | pas dans le programme (dans SAI depuis 2018-09-17) |
| Flou | filtre `crates/paint-core/src/filters.rs:219`, flou de l'aquarelle | l'outil « Flou » n'existe pas |
| Mélange sans peinture à faible pression | `crates/paint-core/src/mix.rs:331` | base pour l'« Estompage » |
| Modèles de tailles de toile (2018-04-28) | fenêtre « Nouvelle toile » — seulement largeur et hauteur | non |

## Ce qui manque : analyse point par point

Pour chacun : ce que fait SAI (date d'après le journal), ce qu'on a, comment faire, où c'est
stocké, quoi mesurer, recette, coût (J ≈ un jour de travail, environ).

### 1. Remplissage lasso (Lasso Fill)
- SAI : contourner une zone — elle est remplie de couleur (mentionné au journal 2026-08-13 ; il se
  crée comme outil). **D'abord vérifier** dans 2026-07-02b qu'on peut le créer et quels réglages il
  a.
- Chez nous : le lasso de sélection et le remplissage existent — à unir : contour du lasso → masque
  → remplissage avec bord.
- Stockage : l'outil dans les réglages. Mesurer : le bord (lissage), le remplissage sur transparent.
- Recette : la feuille d'essais coïncide avec SAI 2026 au bord (±2/255). Coût : 1 J.

### 2. Outil « Flou » (Blur, 2020-01-07)
- SAI : un pinceau qui floute dessous ; paramètres « Force du flou selon la pression », « Largeur du
  flou ».
- Chez nous : le flou de l'aquarelle (`blur_pressure`) et le filtre gaussien — à prendre pour base.
- Stockage : nouveau type d'outil dans `.gsbrush` (version du format +1). Mesurer : le profil de
  flou en cran à différentes pressions et largeurs. Recette : profil ±3/255. Coût : 2 J.

### 3. « Estompage » (Smudge, 2017-11-22)
- SAI : tire la peinture de la toile ; paramètres « Teintage » et « Pression sans teinture »
  (plage de pression où il étale seulement).
- Chez nous : le mélange dans `mix.rs` (il y a déjà « faible pression — étale seulement »).
- Stockage : nouveau type dans `.gsbrush`. Mesurer : un trait à travers des bandes colorées à 3
  pressions.
- Recette : la longueur de la « queue » et la couleur ±5/255. Coût : 2–3 J.

### 4. Symétrie : ligne et point, jusqu'à 20 parties (2019-07-28)
- SAI : règle de symétrie — centre et angle, en miroir selon la ligne ou par rotation autour du
  point, 2–20 parties ; agit sur tous les pinceaux (depuis 2024-02-22 — aussi sur les courbes, les
  droites).
- Chez nous : deux axes par le milieu de la toile (`Mirror`).
- Comment : généraliser `Mirror` en « centre, angle, N, miroir ou non » ; des poignées sur la toile
  comme pour la règle.
- Stockage : dans son propre bloc de dessin (SAI 2017 ne le voit pas) ; **pas** comme calque SAI.
  Mesurer : seulement la géométrie (rotation/reflet des points). Recette : 20 parties, les
  empreintes coïncident avec la rotation à 0,5 px près ; le mode sans couture ne casse pas. Coût :
  2 J.

### 5. Pinceau de dispersion (Scattering, 2018-09-17 et 2019-05-18) et stylo d'effets (Effect Pen, 2019-05-18)
- SAI : un pinceau de dispersion à part — les formes se dispersent autour du trait ; paramètres :
  taille et dispersion de la taille, angle et sa dispersion, rapport des côtés et dispersion,
  nombre par fois et sa dispersion, pas, densité, dureté, diffusion, « par Gauss », « dans toutes
  les directions », coordonnées entières, dispersion de teinte, de saturation, de luminosité et
  « couleur principale → couleur d'arrière-plan », « à chaque forme ou au trait », mode de
  superposition comme mode de dessin. Le stylo d'effets — le trait se superpose selon le mode du
  calque.
- Chez nous : les formes-images (`Tip`), la dynamique avec aléatoire, les modes de superposition —
  la base est là.
- Stockage : nouveaux types dans `.gsbrush` ; paramètres — d'après les noms de SAI. Mesurer : la
  distribution (centaines d'empreintes sur la feuille, histogrammes des distances et des angles),
  les dispersions de couleur.
- Recette : les distributions coïncident par la moyenne et la dispersion (±10 %) ; le stylo
  d'effets — pixel par pixel avec les modes ±3/255. Coût : 4–5 J.

### 6. « Liquify » (Liquify)
- Au journal **il n'y a pas** parmi le nouveau ; il y a seulement le nom de l'outil. **Première
  étape** — vérifier dans 2026-07-02b s'il se crée et quels modes il a. S'il est caché ou pas fini —
  le point descend à la fin ; on ne promet pas de modes tant qu'on ne les a pas vus.
- Comment (s'il y en a) : grille de décalages, pinceau « pousser / tourner / presser / gonfler /
  restaurer » — selon ce qui se trouvera dans SAI ; aperçu sans écrire dans l'historique, le
  résultat — une seule étape.
- Coût : 3–4 J après la vérification.

### 7. Stylo pixel et gommes binaires, stylo et gomme de sélection (2020-01-07)
- SAI : « Stylo pixel » (auparavant « Stylo binaire »), gomme binaire, stylo et gomme binaires de
  sélection — sans lissage, exactement au pixel près.
- Chez nous : le stylo binaire existe ; le reste — les mêmes types avec une forme binaire.
- Stockage : `.gsbrush`. Mesurer : les formes des petites tailles 1–10 px. Recette : pixel par
  pixel. Coût : 1–2 J.

### 8. Petites choses des pinceaux
- Pression minimale pour le trait (avec un rond de la taille minimale, 2024-08-14), réglage de la
  coupe des crochets au stylo de contour (2018-04-28), « Anti-ondulation » aux grands pinceaux plats
  (2017-11-22), Shift après le début du trait — en droite selon l'horizontal/vertical (2026-09-15),
  échantillon de trait dans le programme lui-même (2018-09-17).
- Stockage : réglages et `.gsbrush`. Recette — pour chacun une essai distinct. Coût : 2–3 J.

### 9. Modèles de tailles de toile (2018-04-28), mémoriser et revenir aux réglages de l'outil (2020-01-07)
- Fenêtre « Nouvelle toile » : liste de modèles (ajouter, modifier, supprimer, ordre) ; à l'outil —
  « mémoriser » et « revenir » (avec annulation du retour).
- Stockage : réglages du programme. Coût : 1–2 J.

### 10. Règles : lignes parallèles, ellipses concentriques, point de fuite (2017-11-24)
- Ajouter trois types dans `ruler.rs` ; édition aux poignées comme pour les existantes.
- Stockage : dans son propre bloc (les règles de SAI 2026 — des calques, on ne les écrit pas).
  Coût : 2 J.

### 11. Groupes et « Gestionnaire de ressources » (2020-01-07), jeux d'échantillons de couleur
- Groupes pour les outils, les formes, les textures, les échantillons, les croquis ; une fenêtre
  pour l'ordre et le déplacement.
- Stockage : réglages. Coût : 3 J. Moins utile — plus tard.

### 12. Outils binaires du calque de contour (2020-01-07)
- Stylo, gomme, courbe, épaisseur pour les traits binaires. Dans le fichier SAI 2026 ils sont à
  l'intérieur de `liwk` — SAI 2017 ne lira probablement pas un tel calque. À faire seulement si les
  traits sont stockés chez nous à part, et que `liwk` reçoit un compatible. Dernier point.

### 13. De 2026 — selon les forces
- Baguette et remplissage : « Réduire les trous » aux extrémités (2026-08-31) ; mode d'opération de
  sélection dans les réglages de l'outil (2026-07-27) ; stabilisateur au lasso (2026-10-11) ;
  conversion de l'image en nuances de gris avec avertissement ; liste des types dans le menu
  « Affichage » ; purge des « Récents ».

### On ne fait pas
- Transfert des réglages depuis SAI Ver.1, mode tablette « comme Ver.1 » (WinTab), répartition sur
  les cœurs P Intel — chez nous cela ne touche pas au dessin (on a sa propre entrée de stylet et
  son propre pool de threads).

## Ordre des travaux

D'abord ce dont on se sert chaque jour et qui ne touche pas les fichiers et se vérifie facilement.
C'est pourquoi les points bon marché et fréquents passent avant la dispersion, « Liquify » et les
règles promis plus tôt :

1. Étape de contrôle : les traits de base 2026-07-02b contre les feuilles 2017 (sans cela ne pas
   étalonner).
2. Remplissage lasso — après la vérification que l'outil existe.
3. Flou.
4. Estompage.
5. Symétrie par ligne et point jusqu'à 20 parties.
6. Pinceau de dispersion et stylo d'effets.
7. « Liquify » — après la vérification que l'outil existe et quels modes.
8. Stylo pixel et gommes binaires.
9. Petites choses des pinceaux (pression minimale, crochets, anti-ondulation, Shift après le début,
   échantillon de trait).
10. Modèles de toile ; mémoriser/revenir aux réglages de l'outil.
11. Nouvelles règles.
12. Groupes et gestionnaire de ressources.
13. Petites choses 2026.
14. Contour binaire — si un stockage compatible se trouve.

## Pour chaque outil de dessin — vérifier à la livraison

- Historique (un trait — une étape) et journal d'enregistrement du processus.
- Symétrie, mode sans couture, stabilisateur, règles.
- Interdiction sur les calques 3D, de contour, de formes, de texte.
- Traductions en 9 langues ; manuel ru/en ; feuille de route ru/en.
- Ligne dans l'auto-vérification (`--self-test`) — pour vérifier sur Windows.
- Enregistrement et lecture de `.gsbrush`, compatibilité des anciens fichiers de pinceaux.
