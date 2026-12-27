# EXP-0072 · Objets connus au-delà de la dernière commande

27 décembre 2026, C2SP, Windows x64, Rust 1.100.1 optimisé. [EXP-0057](EXP-0057-effects.md) complète des commandes matérielles existantes. Pendant la course, un objet à gauche disparaît de la liste des sprites alors qu’il reste dans le champ élargi. Le jeu le place à X = −24 en f05894. En f05895 sa case se trouve à X = −48 et sa commande disparaît. Le second objet suit en f05897.

## Qualification

Le [lecteur](../../crates/sky-nds/src/world/dungeon/items.rs) recoupe la case, sa découverte, la ligne de vue, les pointeurs, la position fixe de l’entité et sa fiche. Les [indicateurs de visibilité](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L844-L909) distinguent lumière naturelle, révélation artificielle et information sur la carte. La [routine d’affichage des objets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L10648-L10661) dépend aussi de l’état du personnage visé. Ces sources ont guidé les contrôles. Aucune ressource externe n’est utilisée.

- Un des trois profils connus doit avoir été soumis entièrement dans le rectangle natif, hors course, hors grille et sans fondu. Le [témoin](../../crates/sky-nds/src/video/presentation/sprites/effects/floor.rs) conserve l’identité et une empreinte SHA-256 des six octets de fiche, des 256 octets de texture et des 512 octets de palette. Aucun pixel précédent ne sert au rendu. Les trois ensembles observés restent identiques sur 360 vues chacun.
- Le [contrôle de case](../../crates/sky-nds/src/world/dungeon/items/witness.rs) retrouve la position à partir de la case effectivement occupée et de la caméra affichée. La ressource doit correspondre octet pour octet par son empreinte. Seul le côté gauche, de X = −128 à −33 pour Y de −32 à 216, peut prolonger un objet sans commande. Une allocation concurrente, un recouvrement potentiel, une pièce masquée ou une liste de commandes incohérente bloquent le dessin.
- La lumière doit être naturelle et la case déjà visitée. En mode grille, les tuiles BG2 au-dessus de l’objet doivent être vierges. La priorité 3 est conservée. Le moteur réserve uniquement un emplacement libre de présentation dans le suffixe désactivé et relit les couleurs et les pixels courants. Le masque du décor s’applique à chaque pixel.
- La preuve de ressource est liée à l’étage, au bloc de scène et à une progression monotone. Une réinitialisation de la présentation l’efface. Hors changement de caméra en attente, elle peut survivre à une absence d’échantillon, puisque le lien complet avec la case et les données actuelles est revérifié. Pendant le décalage d’un sprint, il faut en plus le même emplacement effectivement utilisé à l’image immédiatement précédente. Cette condition rétablit f05896.
- Les commandes matérielles de f05518 à f05522 montrent les ordonnées −32, −30, −28 et −26. Leur lecture accepte désormais cet intervalle après vérification de la case. Les ordonnées 192 à 216 restent en bas. Les deux intervalles ne se recouvrent pas après réduction sur huit bits.

## Mesures

Le banc privé lit 909 relevés graphiques. Il reconnaît 493 donjons et 379 scènes au sol. Le contrôle détaillé porte sur les 361 vues de donjon du trajet où les objets restent chargés. Pour le passage témoin, l’historique est effacé à chaque vue. Sur les cinq vues du bord supérieur, seule la désactivation de l’objet concerné dans le tampon privé reproduit son rejet antérieur. Aucune modification des relevés.

Un second calcul décode les tuiles de 8 × 8 et la palette, applique les coordonnées de la case, la découpe et l’échelle. Il concorde avec les **27 746 pixels** attribués à ces objets par les images natives disponibles hors fondu. Les 237 écarts d’un premier contrôle venaient tous de f02918, pendant une transition de luminosité. Cette vue n’autorise pas de témoin.

| Sortie | Vues modifiées | Dont grille | Pixels physiques rétablis | Pixels centraux vérifiés |
|---|---:|---:|---:|---:|
| 1 280 × 720 | 142 | 30 | 65 907 | 159 694 848 |
| 1 920 × 1 080 | 22 | 18 | 52 525 | 443 596 800 |
| 1 573 × 1 027 | 0 | 0 | 0 | 443 596 800 |
| 3 440 × 1 440 | 137 | 30 | 911 848 | 869 449 728 |
| 3 840 × 2 160 | 22 | 18 | 210 100 | 1 774 387 200 |
| 5 120 × 2 160 | 137 | 30 | 2 555 200 | 1 774 387 200 |

Sur 2 166 présentations en fin de pas, **zéro écart** entre le centre et le balayage logiciel du même essai, et zéro écart entre la surface complète et le témoin complété par le calcul indépendant. Le banc désactive la personnalisation des acteurs. Au plus large, 272 apparitions hors cadre comptent pour 25 552 pixels logiques. La surface 1 573 × 1 027 ne montre pas ces positions.

Sur les vues f05897, f06585 et f06746, la préparation complète sur PC prend respectivement 709, 597 et 600 µs en médiane sans témoin, puis 719, 603 et 606 µs avec témoins. Le banc alterne les deux modes sur 51 lots de 16 appels, premier lot écarté, sans balayage ni composition finale chronométrés. Les coûts sur Thor et les phases intermédiaires restent à mesurer.

## Refus et reproduction

Les essais privés sur copies de tampons en mémoire rejettent notamment la modification de la case, de la visibilité, du pointeur, de l’étage, de la fiche, de la texture, d’une couleur inutilisée, de la grille ou de l’allocation. L’absence de témoin, une rupture explicite, le décalage sans image contiguë et la liste déchirée de f05901 n’autorisent aucun ajout. Les [tests de fiche](../../crates/sky-nds/src/world/dungeon/items.rs) et de [rendu](../../crates/sky-nds/src/video/presentation/sprites/effects/floor/tests.rs) utilisent des données synthétiques.

```powershell
cargo test -p sky-nds --lib --release --locked --offline world::dungeon::items
cargo test -p sky-nds --lib --release --locked --offline video::presentation::sprites::effects
```

Aucun changement des autres effets. Les particules de f28146 et f28147 à l’ordonnée matérielle 194 peuvent provenir du haut après rebouclage. Les afficher en bas serait arbitraire. Les objets de f05173 et f05174 restent exclus lors de la divergence des listes. Sans observation préalable au même étage, une commande manquante reste absente.

---

## TLDR

- Les objets de deux cases déjà connues restent visibles à gauche sur le trajet vérifié, y compris derrière une grille transparente.
- Les 5 465 112 576 pixels centraux contrôlés restent identiques. Les cases inconnues, les commandes ambiguës et les autres bords restent protégés.
