# EXP-0043 · Un personnage disparaît au bord gauche du décor

**VERIFIED sur le trajet européen étudié, Windows x86-64, 27 décembre 2026.** Deux poses ordinaires restent disponibles après la coupure de la liste des objets vidéo, appelée OAM. Le [lecteur](../../crates/sky-nds/src/world/ground/edges.rs) et le [compositeur](../../crates/sky-nds/src/video/presentation/sprites/edges.rs) prolongent uniquement ces cas à gauche. Le centre de 256 × 192 et la présentation des donjons gardent leur comportement. Ce résultat porte sur les relevés C2SP révision 0 disponibles.

## Pourquoi la mémoire vidéo seule trompe

Les [coordonnées matérielles](https://mgba-emu.github.io/gbatek/#obj-attribute-1-rw) rebouclent après 512 pixels en X et 256 en Y. Elles ne déterminent ni la position absolue ni la visibilité d’un acteur. Les définitions publiques de [l’acteur au sol](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L397-L458), du [contrôle d’animation](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L11-L82), des [poses WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L63-L144) et des [listes graphiques](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L453-L518) ont guidé les lectures indépendantes. Le jeu peut [faire clignoter un acteur](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay11.yml#L895-L905). Les champs de mode et de temporisation ci-dessous sont des invariants observés. Leur sens général reste inconnu.

Sur 314 relevés privés, 180 sont reconnus par le lecteur de décors, dont cinq sans acteurs, et 123 par celui des donjons. Les contrôles de présentation acceptent 297 vues. Pour les décors, 934 observations d’acteurs donnent 946 fragments de corps. Pour les 946, les données WAN concordent avec les octets OBJ et les quinze couleurs non transparentes de la palette.

| Fragments au sol | Nombre | Observation |
|---|---:|---|
| Commande native et regroupée unique | 708 | 587 entièrement dans l’écran, 51 à cheval sur le bord, 70 déjà entièrement dehors |
| Sans commande, position périmée | 176 | Centre de collision et contrôle d’animation en désaccord malgré les bons pixels |
| Sans commande, position cohérente | 62 | 57 cas du côté gauche, cinq autres cas refusés |

À f10219, le coin d’un fragment de 32 × 16 vaut −65. À f10220, il vaut −64 et la commande apparaît. Les 220 pixels opaques, leur palette et l’identité restent les mêmes. En 1 920 × 1 080, le coin reste à 100 pixels de la gauche de la surface. Sans correction, 5 500 pixels de sortie changent brusquement. Les deux poses de cette animation observées avant la coupure sont retrouvées à l’identique sur des objets réellement soumis après la coupure.

Une seconde série de 48 relevés consécutifs de f10234 à f10281 sert de contrôle. Pour un autre personnage, l’animation et l’ombre commencent ensemble à f10240. Le corps de 32 × 32 est envoyé à f10260. À f10254, la présentation initiale conserve les 64 pixels de l’ombre et perd les 293 pixels opaques du corps. Le corps retrouvé avant f10260 concorde avec celui soumis ensuite, y compris les décalages et la palette. Le lecteur ne consulte jamais une image future.

## Conditions d’admission

1. Reprendre [les contrôles du décor](EXP-0035-ground.md) et [du cadrage](EXP-0041-camera.md). Exiger les deux acteurs de l’équipe actifs, leurs modes observés et leurs corps soumis dans le champ. Exiger une liste regroupée identique à l’OAM active et des associations uniques pour toutes ses entrées. Refuser les effets, les changements de luminosité et les objets non identifiés.
2. N’admettre qu’un seul personnage secondaire immobile de profil connu. Contrôler sa routine, sa case, les modes de script observés, sa position par rapport à la caméra, sa ressource WAN active, son pointeur de pose et ses horloges. Le coin doit se trouver de −84 à −65 inclus, avec le point de l’acteur dans le fragment. Tout le corps doit rester hors du centre, à hauteur du panneau.
3. Vérifier en lecture seule chaque plage de pixels de la pose contre la mémoire OBJ courante, y compris les zéros implicites. Vérifier la palette standard sur quinze couleurs. Interdire un second propriétaire des tuiles, un recouvrement d’objet ou une ambiguïté. Seule l’ombre correspondante peut toucher son corps.
4. Pour le corps de 32 × 32, exiger son ombre soumise une seule fois et effectivement visible dans la marge. Pour celui de 32 × 16 sans ombre, exiger deux trames successives compatibles avec la même identité et position monde. Le compteur avance d’une unité et la durée restante décroît. Le changement de pose ne peut intervenir qu’au retour de 1 à 16. Une première observation isolée ne donne aucune autorisation.
5. Le [dessin des objets](../../crates/sky-nds/src/video/presentation/sprites.rs) prélève les pixels actuels en respectant priorité et transparence. Le corps supplémentaire a son propre emplacement dans le compositeur, sans numéro OAM. Il ne peut donc pas réclamer un pixel du centre. Le retour à la liste habituelle conserve la position précédente si les deux poses sont compatibles. Le témoin temporel tient dans une structure fixe, sans pixels conservés ni allocation par trame.

Ces conditions excluent les cinq cas du bas et de droite, même avec une ombre, et les 176 positions périmées. Sur la série initiale, 49 observations sans ombre et trois avec ombre sont admises. Cinq observations sans voisin temporel sont refusées. Les 48 vues continues ajoutent une vérification indépendante de la coupure, avec recouvrement des deux séries. Elles ne s’additionnent donc pas comme autant de lieux distincts.

## Comparaison de présentation

Jouer les registres et les plans graphiques déjà résolus dans le moteur [Video](../../crates/sky-nds/src/video.rs). Pour chaque trame, comparer deux listes de présentation. Dans le témoin seulement, invalider une condition de script du nouveau lecteur sur la mémoire de diagnostic en RAM. Ce champ ne participe pas au traitement ordinaire. Ne jamais modifier la mémoire de la machine en jeu. Comparer à phase entière les pixels physiques du centre à la sortie native du moteur. Compter séparément les pixels dont la couleur change à gauche, après transparence et recouvrements.

| Surface | Pixels changés à gauche sur les 52 corrections initiales | Sur les 20 corrections de la série continue |
|---|---:|---:|
| 1 920 × 1 080 | 282 650 | 131 425 |
| 3 840 × 2 160 | 1 130 600 | 525 700 |
| 5 120 × 2 160 | 1 146 500 | 578 400 |
| 3 440 × 1 440 | 561 785 | 283 416 |
| 2 560 × 1 080 | 286 625 | 144 600 |

**Aucun écart du centre** sur 1 065 271 296 comparaisons initiales et 328 335 360 supplémentaires. Le contrôle 1080p couvre toutes les vues élargies, les quatre autres formats toutes les corrections. En complément, la relecture du centre natif des décors concorde avec la capture de référence pour toutes les vues corrigées et les 48 trames de marche. Sur 74 autres vues au sol de la série initiale, les seules données disponibles ne reproduisent pas tout le centre capturé. La comparaison différentielle au moteur reste valable, la fidélité à la capture y reste indéterminée.

Sur la série continue, les six trames précédant f10240 n’obtiennent aucun corps supplémentaire. Les vingt suivantes l’obtiennent, puis les vingt-deux dernières retrouvent le chemin normal. En 1080p, les coordonnées de début et fin du mouvement passent de −10 à −5, puis de −5 à 0, puis de 0 à 5 pixels autour du retour à l’OAM. Aucun doublon.

**Donjon.** Les quatre corps déjà soumis qui possèdent des pixels opaques hors du champ donnent ensemble 506 pixels sources hors du panneau avant cadrage. Les deux corps cohérents sans commande et entièrement hors du champ, f27851 et f28520, donnent zéro pixel après cadrage dans les cinq formats. La [visibilité en donjon](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L651-L698) impose d’autres règles. Aucune exception ajoutée à [EXP-0034](EXP-0034-dungeon.md).

## Coût et reproduction

Mesure indicative du seul lecteur Rust sur le poste Windows avec Rust 1.100.1 et optimisation `-O`. Après 2 000 appels de chauffe, 21 séries de 4 000 appels par observation en mémoire, avec entrées et sorties opaques à l’optimiseur. Médiane par appel de 701 ns à f10219, 1 160 ns à f10240 et 1 158 ns à f10254. Deux refus précoces, f10275 et f10941, prennent respectivement 31 et 21 ns. Les médianes excluent le chargement, le dessin, le transfert et l’affichage. Aucune extrapolation à la console.

Les [six tests du lecteur et du rendu](../../crates/sky-nds/src/world/ground/tests/edge.rs) et le [test des collisions](../../crates/sky-nds/src/video/presentation/sprites/edges.rs) n’emploient que des formes synthétiques. Le banc de relecture privé ne distribue ni image ni état de jeu.

```powershell
cargo +1.100.1 test -p sky-nds --lib --release --locked --offline
cargo +1.100.1 clippy -p sky-nds --lib --tests --release --locked --offline -- -D warnings
```

**VERIFIED.** Après intégration, une reprise du jeu de laboratoire sur Windows et sur la Thor ARM64 en ligne de commande a reproduit la même marche. Sur 10 281 pas au total, les 171 vérifications de l’image DS et des processeurs, le son et la sauvegarde concordent. Les 282 derniers pas préparent tous un champ 1 920 × 1 080, dont 149 en mouvement, sans correction du fond natif. Sur PC, les captures de contrôle aux deux raccords conservent le rectangle DS. Les commandes supplémentaires passent de 1 à 3 à la trame 10 240 et restent à 3 au passage de la trame 10 259 à 10 260. Le test ARM64 compare les compteurs et les sorties DS, sans observer la fenêtre physique.

**UNKNOWN.** Aucun résultat ne garantit la visibilité d’un personnage dans un autre scénario ou une cinématique. La phase temporelle sans ombre est une déduction bornée par les observations. Un nouveau mode doit être vérifié contre des cas visibles et cachés avant tout élargissement. Le trajet inverse, les autres directions de sortie et le coût complet sur Thor restent à contrôler séparément.

---

## TLDR

- Les deux apparitions brusques étudiées à gauche sont corrigées. Le centre reste identique sur les vues testées.
- Les données périmées, les poses inconnues et les donjons restent exclus du prolongement.
- La marche est reproduite sur PC et Thor. La vérification des pixels du bord reste limitée aux captures de PC.
