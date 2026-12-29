# GFX-025 · Regarder autour de soi avec le stick droit

**29 décembre 2026 · Lecteur Android, contrôles sur PC.** En affichage adaptatif avec Relief 3D, pousser le stick droit décale le regard et change légèrement l’angle sur les volumes. Relâcher ramène la caméra au cadrage du jeu. Le nord reste en haut. Le stick gauche, R3 et L3 + R3 gardent leurs actions. Les vues DS, la vue large 2D et le panneau secondaire conservent leur cadrage.

## Entrée et mouvement

Le [lecteur de manette](../../apps/android-player/src/PlayerInput.java) suit les [axes Android](https://developer.android.com/games/sdk/game-controller/controller-input) Z et RZ. Sur un périphérique qui déclare une autre paire centrée, il peut utiliser RX et RY. Une gâchette à sens unique ne constitue pas un axe de remplacement. L’amplitude est radiale. La zone morte de 16 % s’adapte à celle du périphérique, jusqu’à 45 %. La course utile atteint son maximum à 96 %. Entre les deux, une courbe progressive facilite les petits mouvements. Deux manettes ne cumulent pas leur amplitude.

La [caméra](../../apps/android-player/src/PlayerCamera.java) reçoit un échantillon de deux axes, indépendant des boutons et du stylet de la DS. Elle suit un amortissement critique calculé au temps de présentation. Le [contrôle d’amortissement de Cinemachine](https://docs.unity.cn/Packages/com.unity.cinemachine%402.9/manual/CinemachineAimComposer.html) illustre la distinction entre zone neutre et rattrapage d’une cible. Ici, la cible du regard dépend du stick et du cadrage courant. Le filtrage est local au lecteur et n’ajoute aucune bibliothèque.

Au centre du terrain, le déplacement maximal est de 17 pixels natifs à l’horizontale ou 11 à la verticale. La diagonale respecte le même rayon normalisé. La projection ajoute au plus 0,052 pixel horizontal ou 0,046 pixel vertical par unité de hauteur. Elle garde les axes du sol fixes. Les bords de carte amortissent la course sur 32 pixels. Pendant un déplacement rapide, la partie de défilement restant à dessiner réduit la marge disponible. Sur la salle 189, une première limite à 29 laissait apparaître jusqu’à onze pixels vides en haut de l’image dans les essais extrêmes. La limite est de 26 sur les peintures pouvant descendre de 40 unités sous le sol.

Les [trois programmes](../../apps/android-player/src/PlayerReliefGl.java) reçoivent le même déplacement et la même inclinaison. Le [compositeur](../../apps/android-player/src/PlayerBlitter.java) conserve pour le toucher les valeurs du dernier dessin accepté. La carte, la jauge et les fenêtres restent fixes. Un nouveau rafraîchissement du regard réutilise la géométrie, les textures et les fenêtres en place. La [surface](../../apps/android-player/src/PlayerSurface.java) cesse de demander des rafraîchissements supplémentaires à la stabilisation. La perte de focus, un changement de session ou le repli 2D réinitialisent la vue. L’annulation et le retrait d’une manette libèrent ses axes.

## Contrôles

- **Manettes.** JDK 17 et Robolectric, API 35. Les onze cas [ControllerCheck](../../tools/android/tests/ControllerCheck.java) et les quatorze cas [OptionsActivityCheck](../../tools/android/tests/OptionsActivityCheck.java) passent. Les essais comprennent le déplacement simultané, les gâchettes, un périphérique RX/RY avec zone morte de 25 %, la reconnexion, les options et la perte de focus.
- **Réponse.** Avec des temps simulés de 60, 90 et 120 Hz, une poussée horizontale maximale atteint 14,50 pixels après 100 ms dans les trois cas. Les 90 % de course prennent entre 117 et 122 ms. Après relâchement, les 90 % de retour prennent 150 à 156 ms. La dernière fraction de pixel revient exactement à zéro en moins de 390 ms. Ces mesures décrivent le filtre, hors latence du périphérique et de la dalle.
- **Projection.** Le [banc JVM](../../tools/android/tests/PlayerReliefCheck.java) vérifie les six types de scènes, la diagonale, l’inversion de direction, le toucher, le retour au neutre et l’arrêt des dessins sur une image tenue. Il contrôle 1 296 positions tactiles au total. Les contrôles des routes, de la reprise, des fenêtres et des 100 000 publications passent également.
- **Rendu.** À 1 280 × 720, Quadro P620, ANGLE et OpenGL ES 3, le banc du catalogue et des parcours produit 16 038 rendus du décor avant fenêtres. Il couvre le centre et les huit directions de stick, avec et sans défilement selon le cas. Zéro trou alpha et aucun prélèvement visible hors du rectangle utile sur les faces texturées des modèles. Les terrains fixes de combat utilisent les peintures reconnues et un sol de test. Les parcours en donjon incluent aussi des images du lecteur.
- **Personnages.** Sur 300 images avec cartes de personnages ou d’effets, neuf directions par image donnent 2 700 vues. La comparaison des fragments avec et sans la profondeur du décor conserve les 46 842 140 pixels de corps, 3 274 059 pixels d’ombre et 18 428 302 pixels d’effets déjà présents dans le champ. Un objet situé hors du nouveau cadre peut naturellement sortir de l’image. Ce contrôle ne qualifie pas tous les combats.

## Reproduction et limites

Lancer `./tools/android/tests/controller-host.ps1`, `./tools/android/tests/options-host.ps1` et les contrôles du [lecteur en relief](EXP-0086-relief.md). Le dossier ignoré `target/evidence/places-quality` contient les scripts de test et les rendus. `LookPath.java` interroge le filtre du lecteur, `survey.py` vérifie les six familles et `actors.py` compare les masques. La [passe des décors](GFX-024-volumes.md) indique les durées sur hôte. Les vues d’exemple gardent le même instant du jeu pendant le balayage. Aucun réglage système, lancement sur la console ou changement de sauvegarde. La sensation du stick physique et la cadence des deux écrans sur Thor restent à confirmer.

---

## TLDR

- Le stick droit déplace doucement le regard dans toutes les vues en relief. Le nord reste en haut.
- Le retour au centre, le toucher et les limites sont vérifiés sur hôte. Le ressenti sur la Thor reste à tester.
