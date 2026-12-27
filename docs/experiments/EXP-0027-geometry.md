# EXP-0027 · Retrouver la couche 3D dans les écrans de jeu

**VERIFIED · Windows x86-64, 27 décembre 2026.** Les commandes graphiques envoyées par les ports individuels et par la file de commandes produisent les mêmes 49 152 pixels attendus pour un carré texturé synthétique. Sur les captures locales du parcours en donjon, l’étage, le niveau, la barre de PV et les cadres du journal apparaissent après raccordement du plan 3D. Aucune image, texture ou description de partie provenant du jeu ne fait partie de ce test versionné.

## Diagnostic

Le [manuel européen, pages 18 et 19](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_EN.pdf#page=10) décrit les indications d’étage, de niveau et de points de vie dans le donjon. Les contrôles affichés sur la dalle supérieure relèvent d’un réglage séparé.

1. L’exécution initiale avec le [moteur 2D](EXP-0023-video.md) montre le décor, les personnages, la mini-carte et le texte du journal. Les indications du haut de l’écran inférieur manquent dans sept observations de la phase d’exploration, au repos, en déplacement et au combat.
2. Le relevé du bus sur cette phase identifie `DISPCNT_A=0xc0211f18`, `DISPCNT_B=0x40a11f10`, `POWCNT1=0x020f`, `BG0CNT=1` et `DISP3DCNT=0x301d`. Le moteur A alimente la dalle inférieure. Son fond 0 est actif, en mode 3D, avec priorité 1. Les accès au moteur géométrique incluent coordonnées de texture, sommets, attributs de polygones et échange des tampons. Un drapeau de configuration isolé n’aurait pas suffi à établir l’emploi de ces commandes.
3. Le [décodeur de commandes et les matrices](EXP-0028-gx.md) fournissent les surfaces projetées. La [rastérisation](../../crates/sky-nds/src/video/geometry.rs) calcule la couleur et la couverture de chaque pixel. Le [composeur](../../crates/sky-nds/src/video/compositor.rs) place ce résultat dans le plan BG0 de A. Les données viennent des écritures du programme. Le code n’a besoin d’aucune règle particulière à l’étage ou à la barre de vie.
4. Deux nouvelles captures locales montrent les informations attendues. La jauge est présente dans les deux cas, la mini-carte reste visible et le cadre entoure les lignes du journal quand il est ouvert. L’inspection visuelle suffit à constater le retour de ces éléments. Elle ne mesure pas une différence pixel par pixel avec le matériel d’origine.
5. Une transition avant l’écran de titre présentait aussi un défaut central lors d’une exécution initiale. En rendu continu avec géométrie active, la séquence locale entre les images 54 823 et 56 300 passe par le noir, fait apparaître progressivement le décor, puis le titre et le chapitre suivant. Le défaut central ne réapparaît pas sur les points contrôlés. Le rendu continu et la géométrie ayant changé ensemble, la cause exacte de cet ancien écart reste à isoler.

## Contrat graphique

| Étape | Choix et contrainte | Référence technique |
|---|---|---|
| Publication | `gx_write` reçoit le décalage d’entrée-sortie ARM9 et le mot. Le [bus](../../crates/sky-nds/src/hardware.rs) appelle `gx_swap` au début de la ligne 192. Une liste publiée remplace la précédente, y compris si elle est vide. En l’absence d’échange, la dernière liste reste affichable. | [Commandes et projection](EXP-0028-gx.md). |
| Mémoire | Les banques A à D en mode texture occupent quatre emplacements de 128 Kio. E, F et G servent jusqu’à six emplacements de palette de 16 Kio. Le [décodeur des pages](../../crates/sky-nds/src/video/memory.rs) exclut ces affectations de la fenêtre d’accès direct du processeur. La ligne 0 lit l’état après les transferts du retour vertical. | [Organisation de la mémoire vidéo](https://mgba-emu.github.io/gbatek/#dsmemorycontrolvram). |
| Couverture | Les coordonnées projetées ont quatre bits de fraction. Un [traitement spécialisé](../../crates/sky-nds/src/video/geometry/coverage.rs) reconnaît les rectangles aux coins distincts de profondeur, teinte et W constants, avec texture affine. Les autres polygones sont traités par triangles au centre du pixel. Les bords hauts et gauches sont inclus. Les coordonnées de texture et la couleur des triangles sont pondérées par l’inverse de W. | [Polygones](https://mgba-emu.github.io/gbatek/#ds3dpolygondefinitionsbyvertices) et [profondeur](https://mgba-emu.github.io/gbatek/#ds3dpolygonattributes). |
| Texture | [Lecture](../../crates/sky-nds/src/video/geometry/texture.rs) des formats à 4, 16 et 256 couleurs, du format direct, des formats A3I5 et A5I3 à alpha intégré et des blocs compressés 4 × 4. La palette commence par pas de 8 octets pour le format à 4 couleurs et de 16 pour les autres. Une coordonnée négative peut se répéter ou être bornée. | [Formats de texture](https://mgba-emu.github.io/gbatek/#ds3dtextureformats). |
| Combinaison | Le plan arrière utilise une couleur et une profondeur uniformes ou les deux images de mémoire vidéo prévues à cet effet. Les polygones opaques sont traités avant les translucides. Test de profondeur stricte ou tolérance de 512 unités sur 24 bits. La comparaison d’alpha a lieu après le calcul de la couleur du fragment. | [Plan arrière](https://mgba-emu.github.io/gbatek/#ds3drearplane), [traitements de texture](https://mgba-emu.github.io/gbatek/#ds3dtextureblending). |
| Insertion | Le [module vidéo](../../crates/sky-nds/src/video.rs) applique la priorité de BG0, les fenêtres, le décalage horizontal sur 512 positions et l’alpha par pixel. La capture directe du plan 3D ignore le décalage de BG0. La capture composée conserve les plans visibles avant la luminosité générale. | [Sortie 2D](https://mgba-emu.github.io/gbatek/#ds3dfinal2doutput) et [capture](https://mgba-emu.github.io/gbatek/#dsvideocaptureandmainmemorydisplaymode). |

Le plan projeté est borné à 2 048 polygones et 256 × 192 fragments. Sa liste et son tampon de profondeur sont alloués à la création. La boucle de dessin réutilise ces ressources. Le programme peut continuer à publier des listes lors des images que l’hôte n’affiche pas.

## Vérification synthétique

Les [11 essais de rastérisation](../../crates/sky-nds/src/video/geometry/tests.rs), les 13 essais du [décodeur](../../crates/sky-nds/src/video/gx/tests.rs) et les 17 essais du [moteur 2D](../../crates/sky-nds/src/video/tests.rs) passent dans le paquet optimisé et par compilation autonome, soit 41 essais vidéo.

- Deux séries de commandes, l’une compacte et l’autre par ports, décrivent le carré central couvrant les abscisses 64 à 191 et ordonnées 48 à 143 incluses. Une texture indicée 8 × 8 chargée après l’échange de liste définit des plages de 16 × 12 pixels. Pour chaque série, la comparaison indépendante utilise l’emplacement global de chaque pixel et l’arithmétique des plages. Cela couvre les quatre marges. La liste est ensuite conservée une image puis effacée par un échange vide.
- Une paire de triangles de couleurs translucides différentes partage la diagonale d’un carré 16 × 16. Les deux couleurs occupent exactement 120 et 136 points. Le test refuse un trou, une double application ou une couleur inattendue. Un autre triangle à W non constant exige une adresse de texture différente de celle d’une interpolation affine.
- Les autres contrôles isolent le débordement à gauche et en haut, les palettes des petites banques, les unités de palette, le premier texel dans un octet, l’alpha explicite, les deux moitiés des descripteurs de blocs compressés, la répétition miroir et le plan arrière défilant. Des profondeurs distantes de 488 puis 513 unités éprouvent les deux côtés de la tolérance. Un identifiant translucide répété ne doit pas compter deux fois.
- Une capture brute, le décalage de BG0 et une fenêtre sont activés simultanément. La sortie composée doit présenter des pixels mélangés et masqués, tandis que la mémoire capturée conserve le premier pixel 3D sans décalage.

## Coût du calcul isolé

Windows x86-64 MSVC, Ryzen 7 7745HX, rustc 1.100.1 et LLVM 23.1.5. Trois processus successifs. Chaque processus exécute 12 itérations de chauffe puis 120 mesures par charge, dans l’ordre du tableau. Temps en microsecondes. Les centiles utilisent le rang supérieur. Chaque charge inclut la publication de la liste, la remise à zéro du plan arrière et le calcul des fragments. Elle exclut le décodeur des commandes, la composition 2D, le reste de la simulation et la présentation Android.

| Quadrilatères de 16 × 16 | Médianes des trois séries | P95 des trois séries | Maximum |
|---:|---|---|---:|
| 0 | 5 / 6 / 6 | 5 / 6 / 6 | 20 |
| 16 | 42 / 42 / 42 | 42 / 42 / 46 | 78 |
| 192 | 448 / 453 / 447 | 464 / 719 / 471 | 831 |

La série de 192 rectangles couvre une fois tout l’écran. Elle exerce le chemin des rectangles à texture répétée et indice zéro transparent. Le motif attendu est vérifié sur les 49 152 positions avant la mesure. La fréquence du processeur et les tâches concurrentes ne sont pas contrôlées. Le surdessin, les formes obliques et le calcul sur ARM64 demandent une mesure séparée.

```powershell
$env:CARGO_TARGET_DIR = "target/worker-video"
New-Item -ItemType Directory -Force $env:CARGO_TARGET_DIR | Out-Null
cargo test --locked --offline --release -p sky-nds video::
rustc -O --edition=2024 --test -D warnings crates/sky-nds/src/video.rs -o target/worker-video/video-test.exe
$env:SKY_GX_BENCH = "1"
1..3 | ForEach-Object {
    & ./target/worker-video/video-test.exe --exact geometry::tests::tiled_quads_match_reference_and_time_optional_batches --nocapture
}
Remove-Item Env:SKY_GX_BENCH
```

## Limites et contrôle suivant

**INFERRED.** Les chemins nécessaires au retour des indications en donjon sont actifs sur les deux observations examinées. Une bordure rectangulaire sombre suit une limite de la zone éclairée. Sa correspondance avec le masque d’origine reste à mesurer. Les calculs de couleur du raster utilisent cinq bits par composante, l’interpolation oblique utilise des nombres flottants et le découpage des quadrilatères généraux suit une diagonale. Leurs arrondis peuvent diverger de ceux du matériel.

**UNKNOWN.** Cette expérience ne valide pas toute la 3D DS. Il reste à qualifier le moment de lecture des textures, la précision des contours et les interactions entre fenêtre, objet semi-transparent et alpha 3D. Le lissage de bord matériel, le marquage des contours, le brouillard, les ombres, le tri automatique des translucides et la profondeur fondée sur W ne sont pas reproduits.

Pour examiner une divergence, comparer les mêmes entrées et les mêmes images invitées. Consigner d’abord les changements de `DISPCNT`, `POWCNT1`, `WININ/OUT`, `BLDCNT` et `VRAMCNT`. Distinguer une liste de polygones vide, une texture non affectée, un rejet de profondeur ou d’alpha et un masque 2D. Mesurer les sorties de chaque étape avant de toucher à la géométrie ou à la palette. Les captures locales restent hors du dépôt.

---

## TLDR

- Le plan 3D a rétabli les indications en donjon et les cadres observés sur PC.
- Sur le PC de test, 192 rectangles texturés couvrant l’écran coûtent environ 0,45 ms en médiane pour le seul calcul des fragments.
- Les formes complexes, les transitions et la précision matérielle restent à comparer.
