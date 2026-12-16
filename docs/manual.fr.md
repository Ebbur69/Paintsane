# GrazySAI — Manuel d’utilisation

[English](manual.en.md) | [Русский](manual.md) | [Українська](manual.uk.md) | [Deutsch](manual.de.md) | **Français** | [Español](manual.es.md) | [Português](manual.pt.md) | [日本語](manual.ja.md) | [中文](manual.zh.md) | [한국어](manual.ko.md)

GrazySAI est un logiciel de peinture inspiré de PaintTool SAI 2 : pinceaux qui mélangent la peinture avec la toile, calques, sélections, règles, stylos de tablette graphique. Il fait bien plus : animation, déformation de marionnette, calques 3D, et panneaux qui s’ancrent comme dans Clip Studio. Il fonctionne sous Windows et Linux (des versions pour FreeBSD existent aussi), ouvre et enregistre des fichiers `.sai2`, et lit les fichiers `.sai` de PaintTool SAI 1.

Si vous avez déjà peint dans SAI, la plupart de ce que vous connaissez est déjà en place : « comme dans SAI » dans le texte signifie exactement cela. Si ce n’est pas le cas, aucun problème : « Les dix premières minutes » vous mènent d’une toile vide à une image enregistrée.

**Comment utiliser ce manuel**

- **Vous venez de l’installer ?** Lisez « Installation et lancement » et « Les dix premières minutes ».
- **Vous devez faire quelque chose de précis ?** Ouvrez « Comment faire ? » : des réponses courtes qui vous orientent vers les détails.
- **Vous voulez les détails ?** Les chapitres suivent l’ordre de travail : fenêtre → pinceaux et couleur → calques → toile et affichage → animation et 3D → fichiers → personnalisation.
- **Vous rencontrez un terme inconnu ?** Il est expliqué dans le « Glossaire » à la fin.

« Calque → Nouveau calque » est un chemin de menu : le menu « Calque », l’élément « Nouveau calque ». Les raccourcis sont identiques sous Windows et Linux ; Ctrl désigne la touche Ctrl.

**Sommaire**

