# EXP-0084 · Objets posés aux quatre bords du donjon

**VERIFIED, C2SP, Windows x64, 27 décembre 2026.** Les 28 vues réelles où l’objet 8 quitte le haut du cadre retrouvent chacune ses 86 pixels aux formats 504 × 360 et 480 × 320. Les objets déjà suivis à gauche gardent leur position. Les contrôles de droite, du bas et des angles reposent sur des déplacements de caméra en terrain d’essai.

## Objet 122 et case inconnue

Le diagnostic local du parcours recense 966 commandes de l’objet 122 entre f01189 et f02155. Les dix relevés graphiques où la commande est accessible confirment 91 pixels opaques et cinq indices non transparents, dont un noir. Les 416 pixels affectés à cette commande par le balayage natif concordent avec la texture et la palette. La case porte pourtant le drapeau de découverte 0. En f01206 et f02150, seuls onze pixels appartiennent à cette commande sur le panneau natif.

La [fiche d’objet](../../crates/sky-nds/src/world/dungeon/items.rs) doit maintenant correspondre à la [commande graphique](../../crates/sky-nds/src/video/presentation/sprites/effects.rs). Les quatre correspondances observées sont locales à la configuration testée. Le code laisse intact le traitement du relief et garde les pixels natifs d’une case inconnue dans le panneau. Le profil 122 ne gagne aucune autorisation de prolongement sur son trajet réel.

| Objet | Attribut 2 | Pixels opaques | Indices non transparents |
|---:|---|---:|---:|
| 8 | `0xbd12` | 86 | 5 |
| 99 | `0x1d28` | 136 | 11 |
| 122 | `0x6d32` | 91 | 5 |
| 183 | `0x3d1c` | 126 | 5 |

## Décision pour une commande absente

- La [preuve d’affichage préalable](EXP-0072-items.md) reste obligatoire. La [table des quatre témoins](../../crates/sky-nds/src/video/presentation/sprites/effects/floor.rs) ne conserve aucun pixel. La disparition d’une entité, une fiche incompatible ou la perte du lien avec sa case effacent son témoin dès la préparation de la vue, y compris si le fondu ou la liste matérielle empêchent le dessin.
- Les [entités](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L701-L735) donnent une position absolue. Les [coordonnées des commandes OBJ](https://mgba-emu.github.io/gbatek/#obj-attribute-0-rw) rebouclent. Consultation le 27 décembre 2026. La [relecture](../../crates/sky-nds/src/world/dungeon/items/witness.rs) calcule donc le coin supérieur gauche à partir de la case et de la caméra affichée. Une ordonnée de −48 ne devient pas 208.
- Le diagnostic montre des commandes jusqu’à X = 286 et Y = −32. Pour tenir compte de cette marge, aucune commande absente n’est ajoutée lorsque X est entre −32 et 287 et Y entre −32 et 223, bornes incluses. Hors décalage de caméra en attente, l’absence d’une commande dans ce rectangle retire aussi la preuve précédente.
- Au-delà, la case découverte et éclairée, l’identité, la fiche complète, la signature des pixels et de la palette, les allocations et la visibilité restent nécessaires. Le cadre élargi limite le dessin. Une grille opaque, une collision ou une liste incohérente le bloquent. Si la caméra est en attente, la règle de continuité stricte reste celle d’EXP-0072.

## Contrôles

Le banc privé lit 554 vues de donjon, dont 31 du trajet de l’objet 122. Il répète cinq formats sans éclairage ajouté. Une lecture séparée des indices de tuiles 8 × 8 et de la palette vérifie les couleurs. Les 32 283 pixels attribués aux quatre profils par les relevés natifs concordent hors fondu.

| Sortie | Vues gagnant des pixels | Pixels logiques supplémentaires en haut |
|---|---:|---:|
| 504 × 360 | 28 | 2 408 |
| 480 × 320 | 28 | 2 408 |
| 1 280 × 720 | 2 | 34 |
| 1 920 × 1 080 | 0 | 0 |
| 5 120 × 2 160 | 0 | 0 |

La bande verticale disponible dépend du facteur entier d’agrandissement. Le haut est continu de f05516 à f05522 et la gauche de f05894 à f05897 au format 504 × 360. Aucun pixel d’objet antérieur perdu. Aucune commande ajoutée dans les 175 observations de cases inconnues, tous formats confondus. Sur les 2 770 présentations, les 136 151 040 pixels centraux recomposés restent égaux à ceux du balayage logiciel du même essai.

Le second banc utilise une salle fictive entièrement découverte, distincte des cartes réelles. Il y place chaque profil, y compris le 122, d’abord sous une commande intérieure puis à cinq distances sur chaque bord et chaque angle. Le chef, la caméra, les cases, les listes et le fond défilant sont recalés ensemble. Les 160 déplacements restituent **17 560 pixels sur 17 560**, sans couleur erronée ni ajout. Les 15 728 640 comparaisons centrales, préparation intérieure comprise, donnent zéro écart.

Sur chaque orientation et chaque profil, 17 scénarios négatifs et 13 retours à l’état initial sans nouvelle commande intérieure donnent **960 refus sur 960**. Ils couvrent entre autres le ramassage, l’effacement d’une case, la réutilisation d’un emplacement, une fausse position, une allocation partagée et la rupture de la liste préparée. Les [tests du lecteur](../../crates/sky-nds/src/world/dungeon/items.rs) et du [compositeur](../../crates/sky-nds/src/video/presentation/sprites/effects/floor/tests.rs) utilisent des données synthétiques.

```powershell
cargo test -p sky-nds --lib --release --locked --offline world::dungeon::items
cargo test -p sky-nds --lib --release --locked --offline video::presentation::sprites::effects::floor
```

Aucun essai sur appareil. Les mesures ne couvrent pas les autres objets, une carte sans observation intérieure préalable ni les événements intervenus entre deux relevés.

---

## TLDR

- Les objets déjà vus et toujours présents peuvent rester visibles aux quatre bords. Le gain en haut est confirmé sur 28 vues du jeu.
- L’objet 122 garde ses pixels natifs. Sa case inconnue interdit d’en dévoiler davantage.
- Un objet ramassé ou remplacé perd sa preuve d’affichage. Les quatre côtés et les angles ont été contrôlés sur caméra déplacée.
