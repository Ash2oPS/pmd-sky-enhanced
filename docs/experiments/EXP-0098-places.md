# EXP-0098 · Relief des lieux hors donjon

**27 décembre 2026 · GFX-013 · J05 partiel.** [Relief 3D](EXP-0086-relief.md) est facultatif. En affichage adaptatif, L3 + R3 ouvre les réglages. Un appui long sur R3 ou F6 bascule le relief. Le mode DS et le témoin large 2D restent disponibles. Les commandes et les sauvegardes sont indépendantes du décor.

## Contours et profondeur

Le premier essai relevait le sol avec les motifs du dessin. À Bourg Trésor, la bande d’herbe derrière le toit décollait. Sur la plage, les rochers semblaient taillés dans un seul bloc. Ces deux cadrages ont servi de témoins au remplacement du procédé.

La [sonde](../../crates/sky-nds/src/world/ground.rs) contrôle les entrées visibles des deux plans contre les tables du lieu. Elle accepte une dernière colonne partielle sur les quatre fonds larges de 32 cases. Si les neuf points de contrôle tombent dans du vide, elle vérifie les tuiles intermédiaires. Un premier plan valide peut couvrir un arrière-plan vide. Une scène sans acteur, un cadrage vide ou une transition incohérente ne déclenchent pas le relief.

Le [lecteur](../../crates/sky-nds/src/video/presentation/relief/scenery.rs) garde BG3 et BG2 séparés. Un changement du lieu ou de ses tables renouvelle les formes. Les tuiles animées du cadrage et la palette restent lues à chaque image.

- **Traitement commun.** Le [sol et le premier plan](../../crates/sky-relief/src/ground/surface.rs) restent alignés quand le fond est ajouré ou qu’un chemin recouvre l’eau. Les autres silhouettes contiguës du premier plan partagent un appui fixé à la carte. Une bande arrière fermée peut se dresser à partir de la limite de marche. Les variations de couleur du sol ne commandent aucune hauteur. Sans indice fiable, un dessin peut rester plat.
- **Volumes indépendants.** Sur 51 fonds dont l’identité et les dimensions sont vérifiées, les [objets](../../crates/sky-relief/src/ground/objects.rs) ont leurs propres faces. Le lecteur reconstitue le sol sous les silhouettes déplacées. Chaque rocher possède ses anneaux et son sommet. Les auvents, les enseignes, les échelles, les marches, le pont et les arbres ont des profils distincts. L’emblème de la guilde reprend les pixels fournis. Le sol, la végétation et le mobilier reçoivent leurs ombres à la construction du lieu. Seules les faces du cadrage élargi sont transmises.
- **Lieux de scénario.** Les cinq variantes du Pinacle séparent ciel et architecture. Les fonds identiques à ceux des salles fixes partagent leurs appuis avec le combat. Les commandes et les couches de carte restent celles de chaque mode.
- **Personnages.** Le [compositeur](../../crates/sky-nds/src/video/presentation/relief/ground_cast.rs) vérifie les silhouettes et leurs extensions. L’appui suit le pont et les escaliers reconnus. Le décalage près des bords est commun à l’image et au toucher. Un changement de lieu annule l’interpolation. Les portraits et fenêtres passent devant le décor. La vue large de la même image reste disponible en cas de refus.

## Contrôles sur PC

Les jeux d’essai, le lecteur privé et les images restent sous `target/evidence/relief-lab`. Les contrôles n’exigent aucune copie de la source dans le paquet.

- **Données.** Les 459 entrées de niveau renvoient à 459 des 471 fonds. Les 151 fonds munis de collisions passent la sonde sur 106 967 cadrages d’essai centrés sur les cases ouvertes du premier plan. La comparaison de 543 observations sur dix fonds donne 2 373 057 cases de collision simple concordantes. Sur les quatre doubles plans 74, 117, 176 et 251, le lecteur utilise le dessin seul.
- **Catalogue.** Le banc reconstruit les plans européens avec un signal d’acteur synthétique, sans pixels de personnage. Six petits fonds ne remplissent pas le champ natif. Les 465 autres produisent au moins une vue. Le fond 248 est refusé au centre vide et accepté après déplacement. Les 1 281 vues conservent le composite source au pixel près et les commandes et l’atlas 2D. Le chemin commun en fournit 410, le Pinacle 242 et les objets autonomes 629. Le maximum atteint 13 325 instances de décor. Le contrôle brut des 3 253 phases à 1 280 × 720 sur Radeon 610M ne trouve aucun trou. Ces essais de format incluent des illustrations et ne prouvent pas que chaque lieu est accessible ou animé dans le scénario.
- **Trajets.** Sur 173 observations reconnues, 117 images de plage et de guilde sont exportées dont 10 avec une couche de fenêtre. À 720p, les 421 phases gardent les 1 249 apparitions des personnages. Avant les fenêtres, aucune perte parmi 5 156 203 pixels de corps, 506 954 d’ombre et 24 684 d’effets. Une première sonde confondait les pixels noirs du décor et le vide. Le contrôle du canal alpha du rendu direct et le marquage après le calcul du fragment concordent. Les vues de Bourg Trésor et du porche sont des parcours de catalogue.
- **Falaises.** Les 339 294 origines de caméra admissibles des six fonds 218 à 223 gardent au plus 6 964 faces visibles, sol compris. Les 2 126 cases accessibles conservent un appui et les 112 points des bases des tonneaux touchent le sol. Le banc de projection contrôle aussi les variantes nocturnes.

