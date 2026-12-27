# EXP-0074 · Retirer le doublon de carte du seul écran de jeu

**Vérifié localement sur Windows x64, C2SP européen révision 0, le 27 décembre 2026.** Le [calcul de la vue alternative](../../crates/sky-nds/src/video/presentation/map_layer.rs) retrouve le décor, les personnages et le voile derrière la carte déjà transférée au second écran. Les deux sorties de référence restent intactes. L’essai couvre ici le traitement des pixels. L’activation de la seconde surface et son affichage physique dépendent de l’hôte.

## Périmètre et cause

Le [choix du panneau secondaire](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L4268-L4286) est distinct du réglage de carte sur l’écran de jeu. Le [lecteur de carte A](EXP-0039-party.md) vérifie une matrice de 28 × 16 tuiles dans la mémoire vive et le plan BG1 du moteur A. Le [panneau natif B avec équipe](EXP-0054-party.md) a sa propre preuve. L’existence d’une matrice en mémoire ne garantit donc ni sa visibilité sur A ni sa disponibilité sur B.

Le [routage de la présentation](../../crates/sky-nds/src/video/presentation.rs) réserve cette variante au double écran demandé, avec équipe à jour et carte A vérifiée. Le panneau B doit être le panneau de commandes entièrement reconnu. Une autre fenêtre de B, le panneau natif de l’équipe, une carte du monde ou la séparation des fenêtres de A excluent la substitution. Un défaut de reconnaissance conserve les pixels intégrés à l’écran de jeu. La sélection du panneau hôte et le contrôle de ses données sont en amont du banc décrit ici.

