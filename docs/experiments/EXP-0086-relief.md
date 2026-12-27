# EXP-0086 — Relief des donjons et continuité des combats

Le 27 décembre 2026, GFX-012. Le lecteur Android propose le relief en affichage adaptatif. Le réglage reste facultatif. Il se trouve dans le menu L3 + R3. Un appui long sur R3 ou F6 permet aussi de le basculer. Les tests de rendu sont hors écran sur PC. L’APK ARM64 est compilé et signé. La validation sur Thor reste ouverte.

## Décision

Le [mode voxel de référence](https://github.com/Gummygamer/DramaticShapeVoxelMod) montre plusieurs angles de vue. Le [prototype FRLG](https://github.com/Gummygamer/gen1recomp-voxel-frlg) dissocie les personnages debout et la carte. Pour les étages générés, construire la géométrie à partir des tuiles publiées et de leurs encres, puis réutiliser les surfaces tant que les contours restent identiques. Les [types de terrain](https://wiki.skytemple.org/Dungeon_Tileset) et la [table des raccords](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dma/README.rst) expliquent les rôles. Aucun code ni asset externe ajouté.

La caméra approuvée conserve 320 pixels de largeur au centre, une inclinaison de 33,56 degrés depuis la verticale et une focale inverse de 0,00135. Le pied ancre la silhouette. Le premier plan descend vers les couloirs. L’eau, la lave, les creux et le vide sont respectivement à −3, −4, −10 et −28 pixels. Les hauts-fonds restent à +3. Un mur de collision peut être un gouffre. Les salles peintes gardent leur illustration et les découpes identifiées. Il reste à qualifier leurs particularités en partie.

La caméra et les tuiles du donjon doivent correspondre à l’affichage courant. Les fenêtres, le ciblage et la présence d’effets ne conditionnent plus le relief. Le moteur sépare les impacts, les chiffres et les fenêtres transparentes. Une image 256 × 192 facultative suit les instances. Le lecteur compose cette couche en dernier, avant l’unique échange des tampons. Il conserve le curseur, les portraits et le toucher du menu. Un élément trop grand ou au-delà des 42 emplacements rejoint la couche plate. Aucune ancienne fenêtre ne reste affichée. Un changement de cible supérieur à 26 pixels recadre directement.

Le paquet de secours 2D reste celui de la même image. Les sorties invitées, les commandes, les sauvegardes et la logique de collision restent inchangées. L’absence de scène identifiable, un terrain non validé, une géométrie hors budget ou un échec du pilote peuvent encore imposer la 2D. Le rendu hors donjon relève d’une maquette indépendante.

## Vérification

- Relecture locale des deux séries de vues, 335 instants directs et 271 compléments où les couches manquantes ont été retrouvées par concordance exacte des couleurs. Sur 334 images directes de donjon, 91 paquets de relief avant correction et 334 après. Les 271 compléments passent. D2913 précède le premier décor valide. La comparaison des commandes et pixels 2D avec et sans observation du relief ne relève aucune différence.
- Sur 605 images de donjon, les catégories se recouvrent. On compte 38 impacts visibles, 61 images avec particules, 458 avec fenêtres, 62 en ciblage et 285 dans la pénombre. D6098–6117 et D6189–6204 couvrent les deux attaques. D6202–6203 couvrent la perte d’un PV. Le journal continue son défilement pendant les coups.
- OpenGL ES hors écran sur GeForce RTX 4070 Laptop et Radeon 610M en 1280 × 720, 605 images et 156 phases intermédiaires. Aucun trou dans le décor. Aucun pixel de corps, objet ou impact caché par la géométrie par rapport aux mêmes sprites projetés seuls, avant pose des fenêtres. La paroi cache 432 pixels d’ombres décoratives par GPU. Le test ne mesure pas les parties déjà masquées sur la console source.
- Catalogue séparé de 170 décors modulaires sur une disposition d’essai et 29 fonds spéciaux. 850 silhouettes projetées sur les décors modulaires, aucune occultée. Ces 199 emplacements graphiques incluent des réserves. Ce décompte ne correspond pas à des donjons joués.
- Les premières mesures sur PC, avant séparation étendue des fenêtres, donnent 0,62 ms de préparation médiane en 2D et 1,41 ms en relief dans le couloir immobile. En défilement, 0,64 et 3,47 ms. En 1080p, la médiane de dessin avec transfert et synchronisation variait de 0,78 à 8,16 ms entre les deux GPU. Ne pas en déduire une cadence sur Thor. Mesurer la version finale avec deux sorties, journal, carte et effets sur appareil.
- Rejouer les tests des paquets et des couches avec `cargo test --release -p sky-relief -p sky-nds -p sky-player`. Vérifier `PlayerReliefCheck` avec les suites Java du lecteur. Les 32 essais JVM de fenêtres sur quatre tailles ont retrouvé les coordonnées attendues sans fuite vers le sol. Les résultats privés restent dans `target/evidence/relief-lab`, notamment `actions-split.csv`, `battle/coverage.csv` et les relevés des deux GPU.

---

## TLDR

- Le relief reste disponible sur toutes les vues de donjon identifiées dans les deux séries.
- Le lecteur garde les messages et les contrôles devant la scène. Les performances et la stabilité sur Thor restent à vérifier.
