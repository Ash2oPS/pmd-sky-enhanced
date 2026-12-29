# GFX-024 · Objets des lieux hors donjon

**29 décembre 2026 · Lecteur Android, essais sur PC.** Le [premier rendu des lieux](EXP-0098-places.md) projetait tous les pixels d’une échelle sur une même surface bombée. Son ombre s’étirait jusque dans le passage. Dans le hall, le panneau de droite ne touchait plus son socle. Le projet conserve la perspective d’origine de l’option Relief 3D et les couleurs actives du support européen.

## Ce qui change

- **Guilde.** Les [échelles](../../crates/sky-relief/src/ground/objects/hall/ladder.rs) portent onze barreaux pour la montée et quatre pour la descente. Dans le hall, leurs deux poteaux restent séparés. Les ligatures en croix, les extrémités biseautées et les zones à l’ombre du toit ont des faces propres. Le mur et le trou du sol restent visibles entre les barreaux. Une vérification des pleins et des vides conserve le dessin si le motif manque.
- **Salles.** Les [murs](../../crates/sky-relief/src/ground/objects/hall.rs) s’arrondissent au pied. Les affiches, les pierres du seuil, la porte ouverte ou fermée, le comptoir, sa coupe, les couvercles des coffres, les trésors, les réchauds, les paniers, la vaisselle et les lits ont chacun leur appui. Les [autres intérieurs](../../crates/sky-relief/src/ground/objects/hall/interiors.rs) séparent notamment les tables, les boissons, les tonneaux, les caisses, les deux vantaux des grilles et les torches.
- **Bourg Trésor et chemins.** Les [commerces](../../crates/sky-relief/src/ground/objects/market.rs) retrouvent les motifs propres à leurs toiles. Les étals, les coffres, les jarres, les fagots, les clôtures et les planches du pont se détachent du sol. Le [moulin](../../crates/sky-relief/src/ground/objects/crossroads/mill.rs) et les [sept petites roues](../../crates/sky-relief/src/ground/objects/market/pinwheels.rs) lisent la phase des tuiles en cours. Les quatre positions sont prêtes à l’entrée. Un fondu qui rend les couleurs ambiguës laisse la tuile mobile sur son plan. Les ombres du bâti restent fixes.
- **Extérieurs.** Le [porche](../../crates/sky-relief/src/ground/objects/porch.rs) garde l’encre de l’emblème, la toile et les cordages. Les reliefs des marches et des fenêtres épousent la pente. La [plage](../../crates/sky-relief/src/ground/objects/coast.rs) retrouve les touffes au pied des palmiers et dans le sable. Sur les [falaises](../../crates/sky-relief/src/ground/objects/bluff.rs), les arbres, les panneaux, le puits, la bannière, les bûches et la fontaine ont leurs propres formes. Les [autres silhouettes](GFX-024-appuis.md) sont traitées à partir de la couverture du premier plan.

