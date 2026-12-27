# EXP-0053 · Retour des personnages au bord du décor

**VERIFIED, C2SP révision 0, relecture locale sous Windows x86-64 le 27 décembre 2026.** Sur le chemin inverse de [l’expérience initiale](EXP-0043-edges.md), deux personnages au sol disparaissaient en pleine vue. La correction rétablit les corps et l’ombre attestée sur 76 vues consécutives. Elle concerne la marge gauche de la présentation élargie.

## Trois coupures distinctes

| Pas du trajet inverse | Observation | Décision |
|---|---|---|
| 10 306 → 10 307 | L’origine du corps de 32 × 32 passe de −64 à −65. Sa commande disparaît. Son ombre est encore soumise. | Vérifier le cycle d’animation entier. La pose longue de 40 pas appartient à une boucle de 53 pas. L’ancien test des multiples de 40 refusait le second tour. |
| 10 346 → 10 347 | Un corps de 32 × 16 sans ombre franchit la même limite. La première observation sans commande perdait une image. | Prendre le dernier corps soumis comme première observation de l’horloge, sans le dessiner deux fois. |
| 10 326 → 10 327 et 10 358 → 10 359 | Lorsque le **centre de l’acteur** passe de −64 à −65, le contrôle d’animation cesse d’avancer. Les positions dans le monde, poses et ressources restent en place. | Après un passage observé à −64, vérifier à chaque pas les données courantes et déduire la position écran de la caméra. Aucune animation de remplacement. |

