# EXP-0040 · Lire les caractères français déjà inscrits dans les fenêtres

**VERIFIED · Windows x86-64, C2SP européen révision 0, langue française, 27 décembre 2026.** Le [lecteur Rust](../../crates/sky-nds/src/world/letters.rs) distingue 6 047 glyphes dans 130 contenus de fenêtre différents. Un second calcul vérifie les 155 007 indices d’encre et d’ombre correspondants. Trois contenus avec du texte restent indécidables ou coupés et dix autres ne fournissent aucun texte qualifié. Ce banc ne présente aucune nouvelle interface. Il ne valide ni une police de remplacement ni le résultat d’une mise à l’échelle.

## Choix de la source

Il faut suivre une ligne progressivement révélée, les couleurs des mots, les accents et les colonnes d’un menu sans lire la suite d’un dialogue. Trois sources ont été confrontées.

| Source | Observation | Décision |
|---|---|---|
| Fichier de chaînes et tampons temporaires | Le format [STR](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/data/str/model.py#L34-L54) décrit des offsets sur disque. Un [pool de huit tampons de 1 024 octets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L6721-L6750) réutilise ses emplacements. | La présence en mémoire ne prouve ni le propriétaire ni la trame d’affichage. Aucune lecture de fichier dans le lecteur. |
| Contrôle d’un dialogue ou d’un titre | Les [structures de dialogue](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L385-L469) et de [nom de zone](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L551-L573) permettent des vérifications fortes. Les [menus simples](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L708-L766) ont une disposition différente. | Témoin indépendant privé. Le curseur peut être revenu au début alors que la ligne reste affichée. Certains contrôles sont hors de la plage de diagnostic. |
| Indices de couleur du plan actif et police courante | La fenêtre contient les caractères déjà composés. Les [paramètres du dessin](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L6825-L6840) distinguent dessin et actualisation de la fenêtre. | Décomposer les pixels effectivement adressés. Exiger une correspondance exacte et unique, conserver les couleurs et les positions. Toute ambiguïté annule la lecture du rectangle. |

**DOCUMENTED.** Les [dimensions des entrées DAT](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/fonts/font_dat/__init__.py#L20-L21), les [champs](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/fonts/font_dat/model.py#L123-L138), la [page de caractères](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/common/string_codec.py#L26-L159) et les [balises de contrôle](https://wiki.skytemple.org/Text_Tags) donnent les hypothèses initiales. Les symboles et en-têtes de pmdsky-debug `bc253325` sont sous [licence MIT](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/LICENSE.txt). SkyTemple Files `6b5a243c` indique la [GPL v3 ou ultérieure](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/fonts/font_dat/model.py#L1-L16). Le lecteur et les vérifications ont été écrits indépendamment. Aucun texte du jeu, glyphe extrait, fichier de police, code tiers ou instantané n’est distribué.

## Lecture déterministe

1. Vérifier le profil. Sur les 390 relevés, l’octet à `0x020B05A8` vaut 1. Il sert de garde empirique. L’adresse de la [structure de langue](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17552-L17557) est documentée. La valeur de l’octet seule n’identifie pas la version du jeu.
2. Lire le pointeur à `0x022A839C` et vérifier que celui à `0x022A8394` désigne les entrées quatre octets plus loin. La police proportionnelle contient 224 entrées ordinaires et sept entrées de table 129. Chaque bloc de 28 octets indique le code, la table, l’avance et le pas, puis douze lignes de 16 bits. Le bit de poids faible est à gauche. Refuser les pixels au-delà de l’avance. La seconde police de 224 entrées à `[0x022A83A0]` ne fournit aucune ligne complète dans le contrôle comparatif. Le module ne l’utilise pas.
3. Vérifier en amont que la fenêtre est active et ses tuiles entièrement attribuées. Le banc vérifie les entrées du plan A1 à `0xD800` ou du plan B0 à `0xD000`, leur première tuile, leur ordre et l’absence de retournement. Ces décalages sont relatifs au plan mémoire de chaque moteur. Tout recouvrement par une autre fenêtre écarte le rectangle de cet essai. Les indices viennent de la mémoire vidéo courante, avant la conversion en couleurs d’écran.
4. Isoler l’encre et vérifier chaque pixel d’ombre. L’indice 19 se trouve à droite et en dessous d’un pixel de lettre quand un autre pixel de lettre ne le couvre pas. Aucun décalage diagonal. Les séparateurs doivent avoir deux lignes pleines de même étendue et les indices attendus. Les icônes reconnues par leurs plages d’indices restent à leur place. Un mode inconnu, une ombre manquante ou un indice supplémentaire invalide l’ensemble.
5. Le [calcul par ligne](../../crates/sky-nds/src/world/letters/line.rs) essaie les positions verticales possibles d’une cellule de douze pixels. Pour chaque position, il suit les avances possibles de gauche à droite et compte les décompositions jusqu’à deux. Il vérifie la forme complète et une seule couleur par caractère. Deux caractères distincts de même dessin, deux hauteurs possibles ou deux découpages concurrents sont des motifs de refus. Aucun score de ressemblance, lexique prédictif ou OCR probabiliste.
6. Renvoyer les codes visibles avec leur origine absolue, leur avance, leur indice de couleur et leur groupe horizontal. Un changement de ligne ou un intervalle d’au moins six colonnes vides ouvre un groupe. Les espaces ne sont pas ajoutés au texte. Les positions conservent les écarts. Deux balises produisant les mêmes pixels restent indiscernables.

Le code français dérive de Windows-1252 avec des exceptions. Le code `0x8D` donne ici « ᵉ », `0xBD` et `0xBE` des symboles de sexe. Le préfixe `0x81` désigne une autre table. Les abréviations à plusieurs lettres, les codes sans correspondance Unicode sûre et les styles de texte inconnus sont exclus.

## Preuves croisées

**VERIFIED.** Trois séries locales de 23, 53 et 314 relevés, obtenues sans requête réseau ni accès aux fichiers personnels pendant la mesure. Sur 611 fenêtres actives de format exploitable, 41 sont écartées au contrôle des tuiles. Les 570 restantes donnent 492 succès avant dédoublonnage. La comparaison exacte des dimensions et des octets de tuiles donne 143 contenus distincts.

| Contenu distinct | Acceptés | Refus ou absence de texte | Glyphes validés |
|---|---:|---:|---:|
| Listes, options et tableau du sac | 10 | 0 | 369 |
| Nom de zone | 1 | 0 | 17 |
| Boîtes de texte statique | 6 | 1 | 349 |
| Panneaux de commandes | 2 | 0 | 259 |
| Dialogues | 72 | 1 | 3 093 |
| Journal de messages | 38 | 2 | 1 944 |
| Autre panneau avec texte | 1 | 0 | 16 |
| Portraits | 0 | 9 | 0 |
| **Total** | **130** | **13** | **6 047** |

Sur les 130 fenêtres validées, 46 sont entièrement textuelles et 84 comportent des éléments conservés séparément. Le contrôle indépendant repart des codes et positions, relit les douze lignes de chaque enregistrement et produit séparément le masque d’encre et d’ombre. Sur 310 lignes, **155 007 pixels d’encre et d’ombre identiques**, 23 204 pixels laissés aux décorations et aucun écart d’indice. Maximum observé de 176 glyphes et onze lignes dans une fenêtre.

- Le menu principal de cinq lignes donne 33 glyphes et 866 pixels d’encre et d’ombre. Deux sélections du sac donnent respectivement 26 et 23 glyphes de détail, 713 et 588 pixels. Un relevé des options donne 167 glyphes, dont six lettres accentuées, 4 306 pixels de texte, 788 pixels de séparateurs et 2 394 pixels de décoration.
- Le contrôle privé retrouve les 22 occurrences du nom de zone après résolution de la balise de l’ordinal. Sur 96 contrôles de dialogue, 73 sont masqués dans les relevés. Les 23 lisibles ont `[contenu + 0x94] = contenu + 0x128` et un curseur à `contenu + 0x98`. Sur 22, les codes non blancs déjà révélés correspondent aux 1 481 glyphes lus, dont 41 accents. Le dernier curseur est revenu au début alors que 68 glyphes restent présents dans le plan.
- Sur 381 groupes de quatre glyphes ou plus, 259 ont une occurrence littérale en mémoire et 185 en ont plusieurs. Seuls 109 se retrouvent dans la zone de huit tampons à partir de `0x022A6348` après traitement des contrôles reconnus. Les 121 lettres accentuées du résultat représentent huit types. Chacun a au moins une occurrence confirmée par des octets de texte indépendants. Une occurrence isolée ne prouve pas l’identité de la fenêtre.
- Les trois refus portant sur du texte correspondent à deux découpages de longueurs différentes sur une même ligne, un séparateur coupé au bas du rectangle et un défilement avec glyphes tronqués. Les dix autres ne fournissent aucune ligne qualifiée. Ces cas conservent le rendu natif.

## Menu de démarrage à huit choix

**VERIFIED.** Dix observations supplémentaires comparent le menu à deux choix et celui à huit choix aux mêmes cinq instants. Le premier donne deux lignes, 15 glyphes et 378 pixels d’encre et d’ombre. Le second était entièrement refusé malgré une décomposition unique de huit lignes. Deux pixels de l’icône finale utilisaient l’indice 153, encore inconnu du lecteur.

Les dix occurrences de cet indice sur cinq relevés sont toutes entourées à gauche, à droite, au-dessus et en dessous par des indices graphiques déjà qualifiés. Le contrôle utilise deux lignes successives. Il accepte ce détail exclusivement avec les quatre voisins, sans changer l’alphabet ni les règles de couleur ou d’ombre. Un indice isolé, un voisin manquant ou une coupure au bord invalide la fenêtre.

Dans les cinq relevés du menu long, la lecture donne désormais **93 glyphes, 2 452 pixels d’encre et d’ombre, 95 pixels décoratifs**. Les dix menus ont ensuite été vérifiés avec les [métadonnées et le bus vidéo](EXP-0042-transcript.md). La reprise des 390 relevés initiaux donne les mêmes 130 succès, trois refus textuels et dix autres contenus sans texte qualifié.

## Coût et intégration

Windows 11 x64, Ryzen 7 7745HX, Rust 1.100.1, `rustc -O`. Cinq processus. Chaque contenu distinct est mesuré trois fois par processus, avec 350 lectures de police ou 120 décodages par série. Le calcul conserve les résultats via `black_box`. Les P50 et P95 sont les médianes des percentiles des cinq processus, calculés sur les moyennes par série. Les valeurs sont en microsecondes. Les tests de fenêtre incluent la lecture par adresse dans le plan local. La ligne vide de référence utilise un tableau linéaire de zéros aux mêmes dimensions.

| Opération | Séries par processus | P50 | P95 |
|---|---:|---:|---:|
| Vérifier et indexer la police | 429 | 2,888 | 2,968 |
| Listes, options, sac et nom de zone sur A | 33 | 13,682 | 107,498 |
| Deux lignes de détail dans le sac | 6 | 7,367 | 7,539 |
| Autres fenêtres acceptées sur A | 336 | 25,622 | 31,962 |
| Fenêtres acceptées sur B | 15 | 106,987 | 118,528 |
| Contenu coupé ou ambigu | 9 | 19,429 | 29,557 |
| Aucun texte qualifié | 30 | 0,093 | 0,256 |
| Tableau entièrement vide | 429 | 0,823 | 1,295 |

Les valeurs des petites séries décrivent ces seuls cas. Les contrôles d’appartenance des tuiles, le bus du moteur, la composition, le rendu d’une autre police, Android et la sortie 4K sont hors mesure.

`Letters::read` emprunte la RAM de la trame. La structure occupe 6 280 octets sur la cible Windows x64. `decode` lit au plus une fois chaque indice du rectangle absolu `[x, y, largeur, hauteur]` dans la limite de 256 × 192. Il utilise des tableaux bornés et le tampon fourni par l’appelant. Aucune allocation dynamique dans le lecteur. Un tampon de 512 glyphes représente 8 192 octets. En cas de succès, seuls les `Report.count` premiers glyphes sont valides. Une erreur tardive efface les glyphes écrits par cet appel.

**UNKNOWN.** Une composition finale peut masquer un texte pourtant présent dans le plan. Le consommateur doit vérifier les masques, la priorité et les recouvrements, puis conserver le rendu natif en cas d’incertitude. Une optimisation par cache doit inclure la police active, les indices réellement utilisés et les changements de visibilité. Aucun essai ici n’autorise une nouvelle présentation.

## Reproduction

Les [dix tests](../../crates/sky-nds/src/world/letters/tests.rs) utilisent uniquement des formes mathématiques inventées. Ils couvrent les accents et codes spéciaux, les bornes, la couleur, les colonnes, l’ombre, les séparateurs, les quatre voisins d’un détail d’icône, les glyphes identiques, les décompositions concurrentes et l’abandon d’un résultat partiel. Depuis la racine du dépôt sous PowerShell avec le répertoire `target` existant.

```powershell
rustc --edition 2024 --test -D warnings crates/sky-nds/src/world/letters.rs -o target/letters-tests.exe
& ./target/letters-tests.exe
```

Pour le contrôle privé, prélever simultanément les seules plages de données autorisées et les plans actifs, vérifier les tuiles, dédoublonner les rectangles puis comparer le masque par caractère avec les pixels placés. Limiter la vérification des dialogues au préfixe déjà révélé. Publier uniquement des comptes agrégés. Les relevés personnels et les contrôles de contenu ne sont pas des ressources de test distribuables.

---

## TLDR

- Le lecteur a reconnu exactement 6 047 glyphes, dont 121 lettres accentuées, sur les fenêtres testées.
- Les icônes, séparateurs et positions restent distincts. Une ambiguïté ou une coupure garde la fenêtre native.
- La fidélité de la lecture est mesurée. La présentation haute définition et le coût sur la Thor restent à vérifier.
