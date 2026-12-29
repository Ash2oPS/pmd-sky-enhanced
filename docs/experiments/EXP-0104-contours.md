# EXP-0104 · Lumière au bord des parois

**29 décembre 2026 · GFX-017 · J05 partiel sur Windows.** Rejeu privé de la cartouche européenne contrôlée par empreinte. Les commandes du parcours normal sont lues jusqu’au pas 29 600. Les mesures de présentation commencent au pas 27 200. Aucun fichier de sauvegarde ouvert. Les sorties restent sous `target/evidence/visual-audit`.

## Éclairage

Le [lecteur du terrain](../../crates/sky-nds/src/world/dungeon/terrain.rs) distingue une case découverte pouvant porter une source et le niveau de visibilité de chaque pixel. Le déplacement du voile ne remplace plus la source. Une zone de cinq cases de côté peut recevoir deux lumières espacées. L’entrée dans une autre région adoucit la lumière nouvellement admise pendant huit pas. Une fermeture masque immédiatement les zones devenues invisibles.

Les [contours](../../crates/sky-nds/src/video/presentation/ambience/contours.rs) utilisent les caractères, retournements et palettes chargés pour le relief. Seuls les motifs de sol raccordés au bord sont ouverts. Les [intervalles](../../crates/sky-nds/src/video/presentation/ambience/occlusion.rs) reprennent la silhouette ligne par ligne, avec fermeture des angles. Une lumière d’impact oriente l’ombre selon son enveloppe réelle. Les deux modes échantillonnent les corps par pixel. Les peintures fixes sans séparation fiable conservent le masque logique. Les fenêtres et le voile gardent la priorité.

## Observations

Trois exécutions de `Machine::frame_present` en release à 1 920 × 1 080, avec et sans lumière en 2D et avec lumière en relief. Les empreintes cumulées des deux écrans natifs et du son concordent sur 2 401 pas. Les 34 échantillons de la vue native inférieure concordent pixel par pixel. La vue de secours 2D est identique à la vue 2D seule sur les 34 images réduites à l’échelle logique. La passe de relief utilise les programmes OpenGL ES du lecteur sur ANGLE à 960 × 540. Les fenêtres Android et le second écran physique ne font pas partie de cette comparaison.

| Cas | Observation |
|---|---|
| Cadrage | Les pas 27 424, 27 427, 29 554 et 29 557 conservent la vue étendue et le relief. Aucun repli entre 27 240 et 29 104 ni entre 29 250 et 29 600. Le chargement reste natif. |
| Halos | Sur la somme des deux canaux quantifiés des cases centrales, la baisse au pas 28 513 passe de 61,4 % à 0,9 %. Au pas 28 782 elle passe de 57,0 % à 0,6 %. Ces valeurs portent sur la lumière ajoutée avant composition. |
| Bord du voile | Sur huit images dans le couloir, aucune composante au-dessus de 115 entre les rayons 46,75 et 47,5 pixels logiques après correction. Le dessin natif seul contient de 28 à 40 pixels au-dessus du seuil par image. La bande du HUD concorde. |
| Contours | Au pas 28 920 sur la ligne 217, le halo traverse les onze pixels de sol à partir de la colonne 168 et s’arrête au rocher en 179. Sur 34 paquets, 430 113 pixels portent une contribution ambiante, zéro sur une paroi opaque ou sous le voile. Les tests comparent aussi chaque rayon à une traversée indépendante sur un bord irrégulier. |
| Corps | Au pas 28 900, le partenaire retrouve 204 pixels assombris, validés par le dessin natif, en plus du pixel opaque et des trois pixels de contour. Les appuis ne sont plus écartés selon la proximité du voisin. |
| Escalier | Au pas 28 900, les caractères du fond et le dessin visible attestent déjà les marches avant la mise à jour de la découverte. Les 40 pas de 28 900 à 28 939 publient la descente sans retour au dessin plat. Les dix pas précédents ne publient aucune marche. |

## Coût et contrôles

Sur les 1 701 pas de 27 400 à 29 100, les médianes de la simulation avec préparation de la vue sont de 7,232 ms sans effets, 8,796 ms en 2D éclairée et 12,650 ms en relief. Les 95ᵉ centiles sont de 11,875, 13,343 et 20,380 ms. Les trois processus ont tourné en parallèle sur PC. Ces durées incluent la contention, excluent le dessin GPU et ne qualifient ni 60 Hz ni la Thor.

`cargo xtask validate` et `cargo xtask test --release` donnent chacun 866 réussites et 34 essais privés ou facultatifs exclus. Le contrôle `cargo check --release --locked -p sky-player --lib --target aarch64-linux-android` passe, ainsi que [PlayerReliefCheck](../../tools/android/tests/PlayerReliefCheck.java) sous JDK 17 sur six tailles. Le rejeu privé utilise les options du lecteur adaptatif, le déplacement de la carte vers l’autre écran et les dessins natifs. Aucune installation, aucune génération d’APK. Les autres donjons, les accessoires graphiques facultatifs et les performances sur l’appareil restent à vérifier.

## Hauts de paroi rocheuse

**GFX-018 · 29 décembre.** La [deuxième route](M05-progress.md) utilise la première génération de laboratoire en lecture seule. Au pas 14 528, la teinte dominante du plateau est uniforme dans l’atlas. Le calcul de la normale par facette reproduisait la grille du maillage sur cette teinte. Pour la roche seule, le [programme de relief](../../apps/android-player/src/PlayerReliefShaders.java) conserve la contribution de la pente jusqu’à la hauteur 12 puis l’atténue progressivement jusqu’à 18. Aucun changement de texture, de position ou de commande du jeu.

Sur Windows, ANGLE OpenGL ES 3.0 à 960 × 540, mêmes paquets aux pas 14 528, 14 752 et 17 600. Sur le fond vert du premier cadrage, rectangle de 266 × 73 en (445, 45), l’écart type du canal vert pour les valeurs inférieures à 64 passe de 3,32 à 1,55 sur 255. Les motifs et la paroi restent visibles. Le contrôle sans la contribution de pente donne également 1,55. Les quatre variantes compilent et se lient. Les aperçus de lucioles et de braises utilisent séparément les profils du catalogue sur des scènes témoins. Ils ne changent aucune association du jeu.

---

## TLDR

- Les halos suivent le bord des parois modulaires et les personnages restent visibles dans la pénombre du passage testé.
- Le contrôle couvre deux étages sur PC. La cadence sur la Thor reste inconnue.
