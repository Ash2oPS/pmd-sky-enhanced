# EXP-0083 · Acteurs aux quatre bords et aux angles du donjon

**VERIFIED, Windows x64, C2SP, 27 décembre 2026.** Sur 760 déplacements contrôlés de 19 poses réellement observées, les 320 pertes reproductibles ont disparu. Le test utilise des cases synthétiques et conserve les textures du jeu en mémoire privée. Le nombre de cas ne mesure pas leur fréquence dans une partie.

## Origine de la perte

Une pose à deux pièces exigeait que le corps et sa bande tiennent entièrement dans les 256 × 192 pixels. De plus, quand le contrôleur annonçait le pas suivant, le [rapprochement du pas encore affiché](EXP-0073-resident.md) exigeait aussi des commandes intérieures. Aux bords, le compositeur pouvait donc perdre une bande ou une pose entière alors que toutes les commandes figuraient encore dans la liste des objets matériels, appelée OAM.

Les [coordonnées OBJ](https://mgba-emu.github.io/gbatek/#obj-attribute-0-rw) se codent sur neuf bits en X et huit en Y. Le [contrôleur](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L8-L79) et les [pièces WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L46-L64) documentent la structure des animations. Consultation le 27 décembre 2026. L’ordre, les conditions de lumière et les seuils ci-dessous viennent de mesures locales.

## Conditions d’acceptation

- Le [lecteur](../../crates/sky-nds/src/world/dungeon/actors/edges/border.rs) part de l’image chargée. Il retrouve la position signée la plus proche du contrôle. Trois pixels bornent la recherche. Le [pas d’animation](EXP-0066-motion.md) doit expliquer exactement la direction, les décalages du corps et des pieds, les identités et chaque octet des textures. Les quinze couleurs doivent correspondre.
- Le corps simple mesure 16 × 32 ou 32 × 32. Le groupe double associe un corps 16 × 32 et une bande 8 × 32 à droite ou à gauche. Les commandes du groupe sont consécutives, le disque vient après. La liste préparée et l’OAM doivent concorder. Un conflit d’allocation ou une commande ambiguë ferme cette voie.
- L’acteur doit être visible, ancré sur une case découverte et éclairée, tout comme le pied affiché. Dans un étage sombre, les deux ancrages doivent appartenir à la salle de la caméra. Le [compositeur](../../crates/sky-nds/src/video/presentation/sprites/dungeon.rs) conserve l’ordre matériel et masque les pixels hors champ sous une couche prioritaire ou dans l’ombre. Au centre, les pixels viennent toujours du balayage natif et de leurs propriétaires.
- La voie ajoutée exclut le sprint actif, le ciblage, les listes partielles ou effacées et les commandes absentes. Le [cas déjà prouvé en couloir](EXP-0052-dungeon-actors.md) reste distinct. Aucune mémoire de pose antérieure entre images, aucune allocation supplémentaire par pose.

## Vérification

Sur les 523 vues de donjon reconnues parmi 938 relevés locaux, cinq vues non modifiées récupèrent une association lors d’une attaque au bord inférieur. Ce sont les vues paires de f28138 à f28146. Les cinq lignes de texture au-delà du bord sont transparentes. Le gain sur ces cinq vues concerne la continuité d’identité. Les 518 autres conservent leurs résultats. Les associations ordinaires passent de 1 836 à 1 841, les phases reconnues de 1 788 à 1 793. Les 308 associations de grille et les compteurs d’ombres, de liserés et d’écarts natifs restent identiques.

Pour observer des pixels opaques coupés sur chaque côté, le banc privé place les poses sur un terrain fictif entièrement découvert. Il alterne deux motifs ordinaires déjà connus. Il recale ensemble la caméra, le chef, les cases, les contrôles, l’anneau de fond et les deux listes de commandes. Les poses couvrent les huit directions et les groupes 0, 1, 4, 6 et 7. Le centre du corps se situe à −5, 0, 5, 11 ou 17 pixels vers l’extérieur du bord, dans les deux axes pour les angles. Un lecteur indépendant décode les textures 4 et 8 bits, les palettes et les retournements. Il compare les couleurs et la transparence des marges à la composition sans embellissement.

| Mesure à 1920 × 1080 | Cas | Pixels attendus | Avant | Après |
|---|---:|---:|---:|---:|
| Corps simples au pas courant | 440 | 56 886 | 56 886 | 56 886 |
| Corps simples au pas précédent | 160 | 20 500 | 0 | 20 500 |
| Corps et bande, deux orientations | 160 | 17 564 | 0 | 17 564 |
| Total | 760 | 94 950 | 56 886 | 94 950 |

Les mêmes positions à 1280 × 720 et 5120 × 2160 donnent respectivement 126 681 et 94 950 pixels logiques attendus et retrouvés. Le champ logique dépend du facteur entier d’agrandissement. Aucun pixel parasite ni couleur erronée sur les trois formats. Les 112 066 560 comparaisons du centre recomposé avec les panneaux natifs donnent zéro écart.

Sur les 320 cas récupérés, 19 corruptions indépendantes par cas et quatre supplémentaires par cas double donnent 6 720 refus sur 6 720. Elles touchent les listes, les coordonnées, le pas, les allocations, les textures, la palette, l’identité et la visibilité. Les cinq vues d’étage sombre rejettent aussi 40 altérations de salle, de découverte, de visibilité ou d’horloge.

Les [tests de géométrie](../../crates/sky-nds/src/world/dungeon/actors/edges/tests/border.rs) et [de composition](../../crates/sky-nds/src/video/presentation/sprites/dungeon.rs) utilisent des données inventées. Ils se relancent sans image personnelle avec `cargo test -p sky-nds --lib --release boundaries` et `cargo test -p sky-nds --lib --release flipped_tiles_fill`. Les relevés réels, leurs mutations et les sorties pixel par pixel restent privés. La fréquence en jeu et le coût sur la console restent à mesurer.

---

## TLDR

- Le bord et les angles gardent le corps, sa bande latérale et son disque quand le jeu fournit encore le groupe complet.
- Les trois formats testés conservent chaque pixel du centre. Les poses invisibles et les groupes ambigus ne gagnent aucun droit d’affichage.
- Les mesures de pixels portent sur des déplacements contrôlés de vraies poses. Elles ne couvrent pas les animations dont le jeu retire une commande.
