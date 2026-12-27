# EXP-0082 · Personnages de terrain aux quatre bords

**Vérifié en relecture graphique sur PC, C2SP révision 0.** Deux trajets montrent des commandes d’ombre encore actives alors que le jeu ne soumet plus le corps. Le nouveau traitement complète la droite et le bas. Le haut et les quatre coins sont couverts par des tests synthétiques. Les deux marches à gauche conservent les résultats de [l’EXP-0043](EXP-0043-edges.md) et de [l’EXP-0053](EXP-0053-ground-actors.md).

## Localiser la disparition

Le cadre natif mesure 256 × 192 pixels. L’origine d’une pièce était admise entre −64 inclus et 256 exclu en X, entre −64 inclus et 192 exclu en Y. Les ombres ont leurs propres origines et peuvent rester dans la liste matérielle des objets, appelée OAM. Le chemin précédent traitait déjà une exception à gauche. Un corps ou une ombre pouvait donc disparaître à la limite du cadre, même quand son dessin restait disponible dans la marge élargie.

| Trajet | Observation vérifiée |
| --- | --- |
| À droite, pas 10 941 | Centre en (301, 140), corps de 16 × 32 à (294, 114), ombre de 8 × 8 soumise en (298, 136). Les 256 octets du dessin et les 15 couleurs opaques correspondent à la mémoire vidéo courante. |
| À droite, pas 11 064 à 11 066 | Le centre passe par 318, 319 puis 320. La position du contrôle reste à 319 au dernier pas. La commande d’ombre disparaît à 320. Le rectangle de collision dans le monde, le dessin, les couleurs et la pose immobile restent identiques. |
| En bas, pas 48 980 et 48 990 | Deux corps réels franchissent successivement la limite. Leurs ombres sont encore soumises avec leur origine à Y = 196. Le traitement ordinaire du corps reste prioritaire. |
| En bas, pas 48 990 à 49 300 | 63 observations de corps absents, dont deux simultanés à partir de 49 000. Tous ont une ombre effectivement commandée. Chaque corps de 32 × 32 occupe 512 octets. Les coordonnées de phase sont signées. |

Le numéro de pas seul ne désigne pas une scène. La première série au pas 10 941 avait le même panneau supérieur mais un autre panneau inférieur et d’autres commandes. Elle est exclue du trajet droit. La série retenue concorde au même pas sur les deux panneaux, les registres, l’OAM, la palette et les mémoires du fond et des objets. Les deux repères 49 000 et 49 250 concordent aussi pour le trajet du bas.

## Règles d’admission

Le [lecteur](../../crates/sky-nds/src/world/ground/edges/submitted.rs) intervient uniquement sur une scène de terrain reconnue. Il exige un acteur actif distinct des deux membres de tête, une ombre unique dans la liste groupée actuelle et une copie de cette liste conforme à l’OAM. L’activation d’une ombre dans un script ne suffit pas. Les positions écran dérivent du centre de collision et de la caméra. Le centre doit être dans le corps et dans l’empreinte de l’ombre. Le lecteur vérifie l’espèce, la ressource active, la pièce unique, la phase en cours, la fin de séquence et la durée. Il rejette les modes invisibles, clignotants, translucides, les effets non reconnus et les contrôles périmés. Il compare les plages transparentes et opaques ainsi que les quinze couleurs utilisables. Une ombre vide ou une allocation attribuable à un autre corps invalide la déduction.