La [description de l’acteur](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L397-L437), le [contrôle d’animation](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L8-L79) et les [champs WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L53-L133) documentent la structure des observations. Les [commandes de script](https://wiki.skytemple.org/List_of_Opcodes#0xd2_-_ResetOutputAttribute) prévoient notamment l’invisibilité, les clignotements, les ombres et un mode de rendu distant. Le lecteur ne change aucun bit. Une activation de l’ombre dans le script ne démontre pas à elle seule sa présence. Les [attributs OBJ](https://mgba-emu.github.io/gbatek/#obj-attribute-1-rw) rebouclent et ne suffisent pas non plus à identifier une position absolue. Ces références de structure ont guidé une implémentation indépendante. Les bornes d’admission et la chronologie viennent des observations locales.

## Conditions de visibilité

Le [lecteur](../../crates/sky-nds/src/world/ground/edges.rs) conserve les deux profils de la série initiale. Il vérifie la présence des deux membres de l’équipe, le mode de l’acteur, l’absence d’effet, les coordonnées, la commande d’animation active et son pointeur suivant. Il parcourt au plus huit poses avant le terminateur nul. Le compteur plus la durée restante doit indiquer la fin de la pose courante, décalée d’un nombre entier de boucles. L’index actif reste limité aux deux positions déjà étayées. Les phases brèves du premier cycle interviennent dans le calcul de la période, sans ouvrir de nouveau profil de dessin.

Les pixels de la ressource active, y compris les plages transparentes implicites, doivent correspondre à la mémoire vidéo courante. Même contrôle sur les quinze couleurs utilisables. Un personnage hors écran peut réserver des tuiles dont l’adresse de départ est plus basse et qui débordent sur celles du candidat. Le lecteur exclut aussi ce recouvrement. Une position écran périmée ne sert ici qu’à **refuser** une allocation ambiguë.

Pour conserver une pose lorsque son horloge s’arrête, le [compositeur](../../crates/sky-nds/src/video/presentation/sprites/edges.rs) exige un corps déjà visible au franchissement, puis des pas consécutifs sur la même carte avec une caméra compatible. Il contrôle l’identité, les quatre coordonnées de collision en précision fixe, la direction, l’espèce, l’horloge, la forme et les attributs de la pose. Le centre doit rester de −128 à −65, sur la même ligne de caméra, avec son contrôle resté exactement à −64. La position et tous les pixels sont relus. Aucun pixel précédent n’est mis en cache. Une pose isolée, un saut temporel, un changement de palette, une commande non reconnue ou une incohérence mettent fin à la continuité.

Pour un corps avec ombre, le passage doit avoir montré sa propre ombre. À chaque pas prolongé, une autre ombre soumise doit encore employer la même tuile, le même mode de couleur et la même priorité. Le corps et son ombre doivent tous deux donner des pixels visibles. Le rendu rejette une ambiguïté au lieu de choisir un ordre supposé entre personnages. Les deux pièces sont publiées ensemble dans des emplacements libres de la liste de présentation, aux indices de deux objets matériellement désactivés. Le corps gagne à priorité égale. Le rendu utilise le masque du décor, les couleurs OBJ courantes et le contrôle de luminosité existant. Les pièces ne peuvent atteindre le rectangle natif. Aucun accès en écriture à la mémoire du jeu ni à la liste matérielle OAM. Deux témoins fixes, un par profil, suffisent sans allocation à chaque pas.

## Résultats avant et après

Deux exécutables locaux relisent les mêmes états graphiques de début de pas. La référence a été compilée avant le changement. Les deux préparent la présentation, exécutent les 192 lignes et composent à phase entière. Le banc compare chaque pixel physique du centre à la sortie du moteur. Il compare les surfaces avant et après en tenant compte de la taille exacte de chaque bloc de mise à l’échelle entière, y compris les blocs coupés par les bords. La vérification indépendante des captures compare aussi les 49 152 pixels natifs à la sortie de référence de chaque pas.

Le trajet inverse compte 87 observations dont 76 corrigées, les pas 10 307 à 10 382 inclus. Les commandes supplémentaires s’arrêtent lors de la lacune suivante, au pas 10 389. Les 87 centres natifs concordent avec les captures. Sur cinq formats, les 1 278 590 976 comparaisons physiques du centre ne montrent aucun écart. Aucune différence en haut, en bas ou à droite du rectangle d’origine.

| Surface | Pixels modifiés à gauche | Pixels du centre contrôlés |
|---|---:|---:|
| 1 920 × 1 080 | 498 925 | 106 905 600 |
| 2 560 × 1 080 | 708 100 | 106 905 600 |
| 3 440 × 1 440 | 1 387 876 | 209 534 976 |
| 3 840 × 2 160 | 1 995 700 | 427 622 400 |
| 5 120 × 2 160 | 2 832 400 | 427 622 400 |

Un second témoin en 2 560 × 1 080 compare les rectangles de l’atlas à ceux des dernières poses équivalentes **effectivement soumises**. Chaque origine attendue doit avoir exactement un rectangle de même taille. Les 103 424 pixels concordent, transparence comprise.

| Pièce | Pas de référence | Poses comparées | Pixels contrôlés |
|---|---:|---:|---:|
| Corps de 32 × 32 | 10 306 | 76 | 77 824 |
| Ombre de 16 × 8 | 10 326 | 56 | 7 168 |
| Corps de 32 × 16, première pose | 10 346 | 3 | 1 536 |
| Corps de 32 × 16, seconde pose | 10 325 | 33 | 16 896 |

Les 283 autres vues élargies au sol en 1 920 × 1 080 donnent une présentation identique avant et après. Elles couvrent 175 vues de l’inventaire initial, 48 du trajet aller, 23 du sac, 27 de menus et 10 de la série d’exploration. Ces ensembles peuvent se recouper. Les 347 750 400 pixels physiques centraux concordent avec le moteur. Sur 126 de ces vues, la relecture des seules données filtrées ne reproduit pas tout le centre de la capture. La fidélité de ces 126 captures reste **UNKNOWN**.

## Coût et reproduction

Mesure indicative sur le poste hôte avec Rust 1.100.1 et optimisation `-O`, données en mémoire et entrées et sorties opaques à l’optimiseur. Après 2 000 appels de chauffe, médiane de 21 séries de 4 000 appels. Le lecteur de pose active prend 551 ns au pas 10 307. Au pas 10 359, il refuse en 28 ns et les deux lectures de poses conservées prennent 439 et 489 ns. Ces chiffres excluent la lecture des fichiers, le dessin, les transferts et l’affichage. Aucun chiffre sur l’autonomie ou la Thor physique.

Les [tests synthétiques](../../crates/sky-nds/src/world/ground/tests/edge.rs) couvrent le cycle variable, les données incohérentes, la dernière soumission, le retour vers le centre, le gel, les recouvrements, la disparition de l’ombre, la perte de continuité et la conservation des pixels du centre. Le banc privé ne distribue ni image ni état de jeu.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline
cargo +1.100.1 test -p sky-nds --lib --release --locked --offline
cargo +1.100.1 clippy -p sky-nds --lib --tests --release --locked --offline -- -D warnings
```

Les deux exécutions ont passé 285 tests chacune à la vérification du lot. Clippy passe. Les autres côtés, personnages jamais activés, phases à plusieurs fragments, cinématiques et effets ne gagnent aucune autorisation. Le comportement sur d’autres trajets et l’affichage physique restent à confirmer.

---

## TLDR

- Deux personnages et l’ombre observée restent visibles au retour sur le trajet testé.
- Le cadre d’origine reste identique aux cinq formats.
- Une pose périmée sans passage observé ou après interruption reste exclue.
