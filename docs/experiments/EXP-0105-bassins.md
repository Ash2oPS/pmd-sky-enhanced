# EXP-0105 · Eau, lave et gouffres en relief

**29 décembre 2026 · GFX-019 · J05 partiel.** La maquette validée utilise le pas 15 776 du [deuxième parcours](M05-progress.md). Elle montre le même dessin avec trois matières différentes. Seule l’eau est présente dans cette salle en partie. Les captures, commandes et paquets témoins sont conservés hors Git dans `target/evidence/basins` et `target/evidence/shore-qa`.

## Contours et animation

Le [maillage](../../crates/sky-relief/src/lib.rs) descend de 9 pixels logiques pour l’eau, 8 pour la lave et 25 pour le vide. Le haut-fond et la fosse sèche gardent leurs hauteurs. Les [salles peintes](../../crates/sky-relief/src/batch.rs) tiennent compte de la falaise déjà dessinée et limitent les pentes entre deux sommets voisins. Le ciel derrière les colonnes du Pinacle garde sa projection dédiée.

Le [calcul de distance](../../crates/sky-relief/src/batch/shore.rs) suit les contours publiés, y compris les îlots et les passages d’un pixel. Deux balayages verticaux puis une recherche horizontale bornée appliquent la [séparation par axe](https://cs.brown.edu/people/pfelzens/papers/dt-final.pdf). La distance au centre du pixel voisin se lit par pas de 0,05 pixel jusqu’à 12,75 pixels. Une portion de lave masquée ne produit pas de lueur sur le sol. La forme reste stable lorsque le voile recouvre le liquide.

Les [programmes de relief](../../apps/android-player/src/PlayerReliefShaders.java) et de [décor peint](../../apps/android-player/src/PlayerSceneryShaders.java) utilisent le même dessin en coordonnées du donjon. Les cycles de 5,1 s pour l’eau, 8,3 s pour la lave et 3 s pour la brume suivent le temps simulé. Le liseré d’écume varie le long du contour. Les veines dorées se forment entre les zones de lave refroidie. Les particules du gouffre restent au fond.

Le [lecteur](../../apps/android-player/src/PlayerReliefGl.java) réserve 67 lignes supplémentaires de 512 texels RGBA après les 672 lignes existantes. Quatre distances tiennent dans un texel. Chaque publication en relief ajoute 137 216 octets au transfert vers Java. Le transfert GPU de ces lignes est réservé aux scènes avec liquide. Carte, ombres, éclairage, fenêtres et personnages conservent leurs canaux. Le mode DS et le mode 2D ne publient pas ce paquet.

## Contrôles sur PC

- **Rejeu privé.** Démarrage avec la première sauvegarde de laboratoire ouverte en lecture seule et la cartouche européenne vérifiée. Le [lecteur de scène](../../crates/sky-nds/src/video/presentation/relief.rs) produit dix paquets entre les pas 14 528 et 16 000. Les variantes de lave et de gouffre reprennent le tracé de 10 944 pixels du bassin témoin. Aucune modification du scénario ni des sauvegardes.
- **Comparaison.** Les trois captures du moteur hors écran et les trois images directrices ont été vues côte à côte à 640 × 360, à cadrage et phase de départ identiques. Les écarts visibles portent surtout sur l’éclairage du sol autour de l’équipe, qui dépend de la continuité du rejeu. La boucle de chaque matière a été examinée séparément.
- **Couverture synthétique.** Les 199 identifiants passent la préparation des paquets, dont 170 thèmes modulaires, 27 peintures et deux sommets. Ce contrôle ne constitue pas un parcours de tous les donjons. Sur les formes témoins, 28 060 distances correspondent à la recherche exhaustive. Les tests de [raccord](../../crates/sky-relief/src/batch/tests.rs) projettent cinq origines successives et les quatre extrêmes du déplacement sur les sept décors concernés.
- **Dessin.** ANGLE OpenGL ES 3.0 sur PC, 960 × 540. Les quatre variantes de lumière, le programme général, les peintures et le sommet compilent et se lient. Les images des trois matières changent avec le temps. Les 4 827 pixels opaques du HUD contrôlés restent identiques. Un voile intégral empêche tout mouvement visible. Changer la couleur d’effacement ne révèle aucun trou dans les paquets témoins.
- **Coût indicatif.** Sur 100 préparations après 30 passages de chauffe, 20 964 surfaces et décalage d’un pixel par pas, médiane de 3,37 ms pour le vide, 3,69 ms pour l’eau et 3,80 ms pour la lave. À géométrie fixe, les trois médianes sont comprises entre 0,39 et 0,42 ms. Le banc graphique avec transfert et lecture synchrone sur PC prend environ 15 à 16 ms en médiane sur la scène témoin à 960 × 540. Il inclut le pilotage externe et ne mesure pas le temps GPU seul.

`cargo xtask validate` et `cargo xtask test --release` donnent chacun 878 réussites, zéro échec et 35 tests exclus sur le poste. Le contrôle `cargo check --release --locked -p sky-player --lib --target aarch64-linux-android` et [PlayerReliefCheck](../../tools/android/tests/PlayerReliefCheck.java) passent. Compilation Java 8 avec le SDK 36. Aucun APK produit. La cadence soutenue, le coût des transferts et les deux écrans sur la Thor restent à vérifier.

---

## TLDR

- Les trois matières utilisent le contour réel du terrain et le temps du jeu.
- L’eau a été rejouée en situation. Les variantes de lave et de gouffre ont été comparées sur le même tracé et sur des formes de test.
