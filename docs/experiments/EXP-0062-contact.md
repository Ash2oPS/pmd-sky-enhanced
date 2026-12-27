# EXP-0062 · Contacts du sol au pied des murs

**VERIFIED pour le calcul sur Windows x64, C2SP européen révision 0, 27 décembre 2026.** Sur 439 vues de 464 × 262 pixels, le [lecteur Rust](../../crates/sky-nds/src/world/dungeon/contact.rs) et un calcul indépendant donnent les mêmes profondeurs sur 53 368 352 pixels. Les deux utilisent les mêmes données filtrées et les mêmes règles de qualification. Cela mesure la fidélité au calcul de référence. L’aspect en jeu, la protection des sprites par le compositeur et le coût sur la Thor nécessitent leurs propres contrôles.

## Contrat avec le rendu

`Dungeon::contacts(io, clip, row, palette, colors, emit)` s’emploie pendant la même image que [la lecture du terrain](EXP-0034-dungeon.md). Aucun état n’est reporté sur l’image suivante.

- `clip` contient les bornes gauche, haute, droite et basse relatives à l’origine A native. Les deux dernières sont exclues. Une coordonnée négative ou supérieure à 255 peut être normale en extension. Inclure la marge de défilement dans la mesure du possible.
- `row` lit un mot petit-boutiste de 32 bits à une adresse en octets alignée du plan A. `palette` fournit la couleur de fond d’indice 0 à 255. Les deux rappels lisent le même état que l’image.
- `colors` est une table de 512 mots de 64 bits, soit 4 096 octets, réinitialisée à chaque appel. `Dungeon::on_floor(&colors, argb)` vérifie en temps constant l’opacité, l’expansion exacte des canaux RGB5 puis la présence de la couleur du pixel initial dans l’ensemble de référence. Un test de couleur seul ne prouve ni le propriétaire ni l’éclairage. Le rendu doit protéger les objets, fenêtres et autres plans. Une teinte déjà modifiée ne peut pas servir de référence pour une seconde ombre.
- `emit(x, y, d)` fournit une profondeur de 0 à 6. Aux angles, garder le minimum des demandes au même point, sans addition. Les intensités de présentation approuvées sont, dans cet ordre, 44 %, 33,5 %, 24,5 %, 15,5 %, 9,5 %, 5,2 % et 2,5 %. Le module ne modifie aucun pixel invité.
- Une transition de luminosité, un profil inconnu ou une référence incohérente vide la table et interrompt les contacts. Le premier essai coupait les contacts de murs sur la grille de ciblage. Le [compositeur intégré](EXP-0071-lighting.md) conserve les contacts sur le sol vérifié et protège séparément les pixels de grille.

## Retrouver la matière du sol