## Mesures et reproduction

Le banc Windows utilise un Ryzen 7 7745HX. La sélection des couches passe de 467 à 87 µs dans la guilde et de 466 à 86 µs sur la plage, sur trois séries de quinze passages après deux échauffements. Les 5 750 784 couleurs et propriétaires concordent. La mise en cache des ombres conserve les données des 252 vues comparées sur sept cartes. Le surcoût ponctuel à l’entrée du lieu reste à profiler sur Android.

Pour les 96 positions de caméra de la plage, les médianes de préparation et de fin sont de 2,88 et 0,40 ms contre 1,26 et 0,21 ms en 2D. Pour les 122 du marché, elles sont de 2,73 et 0,41 ms contre 1,31 et 0,20 ms. Sur la Radeon 610M en 1080p, depuis les données émises, les médianes avec transfert et attente de fin de dessin sont de 9,58 ms sur la plage, 7,56 ms au marché, 7,19 ms dans la guilde et 7,31 ms au Pinacle. Il y a 180 mesures par cas. La charge du PC et la fréquence du processeur graphique varient. Ces durées isolées ne constituent pas une mesure de la boucle du jeu.

Sur la Thor, un banc synthétique avant la dernière révision des objets a utilisé l’Adreno 740, pilote V@0676.53, OpenGL ES 3.2, hors écran. Après six paires d’échauffement, 24 paires alternent dessin seul et transfert suivi du dessin. En 1080p avec transfert, la médiane varie de 6,47 à 8,10 ms selon le profil. Le test exclut la simulation, le passage Java, la présentation et le second écran. Les nouveaux objets séparés et la cadence soutenue sur les deux sorties restent à mesurer.

Lancer `cargo test --locked --offline --release -p sky-relief -p sky-nds -p sky-player`, puis `cargo xtask validate --android`. La série ciblée compte 619 réussites et un test privé d’équilibrage ignoré. Cinq contrôles privés de scène passent. Les contrôles JVM couvrent 1 197 points de toucher, 12 routes, 20 reprises, 36 données malformées rejetées et 100 000 publications. Les répertoires locaux `ground-runtime`, `ground-integrated`, `ground-cast` et `ground-cost` contiennent les observations et les résultats de banc.

## Sources et choix

Les [plans des cartes](https://wiki.skytemple.org/Map_Background), la [disposition BMA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/bma/README.rst#L20-L78), les [structures de scène](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L845-L971) et la [table des niveaux](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L16675-L16687) ont guidé les contrôles sur l’édition fournie. Le [rendu voxel de référence](https://github.com/Gummygamer/DramaticShapeVoxelMod) illustre la séparation des surfaces et des personnages. Les plans peints du jeu permettent de garder l’encre des façades et de leurs variantes avec une seule géométrie par disposition. Le lecteur emploie les bandes instanciées d’[OpenGL ES 3](https://registry.khronos.org/OpenGL/specs/es/3.0/es_spec_3.0.withchanges.pdf#page=32). Les [transferts de textures](https://developer.android.com/agi/sys-trace/texture-memory-bw) et le [passage Java-natif](https://developer.android.com/ndk/guides/jni-tips) restent à mesurer dans l’application complète.

---

## TLDR

- Le même réglage donne du relief aux lieux reconnus. Le lecteur garde les dessins, les couleurs et les dialogues du jeu.
- Le banc PC vérifie les fonds et deux parcours enregistrés. La validation en jeu sur les deux écrans de la Thor reste ouverte.
