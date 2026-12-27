# EXP-0070 · Isoler les indicateurs quand la carte et le voile partagent l’écran A

**Vérifié en lecture locale sur Windows x64, C2SP européen révision 0, le 27 décembre 2026.** Les [couches de présentation](../../crates/sky-nds/src/video/presentation/layers.rs) récupèrent le bandeau dans les 73 relevés du premier parcours. Les 227 acceptations et les trois refus de l’autre parcours sont inchangés. Le contrôle porte sur les données qui autorisent l’ancrage. Il ne mesure pas l’affichage physique de la Thor.

## Cause et correction

La [règle initiale](EXP-0058-hud.md) exigeait deux lignes sans pixel GX sous les huit lignes du bandeau. GX désigne ici le résultat du moteur 3D envoyé au premier plan de fond BG0 de A. La [description du matériel](https://mgba-emu.github.io/gbatek/#ds-3d-final-2d-output) explique son défilement horizontal, sa priorité et son alpha. Les [compteurs du jeu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L923-L947) restent contrôlés séparément par le [lecteur d’équipe](EXP-0039-party.md). La forme du voile et ses valeurs ci-dessous proviennent des relevés locaux.

Les deux cas de départ ont les mêmes registres de priorité, de mélange et de luminosité. Sur le premier, la carte visible sur BG1 commence à y = 8. Un voile translucide du décor utilise aussi BG0. Ses 25 puis 24 pixels visibles aux lignes 8 et 9 faisaient refuser le bandeau entier. Sur l’autre parcours, aucune contribution de BG0 n’atteint ces deux lignes.

| Observation | Avec carte sur A | Avec carte sur B |
| --- | ---: | ---: |
| Pixels opaques du bandeau dans les lignes 0 à 7 | 773 | 999 |
| Pixels de voile dans ces mêmes lignes | 226 | 0 |
| Étendue horizontale de la jauge, bornes incluses | 144 à 175 | 144 à 201 |
| Début du voile sur les huit lignes | 224 à 231 | Aucun |

Le [masque](../../crates/sky-nds/src/video/presentation/layers.rs) contient un bit pour chacun des 2 048 pixels des huit lignes, soit 256 octets sans allocation par image. Il expire avec les autres plans. Le lecteur vérifie que BG0 n’a pas défilé. Seuls les pixels de propriétaire GX, d’alpha 31, dont la couleur affichée concorde avec le raster 3D, sont candidats au déplacement. Les huit lignes et les trois sections doivent être représentées. Les huit premières colonnes ne peuvent contenir aucun candidat. Un pixel extérieur à GX doit avoir le même propriétaire et la même couleur que lors du second calcul du fond et des objets.

Un voile exige du noir en RVB555 et un alpha de 16. Chaque voile visible de la bande doit reproduire exactement la couleur du [compositeur](../../crates/sky-nds/src/video/compositor.rs) sur ce fond. Pour une composante de cinq bits, le [mélange vérifié dans ce moteur](../../crates/sky-nds/src/video/geometry.rs) donne la partie entière de `15 × composante / 32`. Ce critère reste applicable si la couleur finale est égale à celle du fond. Les deux lignes de garde sont alors lues dans le raster GX lui-même, y compris derrière les pixels de carte prioritaires.

La jauge doit former un rectangle plein sur les huit lignes à partir de x = 144 en présence de voile. Deux configurations sont admises.

- **Voile à droite.** Il finit au bord droit de chacune des dix lignes. Au moins une colonne sans voile le sépare de la jauge. Le fond et les objets derrière les caractères conservent leurs couleurs et propriétaires.
- **Voile intégral.** Les huit lignes appartiennent entièrement à GX. Tout interstice entre les pixels opaques contient le voile et les deux lignes de garde en sont entièrement couvertes. Le lecteur réapplique alors le mélange sous les caractères, avec propriétaire GX. La présentation évite ainsi de comparer ces pixels assombris au sol éclairé.

Le [placement des plans](../../crates/sky-nds/src/video/presentation.rs) consulte ce masque avant de détacher un pixel. Les autres pixels conservent leur emplacement. Le chemin de référence garde la bande aux coordonnées natives. Seul l’hôte adaptatif peut la déplacer. Si une vérification échoue, l’image conserve son bandeau intégré. Le refus de projeter une fenêtre reste indépendant du succès de l’ancrage.

## Expérience et résultats

Le banc privé lit les données filtrées d’une même image. Il fournit au code Rust les registres, les fonds, les objets, les palettes, les propriétaires du rendu, les pixels de l’écran A et le résultat GX par pixel avant le mélange 2D. Il recalcule les huit lignes sous les indicateurs avec les plans de priorité 2 et 3. Il compare le masque à la présence simultanée d’un pixel GX visible et d’un alpha de 31 dans la bande. Il confronte également chaque pixel restauré à un deuxième calcul du fond, avec réduction arithmétique indépendante des composantes dans le cas du voile intégral.

| Série | Relevés | Ancrages avant | Ancrages après | Pixels sélectionnés après |
| --- | ---: | ---: | ---: | ---: |
| Premier parcours, voile intégral | 46 | 0 | 46 | 35 558 |
| Premier parcours, voile à droite | 27 | 0 | 27 | 20 871 |
| Second parcours, hors transition | 227 | 227 | 227 | 224 842 |
| Début de l’autre étage | 3 | 0 | 0 | 0 |
| Total | 303 | 227 | 300 | 281 271 |

Les 300 masques acceptés concordent sur 14 745 600 positions vérifiées, y compris hors bande. Les couleurs et propriétaires des 281 271 pixels restaurés concordent selon le protocole précédent. La [carte sur A](EXP-0039-party.md) est validée séparément sur 72 des 73 vues du premier parcours. Un instant sans carte garde ses indicateurs. Les 227 vues du second parcours comprennent les changements de membre. Les trois refus ont lieu à l’entrée d’étage. Deux présentent déjà des pixels opaques de bandeau pendant la transition.

Le banc optimisé avec Rust 1.100.1 chronomètre 400 lots de 16 appels successifs à `clear`, `prepare_hud` et `finish` sur trois états fixes. La médiane par appel combiné vaut 28,2 µs avec voile intégral, 25,9 µs avec voile à droite et 24,0 µs sans voile. Les 95ᵉ centiles des moyennes de lot sont respectivement de 50,3, 48,4 et 44,4 µs. Ces valeurs incluent la reprise du fond et le contrôle du masque, avec lecture d’un tableau GX prélevé. Elles excluent la production de ce tableau, la préparation des fenêtres, l’assemblage de l’atlas, le GPU et Android. Elles ne donnent donc ni le coût marginal du correctif ni un budget matériel garanti.

## Tests reproductibles et limites

Lancer depuis la racine du dépôt sous Windows.

```powershell
cargo test --locked --offline -p sky-nds --lib video::presentation::layers::tests
```

Les [quinze tests des couches](../../crates/sky-nds/src/video/presentation/layers/tests.rs) passent, ainsi que les 41 tests de présentation qui les incluent. Un cas synthétique dessine la même scène deux fois avec le moteur GX, en retirant seulement les trois rectangles opaques au second passage. Un objet traverse le bandeau et une tuile de BG1 masque une partie de la première ligne de garde. Les couleurs et propriétaires sont identiques à cette seconde scène après séparation sur les 49 152 positions de chacune des trois configurations. Les tampons de l’image native observée ne changent pas.

Les contrôles négatifs comprennent une autre teinte de voile, un alpha différent, une couleur opaque incohérente, un trou dans la jauge, une ligne de garde incomplète, un bord touchant ou traversant les chiffres, un défilement et une modification tardive d’un pixel. Chaque cas conserve la présentation native du bandeau.

Sur des données réelles, un pixel sous un glyphe entièrement opaque demeure invisible dans le raster. La continuité du voile est donc une hypothèse bornée par les deux profils mesurés. La double scène synthétique la vérifie directement pour les configurations construites. Un autre effet opaque qui recouvrirait exactement une partie des caractères pourrait échapper à la détection. Les voiles à gauche, coupés ou teintés ne sont pas qualifiés. Les relevés personnels et les outils qui les lisent restent hors du dépôt.

---

## TLDR

- Le bandeau est isolé sur les 73 vues du premier parcours et les 227 vues déjà reconnues du second.
- Les caractères et la jauge se déplacent seuls. L’ombre conserve sa place et le mode de référence garde ses pixels.
- Les trois images d’entrée d’étage restent exclues. Une forme de voile non reconnue laisse le bandeau à son emplacement natif.
