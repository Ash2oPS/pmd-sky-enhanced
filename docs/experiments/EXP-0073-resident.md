# EXP-0073 · Corps et ombres déjà affichés

27 décembre 2026, C2SP, Windows x64, Rust 1.100.1 optimisé. Cette expérience complète [EXP-0052](EXP-0052-dungeon-actors.md) et [EXP-0066](EXP-0066-motion.md). En f05903, deux partenaires gardent un disque jaune en fin de course et l’adversaire en attaque perd son ombre. Le contrôleur a avancé d’un pas. L’écran présente encore le corps et le disque du pas précédent. Pour deux poses, le numéro du dessin reste identique mais son décalage change.

Les descriptions du [contrôleur](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L8-L79) et des [pas WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L46-L64) distinguent les déplacements du corps et de l’ombre. Les profils et seuils ci-dessous viennent des observations locales. Aucun fichier de jeu, relevé ou dessin n’accompagne ce rapport.

## Conditions d’admission

Le [lecteur](../../crates/sky-nds/src/world/dungeon/actors/edges.rs) réserve ces nouveaux cas aux pièces intégralement contenues dans le rectangle 256 × 192. Il faut une case connue et en vue, un acteur vivant et visible, une génération unique, des ressources cohérentes avec son espèce, des commandes ordonnées et uniques dans la liste matérielle OAM et les pixels attendus dans la mémoire graphique. Le compositeur n’utilise que les pixels effectivement attribués à chaque pièce. Aucune image précédente n’est conservée.

- Le [pas résident](../../crates/sky-nds/src/world/dungeon/motion/resident.rs) est celui dont l’image se trouve déjà en mémoire vidéo. Les deux horloges, l’index chargé et les décalages du corps et du pied doivent retrouver une seule réponse dans la fenêtre de trois unités de temps d’EXP-0066.
- Quand le jeu prépare sa liste suivante, les deux commandes doivent aussi être présentes dans l’ordre dans cette liste. Le cas de remise à zéro exige les 112 emplacements désactivés avec attributs vides et un compteur nul ou encore égal à l’effectif affiché. Une liste déphasée interdit de compléter les marges.
- Deux [transitions](../../crates/sky-nds/src/world/dungeon/motion/transition.rs) permettent uniquement de rattacher le disque. Au repos en f03791, le corps de deux alliés bouge d’un pixel vertical au pas suivant. Sur la grille, en f06693–6694 et f06758–6759, la caméra logique a avancé de 24 pixels vers la gauche. Le défilement matériel et les tuiles valident encore l’ancienne origine. Le lecteur impose le début de la nouvelle séquence et retrouve une seule géométrie à l’écran, même si plusieurs pas la partagent. Après remplissage de la liste, les emplacements des deux commandes doivent correspondre à ceux de la pose préparée.
- Le [ciblage](../../crates/sky-nds/src/world/dungeon/motion/menu.rs) conserve le corps en priorité 2 et le disque en priorité 3. L’identité de l’adversaire ne donne aucun liseré d’équipe. Les commandes du menu ne fournissent aucune phase de substitution.
- En f28901, la [pose double](../../crates/sky-nds/src/world/dungeon/motion/packed.rs) du groupe 2 emploie deux images 4 bits, de 16 × 32 et 32 × 32, superposées sur 14 colonnes. Il faut les deux commandes consécutives, le bon fichier d’attaque, les deux textures et la palette. Le [compositeur](../../crates/sky-nds/src/video/presentation/sprites/lighting.rs) remplit les pixels vides en copiant la seconde pièce. Les 22 pixels de la première et les 155 de la seconde sont identiques à leur couleur native, dont 16 que la copie directe écrasait. Aucun pixel opaque supplémentaire. Ce groupe n’autorise aucun remplacement d’animation.

## Résultats

Lecture du même corpus avant puis après raccordement au compositeur. Les deux séries regroupent 494 vues de donjon reconnues parmi 909 relevés graphiques. Reconstitution locale des plans, des banques, des palettes disponibles et de l’OAM. Calcul de 192 lignes, présentation 1920 × 1080 avec éclairage seul, sans planche de substitution. Comptages cumulés d’associations par vue.

| Mesure | Avant | Après |
|---|---:|---:|
| Paires ordinaires, toutes vues | 1 638 | 1 779 |
| Paires sur la grille | 148 | 225 |
| Phases reconnues hors grille, sans historique | 1 593 | 1 731 |
| Liserés appliqués | 1 524 | 1 662 |
| Ombres appliquées | 1 752 | 1 969 |
| Vues à quatre liserés sur les 361 vues de la série à quatre membres | 285 | 359 |