Le parcours d’animation accepte douze phases au maximum pour cette preuve avec ombre. Les anciennes bornes des profils de gauche et leurs contrôles sans ombre restent séparés. Les [champs d’acteur](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L381-L437), les [champs d’animation](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L8-L79) et les [bits de visibilité](https://wiki.skytemple.org/List_of_Opcodes#0xd2_-_ResetOutputAttribute) donnent des repères de structure. Les combinaisons admises et les passages de caméra viennent des observations locales.

Le [compositeur](../../crates/sky-nds/src/video/presentation/sprites/edges.rs) établit une seconde correspondance avec les entrées réellement attribuées à l’acteur. Il refuse un recouvrement ambigu, une collision de tuiles ou une commande pouvant reboucler dans le centre via les [coordonnées matérielles](https://mgba-emu.github.io/gbatek/#obj-attribute-1-rw). Un autre objet non reconnu ne peut être toléré que si son rectangle entier reste au centre et si son allocation est disjointe. Deux corps absents qui se chevauchent restent exclus, même si leurs ombres sont séparées.

Les pièces supplémentaires utilisent exclusivement des positions libres de la liste de présentation correspondant à des objets matériellement désactivés. Le corps passe devant sa propre ombre à priorité égale. Si un corps a déjà sa commande matérielle, le compositeur restaure seulement l’ombre coupée. Si seule la tête entre dans la marge, elle peut rester visible grâce à l’ombre vérifiée plus bas. Le masque de priorité du décor, la couleur et la transparence sont évalués à chaque pixel. L’OAM et la mémoire du jeu restent en lecture seule. La partie donjon, le brouillard, les effets et l’interface n’utilisent pas cette déduction.

## Maintien d’une pose immobile à droite

Le [témoin de droite](../../crates/sky-nds/src/video/presentation/sprites/ground_right.rs) concerne seulement un corps de 16 × 32 sur la première phase immobile et une ombre monochrome de 8 × 8. Le corps et l’ombre doivent avoir des pixels visibles sur la surface physique aux deux positions 318 puis 319. Une marge de préparation invisible ne suffit pas. À chaque pas suivant, le lecteur exige la même scène, deux membres de tête toujours soumis, des pas consécutifs, un déplacement horizontal de caméra d’un pixel au plus, la même hauteur de caméra et les mêmes coordonnées de collision en précision fixe. Le contrôle doit être resté exactement à 319.

Un seul témoin de comparaison garde les 256 octets d’indices, les quinze couleurs, la forme binaire de l’ombre, son index et sa teinte. Le rendu relit toujours la mémoire vidéo courante. Une autre ombre de 16 × 8 effectivement commandée doit encore utiliser ce même index opaque et la même palette. Elle ne sert jamais de texture de remplacement. Le moindre désaccord, un trou ou la sortie du dernier pixel du corps interrompt le maintien. Une pose arrêtée isolée ne peut pas le réamorcer.

En 1 920 × 1 080, les pas 11 065 à 11 071 apportent successivement 2 200, 1 500, 875, 350, 150, 25 puis 0 pixels physiques différents du témoin antérieur. En 2 560 × 1 080, une première borne arbitraire de 64 pas de caméra coupait à nouveau le dessin. Le cadrage se fixe au bord de la carte. Un pixel logique reste visible au dernier relevé 11 148. Le maintien suit maintenant cette visibilité, avec arrêt avant tout rebouclage horizontal.

## Mesures comparatives

Deux exécutables locaux, compilés avant et après le correctif, relisent les mêmes états graphiques de début de pas avec le même chargement des banques principales. À phase entière, le banc compare les couleurs des blocs de pixels agrandis et tient compte des morceaux de blocs coupés par la surface. Les colonnes de pixels sont des sommes sur les vues de chaque trajet. Une vue désigne un relevé disponible. Les trajets comprennent des intervalles non capturés.

| Surface | Vues modifiées à droite sur 122 | Pixels à droite | Vues modifiées en bas sur 51 | Pixels en bas |
| --- | ---: | ---: | ---: | ---: |
| 1 920 × 1 080 | 44 | 183 375 | 3 | 4 200 |
| 1 280 × 720 | 66 | 103 509 | 33 | 23 643 |
| 420 × 300 | 62 | 10 737 | 33 | 19 670 |
| 2 560 × 1 080 | 122 | 488 425 | 3 | 4 200 |
| 1 573 × 1 027 | 0 | 0 | 2 | 510 |

La hauteur disponible varie avec le facteur entier de la surface. Certaines vues ne laissent entrer ni le corps ni l’ombre. Aucun changement dans le cadre central, à gauche ou en haut sur ces deux trajets. Les 87 et 48 vues des deux anciennes marches à gauche restent intégralement identiques aux cinq tailles. Ces quatre séries totalisent 1 286 799 360 comparaisons physiques au centre.

Le rendu autonome à partir des seules banques principales reproduit exactement les 122 panneaux droits et 27 des 51 panneaux du bas. Les 24 autres panneaux contiennent des différences internes déjà présentes avant correction. Pour tester séparément la composition finale, un second passage charge également les palettes étendues et injecte le panneau natif et la carte des propriétaires de pixels capturés juste avant la composition. Les 173 panneaux de référence aux cinq tailles conservent leurs couleurs dans les 722 780 160 comparaisons physiques du centre. Cette seconde épreuve contrôle la composition des panneaux fournis. Elle ne démontre pas à elle seule une reproduction de tout le rendu à partir de l’état initial.

## Vérification et limites

Les [tests de terrain](../../crates/sky-nds/src/world/ground/tests/edge/field.rs) utilisent des dessins synthétiques. Ils couvrent les quatre côtés, les quatre coins, les passages entre une pièce soumise et une pièce hors liste, l’ordre de dessin, les recouvrements, la lecture de la dernière phase et le refus des modes invisibles. Les [tests du profil immobile](../../crates/sky-nds/src/world/ground/tests/edge/stationary.rs) modifient aussi des couples ressource et mémoire vidéo de façon cohérente pour vérifier que l’égalité avec la pose déjà observée reste obligatoire.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline -- world::ground video::presentation::sprites::edges
cargo +1.100.1 test -p sky-nds --lib --release --locked --offline -- world::ground video::presentation::sprites::edges
cargo +1.100.1 clippy -p sky-nds --lib --tests --locked --offline -- -D warnings
```

Les 446 tests de la bibliothèque sont passés en développement et en mode optimisé. Clippy passe sur la bibliothèque et les tests avec les avertissements traités comme erreurs. Le lecteur de paires actuelles, chronométré seul par lots de 500 appels sur chaque vue où il trouve un témoin, donne une médiane de 0,68 µs en bord droit et de 1,46 µs en bas sur le PC de développement. Les 95ᵉ centiles sont de 3,57 et 1,79 µs. Les mesures ne couvrent ni la composition, ni le maintien, ni le coût d’affichage Android.

Les relevés restent locaux. Il manque une traversée réelle du haut et de chaque coin avec disparition de commande, ainsi qu’une inspection sur écran physique. Les profils non reconnus, les corps à plusieurs pièces et les poses invisibles ne gagnent aucune autorisation. La sortie complète de l’ombre n’autorise aucun maintien général.

---

## TLDR

- Le terrain affiche à nouveau des personnages coupés à droite et en bas sur les deux trajets vérifiés.
- Le centre reste identique aux cinq tailles. Les deux marches de gauche ne changent pas.
- Les quatre coins et la coupure complète en haut sont vérifiés sur des scènes synthétiques.