Le [type physique](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L26-L42) et [les attributs de case](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L804-L848) distinguent murs, sol et terrains particuliers. Dans la [correspondance graphique DMA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dma/protocol.py#L27-L64), le sol porte le rang 2. Ses huit voisins de même type donnent le masque 255. Le format prévoit [trois variantes](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dma/README.rst#L26-L66), chacune formée de [neuf caractères](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dpc/README.rst#L25-L57) de [huit pixels de côté en quatre bits](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dpci/README.rst#L18-L23).

Dans la scène européenne, les trois indices se trouvent à `0x12162 + 3 × (512 + 255)`. Le motif commence à `0x102a8 + 18 × indice`. Le lecteur inspecte 1 728 échantillons des trois motifs sans consulter de voisin caché. Il conserve les couleurs RGB5 effectivement utilisées, puis calcule les indices compatibles dans chacune des seize banques. La transparence, un indice de motif nul ou une référence monochrome font renoncer à l’effet.

Les premiers essais utilisaient les couleurs du sol voisin après soustraction des couleurs du mur. Ils retrouvaient 247 des 247 contacts du côté sud de la première famille, mais seulement 148 des 199 à l’ouest. Avec les variantes génériques, les histogrammes des 654 et 798 sols témoins visibles et entièrement entourés de sol coïncident tous avec leur variante. Les deux familles utilisent respectivement six et neuf couleurs de référence.

## Trouver le contour

Une paire exige un mur et une case de sol adjacente sur un axe. Les deux cases doivent couper le rectangle autorisé, même partiellement. Elles doivent être découvertes, porter leurs deux indicateurs de visibilité, avoir un motif ordinaire identique à celui du plan vérifié et se trouver à l’intérieur de la bordure du niveau. Seuls les deux attributs de déplacement et de jonction sont admis en plus du type. Un escalier, une case spéciale, une étendue d’eau ou de lave, le vide et un pixel de caractère transparent disqualifient la paire. Le lecteur ne consulte pas de fiche de créature ou d’objet.

Pour chacun des quatre côtés, l’axe normal va du mur vers le sol. Le long du bord, on contrôle les 16 colonnes centrales dans trois bandes de huit pixels. Les valeurs sont des nombres de pixels appartenant aux couleurs du sol.

| Bande le long de la normale | Critère sur 128 | Plage mesurée sur les deux premières familles |
| --- | ---: | ---: |
| Milieu du mur | Au plus 32 | 0 à 27 |
| Premiers pixels du sol | Plus de 64 | 89 à 125 |
| Milieu du sol | Au moins 96 | 122 à 128 |

Ces seuils empiriques écartent les 754 témoins de même terrain. La couleur seule aurait accepté au moins une colonne sur 292 de ces témoins. Sur 111 jonctions distinctes admissibles, chaque paire offre 19 à 24 colonnes qualifiées. Le minimum retenu est 12.

Pour chacune des 24 colonnes, le lecteur part de la dernière ligne du mur et remonte jusqu’au premier pixel extérieur à la palette du sol. Une suite de un à sept pixels désigne un pied de mur. Une suite vide ou couvrant les huit pixels inspectés reste ambiguë. Le contact commence au premier pixel de sol trouvé et avance sur sept pixels au maximum. Il s’arrête au premier changement de matière. Chaque demande passe le contrôle de lumière du [terrain](../../crates/sky-nds/src/world/dungeon/terrain.rs), y compris dans les angles arrondis. Deux contacts peuvent se croiser. Une diagonale seule ne produit rien.

## Comparaisons sur données filtrées

Le banc privé lit la caméra affichée, les motifs, les registres et la palette. Le témoin en JavaScript décode chaque caractère pixel par pixel, fait pivoter ses coordonnées, cherche la première suite admissible et applique les limites de lumière. Le lecteur Rust emploie des masques binaires par ligne. Les fichiers de test, les valeurs privées et les images restent hors du dépôt.

Sur les 190 premiers instants, les trois variantes étaient reconnues à chaque image. Les 15 vues de ciblage ont conservé la palette sans émettre de contact. Pour les 175 autres, une première comparaison limitée aux cases entièrement présentes dans le cadre natif couvre 6 370 560 pixels. Sur 323 821 contacts de référence, 14 497 se situaient dans l’obscurité. Les 309 324 autres ont tous la profondeur attendue. Avec les cases partielles, les 302 948 contacts dont le propriétaire natif est A3 retrouvent tous la couleur brute dans la série disposant de cette information. Les 61 375 autres pixels de cette série ont un propriétaire différent et doivent être protégés.

L’essai élargi comprend toutes les cases partiellement visibles. Les deux parcours ont fourni 443 candidats hors grille avec le profil de caractères étudié. Un candidat est refusé par la validation générale de la scène, trois autres ont une modification de luminosité active.

| Groupe à 464 × 262 | Vues admises | Pixels comparés | Contacts uniques | Hors du champ natif |
| --- | ---: | ---: | ---: | ---: |
| Première série à quatre | 138 | 16 776 384 | 489 488 | 123 173 |
| Première série à deux | 37 | 4 498 016 | 124 371 | 47 245 |
| Complément à quatre | 176 | 21 395 968 | 686 273 | 208 582 |
| Complément à deux | 88 | 10 697 984 | 208 252 | 72 819 |
| Total | 439 | 53 368 352 | 1 508 384 | 451 819 |

Le témoin initial appliquait le motif de terrain brut. Il demandait 420 contacts supplémentaires sur trois vues. Chaque fois, les neuf descripteurs du voisin sur A3 différaient du motif ordinaire. Le lecteur Rust refusait déjà ces trois paires. Après contrôle indépendant des descripteurs du plan réellement affiché, **aucun écart** ne subsiste. Les 1 534 361 demandes brutes se réduisent à 1 508 384 après fusion. Les quatre directions et les quatre bords sont couverts. Le complément à deux offre notamment 50 vues avec 46 596 contacts à droite du champ natif.

La comparaison de rectangles emboîtés sur les 175 premières vues n’a trouvé de différence qu’à moins de sept pixels du bord du plus petit rectangle. Une case jusque-là entièrement extérieure peut alors devenir admissible. Sur 64 changements de caméra dans un même étage, 167 404 points du monde ont un contact avant et après le déplacement. Trois changent de profondeur au même angle. La case de droite vient de passer de non découverte à découverte, ce qui ajoute une seconde normale. Les points apparus ou disparus sont exclus de ce dernier décompte.

## Coût et reproduction

Le banc Rust hors affichage utilise `rustc 1.100.1 -O` sur Ryzen 7 7745HX, Windows x64. Chaque vue est validée avant mesure. Trois passages sur 175 vues chronomètrent chacun 15 appels par vue. Les valeurs sont les plages des percentiles entre passages, calculés sur la moyenne des 15 appels. Sont compris la palette, les contrôles, la lecture de caractères dans des tranches en mémoire et la fusion par minimum. Les entrées-sorties de fichiers, la lecture du matériel vidéo réel, le rendu des ombres et la présentation ne sont pas inclus.

| Rectangle source | Médiane | P95 | P99 |
| --- | ---: | ---: | ---: |
| 464 × 262 | 54,1 à 54,2 µs | 72,3 à 74,8 µs | 91,4 à 97,6 µs |
| 1 024 × 384 | 54,6 à 54,7 µs | 112,3 à 113,1 µs | 150,7 à 152,3 µs |

À 464 × 262, les deux séries initiales demandent en moyenne 3 622 et 4 728 lectures de mots graphiques, plus 256 lectures de palette. Le nombre varie avec les paires visibles. Le module ne fait aucune allocation sur le tas.

Les [tests synthétiques](../../crates/sky-nds/src/world/dungeon/contact/tests.rs) s’exécutent avec `cargo test --locked --offline -p sky-nds --lib world::dungeon::contact::tests` après raccordement. Ils couvrent les 32 768 couleurs RGB5, les deux retournements, les banques distinctes, les quatre orientations, les angles, les seuils, les trous, les limites de champ, la grille, l’obscurité et les références invalides. Le banc Rust isolé passe les onze tests.

Les seuils restent à éprouver sur d’autres jeux de tuiles. Il faut également valider le coût ARM64 avec la mémoire vidéo du moteur, les interactions avec les ombres d’acteurs, les fenêtres et la stabilité de la présentation physique.

---

## TLDR

- Le calcul retrouve les 1 508 384 contacts attendus sur 439 vues, dont 451 819 hors du cadre natif.
- Les zones sombres et les motifs spéciaux sont protégés. Le rendu doit aussi vérifier le propriétaire de chaque pixel avant de l’assombrir.
- La médiane sur PC est proche de 54 µs pour le calcul seul. Les essais de présentation sur Thor sont décrits dans [EXP-0071](EXP-0071-lighting.md).