- Les 359 vues après l’entrée ont toutes quatre liserés. f02914 et f02918 restent exclues pendant l’entrée. f05903 passe de deux liserés et deux ombres à quatre liserés et cinq ombres. f05896 et la vue de partenaire f38400 gardent leurs associations. Sur les 45 vues de ciblage, les 180 présences alliées et 45 présences ennemies ont un ancrage.
- Les 115 vues avec mini-carte A authentifiée ont 230 ancrages d’équipe sur 230 présences. Le compositeur y dessine 218 liserés. Sur les six vues restantes entre f46900 et f48100, les trois indices de sol de référence valent zéro. Les 1 728 pixels correspondants sont transparents. Le [lecteur de matériau](../../crates/sky-nds/src/world/dungeon/contact.rs) désactive donc l’éclairage. Les associations d’équipe restent présentes sous la mini-carte.
- Aucune association ou phase antérieure supprimée. Le compteur d’écarts du centre avant embellissement reste nul. Ces mesures sur des vues échantillonnées ne quantifient ni le temps de calcul sur console ni les interruptions entre ces vues.

## Les 29 décrochages du parcours long

La campagne intégrée comptait alors 3 859 images avec quatre liserés sur 3 888 en mode 6. Les 29 autres images ont fait l’objet de nouveaux relevés. Elles s’ajoutent aux 494 vues initiales. Le contenu des fenêtres varie pendant le balayage. Relire les seuls registres en fin d’image faisait disparaître certaines occultations et surestimait la couverture. Le contrôle final réinjecte donc le panneau de base et ses propriétaires de pixels au point d’entrée de la composition.

| Cas | Vues | Conclusion |
|---|---:|---|
| Grille en cours de remise à zéro | 2 | f03623 et f06584 retrouvent cinq ancrages chacune. Les 112 emplacements sont vides et les deux commandes matérielles de chaque pose sont authentifiées. |
| Bande latérale au pas précédent | 8 | Un corps simple est annoncé alors que les pièces 16 × 32 et 8 × 32 occupent encore deux commandes consécutives. Les deux textures et le pas résident concordent. La bande de f04165 demeure entièrement masquée par les propriétaires natifs. |
| Échange de deux cases | 2 | En f03911 et f05516, le chef et un allié se croisent exactement au milieu d’un pas. Le [lecteur](../../crates/sky-nds/src/world/dungeon/motion/exchange.rs) exige le trajet réciproque, deux identités et allocations distinctes, les poses de marche et deux disques identiques. Le [compositeur](../../crates/sky-nds/src/video/presentation/sprites/dungeon.rs) réserve deux emplacements matériels. Le premier disque possède 41 ou 36 pixels, le second zéro. Une seule ombre est projetée au croisement. |
| Personnages entièrement occultés | 15 | Les propriétaires natifs expliquent les 15 effectifs réduits. Ces images conservent leurs masques. |
| Interface séparée en campagne | 2 | En f06653 et f06720, le corps et le disque en cause ne possèdent aucun pixel sur le panneau natif. La campagne utilise un calque de scène séparé. Le seul panneau final ne peut trancher l’identité du pixel sous la fenêtre. Aucune extension sur ce motif. |

Les douze images corrigées présentent 48 liserés et 55 ombres pour 57 corps, avec les deux croisements. Les 74 445 pixels d’interface BG0/BG1 de ces douze panneaux restent identiques sur les 1 861 125 pixels physiques comparés en 1920 × 1080. Même résultat sur les 14 403 750 pixels physiques BG0/BG1 de l’ensemble des 29 vues, avec ou sans observation des fenêtres. Cette comparaison porte sur la sortie de référence du compositeur PC, sans dessin de remplacement et à la fin de chaque pas.

Les mêmes essais de refus couvrent les 22 associations supplémentaires. Le test d’allocation a révélé que, pour les huit bandes latérales, un acteur non soumis pouvait revendiquer la même zone mémoire. Le contrôle des six unités graphiques de 128 octets rejette désormais le conflit. Les 523 vues présentent les mêmes commandes et les mêmes effectifs avant et après ce dernier contrôle.

## Refus et reproduction

Chaque association supplémentaire a subi dix modifications isolées en mémoire locale. Visibilité coupée, invisibilité, retrait pendant l’action, case non découverte, allocation ou génération concurrente, corps ou disque absent, altération d’un octet de chacune des deux textures. Après correction des conflits, les 153 ajouts ordinaires et les 87 ajouts en ciblage sont refusés dans les 2 400 essais négatifs.

Les [neuf tests de base](../../crates/sky-nds/src/world/dungeon/motion/tests/resident.rs) et les [trois tests complémentaires](../../crates/sky-nds/src/world/dungeon/motion/tests/resident/special.rs) utilisent des créatures fictives. Les 92 tests du module de donjon passent en mode optimisé. Le contrôle de format et Clippy ciblés passent aussi. Les témoins synthétiques sont rejouables sans relevé privé.

```powershell
cargo test -p sky-nds --lib --release --locked --offline world::dungeon::actors::edges::motion::tests::resident
```

---

## TLDR

- La fin de sprint vérifiée conserve les quatre liserés et les cinq ombres. Les deux croisements projettent chacun une seule ombre à l’emplacement commun.
- L’éclairage reconnaît les partenaires et les ennemis déjà affichés pendant le ciblage. Leurs priorités restent intactes.
- Aucune de ces nouvelles voies ne prolonge une pose hors de l’écran ou sur une case cachée.
