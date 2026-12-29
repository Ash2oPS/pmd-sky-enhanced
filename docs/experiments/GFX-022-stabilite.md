# GFX-022 · Continuité du rendu adaptatif

**29 décembre 2026, Windows x64, édition européenne C2SP.** Le contrôle porte sur le lecteur Android exécuté par composants sur PC et la publication du cœur Rust. Les mesures de la dalle, de la chauffe et des commandes physiques de la Thor restent ouvertes.

## Scènes et transitions

Le parcours normal du [prologue](M04-story.md) part d’une machine neuve. Deux relevés de 70 050 trames avec relief, lumières et champ étendu ont servi à chercher les ruptures entre images consécutives. Les échantillons pris tous les 103 pixels dans les deux écrans invités concordent sur tout le trajet. Le [test de régression](../../crates/sky-nds/src/machine/tests/story/rendering.rs) contrôle séparément les 52 paires de captures complètes, 114 publications de relief et la désactivation de l’effet. Il arrive aux 367 révisions de la mémoire de sauvegarde simulée sans ouvrir de slot.

- Sur la plage et devant la guilde, une couche uniforme de fondu ne couvrait que 256 × 192 pixels. Le [compositeur](../../crates/sky-nds/src/video/presentation/fade.rs) vérifie la provenance et la valeur de chaque échantillon avant de traiter les marges. La [projection Android](../../apps/android-player/src/PlayerProjection.java) couvre la surface pour les voiles noirs ou blancs uniformes. Un pixel différent conserve le placement ordinaire. Le masque intégral ne crée aucune cible tactile.
- À la trame 25 921, le scénario avait déjà déplacé la caméra d’un pixel tandis que les deux plans matériels gardaient leur position. La [sonde](../../crates/sky-nds/src/world/ground.rs) vérifie le lieu, l’origine précédente, les registres et toutes les tuiles visibles sur chaque plan en retard. Aucun pixel ancien n’est réutilisé. Les quatre corps et leurs quatre ombres gardent leurs points d’appui. Sur le rendu GPU à 960 × 540, la zone des personnages reste identique entre 25 920 et 25 921. Les reflets de l’eau continuent à bouger.
- Les trois contrôles de plan isolé à 49 225, 63 791 et 70 050 conservent le rôle principal sur la sortie de jeu lorsque l’autre panneau est noir. L’illustration de mer à 18 360 a besoin des deux panneaux. Le changement de caméra à 54 456 reste hors extension sur une image noire. Les autres cartes absentes ou masquées gardent le chemin de sécurité.
- Les rapports 16∶9 et 21∶9 sont contrôlés pour la composition étendue. Le relief conserve sa projection 16∶9 centrée. Une illustration fixe ou une carte trop petite peut garder des marges.