- [Installation et lancement](#chapter-1)
- [Les dix premières minutes](#chapter-2)
- [Comment faire ?](#chapter-3)
- [La fenêtre du logiciel](#chapter-4)
- [Tablette et stylet](#chapter-5)
- [Pinceaux et outils de dessin](#chapter-6)
- [Couleur](#chapter-7)
- [Remplissage et dégradé](#chapter-8)
- [Calques de texte](#chapter-9)
- [Calques](#chapter-10)
- [Sélection et déplacement](#chapter-11)
- [Toile et affichage](#chapter-12)
- [Règles et symétrie](#chapter-13)
- [Filtres](#chapter-14)
- [Animation et marionnette](#chapter-15)
- [Calque 3D](#chapter-16)
- [Bibliothèque de pinceaux](#chapter-17)
- [Atelier de pinceaux (GrazySAI Studio)](#chapter-18)
- [Extensions](#chapter-19)
- [Fichiers et formats](#chapter-20)
- [Convertisseur (GrazySAI Convert)](#chapter-21)
- [Personnalisation](#chapter-22)
- [Glossaire](#chapter-23)
- [Différences avec SAI](#chapter-24)
- [Dépannage](#chapter-25)


<a id="chapter-1"></a>

## Installation et lancement

Les versions prêtes à l’emploi sont sur la page [Releases](https://github.com/grazyping/GrazySAI/releases).

- **Windows** : téléchargez `GrazySAI-…-windows-x86_64.zip`, décompressez-le, lancez `GrazySAI.exe`. Aucune installation n’est requise.
- **Linux** : téléchargez `GrazySAI-…-linux-x86_64.tar.gz`, décompressez-le, lancez `./GrazySAI` (vous pouvez passer un fichier : `./GrazySAI drawing.sai2`).

Windows 7, Windows 8 et FreeBSD ont leurs propres versions sur la même page.

Un fichier peut aussi être ouvert en le déposant sur la fenêtre.

### Mises à jour

Au démarrage, le programme vérifie GitHub pour une nouvelle version. Si elle existe, « ⬆ Version … est disponible » apparaît à droite de la barre de menu. Cliquez dessus pour voir les modifications et appuyez sur « Télécharger et installer » : le programme télécharge l’archive, la vérifie et remplace la version actuelle. La nouvelle version s’exécute après un redémarrage (« Redémarrer maintenant » — une fois le canevas sauvegardé). Si la mise à jour échoue (pas de réseau, pas d’accès en écriture au dossier du programme), la fenêtre propose la page de release pour que vous puissiez télécharger manuellement.

La vérification au démarrage peut être désactivée : « Aide → Rechercher les mises à jour au démarrage ». Pour vérifier manuellement — « Aide → Rechercher des mises à jour… ». La page du projet est « GitHub » à droite de la barre de menu ou « Aide → GrazySAI sur GitHub ». Sur Windows, cela nécessite Windows 10 (1803) ou supérieur.

### Langue

L’interface est traduite dans 10 langues : English, Русский, Українська, Deutsch, Français, Español, Português (Brasil), 日本語, 简体中文, 한국어. Au premier lancement, GrazySAI utilise la langue du système (English si elle n’est pas dans la liste). Pour la changer : « Fenêtre → Langue (Language) » — le changement est immédiat, sans redémarrage, et le choix est mémorisé. Japonais, chinois et coréen nécessitent une police système avec des caractères CJK (toujours présente sur Windows ; le paquet Noto CJK sur Linux).

<a id="chapter-2"></a>

## Les dix premières minutes

Une courte leçon : d’un canevas vide à un fichier sauvegardé. Tout peut être annulé — **Ctrl+Z** annule une étape, **Ctrl+Y** la rétablit.

1. **Créer un canevas.** « Fichier → Nouveau canevas » (Ctrl+N) : choisissez une taille prédéfinie, par exemple 1200×900, et validez. Le canevas s’ouvre dans un onglet sous la zone de travail. Au premier lancement, un canevas vide est déjà présent.
2. **Choisir un pinceau.** Dans la grille des pinceaux, dans la colonne des outils à côté du canevas, cliquez sur **Crayon** pour des lignes ou **Pinceau** pour des traits doux et le mélange de peinture. Les touches `[` et `]` ou le curseur « taille » sous la grille modifient la taille ; « Dureté » va d’un bord doux à un bord net.
3. **Choisir une couleur.** La couronne de la roue des couleurs est la teinte, le carré intérieur est la saturation (droite) et la luminosité (haut). Une couleur déjà présente dans l’image est prélevée avec **Alt + clic**.
4. **Peindre.** La pression du stylet modifie l'épaisseur et la densité. Une souris fonctionne également : la pression est alors constante, et sa valeur s'affiche dans la barre d'état. Pour une ligne plus fluide, activez « Stabilisateur » sur la barre supérieure (3 par défaut) : la ligne suit légèrement le stylet mais le résultat est lisse.
5. **Corriger une erreur.** Ctrl+Z ; la **Gomme** est la touche E. S'il y a de nombreuses erreurs, ouvrez « Fenêtre → Historique » et cliquez sur l'étape à laquelle vous souhaitez revenir.
6. **Peindre sur des calques séparés.** Le bouton « Nouveau calque » se trouve sous la liste des calques à gauche. Une image sur son propre calque peut être masquée avec l'œil, rendue semi-transparente (« opacité ») et réordonnée en glissant le calque dans la liste. Le verrouillage « Préserver l'opacité » permet de recolorier ce qui est peint sans en modifier les contours.
7. **Remplir une zone.** L'outil **Remplissage** (dans la colonne d'outils au-dessus de la grille des pinceaux) : cliquez sur une zone fermée. Si la couleur fuit à travers les lacunes du contour, activez « Fermer les trous » dans les paramètres de l'outil.
8. **Déplacer la vue.** Molette de la souris — zoom au curseur ; Espace + glisser (ou le bouton central) — panoramique ; Shift+PageHaut et Shift+PageBas — rotation de 15° ; H — inverser. Seule l'affichage change, pas l'image. Une vue inversée est un moyen rapide de repérer les dessins décalés.
9. **Enregistrer.** Ctrl+S écrit un fichier `.sai2` avec tous les calques (SAI 2 l'ouvre aussi). Pour afficher ou envoyer l'image, utilisez « Fichier → Exporter… » (PNG, JPEG, …) ; pour Photoshop, utilisez « Enregistrer sous » et choisissez PSD.
10. **La suite.** « Comment faire ? » contient des réponses prêtes ; « Calques » couvre les masques, le masquage et les effets ; « Animation et marionnette » et « Calque 3D » sont ce que SAI n'a pas.

<a id="chapter-3"></a>

## Comment faire ?

Réponses courtes aux questions fréquentes. Les détails sont dans les chapitres nommés entre crochets.

### Dessin

- **J'ai besoin d'une ligne droite.** Activez « Stabilisateur » sur la barre supérieure. Le bouton « Ligne droite » à côté dessine une ligne droite depuis le point où vous cliquez, et Shift enfoncé pendant un trait la prolonge strictement horizontalement ou verticalement. Pour des lignes de règle, utilisez « Règle → Afficher la règle » (Ctrl+R). (« Pinceaux et outils de dessin », « Règles et symétrie »)
- **Je veux des pigments qui se mélangent comme les vrais.** Prenez Pinceau, Eau ou Marqueur et augmentez « Mélange » et « Persistance » dans les paramètres du pinceau. (« Pinceaux et outils de dessin »)
- **J'ai besoin d'une couleur extraite d'une image.** Alt + clic prélève une couleur sur la toile. Placez l'échantillon à côté : « Fenêtre → Image de référence… », ou glissez-déposez l'image sur la fenêtre en maintenant Ctrl. (« Toile et affichage »)
- **Peignez en symétrie.** « Règle → Symétrie » : miroir horizontal, vertical, sur les deux axes ou « Radiale ». (« Règles et symétrie »)
- **Peignez une texture sans couture.** « Affichage → Mode bouclage (la toile se répète) » : la toile se répète en tuiles et un trait qui quitte le bord réapparaît de l'autre côté. (« Toile et affichage »)
- **Remplissez les zones sous le trait.** Le Seau avec « Fermer les trous ». Ou placez des taches de couleur dans les zones sur un nouveau calque et choisissez « Calque → Coloriser selon le trait ». Si le trait est sur un calque séparé, marquez-le comme « Source de sélection ». (« Remplissage », « Calques »)

### Calques et sélections

- **Essayez des couleurs sans gâcher l'image.** Peignez sur un calque séparé ou placez « Calque → Nouveau calque de correction » au-dessus. (« Calques »)
- **Peignez à l'intérieur des contours.** Activez « Masque d'écrêtage » pour le calque (il n'affiche que dans le calque en dessous) ou le verrouillage « Préserver l'opacité ». (« Calques »)
- **Cachiez une partie d'un calque sans effacer.** Le bouton « Nouveau masque de calque » sous la liste des calques : noir dans le masque cache, blanc rétablit. (« Calques »)
- **Déplacez, tournez ou étirez une partie.** Sélectionnez-la (M — rectangle, L — lasso, W — pinceau magique), puis Ctrl+T ; Entrée applique, Échap annule. Pour simplement la déplacer, Ctrl + glisser. (« Sélection et déplacement »)
- **Déplacez un calque vers le haut ou le bas.** Glissez-le dans la liste des calques ou appuyez sur Ctrl+`[` et Ctrl+`]`. (« Calques »)

### Fichiers

- **Ouvrez une image SAI.** Glissez-déposez le fichier `.sai2` sur la fenêtre ou utilisez « Fichier → Ouvrir » (Ctrl+O). Les calques, modes, masques et courbes sont conservés. (« Fichiers et formats »)
- **Transférez une image vers Photoshop ou Krita.** « Fichier → Enregistrer sous » et choisissez PSD (pour Krita et GIMP, OpenRaster fonctionne aussi) : les calques, dossiers et modes sont conservés. (« Fichiers et formats »)
- **Envoyer une image.** « Fichier → Exporter… » → PNG, JPEG, WebP et autres (aplati). Un filigrane — « Fichier → Filigrane… ». (« Fichiers et formats »)
- **Convertir plusieurs fichiers en même temps.** Le programme GrazySAI Convert. (“Convertisseur”)
- **Récupérer son travail après un crash.** Relancez le programme : il propose de restaurer la dernière copie (une copie est écrite toutes les 3 minutes si des modifications ont été apportées). (« Paramètres et récupération »)
- **Montrer à un client que je l'ai peint.** « Fichier → Enregistrement du processus → Démarrer l’enregistrement », puis « Exporter la vidéo… ». (« Fichiers et formats »)

### Autres possibilités

- **Ajouter des pinceaux de Clip Studio, Krita, Photoshop, GIMP.** Déposez les fichiers de pinceaux sur la fenêtre — ils sont ajoutés à la « Bibliothèque de pinceaux ». (« Bibliothèque de pinceaux »)
- **Créer mon propre pinceau.** Modifiez les paramètres du pinceau dans la grille ; pour l'enregistrer en fichier, faites un clic droit sur le pinceau → « Enregistrer le pinceau… ». Pour un travail précis et des essais, il existe l'atelier de pinceaux. (« Pinceaux et outils de dessin », “Atelier de pinceaux”)
- **Créer une animation GIF.** « Animation → Nouveau dossier d'animation », dessinez les images (cels), puis « Animation → Exporter l'animation ». (« Animation et marionnette »)
- **Animer une image sans la redessiner.** « Calque → Marionnette (Puppet)… » : placez des pinces et faites glisser. (« Animation et marionnette »)
- **Peindre sur une pose de personnage.** « Calque → Nouveau calque 3D… » : chargez votre modèle, définissez la pose, peignez dessus ou transformez-le en lignes. (« Calque 3D »)
- **Organiser les panneaux comme dans Clip Studio.** « Fenêtre → Panneaux ancrables ». (« La fenêtre du logiciel »)
- **Attribuer une touche ou créer mes propres boutons.** « Fenêtre → Raccourcis clavier… » et « Fenêtre → Accès rapide » ; Ctrl+Shift+P recherche n'importe quelle commande par son nom. (« Personnalisation »)
- **Répéter un ensemble d'actions.** « Fenêtre → Actions automatiques… » : enregistrez une fois, rejouez avec un seul bouton. (« Personnalisation »)

<a id="chapter-4"></a>

## La fenêtre du logiciel

La fenêtre comporte cinq parties :

- **Le menu et la barre rapide** en haut. Sous le menu se trouvent les boutons pour annuler, sélection, zoom, rotation de la vue et miroir, « Stabilisateur » et la règle.
- **La colonne de gauche** : le navigateur (la toile entière en miniature), les propriétés des calques (mode de fusion, opacité, verrouillages, « Masque d'écrêtage », « Source de sélection »), les boutons de calques et la liste des calques avec leurs miniatures.
- **La colonne des outils** à côté de la toile : la roue des couleurs, les onglets de groupes d'outils, les outils courants (sélection, lasso, baguette magique, remplissage, déplacement, zoom, main, sélecteur de couleur), les couleurs principale et d'arrière-plan, la grille des pinceaux, une prévisualisation du trait et les paramètres du pinceau actuel.
- **La toile** au centre, avec les onglets des images ouvertes en dessous.
- **La barre d'état** en bas : les messages, la source de la pression (stylo ou souris), « Disque utilisé » (le disque qui contient l'historique des annulations) et « Mémoire utilisée ».

Les panneaux peuvent être réorganisés : **Tab** masque tous les panneaux et ne laisse que la toile, « Fenêtre → afficher » active chacun séparément, chaque colonne peut se déplacer à droite (« Panneaux navigateur et calques à droite », « Panneaux couleur et outils à droite »), et « Panneaux ancrables » (ci-dessous) vous permet de les organiser comme vous le souhaitez.

### Navigateur

Le **navigateur**, comme dans SAI : la toile entière en miniature, un cadre sombre pour ce que l'aperçu de la fenêtre affiche, avec une ligne de son centre vers le haut de la vue (il tourne avec la vue). Glisser depuis n'importe quel point déplace la vue de la même quantité ; un clic ne saute pas la vue.

### Outils courants

Les outils courants — sélection, lasso, baguette magique, remplissage, déplacement, zoom, main, sélecteur de couleur — se situent au-dessus de la grille des pinceaux. Chacun possède ses propres boutons dans le panneau. La sélection a le mode (remplacer, ajouter, soustraire, intersecter ; Shift et Alt fonctionnent toujours), « Tous », « Désélectionner », « Inverser » ; le déplacement a l'inversion et la rotation des calques ; le zoom, la main et la rotation ont le zoom, « Ajuster à la fenêtre », la rotation, l'inversion et le réinitialisation de la position.

### Panneaux flottants et ancrables

« Fenêtre → Panneaux séparés » (comme dans SAI) : outils, couleur, calques ou navigateur — chaque panneau dans sa propre fenêtre qui peut aller sur un autre moniteur ; fermer cette fenêtre remet le panneau à sa place.

« Fenêtre → Panneaux ancrables » affiche une disposition de type Clip Studio : le navigateur, les calques, la couleur, les outils, la timeline et la toile elle-même deviennent des onglets. Glissez un onglet et la zone d’atterrissage s’illumine — un bord d’un autre panneau, un onglet à côté, ou une fenêtre flottante au-dessus de la toile (relâchez en dehors des repères). La croix sur un onglet cache le panneau, comme « Fenêtre → afficher ». La disposition et les positions des fenêtres flottantes sont mémorisées et sauvegardées dans les espaces de travail ; « Réinitialiser la disposition des panneaux » restaure les colonnes de SAI. Avec l’option désactivée, les panneaux restent en deux colonnes comme dans SAI.

### Historique et thème sombre

« Fenêtre → Historique » liste les étapes : cliquez sur une étape pour revenir à l’état de l’image après elle (les étapes annulées sont affichées en gris et peuvent aussi être cliquées) ; « État initial » revient au début.

Le menu « Fenêtre » propose « Thème sombre » : panneaux et menus sombres ; la toile, le papier et les couleurs de dessin restent inchangés.

### Autres commandes des menus « Fenêtre » et « Affichage »

Les raccourcis clavier dans les éléments de menu et les bulles d’info peuvent être masqués : « Fenêtre → Afficher les raccourcis ».

Le menu « Fenêtre », comme dans SAI : échelle de l’interface (100–200 %), panneau couleur et outils et navigateur et panneau calques à droite ou à gauche, plein écran (F11, Shift+Tab), « Afficher tous les panneaux » (Tab ne laisse que la toile), « afficher » pour chaque panneau individuellement (navigateur, calques, couleur, outils, barre rapide, onglets d’affichage, barre d’état), curseur en point pour les pinceaux, cercle de taille du pinceau. Le panneau couleur dispose d’un **brouillon** (dernier bouton) : peignez dessus avec le pinceau actuel (avec pression du stylet, en pixels d’écran) pour mélanger une couleur ; Alt + clic ou clic droit sélectionne une couleur, “×” le vide. Le menu « Affichage » : rotation et miroir de la vue, « Réinitialiser la position de la vue » (Home), « Réinitialiser l'angle de la vue » (Shift+Home), 100 % (Ctrl+Alt+0). Les pourcentages de zoom, comme dans SAI, sont en pixels d’écran : avec l’échelle Windows à 125–150 %, 100 % affiche un pixel d’image par pixel d’écran, sans flou.

<a id="chapter-5"></a>

## Tablette et stylet

- **Windows** : le stylet passe par Windows Ink (activez-le dans le pilote ; pour XPPen — « Windows Ink »). WinTab peut être activé pour la pression, l’inclinaison et la rotation : « Paramètres → Windows : stylet via WinTab » (une nouvelle option, non cochée avec une vraie tablette ; si aucune pression n’est détectée, désactivez-la).
- **Linux** : pression, inclinaison et rotation sont lus directement (XInput 2), rien à configurer.
- L’inclinaison et la rotation du stylet sont des entrées de dynamique de pinceau (« Inclinaison du stylet », « Direction d'inclinaison », « Rotation du stylet »). Marques, pilotes et modèles pris en charge — `docs/42-tablets.fr.md`.
- L’extrémité arrière du stylet agit comme une gomme.
- Les boutons du stylet correspondent aux boutons milieu et droit de la souris : « Options → Bouton inférieur du stylet / Bouton supérieur du stylet » — main, sélecteur, palette au curseur, annuler ou rien. Les touches express de la tablette sont transformées en touches clavier par le pilote — assignez les raccourcis GrazySAI à ces touches dans le pilote.
- La barre d’état en bas indique d’où provient actuellement la pression (« pen » ou « mouse ») et sa valeur.

<a id="chapter-6"></a>

## Pinceaux et outils de dessin

Tous les pinceaux sont dans la **grille** de la colonne des outils. Cliquez sur une case : les paramètres de ce pinceau apparaissent en dessous, et au-dessus d’eux un aperçu du trait qui se met à jour avec eux. Ci-dessous ce que signifie chaque paramètre, puis les pinceaux spéciaux (dispersion, pixel pen, smudge, blur).

Dans la grille : **Crayon**, **Aérographe**, **Pinceau**, **Aquarelle**, **Marqueur**, **Gomme**, **Stylo de sélection** (pinceau de sélection), **Gomme de sélection** (gomme de sélection), **Dégradé**. Les valeurs par défaut correspondent à un nouvel outil dans SAI.

Comme dans SAI, la grille peut être modifiée : clic droit sur une case vide pour ajouter un nouvel outil du type dont vous avez besoin (y compris le **Stylo binaire** — lignes sans lissage — et le **Remplissage**) ; clic droit sur un outil pour « Dupliquer », « Supprimer… », « Propriétés… » (son propre nom et une deuxième ligne en dessous) et « Vers le groupe ». La liste des nouveaux outils affiche des icônes. La grille est conservée entre les exécutions.

Les **Groupes d’outils** sont des onglets au-dessus des outils communs, comme dans SAI 2 : « Base » et « Binaire » (pinceaux binaires et pixel art, gommes binaires, bucket). Clic droit sur un onglet pour « Nouveau groupe », « Renommer… », « Supprimer le groupe » (ses outils se déplacent dans le premier groupe). Sélectionner un outil par sa touche ouvre son groupe.

| Réglage | Fonction |
|---|---|
| Dureté | Cinq étapes de bord, de la plus douce à la plus dure |
| Taille | Diamètre en pixels ; `[` et `]` — taille précédente ou suivante de la grille de tailles. La liste à gauche de la barre est la plage de la barre, comme dans SAI : ×0,1 (0,1–10), ×1 (1–100), ×5 (5–500), ×10 (10–1000), ×50 (50–5000) |
| Taille minimale | Taille à la pression la plus légère ; l’icône de stylo dans la ligne active la pression sur la taille |
| Densité, Densité minimale | Opacité du trait et sa valeur à la pression légère ; l’icône de stylo — pression sur la densité |
| « Pression sur le mélange » | Pinceaux de mélange : la pression modifie le mélange |
| Forme, Texture | La liste et la force sont toujours affichées ; le triangle à gauche ouvre le reste |
| Mélange, Dilution, Persistance | Uniquement pour les pinceaux Brush, Water et Marker (voir ci-dessous) |
| Paramètres avancés : Nettoyage, Amplifier densité, « Pression sur la densité comme en version 1 » | Ajustement fin du bord et de la densité, comme dans SAI ; les icônes à droite de l’en-tête sont « Restaurer les réglages réservés » et « Réserver les réglages actuels » |

La grille de tailles peut afficher uniquement les chiffres et se situer au-dessus des paramètres du pinceau : « Fenêtre → Liste des tailles en chiffres seulement » et « Liste des tailles au-dessus des réglages ». Le bas du menu Vue liste les toiles ouvertes avec leur zoom, comme dans SAI.

**Stabilisateur** (barre rapide) : 0–100 et S-1…S-7 — plus la valeur est élevée, plus la ligne est lisse et plus elle suit en retard le stylet. (La référence SAI plafonnait les niveaux simples à 15 ; la plage a été étendue à 100 après les retours des utilisateurs — même algorithme.)

**Ligne droite** (bouton de la barre rapide, comme dans SAI) : chaque trait est une ligne droite depuis son point de départ. Maj + clic dessine une ligne depuis l’extrémité du dernier trait.

**Mélange avec la toile** (Brush, Water, Marker) :

- « Mélange » — dans quelle mesure la couleur de la toile se mélange à la peinture ;
- « Dilution » — dans quelle mesure la transparence de la toile est reprise par la peinture ;
- « Persistance » — combien de temps la peinture continue d’être traînée ;
- « Seuil de flou » — en dessous de cette pression, le pinceau ne fait que frotter.

Water floue également la couche sous le trait.

**Dynamique** (section « Dynamique ») : liens « entrée → courbe → paramètre » au-dessus de la pression SAI. Entrées : pression, vitesse, direction du trait, distance depuis le début du trait, aléatoire (vitesse et distance ont une « Échelle » — combien de pixels comptent pour la plage complète). Paramètres : taille, densité (multiplicateurs), rotation de la pointe et épaisseur, dispersion le long du trait. La courbe comporte 4 points : les extrémités montent et descendent, les points centraux n’importe où ; la courbe peut aussi descendre. Exemples : « Distance → taille » avec une courbe descendante amincit le trait ; « Aléatoire → Dispersion » donne un éclaboussure ; « Vitesse → Densité » descendante rend les traits rapides plus légers. Plusieurs liens vers un paramètre se multiplient (rotation et dispersion s’additionnent). « Depuis l’extension » — dynamiques personnalisées via un plugin installé (une fonction par point de pinceau, docs/36-plugins.fr.md). Les dynamiques sont sauvegardées dans le fichier du pinceau.

**Forme et texture** (sections « Forme » et « texture », comme dans SAI 2) :

- « Forme » — un simple cercle ou une tache du dossier `blotmap` : le bord du trait devient irrégulier selon le motif. « Intensité » définit l’ampleur, « Zoom » la taille du motif (10–500 %). La dureté du pinceau change la netteté de la tache. Après les taches, la liste ajoute les poils du dossier `bristle` : chaque poil dessine sa propre ligne le long du trait ; « Taille des poils », « Poil min. », « Aléatoire », « Direction » (Aucune, Auto, Direction du stylet).
- « texture » — un motif du dossier `brushtex` ou le papier de la couche actuelle : dans un motif, les parties sombres retiennent la peinture, dans le papier de couche les parties claires (comme dans SAI). « Intensité », « Zoom », « Selon densité min. » (le motif est plus faible sur des pinceaux fins et à faible pression).
- « Pointe » (dans la section « Forme ») — un cercle ou une image : chaque point du trait est dessiné avec cette image (son côté le plus long correspond à la taille du pinceau), « Rotation » définit son angle. « Ajouter une image… » dans la liste, glisser-déposer une image sur la fenêtre avec Shift, ou ouvrir un pinceau GIMP `.gbr` transforme une image en pointe du pinceau actuel : foncé sur blanc ou opaque sur transparent est peint. Les pointes sont conservées dans le dossier des paramètres sous `tips`. L’espacement par défaut des points est de 10 % de la taille. Avec une pointe, le curseur du pinceau est le cadre de l’image avec sa rotation.
- « épaisseur de la pointe » écrase la pointe le long de son deuxième axe (un pinceau rond devient une ellipse), « Rotation » définit l’angle, « along stroke » fait tourner la pointe avec la direction du trait : cela crée un stylo calligraphique (par exemple, épaisseur 20 %, rotation 45°).
- Un ensemble d’images (pinceaux GIMP `.gih`, ensembles dans Krita et CSP) — les points changent le long du trait : dans l’ordre ou « random » (la ligne « Jeu » dans la section « Forme »).
- Pinceaux Photoshop `.abr` (« Fichier → Ouvrir », glisser-déposer ou « Ajouter une image… ») : chaque pinceau du fichier devient une pointe distincte dans la liste « Pointe », le premier est assigné au pinceau actuel. Seules les images des pinceaux sont prises ; les paramètres Photoshop (espacement, dispersion, etc.) ne sont pas transférés.
- Les motifs sont fixés à la toile, pas au trait. Les fichiers de motifs proviennent de SAI : si les listes sont vides, entrez directement dans le dossier SAI (avec `blotmap` et `brushtex`) dans la section ; le dossier papier fonctionne aussi.

### Dispersion et stylo à effets

L’outil de grille « Dispersion » (Scatter de SAI 2 2018+) : chaque étape de trait place une ou plusieurs formes (la pointe issue de « Forme → Pointe » ou un cercle). La section « Dispersion » : « Angle selon » (aucun, auto, direction du stylet), angle et son jitter, mise à l’échelle des formes et jitter de taille, « Écartement » — un décalage le long du trait jusqu’à deux tailles de pinceau (« Toutes directions » ajoute un décalage le long du trait, « Gaussien » garde les formes plus proches de la ligne), « L:H » et son jitter, « Nombre » par étape et son jitter, « Taille absolue », « Position entière ». Couleur : « Premier plan → arrière-plan », teinte, saturation et jitter de luminosité — pour tout le trait ou « À chaque forme ». Les distributions sont vérifiées contre le SAI 2026 en temps réel.

L’« Stylo à effets » est un pinceau simple dont le trait se poursuit avec le mode de fusion choisi dans la liste « Mode » (multiply, screen, overlay, shade, shine et autres) : au-dessus de la peinture selon la formule du mode, au-dessus des pixels transparents comme une peinture normale. La liste « Mode » fonctionne aussi pour Scatter.

### Stylo pixel art et outils binaires

Le « Stylo pixel art » (onglet Binary dans SAI 2) peint des points sans lissage et sans pression : la taille est arrondie à un entier et un point est un cercle de pixels exactement comme dans SAI (vérifié aux tailles 1–20). Il existe aussi un gommeur binaire, un pinceau de sélection binaire et une gomme. « pipette → Couleur du calque (ARGB) » (Pixel Art Pen) : Alt-clic prend la couleur et l’opacité du pixel de la couche actuelle ; un pixel transparent fait effacer le pinceau.

Groupes SAI 2 prêts à l’emploi : clic droit sur une onglette de groupe d’outils → « Groupe comme dans SAI 2 » → « Ver.1 » (outils style SAI 1 : crayon, pinceau, eau, « Toile », « Paper », « Crayon », etc.) ou « Artistique » (crayon, eau, huile, gouache, craie). Les formes et textures proviennent du dossier SAI 2 s’il est défini ; sans cela les outils peignent sans elles.

### Estompe

L’outil de grille « Estompe » (depuis SAI 2 2017-11+) : traîne la peinture de la toile avec le pinceau, comme un doigt ; ne dépose aucune peinture de son propre chef. La force suit la densité et la pression. « Coloration » (désactivé par défaut) mélange la couleur du pinceau ; sous « Pression sans couleur » le pinceau ne traîne que. Comportement adapté au SAI 2026 en temps réel (notre propre modèle, pas le code de SAI).

### Flou

L’outil de grille « Flou » (depuis SAI 2 2020+ ; clic droit sur une cellule vide) : un pinceau qui ne floute que ce qui se trouve sous lui et ne dépose aucune peinture. « Largeur du flou » définit la portée du flou ; la densité suit la pression (pression légère — un flou léger). Vérifié contre la version officielle SAI 2 2026.

### Réglages du pinceau

- Au-dessus des paramètres du pinceau — un trait de prévisualisation de ce pinceau ; il suit les paramètres.
- « Avancé → Anti-crochet » coupe les courbures aux extrémités du trait inférieures à la longueur donnée (en pixels d’écran) lorsque le stylet se soulève ; pendant le mouvement du stylet, l’extrémité du trait est en retard de cette longueur.
- Shift enfoncé pendant un trait le maintient droit — horizontal ou vertical (selon le premier mouvement) ; relâchez Shift et le trait est à nouveau libre.
- « Options… → Pression minimale pour un trait  » — une pression plus légère ne peint pas (protège contre les contacts accidentels), et la pression du pinceau est comptée à partir du seuil ; le curseur affiche le plus petit cercle.
- Clic droit sur une cellule d’outil : « Réserver les réglages actuels », « Restaurer les réglages réservés », « Annuler la restauration ».

<a id="chapter-7"></a>

## Couleur

Les couleurs principales peignent, la couleur de fond se trouve à côté (échanger avec la flèche ou la touche X). Une couleur peut être choisie sur la roue, avec des curseurs, avec le mélangeur, parmi les échantillons ou avec le sélecteur.

- Roue de couleur : l’anneau est la teinte, le carré est la saturation (à droite) et la valeur (en haut).
- Les boutons au-dessus de la roue affichent et masquent les vues du panneau de couleur : la roue, les curseurs RGB (rouge, vert, bleu, 0–255), les curseurs HSV (teinte 0–359, saturation et valeur 0–100 ; « Fenêtre → Mode HSV/HSL » : V-HSV comme par défaut de SAI, HSL ou HSV). Plusieurs peuvent être affichés en même temps ; le choix est mémorisé.
- Mélangeur de couleur (quatrième bouton) : quatre barres. Cliquer sur une extrémité d’une barre place la couleur actuelle là ; cliquer ou glisser au milieu prend la couleur mélangée — un marqueur indique où.
- Échantillons (cinquième bouton) : cliquer sur une cellule pour prendre sa couleur ; clic droit — « Enregistrer la couleur » (stocker la couleur actuelle) ou « Supprimer la couleur ». Deux rangées sont visibles, défilez pour le reste. Le mélangeur et les échantillons sont conservés entre les exécutions.
- La couleur que vous peignez est placée dans la première case de l'échantillonnage vide (les cases déjà remplies restent). Une palette GIMP (`.gpl`) ou Krita (`.kpl`) peut être ouverte avec « Fichier → Ouvrir » ou glissée sur la fenêtre — ses couleurs remplissent les échantillons dans l'ordre (remplaçant les anciens).
- La flèche à côté des carrés de couleur principale et d'arrière-plan (ou la touche X) les échange.
- Pipette de couleur : Alt + clic (ou l'outil Pipette ; son panneau a « Calque actuel seulement »).

<a id="chapter-8"></a>

## Remplissage et dégradé

Trois façons de remplir : le seau (une zone d'une seule couleur), le remplissage lasso (un endroit délimité) et le dégradé (une transition douce).

### Remplissage

- Le **seau** remplit une zone connectée de couleur similaire avec la couleur principale. La tolérance fonctionne comme pour la baguette magique.
- **Fermer les trous** (seau et baguette) : le remplissage ne fuit pas à travers les ruptures du tracé jusqu'à deux fois cette largeur ; **Sous la ligne** — le remplissage va de ce nombre de pixels sous le bord de la ligne afin qu'aucun liseré lumineux ne reste. Sur des toiles très grandes, le remplissage avec ces options est plus lent.
- **Réduire les petites omissions** (avec « Fermer les trous », comme dans SAI 2026) : le remplissage atteint les extrémités très fines des lignes qui s'amincissent et les queues de traits pâles, où des pixels non remplis subsistent sans cela.
- **Alt+Suppr** remplit la sélection (sans sélection — toute la couche).

### Dégradé

La case « Dégradé » dans la grille des pinceaux (comme dans SAI). Glissez sur la toile — la couleur change uniformément du début à la fin ; les extrémités peuvent être déplacées et les paramètres modifiés jusqu'à ce que vous appuyiez sur « Appliquer » (Entrée) ; Échap annule.

- « Forme » : « Linéaire » ou « cercle » (à partir du centre vers l'extérieur).
- « Couleur » : « Premier plan → arrière-plan » ou « Premier plan → transparence ».
- « Inverser » échange les extrémités, « Courbe en S » le rend plus doux près des extrémités.
- Avec une sélection, le dégradé ne s'applique qu'à l'intérieur ; le verrou de transparence conserve l'opacité.

### Remplissage au lasso

L'outil de grille « Remplissage au lasso » (clic droit sur une case vide ; dans SAI 2 depuis 2026) : délimitez une zone et elle est remplie avec la couleur principale. Délimitez librement, polygonal (clics ; double-clic ou Entrée termine, Échap annule) ou les deux (libre tant que le bouton est maintenu).

Le remplissage « Zones fermées seulement » ne remplit pas tout le contour, mais uniquement ce que les lignes enferment à l’intérieur (utile pour remplir plusieurs zones en un seul mouvement) : « transparent », « transparent (flou) », « couleur similaire » (la couleur où débute le contour), « non transparent » et leurs tolérances. **« Tolérance d’écart »** referme les ruptures dans les lignes — un anneau avec une rupture est rempli lorsque la tolérance dépasse la moitié de la rupture. « Dilater » agrandit le remplissage de ce nombre de pixels ; « Ignorer les parties peintes » ne remplit que les pixels vides ; « Rechercher dans » — le calque actuel, les calques marqués « Source de sélection » ou l’image fusionnée. Le remplissage reste à l’intérieur de la sélection sauf si « Ignorer la sélection » est activé.

<a id="chapter-9"></a>

## Calques de texte

Les calques de texte issus de `.sai2` sont affichés avec la police choisie dans SAI (si elle est installée) et sauvegardés tels quels. L’outil Texte (« bouton T ») fonctionne comme dans SAI : un clic sur la toile crée immédiatement un calque de texte et vous tapez directement sur la toile (Entrée pour une nouvelle ligne, flèches, Home/End, Backspace/Suppr ; Échap ou un autre outil termine ; cliquez sur le texte sélectionné pour l’éditer). Les réglages sont sur le panneau de l’outil : Vertical, couleur (la couleur principale), taille, Gras, Italique et une liste de polices avec recherche ; ils modifient le texte immédiatement. Toute l’édition est une seule étape d’annulation. Les pinceaux ne peignent pas sur le texte — rasterisez-le d’abord (« Calque → Pixelliser le calque »). Les règles de perspective des versions plus récentes de SAI ne sont pas affichées mais sont sauvegardées également.

<a id="chapter-10"></a>

## Calques

Un calque est une feuille transparente sur laquelle peindre. Une image est généralement construite à partir de plusieurs calques : lignes, couleur, ombres, fond. Ainsi, n’importe quelle partie peut être masquée, déplacée, recolorée ou corrigée sans toucher au reste. Les calques sont empilés dans la liste à gauche ; les supérieurs reposent sur les inférieurs, et les calques peuvent être regroupés dans des dossiers.

- Boutons et le menu « Calque » : nouveau calque, nouveau dossier, nouveau calque de linéaire, nouveau calque de forme, copier, supprimer, effacer (Suppr), transférer vers le bas (F), fusionner vers le bas (Ctrl+E), ordre, miroir, rotation du calque de 90° (autour du centre de sa peinture), « contour », « Luminance en opacité », « Pixelliser le calque », « Fusionner les calques visibles » (les calques visibles en un seul nouveau calque, les invisibles restent), « Aplatir l'image », « Propriétés du calque » (nom ; aussi un double-clic sur le calque).
- **« contour »** — comme dans SAI : contourne la peinture de la couche avec la couleur principale, de 1 à 25 px à l’intérieur, centré ou à l’extérieur ; « Appliquer aussi aux bords du canevas » contourne également là où la peinture rencontre le bord de la toile.
- **Ordre** : glissez une couche dans la liste avec la souris ou le stylet. La couche saisie s’efface en place et une étiquette suit le curseur. Une barre bleue avec des marques d’extrémité indique où elle ira (le haut d’une ligne — au-dessus de cette couche, le bas — en dessous d’elle, au-dessus ou en dessous de la liste entière — tout en haut ou tout en bas) ; en survolant le milieu d’un dossier, celui-ci se contourne — la couche y entre et le dossier s’ouvre. Un curseur “interdit” signifie qu’elle ne peut y être déposée (même endroit, ou un dossier dans lui-même). La liste défile à ses bords, Échap annule le glisser-déposer, Ctrl+Z annule un déplacement terminé.
- **Propriétés** : mode de fusion (les 28 modes de SAI), opacité, visibilité (l’œil dans la liste), « Masque d'écrêtage » (visible uniquement dans la couche en dessous), dossier « Transfert ».
- **Verrouillages** : « Préserver l'opacité » (le pinceau ne change que la couleur), protection contre la peinture, protection contre le déplacement, protection contre la modification.
- **« Source de sélection »** : la baguette magique et le seau lisent la couleur de toutes les couches marquées ensemble. Utile pour remplir une couleur sous un trait de dessin conservé sur une couche séparée.
- **Ctrl + clic sur une miniature** — sélectionnez par l’opacité de la couche. Avec Maj — ajouter, avec Alt — soustraire.

### Papier (texture du calque)

Dans les propriétés de la couche, la section « texture » : choisissez une texture, l’échelle (10–500 %) et l’intensité (0–100). La peinture de la couche devient irrégulière, comme sur du papier ; fonctionne aussi pour les dossiers.

Les textures sont prélevées dans le dossier `papertex` de SAI (GrazySAI ne les fournit pas). Si la liste est vide, tapez le chemin de ce dossier dans le champ au-dessus de la liste et appuyez sur OK ; le chemin est mémorisé. Les fichiers `.sai2` avec papier s’ouvrent et se sauvegardent avec lui.

### Mise en couleur à partir des contours

Sur un nouveau calque, placez des taches de couleur dans les zones à remplir (une tache par zone, des couleurs différentes pour des zones différentes) et choisissez « Calque → Coloriser selon le trait ». Les couleurs se propagent jusqu’aux contours de tous les calques visibles ; les petits trous dans le contour (jusqu’à ~6 px) empêchent la couleur de passer lorsque les deux côtés possèdent leurs propres taches. Le résultat est un nouveau calque « coloriser » en mode Multiplication en dessous du calque des taches, sous forme de pixels simples que vous pouvez retoucher avec un pinceau. Le calque des taches reste — cachez-le si vous le souhaitez.

### Masques de calque

- **Créer** : le bouton « Nouveau masque de calque » sous la liste des calques ou « Calque → Nouveau masque de calque ». Une miniature de masque apparaît à droite de la miniature du calque, et le pinceau peint immédiatement dans le masque.
- **Peindre dans le masque** : cliquez sur la miniature du masque (elle devient entourée). Le noir cache le calque, le blanc le montre, le gris le montre partiellement ; l’effaceur agit sur le masque. Cliquez sur la miniature du calque pour peindre à nouveau dans le calque.
- « Calque → Appliquer le masque » efface la partie cachée du calque et supprime le masque ; « Supprimer le masque » retire le masque sans modifier le calque.
- Le masque se déplace, se transforme et s’inverse avec son calque. Fusionner vers le bas fonctionne aussi avec les calques masqués : le masque du calque inférieur lui est appliqué.
- Les masques des fichiers SAI s’ouvrent et se sauvegardent.

### Effets de calque

Propriétés du calque, section « Effets de calque » :
- **Liseré** — le trait s’épaissit le long du bord, comme de l’aquarelle ; largeur 1–15, intensité 0–100 ;
- **Bicolore** — chaque canal de couleur est soit plein, soit vide ; seuil 0–100.

Calques normaux uniquement (pas les dossiers).

### Styles de calque

« Calque → Style et correction du calque… » (comme « Propriétés du calque » dans Clip Studio et « Styles de calque » dans Photoshop) : un **contour extérieur** (épaisseur 1–64, couleur, opacité), une **ombre portée** (décalage, flou), un **lueur extérieure** et un **superposition de couleur**. Les pixels du calque ne changent pas — le style est calculé pour l’affichage et lors de l’aplatissement ; un calque stylisé affiche « fx » dans la liste. Uniquement pour les calques normaux (pas les dossiers, les calques de linéaire ou les calques 3D). SAI et PSD ne connaissent pas ces styles : avant de transmettre le fichier, appuyez sur « Appliquer le style aux pixels » — le style devient l’image du calque (annulable).

### Calques de correction

« Calque → Nouveau calque de correction » : **carte de dégradé** (luminosité → couleur via des arrêts ; préréglages, « Inverser »), **niveaux**, **teinte/saturation**, **luminosité/contraste**, **inverser**, **posteriser**, **seuil**. Un tel calque n’a pas de pixels : il recolorise tout ce qui se trouve en dessous dans son dossier (au niveau supérieur aussi le papier blanc de la toile, comme dans Clip Studio) ; avec un masquage — uniquement le calque en dessous. Opacité, mode de fusion et masque fonctionnent comme pour un calque normal ; vous ne pouvez peindre que dans son masque. Les réglages sont dans la même fenêtre « Style et correction du calque… ». « Fusionner avec le calque inférieur » applique la correction aux pixels du calque en dessous. Dans `.sai2` les calques de correction et les styles sont conservés dans les blocs propres à GrazySAI : SAI affiche un calque vide et l’image sans le style, l’image aplatie du fichier les inclut.

### Calques de tracés et de formes

- **Calque de linéaire** :
  - le stylo dessine des courbes, pas des pixels ;
  - lorsque le stylo se soulève, le trait devient un chemin avec des points de contrôle et la pression, comme dans SAI.
- **Outils de linéaire** (dans le panneau lorsqu’un calque de linéaire est sélectionné) :
  - Stylo (N) ;
  - Ligne et Courbe — les clics placent des points et le chemin passe droit ou lisse entre eux : double-clic ou Entrée termine, Échap annule, Ctrl+Z supprime le dernier point ;
  - Gomme (E) — supprime un chemin entier ;
  - Épaisseur — définit la taille du pinceau ;
  - Couleur — recolorise avec la couleur principale ;
  - Modifier (I) — glissez un point de contrôle ; un clic sur un point le sélectionne (ou le désélectionne). Glisser un point sélectionné déplace tous les points sélectionnés. Les courbes et les points sont dessinés sur la toile comme dans SAI : les points sont des points verts, les extrémités sont des losanges jaunes, les points sélectionnés sont de grands cercles. « Sélection → Sélectionner les PC dans la sélection / Sélectionner les traits avec la sélection » prennent les points (ou les chemins entiers) sous le contour de la sélection et déposent le contour ; « Désélectionner tous les points de contrôle » les efface ;
  - Pression (P) — glissez un point de contrôle vers le haut ou vers le bas.
- **Calque de forme** : « Courbe » crée une forme à partir des points cliqués, comme la ligne de tracé et la courbe ; « Couleur » recolorie la forme cliquée avec la couleur principale ; « Édition » déplace les nœuds. Ou choisissez un rectangle, un ellipse ou un triangle dans le panneau et glissez sur la toile.
- **Outils raster** : les pinceaux, le remplissage et les filtres ne modifient pas ces calques. « Calque → Pixelliser le calque » rend le calque normal.
- **Enregistrement** : les courbes sont enregistrées dans `.sai2` sous forme de courbes.

<a id="chapter-11"></a>

## Sélection et déplacement

Une sélection limite l’endroit où les pinceaux, les remplissages et les filtres agissent. Ce qui est sélectionné peut être copié, déplacé et transformé.

### Sélection

| Outil | Utilisation |
|---|---|
| Rectangle (M) | Glissez ; un clic sans glisser désélectionne |
| Lasso (L) | Dessinez autour. Avec « polygonal » dans les paramètres de l’outil, des clics placent des coins, Entrée ou un double-clic ferme, Échap annule ; « Anticrénelage » donne un bord doux ou en escalier |
| Baguette magique (W) | Cliquez ; la tolérance est dans le panneau |
| SelPen et SelErs | Peignez la sélection avec un pinceau |

- Maj — ajouter à la sélection, Alt — soustraire, Maj+Alt — garder l’intersection.
- Ctrl+A — sélectionner tout, Ctrl+D — désélectionner, Ctrl+H — masquer ou afficher le contour.
- Le menu « Sélection » a l’inverse ; « Dilater la sélection » et « Éroder la sélection » de 1 à 25 px avec une prévisualisation (les coins sont coupés à 45°, comme dans SAI) ; dilater et éroder de 1 px.
- Les pinceaux, le remplissage, les filtres et Suppr ne font qu’à l’intérieur de la sélection.

### Presse-papiers

- **Ctrl+C** copie le dessin du calque à l'intérieur de la sélection (sans bordure — tout le contenu), **Ctrl+X** coupe, **Ctrl+V** colle en tant que nouveau calque au-dessus du calque actuel (notre propre copie se place au même endroit, une image d'un autre programme au milieu de la toile) ; le déplacement est activé après le collage. Comme dans SAI.
- « Édition → Copier selon les limites de la sélection » copie tout le rectangle de sélection, sans le bord mou.
- « Fichier → Canevas depuis le presse-papiers » (Ctrl+B) crée une nouvelle toile de la taille de l'image du presse-papiers.

### Déplacement et transformation

- **Déplacer** : l'outil Déplacer, Ctrl + glisser avec n'importe quel outil, ou les flèches du clavier, comme dans SAI : Ctrl + flèches coupe la partie sélectionnée et la déplace avec le contour, Alt + flèches déplace uniquement le contour de la sélection ; sans sélection, les deux déplacent le calque (de 1 px ; avec Maj — de 10).
- **Transformation (Ctrl+T)**:
  - coins et milieux des côtés — taille ;
  - Ctrl + coin — déformation libre (chaque coin séparément) ;
  - le panneau propose les modes de SAI : « libre », « Redimensionner », « Déformer » (coins sans Ctrl), « Rotation » ; « Perspective » 0–100 — 0 étire uniformément (bilinéaire), 100 ajoute de la perspective ;
  - glisser à l'intérieur du cadre — déplacer, à l'extérieur — tourner ;
  - la méthode de rééchantillonnage est dans le panneau ;
  - **Lattice et Mesh** (déformation par grille de SAI 2 2026) : une grille de nœuds repose sur l'image — Division 2×2…5×5 ou votre propre jusqu'à 32×32. Avec Lattice, les nœuds tirent l'image doucement (l'image n'atteint pas le nœud), avec Mesh, l'image passe à travers les nœuds. Glissez les nœuds ; à l'intérieur — déplacer la grille entière. Recouvrement : là où l'image se replie sur elle-même — Overwrite ou Blend. Si le cadre a déjà été déplacé, il est appliqué en premier et la grille repose sur le résultat ;
  - Entrée — appliquer, Échap — annuler.

<a id="chapter-12"></a>

## Toile et affichage

La **toile** est la zone de travail d'une image. La **vue** est la façon dont vous la voyez : zoom, rotation, miroir. La vue peut être modifiée comme vous le souhaitez sans modifier l'image.

### Zoom, déplacement et rotation

- **Affichage** :
  - molette de la souris — zoom au curseur ; Espace ou bouton central + glisser — panoramique ;
  - Outil Zoom : cliquez pour zoomer, Alt + clic pour dézoomer ; activez le glissement gauche et droit dans Options pour un zoom fluide autour du point de départ du glissement ;
  - Shift+PageHaut / Shift+PageBas — rotation de 15°, Shift+Accueil — réinitialiser l’angle ;
  - H — inverser l’affichage.

La rotation et l’inversion de l’affichage ne modifient que l’affichage, pas l’image.
- **Rotation de la vue** est un outil : glissez sur la toile, double-cliquez pour réinitialiser ; l’angle et les boutons de rotation sont également dans le navigateur.
- « Affichage → Grille de pixels (dès 800 %) » — fines lignes entre les pixels de la toile à 800% de zoom et plus.
- « Affichage → Mode bouclage (la toile se répète) » — la toile est affichée en tuiles 3×3, et un trait qui quitte un bord continue depuis le bord opposé : pratique pour des textures sans couture. Remplissage, sélection et filtres fonctionnent comme d’habitude.

### Deuxième vue du dessin

- « Affichage → Nouvelle vue » ajoute un nouvel onglet de la même toile avec son propre zoom, position, rotation et miroir (l’onglet affiche le numéro de vue). Fermer une vue conserve la toile tant qu’une autre vue de celle-ci est ouverte. Une touche peut être assignée dans Raccourcis.
- « Affichage → Nouvelle vue flottante » ouvre une seconde fenêtre sur la même toile avec son propre zoom, position, rotation et miroir ; vous pouvez y peindre.
- « Fenêtre → Image de référence… » (ou glissez une image sur la fenêtre avec Ctrl) — une image de référence dans sa propre petite fenêtre au-dessus de la toile. Le curseur « opacité » rend la fenêtre transparente pour que la toile soit visible en dessous ; « Zoom » ou la molette sur l’image la redimensionne ; la pipette ou Alt + clic sélectionne une couleur ; glissez la fenêtre pour la déplacer. Plusieurs peuvent être ouvertes.
- Le bas du menu Affichage liste les toiles ouvertes pour basculer entre elles. « Fichier → Récents → Vider la liste ».

### Dimensions et arrière-plan de la toile

La plus grande toile dans la fenêtre du programme est de 30000×30000 points. Les fichiers `.sai2` plus grands (jusqu’à 100000×100000, comme dans SAI 2) peuvent être convertis par GrazySAI Convert. Lorsqu’elles sont zoomées hors échelle, les grandes toiles sont affichées comme des copies réduites, ce qui consomme peu de mémoire.

- Le menu « Toile » :
  - modifier la résolution (l’image est rééchantillonnée) ;
  - modifier la taille de la toile (l’image n’est pas redimensionnée, ancrage 3×3) ;
  - inverser ;
  - rotation de 90° ;
  - « Convertir en niveaux de gris… » — toutes les calques deviennent grises (avec un avertissement ; seul le Défaire restaure la couleur).
- « Fichier → Nouveaux » propose des tailles prédéfinies : choisissez-en une dans la liste, « + » ajoute la taille actuelle, « Édition » attribue à la prédéfinie la taille actuelle, ↑ ↓ pour réorganiser, « Supprimer… » ; le nom de la prédéfinie se modifie en dessous.
- « Toile → Rogner le canevas selon la sélection » rend la toile égale au rectangle de sélection.
- « Toile → Arrière-plan », comme dans SAI : transparent (affiché comme un damier clair ou sombre, blanc, noir ou votre couleur) ou opaque blanc, noir ou votre couleur ; « Couleur d'arrière-plan ». Le fond est enregistré dans `.sai2` de la même manière que SAI.
- « Toile → Couleur des effets de calque » définit comment les effets de bordure et les textures de papier teintent un calque : Normal, Vivid, Deep, Multiply, Ver.1 Like. Cela s’applique à l’ensemble de la toile et est enregistré dans `.sai2`.

<a id="chapter-13"></a>

## Règles et symétrie

Une règle guide un trait. La symétrie le répète en image miroir.

### Règle

« Règle → Afficher la règle » (Ctrl+R). Tant que la règle est affichée, chaque trait repose entièrement dessus, quel que soit son point de départ.

- **Linéaire** : une bande translucide, le trait en est le bord. Ctrl + glisser la bande pour la déplacer ; avec « Verrouiller le pivot » — pour la faire tourner autour du pivot (la croix).
- **Ellipse** : un anneau ; les traits reposent sur son bord extérieur. En maintenant Ctrl, un cadre apparaît : à l’intérieur — déplacer, à l’extérieur — tourner, sur un côté ou un coin — étirer.
- **Perspective : 1, 2 ou 3 points** : l’horizon, les rayons depuis les points de fuite (vert, bleu, rouge) et les guides passant par le curseur. Un trait part en ligne droite de son point de départ vers le point de fuite vers lequel son premier mouvement pointe (un point donne aussi des horizontales et verticales, deux points donnent des verticales). Ctrl + glisser un point de fuite pour le déplacer. Notre propre version : elle n’est pas enregistrée dans le fichier.
- **Lignes parallèles** : la même bande que Straight, mais le trait part en ligne droite, parallèle à elle, depuis son point de départ.
- **Ellipses concentriques** : le même anneau que Ellipse, mais le trait suit l’ellipse avec le même centre, la même forme et la même inclinaison passant par le point de départ.
- **Point de fuite (rayons)** : le trait part directement de son point de départ vers le point ; Ctrl + glisser déplace le point. Un guide passant par le curseur indique où le trait ira.
- « Ignorer la règle » (menu ou bouton de la barre rapide) — dessiner librement sans masquer la règle ; « Réinitialiser la règle » — la replacer au centre de la vue.

### Symétrie

« Règle → Symétrie » répète chaque trait en miroir : « Gauche ↔ droite », « Haut ↔ bas » ou « Les deux axes » (l’axe est le milieu de la toile, affiché en pointillés). Fonctionne pour tous les pinceaux, le stylo de sélection et les masques. **Radiale** — 1 à 20 parties autour d’un centre : « En miroir » donne autant d’axes que de parties (2N copies), sans cela N copies rotées ; « Angle » tourne le premier axe, « Centre » est un point de la toile. Ces paramètres sont conservés par le programme, pas dans `.sai2`.

<a id="chapter-14"></a>

## Filtres

Le menu « Filtre » ; avec une sélection, le filtre agit uniquement sur la partie sélectionnée. Une fenêtre de filtre s’ouvre avec les paramètres de la dernière fois (même après Annuler) ; « Réinitialiser » restaure les valeurs par défaut. L’aperçu est calculé en arrière-plan, donc la fenêtre ne se fige pas.

- **Teinte et saturation** (Ctrl+U), avec un mode « coloriser ».
- **Luminosité et contraste** (et couleur « Profondeur »).
- **niveaux** (points noirs et blancs d’entrée et de sortie, gamma) et **Courbes** (ton via une courbe avec deux points, comme la courbe de pression).
- **Flou gaussien** (rayon 0,1–40) dans le sous-menu Flou ; à côté, comme dans Clip Studio Paint : Moyenne, Flou et Flou plus, Flou lentille (bokeh), Mouvement, Radial et Flou rotationnel, Lissage.
- **Netteté**, **Plus net**, **Masque flou** (rayon, intensité, seuil) dans le sous-menu Nettoyer.
- **Supprimer la poussière** (petits points ou trous jusqu’à une taille) et **Ajuster l'épaisseur des traits** (mince ou épaissir de 1 à 20 px) dans le sous-menu Correction.
- **Médiane** (Correction, rayon 1–5) : supprime les points isolés sans flouter les bords.
- Effet : aberration chromatique, bruit, mosaïque, cristalliser, film rétro ; Rendu : Bruit de Perlin (le motif remplace le contenu du calque).
- Dessin au crayon (épaisseur, noirceur, hachures, garder la couleur) et Artistique (trait, niveaux de luminosité, contours) dans le sous-menu Effet.
- Déformer : Pincer, Ondulation, Objectif poisson, Coordonnées polaires, Vague, Tourbillon ; le centre et le rayon sont réglés avec des curseurs.

Les modifications s'affichent immédiatement sur la toile. OK applique, « Annuler » rétablit l'état précédent.

<a id="chapter-15"></a>

## Animation et marionnette

L'animation est un dossier d'animation comportant des calques comme des images (cels) et une timeline qui détermine quelle image est affichée. La marionnette déforme une image avec des pinces ; les clés sur la timeline transforment cette déformation en mouvement.

### Animation et ligne de temps

Comme dans Clip Studio Paint. « Animation → Nouveau dossier d'animation » crée une piste de dossier avec le premier cel « 1 » et ouvre la fenêtre « Timeline ». Les calques à l'intérieur du dossier sont des cels ; « Nouveau cel » ajoute le suivant et le place sur le cadre actuel. Un cel est maintenu jusqu'à la prochaine clé ; clic droit sur une cellule de la timeline pour choisir quel cel s'affiche à partir de ce cadre, « Image vide », « Retirer la clé », « Copier le cel » et « Coller le cel » (une copie du calque comme un nouveau cel sur ce cadre) ; tout est annulable. Une clé peut être glissée vers un autre cadre, avec **Alt** elle est copiée. Cliquer sur la règle ou sur une cellule va à ce cadre (son cel est sélectionné). On ne peut peindre que dans le cel affiché sur le cadre actuel. Un calque déplacé hors du dossier ou supprimé laisse des cadres vides sur ses clés.

La fenêtre comporte aller au début, précédent, lecture/arrêt, suivant, aller à la fin, « Boucle », **Peau de oignon** (cels voisins semi-transparents et teintés : les précédents en rouge, les suivants en bleu ; nombre, opacité et couleurs dans « Animation → Réglages Onion skin… »), « Timeline » (désactivé — tous les cels du dossier sont visibles), fréquence d'images, nombre de cadres et la plage de lecture.

« Animation → Exporter l'animation » : **GIF**, **APNG** (PNG animé en pleine couleur), **Images PNG…** (un fichier par cadre) et **MP4 vidéo** — uniquement si ffmpeg est installé (sinon l'élément est grisé). La plage de lecture est exportée, sans la peau de oignon. Dans `.sai2`, les clés et les paramètres de la timeline résident dans le bloc propre de GrazySAI sur le dossier d'animation ; SAI affiche le dossier avec tous ses cels.

### Marionnette (Puppet)

Comme la fonction Marionnette dans After Effects. « Calque → Marionnette (Puppet)… » → « Créer la marionnette » : un maillage triangulaire est construit le long du contour de l'image du calque (**Expansion** — marge autour du contour, **Densité** — finesse du maillage), les attaches tirent le maillage et l'image se déforme « aussi rigoureusement que possible » (les parties ne s'étirent pas inutilement). Un clic sur l'image place une attache du type choisi :
- **Position** — un point que vous faites glisser ;
- **Rigidité** — ne bouge pas, raidit la zone (**Intensité**, **Portée** — rayon) ;
- **Flexion** — rotation et mise à l'échelle de la zone autour d'elle (glisser pour tourner), sa position suit automatiquement ;
- **Avancé** — point, rotation et mise à l'échelle ;
- **Superposition** — ce qui est en avant lorsque des parties se chevauchent (**En Avant**, **Portée**).

Une seule attache déplace tout le maillage, la deuxième le fait tourner (et s'étirer) autour de la première, à partir de la troisième le maillage se plie. Glisser une attache crée une clé sur le cadre courant de la timeline ; entre les clés, le mouvement est fluide. Une marionnette possède sa propre piste timeline : losanges marquent les cadres contenant des clés ; clic droit pour « Poser une clé », « Retirer la clé », « Copier la clé », « Coller la clé » ; un losange peut être déplacé, avec Alt il est copié. **Ctrl + glisser** enregistre le mouvement frame par frame en temps réel (les cadres avancent au rythme de la timeline). On ne peut pas peindre sur une marionnette — « Retirer la marionnette » restaure l'image originale. L'exportation d'animation recalcul la marionnette pour chaque frame. Dans `.sai2`, l'image source et les attaches sont conservées dans le bloc propre de GrazySAI ; SAI voit l'image du frame courant.

<a id="chapter-16"></a>

## Calque 3D

« Calque → Nouveau calque 3D… » (ou « Fichier → Ouvrir », ou glissez-déposez le fichier dans la fenêtre) transforme un modèle glTF (`.glb`, `.gltf`), VRM (VRoid), OBJ, FBX, PMX (MikuMikuDance) ou COLLADA (`.dae`, SketchUp) en calque : une figure pour les proportions, un objet, une pièce, une rue. Aucun modèle n’est inclus — apportez le vôtre. Les fichiers FBX proviennent de Cinema 4D, Maya, 3ds Max, Blender, Daz, Mixamo : l’armature, les morphs (blend shapes), les matériaux et les textures sont lus — intégrés ou situés à côté du fichier (aussi dans le dossier `<name>.fbm`) ; les axes et les unités sont convertis automatiquement. Les fichiers PMX apportent les os, les morphs de vertex et les textures depuis les dossiers à côté, selon les chemins dans le fichier (les morphs de physique et les morphs d’os ne sont pas lus ; sauvegardez un ancien `.pmd` en PMX dans PMX Editor). COLLADA apporte les nœuds, les maillages, les couleurs des matériaux et les textures ; les maillages articulés arrivent dans leur pose de liaison, sans os. Pour Cinema 4D, utilisez “Fichier → Exporter → FBX” (ou glTF). Les maillages glTF compressés (Draco, meshopt) ne sont pas lus — sauvegardez le modèle sans compression.

La fenêtre “3D” s’ouvre automatiquement lorsqu’un calque 3D est sélectionné (encore une fois — « Calque → Fenêtre 3D ») :

- “Souris sur la toile” : **caméra** — glissez pour orbiter, avec Maj pour déplacer, avec Ctrl pour zoomer ; **pose** — les articulations s’affichent en points ; saisissez-en un et glissez : l’os suivant se tourne vers le pointeur (le coude plie l’avant-bras, l’épaule tout le bras) ; **peinture** — la souris fonctionne comme d’habitude.
- « caméra » : orbite, inclinaison, distance, angle de champ (plus petit — perspective “téléobjectif” plate, plus grand — “grand angle”), horizon, « Cadrer ».
- “Affichage” : couleur et lumière (les couleurs et textures du modèle), figure en argile (idéal pour copier les formes), silhouette, contour ; direction de la lumière, couleur et épaisseur de la ligne.
- « Objets » : une scène peut contenir plusieurs modèles (« Ajouter… »), chacun avec sa propre position, rotation et taille.
- « Articulations et parties » : l’arbre du modèle ; la case à cocher cache une partie ; l’articulation sélectionnée a des angles X, Y, Z exacts, « Réinitialiser », « Réinitialiser toute la pose » ; les parties de la scène sans armature peuvent être déplacées.
- « Morphes (forme) » : formes intégrées au modèle (poids, expressions faciales, etc.).
- **Poses** : « Inverser la pose » échange les côtés gauche et droit (articulations dont le nom contient “Left/Right”, “.L/.R” ou “_L/_R”) ; « Enregistrer la pose… » enregistre la pose sous un nom (dans le dossier `poses` des paramètres ; fonctionne avec un autre modèle ayant les mêmes noms d’articulations) ; « Appliquer une pose » liste les poses enregistrées (✕ supprime).
- **tirer l'extrémité** : en mode “pose”, basculez entre “rotate joint” et “tirer l'extrémité”. Dans le second mode, saisissez une main, un pied ou une autre articulation : elle suit le pointeur, et les deux articulations au-dessus (avant-bras et bras, jambe et cuisse) se tournent automatiquement.
- **Caméra depuis la règle de perspective** : affichez « Règle → Perspective : 2 points » (ou 1 point), placez les points de fuite sur votre dessin et appuyez sur « Selon la règle de perspective » — l’inclinaison de l’horizon, l’inclinaison de la caméra, la rotation et le champ de vision suivent (deux points correspondent aux axes X et Z du modèle, un seul à Z).
- **En lignes** : dans la fenêtre “3D”, section « Affichage » → « En lignes » crée une nouvelle couche de linéature au-dessus de la couche 3D : le contour du modèle, ses arêtes et ses plis (faces en angle au-dessus de « Pli à partir de ») sous forme de courbes ; les lignes cachées sont supprimées. Couleur et épaisseur comme pour le contour. Les courbes peuvent être éditées avec les outils de linéature.

Chaque modification est une étape d’annulation (Ctrl+Z). Peignez sur une couche ordinaire au-dessus ; « Calque → Pixelliser le calque » transforme la couche 3D en une image ordinaire. Le modèle est stocké à l’intérieur du fichier `.sai2` ; SAI 2 ouvre ce type de fichier et affiche la dernière image de la couche. Une couche 3D peut être exclue de l’enregistrement du processus comme n’importe quelle autre couche.

<a id="chapter-17"></a>

## Bibliothèque de pinceaux

Les pinceaux d’autres programmes sont regroupés dans la **bibliothèque** — le dossier propre au programme (`library/` dans le dossier des paramètres ; les fichiers originaux y sont également copiés, dans `originals/`).

- **Ajouter…** : glissez-déposez des fichiers de pinceaux sur la fenêtre du programme — `.saitdat`, `.saitgrp` et `.ini` + `.bmp` pour les formes dispersées (SAI 2), `.sut`, `.bfps` (Clip Studio Paint), `.kpp`, `.bundle` (Krita), `.abr` (Photoshop), `.gbr`, `.gih` (GIMP), `.gsbrush`, `.gsbrushes` (GrazySAI) — **plusieurs à la fois ou un dossier entier** (les sous-dossiers sont également recherchés). Idem avec « Fichier → Ouvrir » ou le bouton « Ajouter… » dans la fenêtre de la bibliothèque (plusieurs fichiers peuvent être sélectionnés). Un pinceau d’un ensemble déjà présent n’est pas ajouté en double. Avec Shift, un pinceau d’image de GIMP ou Photoshop devient toujours la pointe du pinceau actuel.
- **La fenêtre** « Fenêtre → Bibliothèque de pinceaux… » (disponible lorsque la bibliothèque contient des pinceaux ; elle s’ouvre automatiquement sur « Nouveaux » après ajout). Comme le docker des préréglages de Krita, la palette de matériaux de Clip Studio et le panneau des pinceaux de Photoshop : sections à gauche — « Tous », « Favoris », « Nouveaux », « Provenance » (Clip Studio, Krita, Photoshop, GIMP, GrazySAI), « Ensembles » (par fichier d’origine), « Étiquettes » ; en haut une recherche par nom, ensemble et étiquette, taille de la carte, vue « Cartes » ou « Liste » ; une carte affiche un échantillon de trait, le nom, la source et l’ensemble (un point — nouveau, une étoile — favori).
- **Fenêtre séparée** (par défaut) — sa propre fenêtre système : déplacez-la sur un autre écran et activez « Toujours au premier plan » ; décoché — une fenêtre flottante à l’intérieur du programme.
- Cliquez sur une carte pour la sélectionner (en dessous — nom et étiquettes séparées par des virgules) ; **double-cliquez** ou « Mettre dans la grille » pour insérer le pinceau dans la grille, dans l’onglet « Bibliothèque », et le sélectionner (encore une fois — il est simplement sélectionné). Clic droit — « Aux favoris », « Retirer de la bibliothèque ».
- Pour supprimer un **ensemble entier**, cliquez sur « × » à côté de son nom dans « Ensembles » et confirmez. Ses pinceaux sont retirés de la bibliothèque ; les copies de sauvegarde des fichiers importés dans `originals/` restent intactes.

Les outils personnalisés SAI 2 (2020+) résident dans « Documents\SYSTEMAX Software Development\SAIv2\settings\ custool» : `nrm` pour les calques normaux, `ink` pour le tracé, `shp` pour les formes. Un fichier `.saitdat` est un outil, `_N.saitgrp` un groupe (onglet) ; vous pouvez déposer l’ensemble du dossier `custool` ou un dossier d’onglet. Portés : le type (crayon, pinceau, eau, marqueur, dispersion, etc.), taille, taille minimale, densité, palier de dureté, pression, amplification de pression et de densité « Ver.1 », mélange, dilution, persistance, seuil de flou, forme (tache, poils) et texture — par nom depuis le dossier SAI 2 (`brushfom`, `brushtex`). Le stylo de tracé, ligne et courbe deviennent un pinceau avec les mêmes réglages et basculent sur leur outil sur un calque de tracé ; gomme, épaisseur, couleur, édition, pression et courbe de forme sont des boutons du panneau. Les outils de tracé binaires ne sont pas convertis. Les formes dispersées SAI 2 (`settings\scatter\name.ini` et `name.bmp`) deviennent des pinceaux Dispersion avec cette forme et ces réglages.

Les pinceaux Photoshop `.abr` (version 6 et plus) arrivent avec leurs réglages : taille, espacement, dureté du pinceau rond, angle et arrondi de la pointe, pression sur taille et opacité, dispersion, nombre, variation taille/angle/arrondi, dynamique de couleur (les pinceaux avec dispersion ou variation deviennent des pinceaux Dispersion). Texture, double pinceau, bruit et bords humides sont ignorés.

Les pointes `.svg` (Krita et n’importe quelle image SVG) sont lues comme pointes : le noir est la peinture.

Les pinceaux Krita : un preset `.kpp` ou un pack `.bundle` s’ouvrent de la même manière — « Fichier → Ouvrir » ou glisser-déposer ; les pinceaux vont à la fin de la grille (tous d’un pack). Portés : taille, opacité et flux, dureté du pinceau rond (« Fade »), espacement, pression sur taille et opacité (la valeur basse de la courbe), gomme, effleurage, et une pointe image (`.png`, `.gbr`, `.gih`) avec sa rotation. La pointe est recherchée dans le pack, à côté du preset, dans un dossier `brushes` et dans les packs Krita sur cet ordinateur. Pinceau masqué, texture, dispersion et autres capteurs Krita sont ignorés ; la barre d’état liste ce qui a été ignoré.

Pinceaux Clip Studio Paint : un pinceau exporté `.sut` (dans CSP : Palette des sous-outils → menu → « Exporter sous-outil ») ou la palette `BrushPreset.bfps` ouverte avec « Fichier → Ouvrir » ou par glisser-déposer. Transférés : taille (millimètres à 350 dpi), opacité et débit (en densité), dureté (à l’étape la plus proche), espacement fixe, pression sur la taille et l’opacité, mélange des couleurs et texture de papier issue d’un `.sut` (stockée dans le dossier des paramètres sous `brushtex`). L’image de la pointe est extraite de la miniature du matériau CSP (une approximation). Ce que GrazySAI manque — spray, double pinceau, épaisseur de pointe, bordure aquarelle — est ignoré, et la barre d’état l’indique. Le trait ressemble à celui de CSP mais n’est pas identique : les moteurs diffèrent. Une palette `.bfps` n’a pas d’images (elle fait référence aux matériaux CSP), seules les paramètres sont pris.

### Fichiers de pinceaux personnalisés

Pinceaux personnels : clic droit sur une case de grille → « Enregistrer le pinceau… » (un fichier `.gsbrush`) ou « Fichier → Enregistrer le jeu de pinceaux… » (tous les outils de grille — `.gsbrushes`). Le fichier contient tous les paramètres, l’image de la pointe, la texture et un trait d’échantillon ; ouvrez-le avec « Fichier → Ouvrir » ou par glisser-déposer — les pinceaux se placent à la fin de la grille. Les taches et poils du dossier SAI voyagent par nom uniquement. Structure du fichier : `docs/35-gsbrush-format.md`.

<a id="chapter-18"></a>

## Atelier de pinceaux (GrazySAI Studio)

L’atelier est un programme séparé où un pinceau ou un plugin est créé et testé sans toucher une image.

Étape par étape : création et partage d’un pinceau — [docs/37-brushes-guide.fr.md](37-brushes-guide.fr.md).

Un programme séparé à côté de GrazySAI : `GrazySAI-Studio` (`GrazySAI-Studio.exe` sur Windows). Vous y créez un pinceau et le testez immédiatement, sans toucher au programme de peinture.

- À gauche — paramètres : nom, type (crayon, pinceau, aquarelle…), taille et densité avec pression, dureté, espacement, mélange, pointe (une image, des pinceaux GIMP, ou « Créer » : cercle, carré, spray, craie), rotation et épaisseur, texture, dynamique « entrée → courbe → paramètre ».
- Au centre — bande de test : le trait d’échantillon est redessiné à chaque modification, et sur le reste de la bande vous pouvez dessiner avec la souris (pression via le curseur « Pression de la souris ») ou un stylet. « Effacer » la nettoie.
- « Enregistrer » / « Enregistrer sous » — un fichier de pinceau `.gsbrush` que vous pouvez partager.
- **« Exporter vers GrazySAI »** — le pinceau apparaît immédiatement dans GrazySAI en cours d’exécution (à la fin de la grille, étiqueté “Studio”) ; une nouvelle exportation le remplace au lieu d’en ajouter un autre. Aucun besoin de fermer l’un ou l’autre programme. Le pinceau est conservé dans le dossier des paramètres sous `brushes/dev/`.
- Vous pouvez glisser une image ou un fichier de pinceau sur la fenêtre de l’atelier.

L’onglet **“Plugin”** est dédié aux plugins : `plugin.txt` et `main.lua` dans l’éditeur à gauche, “Test” à droite — choisissez une commande, définissez ses champs et appuyez sur “▶ Tester sur l’image d’exemple” pour voir l’avant et l’après, le journal et une erreur avec son numéro de ligne. “Nouveau à partir d’exemple” (inversion, grille, bruit), “Enregistrer” (`.gsplugin`) et **“Exporter vers GrazySAI”** — le plugin apparaît immédiatement dans le menu “Plugins” de GrazySAI en cours d’exécution (`plugins/dev/`).

<a id="chapter-19"></a>

## Extensions

Un plugin ajoute des commandes au menu « Extensions » (un fichier `.gsplugin`). Pour l’installer : « Fichier → Ouvrir » ou glissez le fichier sur la fenêtre → une fenêtre avec la description → « Installer ». Une commande avec des paramètres ouvre une petite fenêtre ( curseurs, cases à cocher, choix) → « OK ». Le plugin modifie le calque actuel (ou en crée de nouveaux) et s’exécute dans un environnement sandbox : pas d’accès aux fichiers, au réseau ou au système, avec des limites de mémoire et de temps ; tout peut être annulé. « Extensions → Gérer les extensions… » — la liste, suppression, erreurs et le journal ; « Ouvrir le dossier des extensions » — `plugins/` dans le dossier des paramètres. Comment en écrire un vous-même — [docs/36-plugins.fr.md](36-plugins.fr.md), exemples — `plugins/examples/` dans le dépôt.

<a id="chapter-20"></a>

## Fichiers et formats

Le format de travail est `.sai2` : il contient tous les calques, masques, effets et (pour notre animation, marionnette, calques 3D et styles) des blocs propres que SAI 2 ignore et affiche le reste de l’image. PSD et OpenRaster avec calques sont pour l’échange, et PNG, JPEG et autres images sont pour la publication.

### Onglets et fichiers récents

Chaque toile possède son propre onglet en bas de la fenêtre, comme dans SAI : « Nouveaux », « Ouvrir » et « Canevas depuis le presse-papiers » ouvrent un nouvel onglet (une toile vierge intacte est remplacée). Cliquez sur un onglet pour y basculer ; la croix, le bouton central ou Ctrl+W (« Fichier → Fermer ») le ferme, en demandant d’abord s’il y a des modifications non enregistrées. La récupération après crash conserve une copie de la toile active. La fenêtre « Nouveaux » se souvient de la dernière taille, même après un redémarrage.

« Fichier → Récents » liste les 10 derniers fichiers ouverts ou enregistrés.

### Fenêtres d’ouverture et d’enregistrement

**Visionneuse de fichiers**, comme dans SAI : “Fichier → Ouvrir/Enregistrer via la visionneuse…”, et avec « Toujours utiliser l'explorateur de fichiers » coché, les ouvertures et enregistrements classiques (Ouvrir et Enregistrer sous) l’utilisent également. Le chemin comme une chaîne de dossiers, l’Explorateur et les Favoris à gauche, les vignettes d’images à droite (`.sai2`, `.clip`, `.psd`, `.ora` et images ; mises en cache dans le dossier des paramètres). Boutons : haut (Backspace), rafraîchir, nouveau dossier, renommer, supprimer (vers la corbeille sur Linux), marquer le dossier actuel comme favori ; Vue (vignettes ou liste), Tri (nom, date, taille), Type. Double-clic ouvre ; Entrée valide, Échap annule.

« Ouvrir », « Enregistrer sous » et « Exporter… » affichent la fenêtre système : l’Explorateur de fichiers sur Windows, le propre dialogue du bureau sur Linux (KDE, GNOME). Sans l’un, une fenêtre simple avec le chemin du fichier apparaît.

### Formats pris en charge en lecture et en écriture

| Format | Ouverture | Enregistrement |
|---|---|---|
| `.sai` (PaintTool SAI 1) | Oui : calques raster, dossiers, opacité et modes de fusion ; les calques de linéature et masques sont ignorés | « Enregistrer sous » en `.sai2`, PSD ou OpenRaster ; le `.sai` original n’est pas écrasé |
| `.sai2` | Oui (Ctrl+O) | Ctrl+S, Shift+Ctrl+S (dans le même format que SAI 2) |
| `.psd` | Oui (RGB et niveaux de gris, 8 et 16 bits, masques de calques) | « Enregistrer sous » ou “Exporter → PSD” : avec calques, dossiers, modes |
| `.psb` | Oui (identique au `.psd`) | « Enregistrer sous » ou “Exporter → PSB” : document Photoshop grand format, côtés jusqu’à 300 000 px |
| `.ora` (OpenRaster — Krita, GIMP, MyPaint) | Oui, avec calques et dossiers | « Enregistrer sous » ou “Exporter → OpenRaster” : calques, dossiers, modes, opacité |
| `.png`, `.jpg`, `.bmp`, `.tga`, `.tiff`, `.webp`, `.qoi` | Oui, en une seule couche | « Fichier → Exporter… » (image aplatie ; JPEG à qualité 92, WebP sans perte) |
| `.gsbrush`, `.gsbrushes` (pinceaux propres) | Oui : dans la bibliothèque de pinceaux | Clic droit sur une cellule → « Enregistrer le pinceau… », « Fichier → Enregistrer le jeu de pinceaux… » |
| `.sut`, `.bfps` (pinceaux Clip Studio Paint) | Oui : dans la bibliothèque de pinceaux | — |
| `.kpp`, `.bundle` (pinceaux Krita), `.gbr`, `.gih` (pinceaux GIMP), `.abr` (pinceaux Photoshop) | Oui : dans la bibliothèque de pinceaux | — |

### Enregistrement pour d’autres logiciels

« Fichier → Enregistrer avec numéro » sauvegarde à côté du fichier sous le prochain numéro libre : `picture.sai2` → `picture_001.sai2`, `picture_009.sai2` → `picture_010.sai2`.

« Aide → Options… » possède “PSD et PSB — 16 bits par canal” : GrazySAI travaille avec 15 bits par canal à l’intérieur, et un fichier 16 bits conserve des dégradés doux sans marches de 8 bits ; un profil sRGB est intégré afin que d’autres programmes ne traitent pas l’image comme linéaire (vérifié dans Krita). Le fichier est nettement plus volumineux.

Les modes Shine, Shade, Shade/Shine, Burn, Dodge et Burn/Dodge de SAI n’existent pas dans PSD — normalement ils sont remplacés par les modes Photoshop les plus proches, et l’aspect dérive légèrement. “PSD et PSB : conserver l’aspect exact” écrit de telles couches comme des couches normales contenant le résultat final (ce qui se trouve sous la couche avec elle) : l’aspect est identique, mais le mode ne peut plus être modifié dans un autre programme. Les couches à l’intérieur des dossiers non pass-through sont écrites comme d’habitude.

Les masques de couche sont écrits dans `.psd`/`.psb` (pas dans `.ora`). Le papier, les effets de couche, les styles de couche et les courbes ne passent pas dans `.psd` et `.ora` (la couche est écrite en pixels) ; d’autres programmes affichent une couche tronquée dans `.ora` comme une couche normale.

### Filigrane

« Fichier → Filigrane… » — texte (votre police et couleur) ou une image (PNG avec transparence, etc.), position (un coin, le centre ou sur toute l’image), taille, opacité, marge ; un aperçu sur l’image. Avec “Ajouter à l’exportation d’image…”, le filigrane passe dans les exports d’image (PNG, JPEG, WebP, BMP, TGA, TIFF, QOI) ; il n’est jamais écrit dans l’image elle-même, `.sai2`, `.psd` ou `.ora`.

### Enregistrement du dessin en cours de réalisation

Certains clients demandent la preuve que vous avez peint l'image vous-même. « Fichier → Enregistrement du processus → Démarrer l’enregistrement » écrit chaque étape (trait, remplissage, modification de calque, annulation) dans un fichier à côté de l'image : `picture.sai2` → `picture.sai2.gsrec`. Tant que l'image n'est pas sauvegardée, l'enregistrement réside dans le dossier des paramètres (`recordings`) et se déplace à côté de l'image lors de la première sauvegarde. La barre d'état affiche un « ● REC » rouge et la taille de l'enregistrement. Ouvrir une image dotée d'un enregistrement reprend celui-ci automatiquement (sauf s'il a été arrêté via le menu).

« Exporter la vidéo… » génère une relecture accélérée de l'ensemble du processus sous forme d'animation PNG (s'ouvre dans un navigateur web) : durée, images par seconde, taille des images, temps d'affichage de l'image finale à la fin. Dans « Masquer les calques », cochez les calques qui ne doivent pas apparaître dans la vidéo (images de référence, guides) — cela fonctionne aussi pour les calques supprimés en cours de route (mais si un calque exclu a été fusionné dans un calque visible, son contenu apparaît dans la vidéo avec lui). « Filigrane » applique le marqueur de « Fichier → Filigrane… » sur chaque image. Avec un mot de passe, la vidéo est compressée dans un zip chiffré AES-256 : ouvrez-le avec 7-Zip, WinRAR ou Keka (l'Explorateur Windows ne peut pas ouvrir ce type de zip).

Le fichier `.gsrec` conserve tous les calques, y compris les masqués — donnez aux clients uniquement l'export. Disposition des fichiers — `docs/40-recording.fr.md`.

<a id="chapter-21"></a>

## Convertisseur (GrazySAI Convert)

Un programme autonome à côté de GrazySAI : `GrazySAI-Convert` (`GrazySAI-Convert.exe` sur Windows). Il convertit un lot de fichiers : déposez les fichiers dans la fenêtre (ou utilisez « Ajouter des fichiers… »), choisissez le format cible pour les images, les modèles 3D et les `.clip`, puis appuyez sur « Convertir ». Les résultats se placent à côté des originaux ou dans un dossier choisi ; l'original n'est jamais écrasé (un conflit de nom ajoute « -converted », des noms identiques au sein d'un même lot reçoivent « -2 », « -3 »).

- **Images** : lit SAI 2, Clip Studio Paint `.clip`, PSD, PSB, OpenRaster, PNG, JPEG, BMP, TGA, TIFF, WebP, QOI ; écrit SAI 2, PSD, PSB, OpenRaster (avec calques) et PNG, JPEG, WebP, TIFF, BMP, TGA, QOI (aplati). Les PSD et OpenRaster ne peuvent pas contenir de styles de calque (contour, ombre, lueur), ils sont donc écrits en pixels, comme « Appliquer le style » ; le peintre lui-même les sauvegarde désormais de la même façon. Les calques raster, dossiers et propriétés de calque courantes du CLIP sont importés. Un modèle 3D intégré est ajouté en tant que calque séparé, caché et modifiable : cachez le calque de prévisualisation du haut et affichez le calque 3D pour modifier le modèle et la caméra. La vue caméra originale et les autres objets sans raster décodé utilisent la prévisualisation intégrée. Le fichier source `.clip` reste intact ; sauvegardez votre travail sous `.sai2`.
- **3D à partir de `.clip`** : sélectionnez `obj` ou `glb` dans le sélecteur « .clip → ». Le convertisseur extrait les maillages, nœuds, transformations de parties et couleurs de matériaux réels ; OBJ écrit également un fichier `.mtl`. La version 2 de `catalog_object` intégré a été vérifiée. La pose et la vue caméra de Clip Studio, ainsi que les textures provenant d’autres variantes d’objets 3D, ne sont pas encore transférées.
- **Modèles 3D** : lit glTF/GLB, VRM, OBJ, FBX, PMX, COLLADA ; écrit GLB (nœuds, squelette, morphes, textures, couleurs de matériaux) et OBJ avec MTL et textures PNG (le maillage uniquement dans sa pose de repos : OBJ n’a pas de squelette ni de morphes). Les animations ne sont pas conservées — le modèle ressort dans sa pose de repos. Les matériaux conservent la couleur, la texture, le seuil d’alpha et la double face. Les fichiers `.blend` ne peuvent pas être lus : exportez glTF, FBX ou OBJ depuis Blender d’abord, puis convertissez (par exemple en GLB pour Cinema 4D, qui lit glTF et OBJ). La sortie a été vérifiée en l’important dans Blender 5.2 ; elle n’a pas été testée dans Cinema 4D.

Sans fenêtre : `GrazySAI-Convert --to psd [--out FOLDER] FILES…` (pour les modèles et le 3D CLIP intégré, utilisez `--to glb` ou `--to obj`) ; le code de sortie est 1 si un fichier échoue.

<a id="chapter-22"></a>

## Personnalisation

Tout ce qui rend le programme vôtre : options, raccourcis, recherche de commandes, accès rapide, actions automatiques, actifs, carte graphique et récupération.

### Options

« Aide → Options… », comme dans SAI : propriétés des calques au double-clic, zoom inversé avec la molette, tailles de pinceaux par quart, outil temporaire, changement de couleur et de fonction en maintenant une touche (seuil en ms), retour à l’outil précédent en appuyant à nouveau sur sa touche, protection contre les déplacements accidentels de calques après les raccourcis Ctrl/Alt, mémoire d’historique et intervalle de copie de récupération. “Clic droit sur la toile ouvre une palette” (désactivé par défaut) : couleurs récentes, échantillons et pinceaux grille apparaissent au curseur — clic pour sélectionner, Esc ou un clic ailleurs pour fermer. Il y a aussi « Courbe de pression du stylet » : deux points sur le graphique modifient la réponse du pinceau à la pression (au-dessus de la ligne — plus doux, en dessous — plus dur) ; « Linéaire » restaure la pression telle quelle. Cela affecte le stylet, pas la souris.

### Raccourcis clavier

Les touches peuvent être réassignées : « Fenêtre → Raccourcis clavier… » ou “Aide → Raccourcis clavier…” (95 actions : fichiers, édition, presse-papiers, affichage, panneaux, outils ; recherche par nom) — cliquez sur la touche d’une action, puis appuyez sur la nouvelle combinaison (Esc — annuler ; la touche est prise à une autre action si elle était utilisée) ; “Comme dans SAI” restaure tous les par défauts. Les affectations sont sauvegardées dans les paramètres. Tout outil grille peut aussi avoir sa propre touche dans sa « Propriétés… » (clic droit sur l’outil), comme la touche Raccourci de SAI ; elle prime sur la générale. Les par défauts sont ci-dessous.

| Touches | Action |
|---|---|
| Ctrl+Z / Ctrl+Y (Shift+Ctrl+Z) | Annuler / refaire |
| Ctrl+S / Shift+Ctrl+S | Enregistrer / enregistrer sous |
| Ctrl+C / Ctrl+X / Ctrl+V | Copier / couper / coller en nouveau calque |
| Ctrl+B | Créer une toile à partir du presse-papiers |
| `[` / `]` | Taille du pinceau : diminuer / augmenter |
| Ctrl+`+` / Ctrl+`−` | Zoom |
| N, B, V, C, E | Crayon, airbrush, pinceau, eau, gomme (sur un calque de linéature : N — stylo, E — gomme de linéature) |
| I, P | Sur un calque de linéature : éditer, pression |
| M, L, W | Rectangle, lasso, baguette magique |
| Ctrl+A / Ctrl+D / Ctrl+H | Tout sélectionner / désélectionner / masquer le contour |
| Delete / Alt+Delete | Effacer / remplir (dans la sélection) |
| F / Ctrl+E | Transférer vers le bas / fusionner vers le bas |
| Ctrl+T, Enter, Esc | Transformer, appliquer, annuler |
| Ctrl + flèches (avec Maj — de 10) | Découper la sélection et la déplacer (sans sélection — la couche) |
| Alt + flèches (avec Maj — de 10) | Déplacer le contour de sélection (sans sélection — la couche) |
| Ctrl+`[` / Ctrl+`]` | Amener la couche vers l'avant / envoyer vers l'arrière |
| Shift+Ctrl+`[` / Shift+Ctrl+`]` | Amener la couche au premier plan / envoyer au dernier plan |
| Alt+`[` / Alt+`]` | Sélectionner la couche du dessus / du dessous |
| Alt+`\` | Ouvrir ou fermer le dossier de la couche |
| Ctrl + clic sur l'œil d'un dossier | Marquer le dossier : les commandes « Afficher/masquer le dossier marqué » et « Afficher seulement le dossier marqué » (clavier assignable) s'appliquent à lui, où que se trouve la couche courante à l'intérieur |
| Ctrl + glisser | Déplacer la couche ou la sélection |
| Ctrl+U | Teinte et saturation |
| Ctrl+R | Afficher ou masquer la règle |
| Shift+PageUp / Shift+PageDown / Shift+Home / H | Rotation de la vue / réinitialiser / inverser la vue |
| X | Échanger la couleur principale et la couleur de fond |
| Alt + clic | Pipette de couleur |
| Espace + glisser | Déplacer la vue |

### Recherche de commandes, accès rapide et espaces de travail

- **Recherche de commandes…** — Ctrl + Shift + P ou « Fenêtre → Recherche de commandes… » : taper une partie du nom (commandes de raccourci, filtres, couches de correction, fenêtres, vos actions automatiques), Entrée ou un clic l'exécute, les flèches sélectionnent.
- **Accès rapide** — « Fenêtre → Accès rapide » : un panneau flottant de boutons pour n'importe quelles commandes. « + » ajoute une commande via la recherche, un clic droit sur un bouton donne « Vers la gauche », « Vers la droite », « Retirer » ; « … » — nouveau jeu, supprimer, nommer le jeu. Il peut y avoir plusieurs jeux, choisis dans la liste.
- **Espace de travail** — « Fenêtre → Espace de travail → Enregistrer l'actuel… » mémorise la disposition : quels panneaux sont affichés et où, panneaux séparés, échelle de l'interface, thème sombre, accès rapide ; choisir un espace de travail dans le même menu le restaure.
- Vos propres raccourcis — « Fenêtre → Raccourcis… » ; boutons du stylet — dans les paramètres (« Tablettes »).

### Actions automatiques

« Fenêtre → Actions automatiques… » (comme les Actions automatiques de Clip Studio et les Actions de Photoshop) : « Nouvelle action » commence l’enregistrement immédiatement — utilisez des commandes de menu (filtres avec leurs réglages, calques, commandes de toile et de sélection, création de nouveaux calques et de calques de correction, remplissage), puis « Arrêter ». « Lancer » (ou un double-clic sur l’action) répète les étapes — à partir de l’étape sélectionnée ou depuis le début ; l’ensemble de l’action est annulé en une seule étape. Les étapes peuvent être désactivées avec leur case à cocher, déplacées, dupliquées ou supprimées ; les actions peuvent être dupliquées et renommées. Le dessin, les changements d’outil et l’annulation ne sont pas enregistrés. Les ensembles d’actions sont des fichiers `.gsact` dans le dossier `actions` des paramètres du programme — vous pouvez les transmettre à quelqu’un d’autre.

### Gestionnaire de ressources

« Fenêtre → Gestionnaire de ressources… » (depuis SAI 2 2020+) :
- **Jeux de nuancier** — plusieurs palettes de teintes ; changez-les aussi avec la liste au-dessus des teintes.
- **Brouillons** — sauvegardez le pad de brouillon actuel sous un nom, ouvrez un pad sauvegardé.
- **Papier de calque, formes de pinceaux, textures de pinceaux, pointes et formes de dispersion** — vos propres fichiers de ces types : renommez, supprimez, mettez dans des groupes. « Nouveau à partir du calque actuel » crée un actif à partir de la partie sélectionnée du calque ou de tout ce qui est dessiné : noir sur blanc, blanc sur noir ou par transparence ; une pointe ou une forme de dispersion peut aussi être créée en « En couleur (ARGB) » : un tel pinceau peint les couleurs de l’image au lieu de la couleur principale (un fichier marqueur vide `<name>.argb` se trouve à côté de l’image).

### Carte graphique

Sur les ordinateurs portables avec deux GPU, Windows choisit le GPU intégré pour les nouveaux programmes. GrazySAI demande le GPU dédié (NVIDIA ou AMD), donc la toile et les gros pinceaux sont plus rapides. Vous pouvez le surcharger dans les paramètres du pilote ou dans « Paramètres → Affichage → Graphismes ». Sur Linux, choisissez le GPU dédié au lancement : `DRI_PRIME=1 GrazySAI` (Intel/AMD), `__NV_PRIME_RENDER_OFFLOAD=1 __GLX_VENDOR_LIBRARY_NAME=nvidia GrazySAI` (NVIDIA).

### Paramètres et récupération

- **Options** sont sauvegardés à la sortie et restaurés au démarrage : pinceaux, couleurs, stabilisateur, tolérance de la baguette magique, langue de l’interface. Où ils se trouvent :
  - Windows : `%APPDATA%\GrazySAI\`;
  - Linux : `~/.config/GrazySAI/`.
- **Récupération** :
  - toutes les 3 minutes, en cas de modifications, GrazySAI sauvegarde une copie de la toile en arrière-plan ;
  - si le programme s'est fermé anormalement, au redémarrage suivant, il propose de récupérer le travail ;
  - la cause d'un crash est écrite dans `crash.log` dans le même dossier — joignez-le à un rapport de bug sur GitHub.

<a id="chapter-23"></a>

## Glossaire

| Terme | Définition |
|---|---|
| `.sai2` | Un fichier image avec des calques ; le même format que SAI 2 |
| Cel | Une image d'animation — un calque à l'intérieur d'un dossier d'animation |
| Peau d'oignon | Images voisines affichées sous la courante, semi-transparentes : on voit d'où vient et où va le dessin |
| Pin | Un point sur une marionnette par lequel on déplace l'image |
| Stylo pixel art | Un pinceau sans lissage ni bords doux : un point est soit là, soit non |
| Tolérance | La marge de différence qu'une couleur peut avoir par rapport à celle choisie pour être considérée comme « la même » (baguette, seau) |
| Source de sélection | Un calque dont les couleurs sont prises en compte par la baguette et le seau, en plus du calque actuel |
| Liseré | Un effet de calque : la peinture s'épaissit le long du bord, comme de l'aquarelle |
| Clé, marque | Une image où une position ou un cel est fixé ; entre les clés, le mouvement est fluide |
| Masque de calque | Un « pochoir » invisible d'un calque : le noir dans le masque cache l'image, le blanc la montre |
| Pression | La force avec laquelle on appuie sur le stylet ; contrôle la taille et la densité d'un trait |
| Tip | L'image dont un pinceau construit un trait |
| Dossier de passage | Un dossier dont les calques se mélangent avec ce qui est en dessous comme si le dossier n'était pas là |
| Masque d'écrêtage | Un calque n'est visible que dans les limites du calque en dessous (masque de recadrage dans d'autres programmes) |
| Rasteriser | Transformer une ligne, une forme, un texte ou un calque 3D en pixels ordinaires |
| Espace de travail | Une disposition de panneaux enregistrée que vous pouvez rétablir en un clic |
| Dispersion | Un pinceau qui disperse de nombreuses formes le long d'un trait |
| Grille de pinceaux | Les cases avec les outils dans la colonne des outils |
| Stabilisateur | Lissage : plus le chiffre est élevé, plus la ligne est fluide et plus elle suit en retard le stylet |
| Calque de correction | Un calque sans pixels qui recolorie tout ce qui se trouve en dessous (niveaux, teinte, carte de dégradé, …) |
| Calque de lignes | Un calque où le stylo dessine des courbes avec des nœuds au lieu de pixels |
| Style de calque | Contour, ombre, lueur, superposition de couleur : calculé à l’affichage, les pixels du calque ne changent pas |
| Toile | Zone de travail d’une image ; chaque image possède sa propre toile et son onglet |

<a id="chapter-24"></a>

## Différences avec SAI

Une comparaison fonction par fonction est disponible dans [docs/32-sai-comparison.md](32-sai-comparison.md). Les points principaux :
- la règle de perspective est notre propre (1 à 3 points de fuite, pas un calque, pas de grille) et n’est pas sauvegardée ;
- l’eau avec « Amplifier la densité » est adaptée aux mesures, et non extraite du code de SAI ;
- les marques de dossier pour la visibilité ne sont pas sauvegardées dans le fichier ;
- les filtres au-delà des trois fonctionnels de SAI 2017 sont les nôtres, comme dans Clip Studio Paint.

<a id="chapter-25"></a>

## Dépannage

Signalez un bug sur la page [Issues](https://github.com/grazyping/GrazySAI/issues) (en anglais ou en russe) :
- ce que vous avez fait ;
- ce que vous attendiez et ce qui s’est produit ;
- la version de GrazySAI (dans le titre de la fenêtre) et le système (Windows ou Linux).

Si possible, joignez le fichier ou une capture d’écran.

**Auto-test.** `GrazySAI --self-test report.txt` (sur Windows : `Start-Process -Wait .\GrazySAI.exe "--self-test report.txt"` dans PowerShell) vérifie sans fenêtre ce qui dépend du système : les dossiers temporaire et de paramètres, l’écriture et la lecture de tous les formats (avec des noms de fichiers non latins), SQLite pour les pinceaux CSP, les pointes de pinceau, les polices du système. Le résultat est des lignes OK/FAIL dans le rapport (sans nom de fichier — `self-test.txt` dans le dossier des paramètres) ; vos fichiers ne sont pas touchés. Joignez le rapport à un signalement de bug.

### Questions fréquentes

- **La fenêtre dessine avec des glitches, clignote ou le programme plante au démarrage à cause du pilote vidéo.** Les paramètres permettent de basculer le rendu : « Affichage via Vulkan / DirectX 12 (redémarrage requis) ». Sur Windows, OpenGL est par défaut car Vulkan / DirectX 12 peuvent augmenter la latence du stylet avec certains pilotes ; la case à cocher active le rendu alternatif. Elle reste cochée par défaut sur les autres systèmes. L’image reste identique, seul le chemin d’affichage de la fenêtre change ; la toile elle-même ne gagne pas en vitesse, mais l’aperçu du flou gaussien et du masque de netteté s’exécute sur la carte graphique (plusieurs fois plus rapide en 4K avec un grand rayon) ; le résultat final de « OK » est toujours calculé par le CPU, donc il ne dépend pas de la carte. Si un tel démarrage échoue, le programme revient automatiquement à OpenGL. La version Windows 7 et 8 n’a pas de DirectX 12, seulement Vulkan si le pilote le supporte.
- **Aucune pression du stylet.** La barre d’état indique la source de la pression : « stylet » ou « souris ». Sur Windows, activez Windows Ink dans le pilote de la tablette (ou WinTab dans les paramètres du programme) ; sur Linux, la pression est lue directement.
- **Le pinceau ne peint rien.** Vérifiez dans l’ordre : le calque n’est ni masqué ni verrouillé ; un calque ordinaire est sélectionné (sur les calques de tracé, de forme, de texte et 3D, on ne peut pas peindre avec un pinceau — d’abord « Calque → Pixelliser le calque ») ; aucune sélection n’est active ailleurs (le pinceau ne peint qu’à l’intérieur) ; sur un calque avec un masque, on ne peint pas dans le masque ; la pression n’est pas en dessous du « Minimum pressure » dans les options.
- **Un panneau a disparu.** Peut-être que Tab a été pressé (il masque tous les panneaux) — appuyez à nouveau. Sinon « Fenêtre → afficher » ; pour les panneaux amovibles, « Fenêtre → Réinitialiser la disposition des panneaux ».
- **Le programme est lent sur une grande toile.** Vérifiez la carte graphique (chapitre « Carte graphique » : les portables nécessitent la carte dédiée) et la mémoire d’historique dans « Aide → Options… ».
- **Un fichier ne s’ouvre pas.** Les formats lisibles sont listés dans « Fichiers et formats ». Un fichier corrompu ne plante pas le programme mais affiche un message ; joignez ce fichier à un rapport.
