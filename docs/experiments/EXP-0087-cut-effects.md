# EXP-0087 · Effets coupés par les bords du donjon

27 décembre 2026, C2SP, Windows x64, Rust optimisé. Suite d’[EXP-0057](EXP-0057-effects.md) et d’[EXP-0072](EXP-0072-items.md). On cherche à prolonger une commande graphique active qui traverse la limite des 256 × 192 pixels. L’objet doit avoir laissé une trace visible à l’intérieur. Aucun dessin, texte ou relevé privé n’est nécessaire aux tests publics.

## Cas observés

Le banc local restitue la provenance des pixels, les deux plans utiles, les palettes, les commandes et le panneau natif complet. L’écran de contrôle mesure 1 920 × 1 080, avec un agrandissement entier de cinq. Le premier lot contient 423 vues. Les deux pas communs avec la séquence de combat supplémentaire (32 600 et 35 160) donnent des tampons graphiques identiques. Sur les 151 vues du second lot, 14 recoupent les premières observations. Les dix fichiers graphiques de chaque paire concordent, provenance comprise. Les deux lots ne sont donc pas indépendants.

Le second lot contient 499 commandes de deux profils de particules. Les 7 545 pixels dont l’objet est directement propriétaire correspondent au décodage indépendant des tuiles et de la palette. Parmi les commandes, 27 ont de l’encre des deux côtés d’un bord. Les registres de défilement et l’origine de la caméra concordent sur ces 27 cas. Aucun n’est en course. Le plan de couleur et de transparence GX est disponible sur 37 vues, dont ces 27.

| Pas | Constat et résultat |
|---|---|
| 28 142–143 | Le voile noir laisse respectivement 35 et 28 pixels de la particule visibles. Les 16 pixels extérieurs de chaque pas restent présents. |
| 28 148–149 | Les 42 pixels intérieurs de chaque particule sont sous une jauge opaque. Les 34 pixels extérieurs de chaque commande sont désormais écartés. |
| 28 554–555 et 28 558–559 | Au bord inférieur, les quatre particules conservent 88 pixels intérieurs directs et donnent 216 pixels extérieurs. |
| 28 604–609 | Le bandeau masque la totalité de chaque particule coupée. Aucun prolongement. |
| 28 610–611 | Une traînée se trouve six pixels plus haut que son prédécesseur à l’écran. La seule ligne du prédécesseur hors cadre est transparente. À chaque pas, 48 pixels concordent sous le voile et quatre sont couverts par le prédécesseur. Les 24 pixels extérieurs reviennent. |
| 32 206–207 | La bande traverse deux cases. Sur les 54 pixels extérieurs, 38 sont en terrain connu et 16 sont refusés à chaque pas. |
| 32 214–215 | Deux pixels par pas sont sur terrain connu mais aucun exemplaire du même profil n’est entièrement dans le champ. Refus maintenu. |

Avec le simple contrôle des rectangles et des cases connues, le second lot donnait 694 pixels extérieurs. Avec le contrôle de visibilité et de la traînée, il en donne **674 sur 19 vues**, dont 458 assombris. Le bilan correspond aux 48 pixels récupérés et aux 68 pixels occultés écartés. Les 382 pixels situés au-delà de la limite du monde se trouvent sur le mur extérieur déjà validé. Aucune case inconnue dans le monde ne reçoit d’effet. Les centres des deux lots concordent à la phase finale, soit 519 782 400 puis 185 548 800 comparaisons physiques.

## Contrôles dans le moteur

Le [sélecteur](../../crates/sky-nds/src/video/presentation/sprites/effects.rs) conserve la soumission courante, le rejet en défilement différé, le contrôle des banques, la forme, les indices et la priorité. Les nouveaux cas passent après les objets fixes et les pièces déjà retenues. Une commande entièrement hors champ, une liste déchirée ou une scène en fondu ne donne aucun droit de dessin.

