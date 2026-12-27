# EXP-0057 · Raccorder les objets et les effets aux bords du donjon

**VERIFIED sur les témoins locaux C2SP révision 0, Windows x86-64, 27 décembre 2026.** Sur 365 vues de donjon à 1 920 × 1 080, 68 montrent désormais des pixels d’objets au sol dans les marges et deux montrent la suite d’une particule. Les 1 897 pixels source ajoutés concordent avec un second calcul. Les impacts de combat ont été vus au centre. Leur passage au bord reste une expérience par translation.

## Retrouver la position effectivement affichée

**DOCUMENTED.** Les [champs d’une entité et les 64 pointeurs d’objets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L702-L757) et les [attributs matériels des sprites](https://mgba-emu.github.io/gbatek/#obj-attribute-1-rw) donnent les structures à vérifier. Les conditions d’acceptation, les coordonnées et les comptes de pixels ci-dessous viennent des essais locaux. Aucun dessin, programme externe, relevé de mémoire ou élément de partie n’est intégré au dépôt.

**VERIFIED.** La liste matérielle des sprites, ou OAM, et la liste préparée doivent être cohérentes. Le [lecteur](../../crates/sky-nds/src/world/dungeon/items.rs) exige un préfixe actif de 2 à 111 entrées, une fin entièrement désactivée et les adresses de destination attendues. Hors course en attente, il compare les trois attributs de chaque entrée. Pendant le [décalage de caméra](EXP-0055-scroll.md), il vérifie la commande suivante des objets identifiés en tenant compte du déplacement. Un objet déjà sorti de la plage de soumission suivante doit en être absent. Seules les commandes matérielles actuelles peuvent fournir une position.

Pour les trois descripteurs de 16 × 16 qualifiés, le coin supérieur gauche est à quatre pixels du coin de la case de 24 × 24. Le lecteur recoupe le pointeur de la case, la table d’objets, l’entité, sa position fixe, son état visible et son enregistrement. La case doit être connue et en vue. Les pixels extérieurs doivent rester en lumière. La plage acceptée va de −24 à 280 sur X et de −24 à 216 sur Y. Une ordonnée brute de 192 correspond bien au bord inférieur dans les témoins. Une soustraction systématique de 256 la placerait à tort en haut.

Au pas 4 144, le premier objet est à (48, 0) en position matérielle, alors que la liste suivante porte déjà (48, −24). Au pas 4 145, sa place dans l’OAM passe de 6 à 5. La clé de suivi conserve la case, le numéro d’entité et le descripteur dans le même étage. Les positions aux phases 0, ½ et 1 sont donc 0, −12 et −24 sur Y. Les deux autres objets passent de 120 à 96 et de 144 à 120. Au pas 5 891, le déplacement de 48 à 24 sur X reste continu pour l’objet à Y = 192.

## Effets, priorité et lumière

Le [rendu](../../crates/sky-nds/src/video/presentation/sprites/effects.rs) vérifie la forme, le mode, la priorité 3, la palette étendue, les nombres de pixels opaques et d’indices utilisés. Ces nombres constituent des contrôles de cohérence. Des dessins différents peuvent les partager. Le moteur exige aussi une commande unique, la configuration vidéo observée et un groupe compatible. Il prélève les couleurs et les pixels dans les banques de la trame courante. Il ne génère aucune pose.

- Les pas 6 142 et 6 204 montrent cinq corps et cinq ombres. Aucun impact matériel ne traverse le bord. Les chiffres de dégâts et les repères ne sont pas étendus.
- Les pas 6 105–6 113 et 6 193–6 201 donnent chacun quatre phases d’impact. Les paires opposées d’un même groupe doivent partager un centre déduit des coordonnées. Les 76 commandes totalisent 2 344 pixels opaques. Le masque attribue 2 341 pixels à leur sprite et leurs couleurs concordent toutes. Un pixel passe sous le premier plan à chacun des pas 6 111, 6 112 et 6 113.
- Aux pas 28 142 et 28 143, une particule à Y = −6 garde 60 pixels opaques dans le cadre et 16 dehors. Quatre autres exemplaires sont présents. Les 60 pixels intérieurs sont sous le plan graphique A0. Parmi eux, 35 puis 28 correspondent à l’atténuation de chaque canal sur cinq bits par 15/32. Le haut de l’interface recouvre une partie de cette zone. Aux pas 28 140 et 28 144, deux exemplaires plus bas dans la pénombre confirment chacun 76 couleurs sur 76 à 15/32. La [lumière du décor](EXP-0034-dungeon.md) s’applique donc aussi à la bande extérieure.

Le moteur ne prolonge qu’une coupure sur un seul bord, avec de l’encre de chaque côté. Une particule doit avoir un exemplaire de même descripteur entièrement dans le cadre. Un impact doit aussi rester sur des cases connues. Le masque de priorité du décor, les sprites non classés qui peuvent passer devant et les [parties d’acteurs ajoutées hors champ](EXP-0052-dungeon-actors.md) peuvent bloquer l’extension. Les pièces retenues conservent leur indice OAM. La bande d’effet n’occupe jamais le centre. Sa clé alterne pour empêcher une interpolation entre deux effets sans identité établie.

## Mesures et portée

Le premier banc rejoue 343 vues du trajet de découverte et 22 du second trajet avec les banques vidéo et les palettes étendues disponibles. Deux exécutables locaux, avant et après le raccordement, comparent les sorties logicielles à la phase finale. Ce banc ne reconstitue pas les triangles du moteur 3D. Il compare chaque centre au balayage logiciel du même essai. Les écarts dans les marges sont comptés en pixels physiques après mise à l’échelle et découpe aux limites de la surface.

| Surface | Vues modifiées sur 365 | Pixels extérieurs modifiés | Écarts au centre |
|---|---:|---:|---:|
| 1 920 × 1 080 | 70 | 47 425 | 0 |
| 1 280 × 720 | 70 | 60 228 | 0 |
| 1 573 × 1 027 | 15 | 20 450 | 0 |
| 1 024 × 600 | 14 | 4 644 | 0 |
| 960 × 432 | 70 | 7 588 | 0 |

Les cinq dimensions totalisent 1 825 présentations et 1 291 714 560 comparaisons de pixels centraux. À 1 920 × 1 080, un calcul séparé décode les tuiles 8 × 8, les indices de palette, les coordonnées, le voile et la découpe des vues modifiées. Les 1 865 pixels source d’objets et les 32 de particules concordent, sans manque sur ces vues. L’échelle de cinq multiplie ce total par 25.

Le deuxième banc fournit directement au compositeur l’image native complète et son masque de provenance, sans séparation de l’interface. Les 229 + 11 couples complets disponibles incluent 37 des 70 vues modifiées. Les 294 912 000 pixels physiques des centres à 1 920 × 1 080 concordent. Les 125 autres vues ne disposent pas de ce contrôle complet.

**EXPERIMENTAL.** Pour éprouver un impact au bord gauche, un troisième essai translate à X = 4 les coordonnées des 18 groupes observés dans la liste préparée et l’OAM du banc, uniquement en mémoire. Les 32 bandes admissibles donnent 308 pixels conformes au décodeur indépendant. Les 150 pixels de pièces sans encre intérieure restent exclus. Ce contrôle géométrique ne démontre ni l’émission effective d’un impact à cet endroit par le jeu, ni sa couverture sur tous les étages.

## Reproduction publique

Les huit tests synthétiques utilisent des champs et motifs arbitraires. Ils couvrent les bornes, liens périmés, trous dans la liste, priorité, lumière, quatre directions de coupe, conflit avec un acteur, capacité de l’atlas et interpolation pendant un changement d’indice. Les commandes suivantes fonctionnent sans partie. Le banc sur données filtrées reste local.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline world::dungeon::items
cargo +1.100.1 test -p sky-nds --lib --locked --offline video::presentation::sprites::effects
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release
cargo +1.100.1 clippy -p sky-nds --lib --tests --release --locked --offline -- -D warnings
```

Les 309 tests de la bibliothèque passent en modes normal et optimisé. Clippy strict et le formatage passent sur ce lot. Le coût sur console, les autres familles d’effets, les coins et les commandes absentes de l’OAM restent hors mesure.

---

## TLDR

- Trois types d’objets suivent désormais leur case jusque dans les marges, y compris au sprint.
- Une particule réellement coupée se prolonge avec la luminosité du décor. Les centres des 240 images complètes restent exacts.
- Les impacts ont passé un essai de déplacement contrôlé. Il reste à observer un combat réel au bord.