Un effacement des pixels de propriétaire BG1 détruirait aussi du texte. Le repère clignotant du chef appartient à l’objet matériel numéro zéro. Au repos du clignotement, un personnage peut occuper ce numéro. Enfin, la couche de carte peut couvrir un mélange entre le voile 3D et le fond. Le [fonctionnement de BG0 en sortie 3D](https://mgba-emu.github.io/gbatek/#ds-3d-final-2d-output) et le [compositeur](../../crates/sky-nds/src/video/compositor.rs) imposent de conserver l’ordre des plans et de recalculer la couleur avant l’expansion en RVB sur huit bits.

## Calcul vérifié

1. Avant les lignes visibles, `Readout` fournit uniquement les indices déjà validés et résolus dans la palette étendue actuelle. La zone va de x = 8 à 231 et de y = 8 à 135 inclus. Le [lecteur](../../crates/sky-nds/src/world/dungeon/minimap.rs) exige les 448 tuiles concordantes, les cases découvertes et l’affichage actif. Il indique séparément le centre d’un repère réellement présent et unique.
2. La préparation vérifie les quatre priorités, l’absence de fenêtre matérielle, de capture, d’effet de luminosité et de défilement de BG0 et BG1. Aucun autre objet actif de priorité 0 ou 1 ni aucun objet à mélange spécial n’est admis. Le repère éventuel doit respecter ses attributs, sa position, ses deux classes de couleur et sa couverture sur les 64 points de sa tuile résidente, espaces transparents compris. Ni couleur particulière ni numéro de tuile fixe ne sont nécessaires.
3. Pour chaque ligne touchée, les mêmes échantillonneurs que dans `compose::<2>` reprennent les priorités 2 et 3. La sélection des objets se fait après exclusion du repère éventuel. Un objet de priorité 2 gagne les égalités. Seul BG2 opaque passe devant un objet de priorité 3. Les autres points conservent BG2, BG3 ou la couleur de fond selon la transparence. Ce calcul retrouve donc aussi un personnage masqué par le repère. Il conserve son propriétaire et la couleur à cinq bits par composante. Le calcul du mélange attend le résultat 3D de l’image en cours.
4. À la fin des lignes, `finish` prend le raster 3D courant. Avec les registres vérifiés, chaque composante vaut la partie entière de `(GX × (alpha + 1) + fond × (31 − alpha)) / 32` pour alpha de 1 à 31. Un alpha nul laisse le fond et son propriétaire. Les éventuels transferts suivants vers la mémoire vidéo ou les attributs des objets ne servent jamais à reconstituer cette image.
5. Le propriétaire et la couleur de chaque pixel de carte ou de repère doivent correspondre à la sortie native. Les douze points du repère doivent rester seuls dans le carré de 8 × 8, y compris si une partie transparente dépasse de la carte. Les autres points du rectangle sur chaque ligne touchée doivent retrouver exactement le propriétaire et la couleur du fond recomposé avec la 3D. Sur les lignes vides, une trace supplémentaire de carte, de repère ou l’absence de propriétaire invalide également la proposition. Une divergence annule la substitution pour toute la trame. La lecture ponctuelle `pixel` ne rend un couple propriétaire et couleur que pour les emplacements vérifiés.

Les deux tableaux réutilisables de 224 × 128 mots de 32 bits occupent 224 Kio au total, avec 128 indicateurs de ligne et l’état du contrôle en complément. Aucune allocation par image ni copie de la mémoire vive du jeu. Les chemins natifs du compositeur et des objets restent inchangés.

## Essai sur les relevés filtrés

Le banc privé lit un même ensemble de registres, de plans vidéo, de palettes et d’attributs d’objets que les [essais du bandeau](EXP-0070-map-hud.md). Il injecte le relevé GX de la trame, avec la couleur du raster avant le mélange et son alpha. La sortie de référence du moteur A et son tableau de propriétaires donnent les résultats réellement observés. Un propriétaire désigne le plan ou le numéro d’objet matériel à l’origine du pixel.

| Série | Relevés complets | Carte A active | Repère présent | Abstentions |
| --- | ---: | ---: | ---: | ---: |
| Premier parcours, relevés initiaux | 73 | 72 | 37 | 1 |
| Suite du premier parcours, étages supplémentaires | 32 | 27 | 13 | 5 |
| Autre parcours, carte A absente | 230 | 0 | 0 | 230 |
| Total | 335 | 99 | 50 | 236 |

L’essai appelle la préparation sur les seules données de la carte A, indépendamment de la sélection du profil par l’hôte. Les 99 préparations acceptées passent aussi le contrôle final. Aucun point de remplacement ne subsiste sur les 236 abstentions, y compris après un succès. Un relevé supplémentaire sans tableau de propriétaires ni raster GX est écarté dès la préparation et exclu de ces décomptes.

La comparaison de référence réutilise le compositeur complet `compose::<0>` sur les données du banc, une première fois avec la configuration observée puis une seconde fois avec BG1 désactivé et le seul objet du repère vérifié désactivé. Cette seconde sortie ne fait foi que dans le rectangle de la carte. Pour le reste de l’écran, la référence est le pixel natif observé. L’oracle vérifie à la fois le couple propriétaire et couleur, ainsi que l’ensemble exact des positions pour lesquelles une substitution est demandée.

- Sur les 29 272 pixels non transparents de carte, 90 sont déjà couverts par le repère. Les 29 182 positions visibles et les 600 positions du repère donnent **29 782 substitutions**.
- Le résultat de ces substitutions provient de GX pour 12 720 points, d’objets ordinaires pour 1 885 et de BG3 pour 15 177. Les tests synthétiques ajoutent BG2 et la couleur de fond.
- Les 4 866 048 positions des 99 écrans complets concordent avec la référence ainsi définie. Les 110 724 pixels BG1 hors rectangle restent natifs.
- Lors de la relecture du rendu initial, les 2 838 528 positions situées dans le rectangle de carte concordent. Sur un relevé uniquement, le recalcul externe diffère en 4 725 positions dans les lignes 136 à 175. La cause exacte reste inconnue. Cette zone est extérieure à la carte, le banc y exige donc systématiquement les pixels observés. Une suppression globale de BG1 aurait aussi retiré du texte.

## Coût sur le poste de mesure

Sur Windows x64, Ryzen 7 7745HX et Rust 1.100.1 optimisé, le premier essai compare deux calculs des 128 lignes du fond. L’un appelle le compositeur générique de priorité minimale 2. L’autre garde les mêmes lectures de plans et le même arbitrage d’objets, avec une sélection directe des couches restantes. Le profil de registres vérifié rend inutiles la seconde pile de pixels et les effets sur ces couches. L’ordre des variantes est alterné 160 fois sur sept relevés. La médiane de cette seule passe diminue de 33 à 41 %. Un contrôle sur la totalité des 99 cartes retrouve exactement les mêmes couleurs et propriétaires pour chacun des 2 838 528 points.

Le second essai mesure 200 lots de huit appels sur chacun des sept mêmes états fixes. Une première série par lot regroupe `prepare` et `finish`. Une seconde ajoute 49 152 appels à `pixel`, dont les résultats alimentent une somme de contrôle. Les temps indiqués sont les médianes et les 95ᵉ centiles des moyennes de lot par trame. Le poste est partagé avec d’autres travaux.

Les plages en microsecondes donnent le minimum et le maximum obtenus sur trois passages. Les deux états à 410 pixels sont deux instants distincts du même parcours.

| Lignes actives | Pixels à remplacer | Préparation et contrôle, médiane | Même passe, p95 | Avec toutes les lectures, médiane | Avec toutes les lectures, p95 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 24 | 146 | 66–138 | 107–448 | 105–209 | 160–663 |
| 40 | 172 | 103–249 | 172–1144 | 142–314 | 239–1436 |
| 40 | 175 | 126–248 | 212–836 | 174–322 | 250–932 |
| 64 | 227 | 195–350 | 269–1559 | 241–426 | 321–1495 |
| 112 | 410 | 252–777 | 443–1787 | 304–883 | 504–1829 |
| 112 | 410 | 414–685 | 1018–2247 | 465–770 | 1064–1963 |
| 112 | 567 | 307–660 | 683–2006 | 358–738 | 762–1892 |

La médiane reste sous 1 ms dans les 21 mesures avec lectures. Le 95ᵉ centile dépasse parfois 1 ms. Il atteint 1,96 ms avec les lectures et 2,25 ms pour une mesure de la passe seule. Ces séries successives incluent les interruptions de l’ordonnanceur. Leurs écarts ne mesurent donc pas à eux seuls le coût d’une lecture. Le banc exclut l’obtention de la carte, le rendu normal et sa production GX, l’assemblage de l’atlas, le GPU et Android. Il ne garantit aucune cadence sur appareil.

## Tests reproductibles et limites

Depuis la racine du dépôt, ces commandes utilisent uniquement des entrées synthétiques.

```powershell
cargo test --locked --offline -p sky-nds --lib video::presentation::map_layer::tests
cargo test --locked --offline --release -p sky-nds --lib video::presentation::map_layer::tests
```

Les [six tests](../../crates/sky-nds/src/video/presentation/map_layer/tests.rs) passent dans les deux profils. La comparaison de deux rendus normaux sur dix-huit configurations vérifie les 884 736 positions, avec trois états du repère et six phases de transparence. Le premier rendu est conservé intégralement, propriétaires inclus. Le second retire seulement la tuile de carte et le repère éventuel, en gardant un texte synthétique sur BG1 immédiatement en dessous. Un essai place l’objet numéro 127 derrière le repère à l’angle inférieur droit, traversé par la limite d’un polygone translucide. Un autre compare directement les deux calculs sur des combinaisons de priorités, de défilement, de transparence et d’objets superposés.

Le refus couvre les profils inconnus, les tuiles de repère incohérentes, la mauvaise position, un autre objet de premier plan, une carte vide, la perte de provenance, une divergence de couleur et une modification tardive de GX. Un transfert de mémoire vidéo après balayage conserve la preuve de la trame déjà visible. L’image suivante exige sa propre preuve.

Un changement du fond pendant le balayage, masqué exactement par les seuls pixels opaques de la carte, resterait indétectable par comparaison des voisins visibles. Le banc ne démontre ni l’absence de tels changements dans tous les étages ni la disponibilité simultanée des deux surfaces Android. Les relevés réels, leurs pixels et les scripts qui les lisent restent privés.

---

## TLDR

- Le calcul rétablit les 29 782 pixels vérifiés sur les 99 cartes A du banc. Le voile et les personnages retrouvent leur place.
- Les 236 autres trames complètes gardent leur image. Un profil non reconnu ou une seule incohérence annule le retrait.
- Les sorties de référence restent intactes. Le coût sur la Thor et la présentation physique des deux écrans restent à mesurer.