Les limites de champ décrites par [bsnes-hd](https://github.com/DerKoun/bsnes-hd#sprites) et [Zelda64Recomp](https://github.com/Zelda64Recomp/Zelda64Recomp#widescreen-and-ultrawide-support) motivent le contrôle séparé des objets et des bords. Les [plans du décor](https://wiki.skytemple.org/Map_Background) sont confrontés aux données locales. Aucun code de jeu externe n’a été repris.

## Combat, lumière et personnages

L’arène du premier combat mesure 456 × 480 pixels. Les huit colonnes transparentes de la marge droite de l’atlas suffisaient à rejeter la scène. Les 2 560 pixels concernés reprennent la couleur de fond du plan peint. Les motifs de donjon modulaires conservent leur refus. La dernière étape du fondu croisé, blanc en haut et noir en bas, exige le meneur immobile à l’entrée de l’arène. Sur les trames 37 919 à 40 838, la publication de relief passe de 0 à **2 920 sur 2 920**. Les deux ruptures à 37 936 et 37 939 ont disparu.

Les lumières ajoutées respectent la plage de couleurs du fondu du jeu. Le [contrôle de lecture GPU](../../tools/android/tests/PlayerReliefGlCheck.java) vérifie les deux variantes de lentille, les deux extrêmes et le bandeau. Sur ANGLE OpenGL ES 3 à 960 × 540, le premier noir du donjon passe de 140 672 pixels parasites à zéro. Les 17 niveaux du fondu entre 27 240 et 27 256 respectent les limites. La lentille conserve les 4 103 pixels de contour projetés sur quatre vues de contrôle. Les dérivées sont évaluées avant les branches divergentes, selon les [règles GLSL ES](https://registry.khronos.org/OpenGL/specs/es/3.0/GLSL_ES_Specification_3.00.pdf).

Le [test de Racaillou](../../crates/sky-nds/src/machine/tests/hover.rs) remplace uniquement le numéro de dessin de l’allié dans la mémoire temporaire du banc. Il vérifie la ressource chargée et sa taille. Le contour cyan apparaît dans les commandes 2D et les paquets 3D sur **338 des 338** images ciblées, contre 298 initialement. Sept contrôles supplémentaires portent sur le doré du meneur, dont les quatre premières trames d’attaque problématiques. La cartouche reste en lecture seule et aucune sauvegarde n’est créée.

Les silhouettes de plus de 32 pixels, contour compris, réservent tous leurs fragments avant le retrait des éléments natifs. Les lectures voisines pour l’éclairage disposent d’une bordure. Le disque du même personnage peut recevoir le nouveau dessin. Un masque, un autre acteur ou un changement de texture invalide les pixels non prouvés. Les [dessins de nouvelles formes](GFX-020-equipe.md) exigent toujours les sources correspondantes.

La première image de certaines attaques peut précéder le transfert des nouveaux motifs. Un [contrôle de la pose affichée](../../crates/sky-nds/src/video/presentation/sprites/lighting/latch.rs) compare la texture entière et la présence du même meneur dans deux instants consécutifs. Seuls les pixels visibles au second instant sont peints. Les [attaques composées](../../crates/sky-nds/src/world/dungeon/actors/edges/strike.rs) doivent présenter une suite complète de commandes, une origine commune et les mêmes pixels en mémoire vidéo. Un test inverse modifie le dernier motif, le marqueur de fin, la position du disque ou l’appartenance à l’équipe.

Sur les 2 887 trames du combat sans fondu maître, les deux couleurs sont présentes dans les paquets 3D sur 2 868 trames, contre 2 777 avant le traitement des attaques composées. Les 91 gains incluent des poses d’Éclair en trois, quatre et cinq fragments. Aucune perte mesurée sur les trames précédemment reconnues. Les 19 autres trames comportent une occultation ou un changement de menu. Sur les témoins examinés, la fumée de Toxik cache l’allié à 38 226 et le menu des capacités recouvre l’équipe à 39 147. Le compteur de couleurs ne certifie pas chaque pixel de ces 19 trames.

## Menus et reproduction

Le passage Aventure ↔ Autres a été rejoué à la manette et au tactile simulés, avec passage de 1 920 à 2 560 pixels de large et activation du relief. Les 57 images sans métadonnées de liste conservent le thème, dont 42 sans liste et 15 avec curseur ou sélection. Les actions de la liste sont suspendues. Les quatre [maquettes de pause](M00-options-paint.md) concordent sur 5 356 800 pixels. Un déplacement groupé qui quitte Appliquer puis revient ne valide plus le réglage. Voir les [échantillons historiques Android](https://developer.android.com/reference/android/view/MotionEvent#getHistoricalX(int)).

Sur l’hôte, les tests de l’activité de pause donnent 14 réussites, ceux du tactile 7 et les projections 10 tailles. Le banc a utilisé Kotlin 2.2.10 en cache pour ces essais, sans modification de la dépendance déclarée. Les vérifications de rendu et de lecture GPU sont distinctes. Les captures, commandes et journaux locaux restent ignorés.

Le lecteur Windows et la bibliothèque du lecteur Android ARM64, API 26, ont été compilés. Le seul paquet construit pendant la passe est celui du laboratoire. Aucun lancement, installation ni changement de profil sur console. Les sept simulations de contrôle et le banc CPU synthétique ne mesurent pas la cadence du jeu.

Les derniers passages de `cargo xtask test` et `cargo xtask test --release` donnent respectivement 934 et 940 réussites, sans échec, et 37 exclusions par profil. Les séries comprennent des tests ajoutés en parallèle entre les passages. Les deux parcours privés ci-dessous ont été lancés séparément. Clippy passe pour `sky-nds` et le lecteur Java compile avec les avertissements traités en erreurs. Le test de la clairière dans le travail concurrent a échoué puis repassé après sa révision. La commande globale `cargo xtask validate --android` s’arrête encore au formatage des décors en cours dans `sky-relief/src/ground/objects`. Conserver la fiche en revue pour le contrôle global et les vérifications sur appareil.

Pour les deux tests privés, employer les variables de la [route normale](M04-story.md) et les entrées de 70 050 trames. Les fichiers de référence doivent provenir du lecteur indépendant. La [vérification des options](M00-options-paint.md) détaille les prérequis du banc de menus.

```powershell
$env:SKY_START_IMAGE = $env:SKY_STORY_IMAGE
$env:SKY_START_SHA = $env:SKY_STORY_SHA
$env:SKY_START_A = $env:SKY_STORY_FAST
cargo test --locked --offline --release -p sky-nds --lib adaptive_transitions -- --ignored --nocapture
cargo test --locked --offline --release -p sky-nds --lib hovering_partner -- --ignored --nocapture
./tools/android/tests/options-host.ps1
./tools/android/tests/displays-host.ps1
./tools/android/tests/options-paint.ps1 -Image $image -ExpectedSha256 $sha256 -InputPath $initialCommands -ReferencePath $frames -CompareApproved
```