- Les [groupes](../../crates/sky-nds/src/video/presentation/sprites/effects/cuts.rs) doivent conserver leurs relations géométriques après réduction des coordonnées aux champs matériels. Les impacts ajoutés sont des quadrants réfléchis autour d’une même origine, parfois deux ensembles liés. Le trio de particules exige trois distances précises et un exemplaire intérieur. La seule exception à une réservation antérieure exige une vague de neuf pièces contiguës, deux textures de même couverture et une zone extérieure entièrement transparente chez le prédécesseur. Toute autre réservation reste active.
- À un coin, les deux bandes forment une seule pièce en L. L’intérieur demeure transparent et le rectangle qui reçoit les pixels natifs reste entièrement extérieur. L’ordre de la liste de sprites et la priorité 3 sont conservés. Une clé alternée empêche toute interpolation entre deux effets sans identité persistante.
- La [vérification finale](../../crates/sky-nds/src/video/presentation/sprites/effects/cuts/proof.rs) relit les six octets de la commande et son profil. Elle exige au moins un pixel intérieur avec le bon propriétaire et la bonne couleur. Sous un voile noir GX d’alpha 16, les cinq bits de chaque canal sont multipliés par 15/32 puis tronqués. Dans la seule configuration vérifiée, le moteur recalcule la concurrence entre le plan BG2 et les sprites sur la ligne concernée. Deux objets de même couleur ne peuvent pas servir de preuve l’un pour l’autre. Une jauge opaque ou un masque inconnu ne fournit pas de témoin.

## Impacts et coins sous déplacement contrôlé

Les 62 relevés de combat autour des pas 32 600 et 35 160 apportent treize profils d’impact et un profil de trio. Pour ces quatorze profils, 119 commandes concordent avec la liste préparée. Les 9 287 pixels attribués directement à leur sprite concordent avec le décodeur indépendant. Deux motifs isolés supplémentaires restent exclus, faute de groupe caractéristique.

**Essai géométrique.** Le banc translate en mémoire les positions des commandes dans la liste préparée et dans la mémoire matérielle des sprites. Il conserve les graphismes courants. Chaque groupe d’impact ou trio est déplacé ensemble. Pour les autres particules, seule la première commande est déplacée. Le balayage logiciel du même essai sert de référence, sans reconstruction du moteur 3D. Un second calcul vérifie les tuiles de 8 × 8, les retournements, la palette, la connaissance du terrain et la lumière.

| Direction testée | Placements avec encre sur 68 | Pièces publiées | Dont pièces sur deux bords | Pixels logiques extérieurs |
|---|---:|---:|---:|---:|
| Gauche | 43 | 76 | 0 | 4 904 |
| Droite | 30 | 57 | 0 | 5 089 |
| Haut | 35 | 56 | 0 | 4 317 |
| Bas | 13 | 15 | 0 | 110 |
| Haut gauche | 34 | 74 | 34 | 7 397 |
| Haut droite | 13 | 15 | 13 | 97 |
| Bas gauche | 44 | 107 | 42 | 7 964 |
| Bas droite | 20 | 22 | 13 | 418 |
| Ensemble | 232 | 422 | 102 | 30 296 |

Un placement peut contenir plusieurs pièces ou une particule voisine restée à sa place. Sur les 544 placements, zéro écart entre les pièces publiées et le calcul indépendant, zéro pixel d’effet sur le centre et zéro différence sur les 668 467 200 comparaisons physiques centrales. Ces translations ne prouvent pas qu’un combat produira chacun de ces impacts à cet endroit. Les performances sur Thor, le relief optionnel, un effet sans commande et la bascule de marche de deux pixels restent hors mesure.

## Reproduction publique

Les [tests synthétiques](../../crates/sky-nds/src/video/presentation/sprites/effects/cuts/tests.rs) couvrent 7 744 combinaisons de coin, taille, orientation et profondeur de coupe avec motifs arithmétiques. Un témoin contrôle les phases 0, ½ et 1 de deux pas consécutifs aux quatre coins. Les altérations de groupe, de transparence, de propriétaire, de priorité et de défilement vérifient les refus. Les relevés réels restent privés. Les 16 tests ciblés en mode normal et les 31 tests de sprites en mode optimisé passent, ainsi que Clippy strict et le formatage des modules concernés.

```powershell
cargo test --locked --offline -p sky-nds --lib video::presentation::sprites::effects
cargo test --locked --offline -p sky-nds --lib --release video::presentation::sprites
cargo clippy --locked --offline -p sky-nds --lib --tests -- -D warnings
```

---

## TLDR

- Une vraie traînée retrouve 48 pixels. Deux particules entièrement cachées par la jauge cessent de dépasser.
- Les quatre côtés et les quatre coins passent le banc contrôlé. Les centres restent identiques.
- Un combat au coin, une transition de marche et le coût sur console restent à observer.
