# EXP-0034 · Retrouver le décor du donjon hors champ

**VERIFIED sur le corpus C2SP, Windows x64, 27 décembre 2026.** Les 27 390 descripteurs du premier contrôle concordent avec le plan vidéo A3. Entre deux positions de caméra, les 117 tuiles déjà découvertes qui entrent ensuite dans le champ sont exactes. Une seconde campagne mesure le voile d’ombre et les couleurs au contact des marges sur 122 vues. Les effets complets et la cadence sur Thor demandent leurs propres contrôles.

## Pourquoi lire la mémoire du donjon

Le plan vidéo A3 est un tampon circulaire de 512 × 256 pixels. Les bords peuvent contenir une ancienne position de caméra. Le [lecteur Rust](../../crates/sky-nds/src/world/dungeon.rs) suit les choix graphiques déjà effectués par le jeu, sans relancer la génération ni avancer la simulation. Une case de 24 × 24 pixels contient neuf tuiles de 8 × 8 pixels. Un descripteur est le mot de 16 bits qui désigne une tuile, ses deux inversions possibles et sa palette.

**DOCUMENTED.** Les [règles DMA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dma/README.rst#L1-L54) choisissent une variante selon le terrain et le voisinage. La [table DPC](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dpc/README.rst#L1-L62) décrit des motifs de neuf mots. SkyTemple Files `6b5a243c` et le [wiki SkyTemple](https://wiki.skytemple.org/index.php/Dungeon_Tileset) documentent la distinction. Ces formats de donjon jouent un rôle voisin de BMA et BPC pour les [autres scènes](EXP-0035-ground.md). L’[implémentation SkyTemple](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dpc/_model.py#L1-L54) est sous GPL v3 ou ultérieure.

Les [symboles ARM9](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17231-L17250), les [pointeurs de scène](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L13149-L13187), les [cases et la caméra](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L786-L947) et les [tampons non identifiés](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon.h#L1344-L1373) de pmdsky-debug `bc253325` donnent les repères européens. Les [symboles](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/LICENSE.txt) et [en-têtes](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/LICENSE.txt) proposent la licence MIT. Références consultées le 27 décembre 2026. Les correspondances ci-dessous ont été mesurées localement. Aucune reprise de code, d’image ou de table externe.

## Lecture contrôlée

| Élément | Vérification |
|---|---|
| Activité | Groupe 14 à `0x020afad4`. Les deux pointeurs `0x02354138` et `0x0235413c` doivent désigner le même bloc aligné dans le tas. Les offsets suivants sont relatifs à ce bloc. |
| Caméra | Origine signée en pixels à `+0x1a224`. Vérifier le défilement A3 modulo 512 et 256, la cible active, le pointeur de sa case et la proximité de sa position logique. La copie précédente peut différer d’un pixel pendant un déplacement. |
| Carte | 56 × 32 cases, soit 1 344 × 768 pixels. À partir de `+0x40e0`, une case occupe 20 octets. Vérifier les 1 792 adresses du tableau à `+0xd2e4`. |
| Motif courant | L’indice à `case + 4` sélectionne directement un motif de 18 octets à `+0x102a8`. Capacité de 400 motifs. Dans le motif, l’offset vaut deux fois la colonne plus six fois la ligne, de zéro à deux par axe. |
| Motifs spéciaux | Le même calcul s’applique à `+0x11ec8`. L’indice 17 exige un piège visible, sa case, sa position et sa fiche concordantes. Les indices 27 et 28 exigent l’escalier ordinaire à la position déclarée par l’étage. Seuls 17 et 27 sont attestés dans le champ du corpus. |
| Cohérence | Vérifier le mode texte A3 en 4 bits, la taille et les bornes. Comparer tous les mots touchés par les 256 × 192 pixels natifs à l’intérieur du monde, bords partiels inclus. Un écart, une table vide ou un champ uniforme suffit à refuser cette trame. |

Les neuf mots d’une case spéciale expliquent chaque groupe d’écarts du premier essai. Les 11 premières vues contenaient 54 écarts sur 8 481 mots avec les seuls motifs ordinaires, puis aucun avec les deux tables. Le mode de travail reste en lecture seule. La caméra peut être négative. Une requête en dehors de la carte échoue, même si la mémoire vidéo contient encore des données à l’adresse repliée.

## Découverte et secrets

Les [drapeaux de visibilité](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L786-L801) occupent le demi-mot à `case + 2`. Le bit 0 signale la révélation sur la carte, le bit 1 la visite. `known` exige les deux bits, y compris en lumière naturelle. Les murs périphériques découverts portent déjà ces marques. Le seul élargissement admis exige simultanément le [mode lumineux](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L881-L900) et la révélation effective de toutes les cases. Ce cas est testé sur synthétique.

`entry` renvoie une absence pour toute case inconnue. Dans une zone visitée mais hors de portée, une case spéciale affiche seulement le terrain ordinaire. Le contrôle considère la lumière naturelle ou forcée, la salle courante et la portée locale. Il refuse cécité, hallucination et vision réduite. Ce filtre conservateur ne reconstitue pas la forme graphique du brouillard. Une autre couche garde la responsabilité de la luminosité et des fondus.

**Carte secondaire.** Le [pointeur européen](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L13177-L13187) est à `0x02354154`. Dans la [structure associée](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L1792-L1811), le mode à `+0x10` vaut [3 pour carte et équipe](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L1434-L1451). Les onze témoins initiaux ont le mode 2, commandes, sans fondu. Aucun transfert des [matrices de mini-carte](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L970-L999) vers le second écran n’est établi.

## Comparaisons privées

Le banc local lit des extraits de RAM masqués hors des zones utiles, les registres graphiques, les descripteurs A3 et la liste native d’objets. Il ne dessine rien. La première série comprend 11 vues de cinq lieux ou étages. Une séquence de 24 trames consécutives en mouvement en partage une. Sur 155 extraits examinés, 34 passent les gardes et 121 sont refusés, dont une transition aux tables vides. Les 34 vues totalisent 27 390 descripteurs comparés avant filtrage. Le filtre en ignore 4 258 et substitue le terrain aux neuf mots d’une case spéciale hors lumière. Le centre natif demeure la référence.

Pour tester les marges, conserver sept paires chronologiques entre positions distinctes de deux étages, sans doubler une paire de caméras identiques. Comparer chaque mot hors du premier rectangle qui entre dans le second, à coordonnées monde égales. La colonne « A3 seul » utilise l’adresse vidéo circulaire de la première vue, avant déplacement.

| Lecture | Mots comparés | Table RAM exacte | A3 seul exact |
|---|---:|---:|---:|
| Diagnostic brut, toutes les positions | 5 547 | 5 547 | 168 |
| Même trajet avec découverte obligatoire | 117 | 117 | 1 |
| Sens inverse, découverte obligatoire | 3 287 | 3 287 | 933 |
| Diagnostic brut limité à 128 pixels latéraux | 256 | 256 | 8 |

La dernière ligne n’inclut aucune case déjà découverte dans le sens aller. Dans le sens retour les 256 sont connues et les deux méthodes concordent. Les lignes se recoupent. Elles ne constituent pas des tirages indépendants. Ce premier essai utilise le contrat strict de `entry` et de `known`.

Pour les onze vues initiales, compter les tuiles touchées uniquement sur les côtés, dans le monde, sans ajouter de hauteur. Les largeurs sont arrondies vers l’extérieur au pixel logique entier.

| Marge de chaque côté | Tuiles candidates | Tuiles connues |
|---|---:|---:|
| 43 pixels, proche de 16:9 | 2 445 | 818 |
| 96 pixels, 21:9 | 5 868 | 1 333 |
| 128 pixels | 7 799 | 1 496 |
| 214 pixels, proche de 32:9 | 12 828 | 1 771 |

Dix vues sur onze ont au moins une tuile accessible de côté avec cette règle. Ce premier décompte mesure l’exploration de la carte. La visibilité graphique du terrain demande une mesure distincte.

## Terrain éclairé et masque des marges

**VERIFIED sur la seconde campagne.** Sur 314 extraits, 187 sont hors du module de donjon et 4 autres échouent aux contrôles de scène. Sur 123 vues reconnues, le [lecteur de terrain](../../crates/sky-nds/src/world/dungeon/terrain.rs) en retient 122. Dans la dernière, BG2 recouvre les 49 152 pixels. Le plan de transition et le mélange ont changé. L’extension est refusée. Le contrôle complémentaire exige le mode texte observé, BG0 en 3D, un mélange compatible, les 768 références visibles de BG2 à zéro et un caractère zéro transparent. Il refuse aussi la grille de ciblage et les modes de portée non mesurés.

La méthode `extension` fournit le descripteur de terrain et un indicateur d’assombrissement. Le bit de visite de la mini-carte ne définit pas la couleur du décor. Le [statut lumineux](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L887-L924) se lit dans `display_data` à `+0x23` et `+0x24`, avec la portée à `+0x21`. Le champ à `+0x2d` reste nul dans les deux régimes testés. Les contrôles de cécité, d’hallucination et de vision réduite restent actifs.

- **Lumière.** Douze vues en lumière naturelle, dont une en fondu, et six en salle fixe éclairée. Sur les onze vues en lumière naturelle sans fondu, les 24 640 pixels de murs encore inconnus mais isolables entre les lignes 16 et 127 ont la couleur A3 exacte. Sur les six vues fixes, les 29 568 pixels inconnus comparables concordent aussi.
- **Ombre.** Dans 68 vues en salle et 36 en couloir de portée 2, le terrain subsiste sous un voile noir. Multiplier chaque composante de 5 bits par 15, diviser par 32 avec troncature, puis appliquer la luminosité générale. C’est le résultat d’un noir d’alpha 16 dans le [mélange 3D](../../crates/sky-nds/src/video/geometry.rs) du [compositeur](../../crates/sky-nds/src/video/compositor.rs). Les couleurs sont mesurées. L’origine exacte de la géométrie du voile reste une hypothèse.
- **Contour.** La salle couvre le rectangle de la table `+0xeee8`, élargi d’une case. Les coins sont arrondis dans une zone de 32 pixels. Le couloir présente un disque centré en (128, 96) et assombrit les deux marges entières. Deux approximations circulaires au quart de pixel privilégient l’ombre sur les points ambigus. Aucun masque du jeu n’est copié.
- **Bord de carte.** Sur 27 vues débordant en haut de la carte et deux à gauche, le motif correspond à la variante zéro du mur aux huit voisins pleins, dans la [table DMA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dma/README.rst#L27-L89) à `+0x12162`. Vérifier l’égalité avec la seconde entrée supplémentaire et un mur du bord supérieur. À défaut, l’extérieur reste indisponible. Les 311 040 positions hors carte testées ont le bon descripteur et les 194 436 couleurs isolées concordent. Les côtés droit et inférieur ainsi que la lumière naturelle au-delà des limites restent à confirmer en situation. Les tests synthétiques contrôlent les coordonnées négatives et les deux axes.
- **Secrets.** Une case encore inconnue fournit uniquement son terrain de base. L’extension masque aussi les motifs spéciaux en zone sombre, sans visite effective ou au-delà de la [portée de caméra](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L781-L790) de six cases horizontalement et cinq verticalement. Elle ne modifie ni la découverte, ni les monstres, ni la liste des objets affichés.

**Contrôle du raccord.** Décoder A3, ses inversions et sa palette dans l’état avant affichage. Choisir le panneau physique selon la permutation des écrans. Comparer les couleurs prédites au panneau composé en excluant les pixels BG1 ou BG2 opaques et les rectangles natifs des objets. Sur les huit colonnes de chaque bord, le contrôle couvre ici les 192 lignes entières.

| Zone | Positions | Écarts observés |
|---|---:|---|
| Deux colonnes au contact direct des marges | 46 848 | 168 substitutions de terrain volontairement plus discrètes. Aucun écart de voile. |
| Huit colonnes de chaque côté | 374 784 | 1 344 substitutions de sécurité et deux pixels trop sombres dans des coins de salle. |
| Même bande sur les lignes 16 à 127 | 218 624 | 672 substitutions de sécurité. Les 217 952 autres positions concordent. |

Ces zones se recoupent. Sur tout le champ entre les lignes 16 et 127, 16 178 écarts subsistent sur 3 219 876 pixels isolés. Ils comprennent 5 712 substitutions de sécurité, 1 586 écarts entre les deux niveaux lumineux et 8 880 couleurs incompatibles avec les deux niveaux. Parmi ces dernières, 8 833 proviennent d’une seule zone centrale entre les colonnes 8 et 247, compatible avec une surimpression. Le banc ne démontre ni sa nature ni une recomposition intégrale des fenêtres, effets 3D ou ombres portées. Le rectangle d’origine reste natif. La mesure de raccord et l’ajustement des rayons utilisent le même corpus.

**Coût isolé.** Cinq processus Windows x64, Rust 1.100.1 optimisé, onze vues, une chauffe, médiane des médianes. La validation seule prend 6,31 µs sur 150 répétitions par vue. Avec une requête par pixel logique sur 192 lignes et deux marges de 43 ou 214 pixels, douze répétitions donnent respectivement 104 et 485 µs. Les mesures incluent les gardes BG2 et excluent la recherche des couleurs, le dessin, les transferts et la présentation.

## Personnages et continuité

Le [second lecteur](../../crates/sky-nds/src/world/dungeon/actors.rs) recoupe les [entités](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L716-L773), les fiches de monstres, les cases, la liste active, les statuts et la position d’animation. Le seul bit de visibilité est vrai pour les 43 monstres des onze vues initiales, y compris ceux hors de portée. Les règles de [visibilité en jeu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L641-L699) diffèrent des règles de la mini-carte.

Les [contrôles d’animation](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L11-L82) et les [fragments WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L103-L134) fournissent les décalages et attributs candidats. Le bit 4 du champ à `contrôle + 0x41` correspond aux objets en 8 bits dans les 68 occurrences de membres de l’équipe. Le lecteur accepte seulement les objets ordinaires à un fragment et les réglages observés. Il écarte les rectangles entièrement hors champ avant de réduire les coordonnées au format matériel. Il ne lit aucun pixel de personnage.

Sur les 34 vues, 75 des 135 occurrences de monstres satisfont les contrôles d’animation. Un objet est entièrement hors champ. Sur les 74 propositions, 73 retrouvent exactement un objet dans la liste native OAM. Un écart de trois pixels horizontalement et d’un verticalement reste inexpliqué. **L’intégration doit exiger une correspondance unique dans les deux sens avant interpolation.** En cas de doute, garder l’objet natif.

La séquence contiguë donne 48 correspondances sur 48 pour deux identités stables. La clé du fragment dépend de la génération du monstre, de son apparence et des allocations graphiques. La clé de lieu dépend du donjon, de l’étage, du décor, de la salle fixe et des positions initiales. Un changement de lieu ou un déplacement discontinu doit interrompre le suivi. Aucune identité persistante n’est garantie au-delà du lieu courant.

## Reproduire et mesurer

Les [dix-huit tests](../../crates/sky-nds/src/world/dungeon/tests.rs) utilisent des données synthétiques originales. Ils vérifient les lectures aux bords, les retournements, les tables incohérentes, la découverte, les effets visuels, les pointeurs de personnages, les changements d’allocation et les coordonnées avant repli. Six contrôlent spécifiquement la lumière, les limites du monde, les secrets et la transition BG2. Ils passent en développement et en mode optimisé avec Rust 1.100.1, formatage et Clippy strict.

```powershell
$file = 'crates/sky-nds/src/world/dungeon.rs'
$bin = Join-Path $env:TEMP 'sky-dungeon-tests.exe'
rustc +1.100.1 --edition 2024 --test --crate-name dungeon -D warnings $file -o $bin
if ($LASTEXITCODE -eq 0) { & $bin }
rustc +1.100.1 --edition 2024 --test --crate-name dungeon -D warnings -O $file -o $bin
if ($LASTEXITCODE -eq 0) { & $bin }
```

Le contrôle sur données personnelles exige de nouveaux témoins locaux. Les extraits et scripts privés sont exclus du dépôt. La campagne de coût initiale, avant ajout du contrôle BG2, emploie cinq processus Windows x64 sur Ryzen 7 7745HX, `rustc -O`, 200 lectures par vue et par mode, sur les 34 vues actives. La médiane des médianes par processus donne 5,41 µs pour la validation du fond, 5,67 µs avec les deux itérateurs de personnages et 10,61 µs avec en plus une lecture par tuile latérale jusqu’à 214 pixels. Un autre appel de contrôle isolé mesure environ 10,6 µs pour le fond seul. La forme de l’appel et l’optimisation du banc comptent. Les chiffres excluent les lectures disque, le dessin, le traitement des palettes, l’appariement final et la présentation. Aucune extrapolation à la 4K ou à Android.

Restent à éprouver les escaliers inversés en situation, les autres pièges, les cartes entièrement révélées, les objets à plusieurs fragments, les statuts inhabituels et les transitions de salle fixe. Tout échec de cohérence impose le maintien du champ natif.

---

## TLDR

- Le lecteur étend le terrain avec son éclairage. Les cases spéciales non découvertes ou hors de portée restent masquées.
- Les 27 390 mots du premier contrôle concordent. Sur 122 vues, le voile donne la bonne couleur au contact direct des marges hors substitutions de sécurité.
- Les personnages restent soumis à la liste native. Un fragment ambigu doit conserver sa position d’origine.
- Les marges peuvent rester vides. La cadence en jeu sur Thor reste à mesurer séparément.