La [projection de textures](https://docs.blender.org/manual/en/5.1/modeling/modifiers/modify/uv_project.html) permet de maintenir les motifs le long des facettes. Une reconstruction par [tranches de voxels](https://berlinnights.itch.io/sprite-stacker) demanderait des vues complémentaires pour décrire les côtés des objets. Le lecteur réutilise ses faces instanciées et limite les subdivisions aux silhouettes, aux plis et aux contacts, conformément aux [recommandations Android sur la géométrie](https://developer.android.com/games/optimize/geometry). Aucun modèle externe, aucune dépendance ajoutée.

## Contrôles sur PC

Les [tests](../../crates/sky-relief/src/ground/objects/hall/tests.rs) couvrent les pieds, le nombre de barreaux, les ouvertures, le rejet d’une silhouette incompatible, une palette animée et une étincelle absente à l’entrée. Le [compositeur](../../crates/sky-relief/src/ground/objects.rs) conserve le plan arrière vivant sous les meubles. Il ne consulte la palette pour les réparations qu’entre le premier et le dernier pixel concerné de la rangée. Les ombres sont calculées une fois par lieu. Les couleurs des pans verticaux ne changent plus de côté selon l’arrondi de la normale. Sur un montant du bourg, neuf phases de déplacement donnent zéro saut supérieur à 12 niveaux sur 8 549 paires de pixels, contre 2 027 auparavant.

Le banc de catalogue prend les deux plans reconstruits depuis la source locale vérifiée. Il compare le composite complet du cadrage et le masque du premier plan. Les 273 vues des 51 fonds spécialisés conservent les deux. Chaque instance occupe 48 octets. L’image de référence, les cartes de personnages et les fenêtres ont leur propre budget.

| Groupe | Cadrages | Instances avant | Instances après | Baisse |
|---|---:|---:|---:|---:|
| Intérieurs | 134 | 166 476 | 77 357 | 53,5 % |
| Bourg Trésor | 23 | 111 184 | 75 692 | 31,9 % |
| Porche | 44 | 438 700 | 300 380 | 31,5 % |
| Plage | 10 | 25 030 | 22 664 | 9,5 % |
| Falaises | 30 | 100 509 | 61 161 | 39,1 % |
| Chemins et clairières | 32 | 77 424 | 67 163 | 13,3 % |
| **Ensemble** | **273** | **919 323** | **604 417** | **34,3 %** |

Le maximum de ces cadrages passe de 13 325 à 9 109. Les contrôles spécifiques parcourent aussi les 446 964 positions possibles des quatre fonds du bourg et les 339 294 des falaises. Les 2 126 centres accessibles des falaises conservent leur appui. Au carrefour et dans les clairières, la comparaison des phases initiales et actives couvre 592 paquets et 60 007 680 pixels du composite.

**Rejeu du prologue.** Les commandes de la partie neuve sont relues sans ouvrir une sauvegarde utilisateur. Sur les 306 observations de terrain, les images natives comparées octet par octet, les données des 3 014 cartes de personnages, ombres ou effets et les fenêtres concordent. Les 61 observations du hall passent de 184 576 à 87 177 instances de décor, soit 52,8 % de moins. Les deux rejeux avec et sans relief concordent sur les empreintes des deux écrans natifs et de la composition de secours en 1 920 × 1 080 aux 317 points, dont onze en donjon. Les contrôles visuels de catalogue et le parcours réellement rejoué sont distincts.

## Temps mesurés

Windows x86-64, Rust optimisé, même banc et mêmes centres. Cinq paires de processus alternées, 61 itérations par lieu pour la préparation. Médianes des valeurs par lieu sur les 51 modèles. La reconstruction est chronométrée séparément une fois par lieu et par passage.

| Opération | Avant | Après |
|---|---:|---:|
| Construction à l’entrée | 3,59 ms | 2,66 ms |
| Projection des deux textures dans le cadrage | 194 µs | 75 µs |
| Émission des faces | 4,9 µs | 3,1 µs |
| Préparation du banc, remplissage des plans compris | 456 µs | 340 µs |

Le gain varie par carte. Les [appuis génériques](GFX-024-appuis.md) coûtent un peu plus à reconstruire. Sur les modèles dédiés, le temps graphique est proche entre les deux séries. La Quadro P620 sous ANGLE, OpenGL ES 3, dessine en 1 920 × 1 080 hors écran. Les durées murales varient avec l’attente du pilote. Le [chronomètre GPU](https://registry.khronos.org/OpenGL/extensions/EXT/EXT_disjoint_timer_query.txt) donne, sur treize cadrages à 32 valeurs par variante après échauffement, une médiane des médianes de 1,99 puis 1,96 ms, transfert et dessin. Dans le hall, elle passe de 1,56 à 1,68 ms. Les mesures de la passe entière ne permettent pas d’isoler la cause de cet écart. Il reste à mesurer la boucle complète sur Thor, y compris les deux écrans.

## Reproduction et limites

Lancer `cargo test --locked --offline --release -p sky-relief` puis `cargo xtask validate --android`. Le dossier ignoré `target/evidence/places-quality` contient les sources de banc, les captures et les mesures. Les fichiers `probe.rs`, `finalbench.py` et `gputime.py` utilisent les plans locaux. Le rejeu `route.rs` utilise le lecteur Rust. Les mesures de transfert et de dessin excluent la simulation, les appels Android et la présentation physique. La bibliothèque ARM64 du lecteur compile séparément, sans installation sur la console. L’impression de profondeur et la cadence sur la dalle restent à vérifier.

---

## TLDR

- Les deux échelles du hall ont leurs propres poteaux, barreaux et attaches.
- Le banc des 51 fonds spécialisés envoie 34 % de faces en moins. La cadence sur la Thor reste à mesurer.
