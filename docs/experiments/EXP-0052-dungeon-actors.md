# EXP-0052 · Acteurs et ombres aux bords du donjon

**VERIFIED sur 343 vues C2SP, Windows x64, 27 décembre 2026.** Un acteur disparaissait pendant deux images en entrant à droite. Sur chaque image, le [compositeur](../../crates/sky-nds/src/video/presentation/sprites/dungeon.rs) retrouve 258 pixels logiques de corps et d’ombre. Tous ont la couleur que montre ensuite le jeu dans le cadre natif.

## Ce qui distingue une pose d’un résidu

Les [entités](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L702-L733), [règles de visibilité](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L636-L684), [ombres](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L5361-L5380), [contrôles d’animation](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L8-L79) et [images WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L15-L131) documentés par pmdsky-debug, révision `bc253325`, donnent les points de départ. [GBATEK](https://problemkaputt.de/gbatek.htm#dsvideobgmodescontrol) décrit les modes vidéo. Consultation le 27 décembre 2026. Les correspondances suivantes sont des observations locales. Aucun code ni contenu externe repris.

| Vue locale | État observé | Décision |
|---|---|---|
| 05893 | Contrôle d’animation périmé | Refuser |
| 05894 | La RAM anticipe déjà la pose. Ombre et palette manquent à l’affichage | Refuser |
| 05895 | Corps écarté de la liste vidéo, ombre présente, texture exacte et 15 couleurs conformes | Compléter la marge |
| 05896 | La RAM prépare le pas suivant. L’ancienne ombre et les mêmes pixels restent actifs | Conserver la position attestée par l’affichage |
| 05897 | Corps et ombre apparaissent dans le champ, 48 pixels plus à gauche | Reprendre les commandes du jeu |

Le [lecteur](../../crates/sky-nds/src/world/dungeon/actors/edges.rs) recoupe les listes d’entités, la case occupée, l’état de visibilité, la caméra, l’animation et les commandes vidéo OAM. Il refuse les listes saturées, les états masqués, les allocations concurrentes et les fragments ambigus. Pour un corps entièrement hors cadre, il vérifie aussi le chef, la proximité dans une limite de six cases sur cinq, la ressource active, chaque octet de la texture, les zones transparentes et la palette. Le mode à huit bits utilise la palette étendue et déploie les demi-octets dans l’ordre bas puis haut.

Le [masque du terrain](EXP-0034-dungeon.md) s’applique à chaque pixel supplémentaire. En étage sombre, l’acteur doit appartenir à la pièce visible. Le seul cas accepté avant découverte sur la carte exige un couloir naturellement éclairé, une ombre déjà commandée sans ambiguïté et un acteur effectivement à portée de vue. Les drapeaux de la carte restent intacts. Une position en mémoire ou un marqueur seul ne suffit jamais.

## Course et poses composées

La [lecture de la course](../../crates/sky-nds/src/world/dungeon/actors/edges/sprint.rs) se cale sur les commandes et les pixels réellement chargés. Pour le corps absent pendant un décalage, elle exige aussi la position précédente, l’identifiant d’animation précédent et le groupe suivant déjà préparé. Aucune image antérieure n’est conservée pour combler les manques. La vue 05522 combine la fin d’un pas de deux pixels et une case de 24 pixels. Les décalages entre corps et ombre se vérifient dans les groupes d’animation actifs.

Sur 16 vues de course dont huit décalages en attente, 70 corps et 70 ombres sont associés. La vue 04144 demande deux éléments pour le même corps. Sur 23 [poses doubles](../../crates/sky-nds/src/world/dungeon/actors/edges/split.rs) observées, les deux commandes adjacentes de 16 × 32 et 8 × 32, leurs textures et l’ombre concordent. Ce format reste limité aux trois commandes effectivement présentes à l’intérieur du panneau.

L’identité du corps contient la génération, l’apparence et l’allocation. L’ombre ajoute le bit 62. Le deuxième élément ajoute le bit 5, libre dans cette allocation paire à huit bits. Les pixels centraux proviennent toujours de leur propriétaire vidéo. Les ajouts en marge occupent des emplacements libres du compositeur, sans écriture dans la mémoire du jeu ni allocation dynamique par acteur.

## Comparaisons et limites

Deux passages du banc privé utilisent les mêmes relevés graphiques filtrés. Le témoin invalide uniquement le nombre de commandes groupées dans son tampon de lecture. En fin de pas, les 192 lignes vidéo sont recomposées et chaque pixel du centre est comparé au panneau natif recomposé. Sur 343 vues à 1 920 × 1 080, **0 écart sur 421 478 400 pixels centraux**. Entre les deux passages, **12 900 pixels changent sur 711 244 800**, tous dans le masque attendu des deux vues. Aucune donnée privée n’accompagne ce rapport.

Pour les deux vues corrigées, un contrôle distinct compare le résultat au panneau original enregistré à la vue 05897 après translation. Le masque réunit 222 pixels de corps et 64 d’ombre dont 28 recouverts. Aucun écart de couleur et aucun changement ailleurs aux cinq tailles testées.

| Sortie | Échelle entière | Pixels corrigés par vue |
|---|---:|---:|
| 1 280 × 720 | 3 | 2 322 |
| 1 920 × 1 080 | 5 | 6 450 |
| 3 440 × 1 440 | 7 | 12 642 |
| 3 840 × 2 160 | 10 | 25 800 |
| 5 120 × 2 160 | 10 | 25 800 |

**Coût isolé.** Rust 1.100.1 optimisé, 20 vues, 101 lots de 32 appels à `edge_pairs` par vue, premier lot écarté. Médiane par appel de 0,81 à 0,98 µs sur quatre témoins hors course et de 13,84 à 17,52 µs sur les huit décalages en attente. Sur les 20 vues, les pires P95 et P99 des moyennes de lots atteignent 17,73 et 24,28 µs. Les lectures utilisent des tableaux déjà décodés. Les coûts du bus, de la composition, de l’interpolation et de Thor restent à mesurer séparément.

**Reproduction sans jeu.** Les [huit tests de lecture](../../crates/sky-nds/src/world/dungeon/actors/edges/tests.rs) et les deux tests du compositeur emploient des scènes fabriquées. Ils couvrent notamment les textures périmées, les collisions, les décalages, les poses doubles retournées et les priorités. Les comparaisons du corpus privé demandent des relevés équivalents.

```powershell
cargo +1.100.1 test -p sky-nds --lib --release --locked --offline
cargo +1.100.1 clippy -p sky-nds --tests --release --locked --offline -- -D warnings
```

---

## TLDR

- Le corps et son ombre réapparaissent sur les deux vues qualifiées. Le cadre d’origine reste exact en fin de pas.
- Les poses ambiguës restent écartées. Les effets de combat et la fluidité sur console demandent leurs propres contrôles.
