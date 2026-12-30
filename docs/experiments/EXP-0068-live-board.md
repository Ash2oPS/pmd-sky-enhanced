# EXP-0068 · Carte et portraits en direct

**VERIFIED sur Windows avec l’application Android sous Robolectric, le moteur Rust et JNI.** Les comparaisons datent du 27 décembre 2026. Elles ne prouvent pas la cadence ou le rendu des deux dalles physiques.

## Le panneau de donjon

[PlayerBoard](../../apps/android-player/src/PlayerBoard.java) sélectionne la vue après contrôle de la [carte et des lignes de l’équipe](EXP-0054-party.md). Le programme n’ouvre aucun menu pour obtenir ces valeurs. [PlayerMap](../../apps/android-player/src/PlayerMap.java) reprend la carte effectivement affichée. Les tuiles non découvertes restent vides. Les symboles inconnus conservent leurs couleurs. Le clignotement suit la carte d’origine. La grille de quatre pixels sert à garder les marqueurs centrés pendant les changements d’échelle. Une carte vide ne garde aucun marqueur de la précédente.

[PlayerDungeon](../../apps/android-player/src/PlayerDungeon.java) reprend le cadre et la police du jeu. Les noms viennent des pixels courants des rangées contrôlées. Quand seule la carte A est disponible, un rôle générique occupe cette place. Une équipe de deux membres donne une rangée et une carte plus haute. Le titre reste disponible pour R3. Aucune commande ne subsiste sous les fiches. Le [décor](EXP-0063-decor.md) est une salle neutre fabriquée avec le thème actif. Sa teinte est précalculée au changement de thème. La mise en page ne dépend pas du contenu du menu de l’écran du haut.

## Sources des visages

Le [lecteur](../../crates/sky-art/src/render/library.rs) charge au démarrage le fichier facultatif `art/faces.sky` issu de [l’import local](EXP-0065-local-faces.md). Il exige une forme valide, des clés strictement ordonnées, des dimensions et une transparence conformes. Un fichier incomplet, incompatible ou vide laisse fonctionner la [source locale de la cartouche](EXP-0059-portraits.md). L’index 0 de forme générique est refusé pour les espèces avec plusieurs fiches. À même rang, le dessin retourné explicitement par l’artiste passe avant le miroir calculé.

Pour une [demande du jeu](EXP-0061-dialogue.md), l’expression exacte du paquet local passe en premier, suivie du dessin natif correspondant. Le neutre externe est réservé aux demandes autorisant un repli quand le dessin natif fait défaut. Une fenêtre instable, masquée ou en fondu conserve la composition originale. L’opération intervient après lecture, sur les tableaux d’affichage de l’hôte. Les écrans de référence, l’horloge, l’audio et la progression ne sont jamais modifiés. Le mode DS désactive la substitution.

Sur les 17 expressions des captures fournies pour le numéro national 39, le contrôle du lecteur retrouve exactement les 108 800 pixels attendus pour deux identités et deux orientations. Seul le portrait neutre existe dans cette fiche primaire sur la cartouche. Sept identités absentes ou incompatibles restent intactes. L’appel contrôlé du lecteur ne démontre pas qu’un dialogue du scénario appelle chacune de ces expressions. La collection complète de dessins et une scène réelle avec une expression supplémentaire restent à valider.

## Réactions

[Les réactions](../../crates/sky-art/src/render/portraits.rs) sont comptées en pas du jeu. Les rafraîchissements intermédiaires ne raccourcissent pas une émotion. Après une coupure, un changement d’étage ou d’identité, la nouvelle valeur de PV devient la référence. Chaque place a son propre historique.

| Événement | Choix initial | Durée ou condition |
|---|---|---|
| Dégâts | Douleur | 24 pas |
| Niveau gagné | Joie | 72 pas après l’impact éventuel |
| PV critiques | Inquiétude | Entrée à 25 % ou moins, sortie à 30 % |
| [Altération](EXP-0060-conditions.md) | Selon la famille, étourdissement, stupeur, soupir, colère ou tristesse | État actif |
| Soin d’au moins quatre PV | Sourire | 32 pas |
| Exploration | Neutre | Hors réaction |

Si la fiche ne contient pas l’expression, la sélection reste sur la même forme et recherche une émotion voisine, puis le neutre. Une fiche vide laisse la place au texte. Les seuils de réaction sont des choix d’affichage indépendants des règles du jeu.

## Contrôles

Le [paquet transitoire](../../apps/android-player/src/packet.rs) passe en version 2. La [validation Java](../../apps/android-player/src/PlayerFrame.java) vérifie les décalages et l’étendue des régions avant utilisation. Chaque publication possède sa police, ses portraits, les indices de bordure et ses propres images. Un consommateur qui saute une image n’a besoin d’aucune publication antérieure.

- Parcours de la copie de test, 6 822 pas. Les 3 888 images de donjon hors fondu ont toutes les quatre fiches et le décor. Le sprint et le menu des capacités conservent ce panneau. Deux pertes de PV déclenchent la douleur aux pas 4 180 et 6 203, puis le retour au neutre 24 pas plus tard. La récupération passive d’un point ne déclenche aucun sourire.
- Partie neuve, 31 500 pas. La vue à deux portraits et carte A est sélectionnée sur 4 388 images. Une perte de PV puis un malus de précision déclenchent successivement les expressions 2 et 5. Les PV critiques et le gain de niveau sont vérifiés en tests ciblés, sans prétendre les avoir vus sur ce trajet.
- Au pas 3 564 de la copie de test, la comparaison côte à côte à 1 240 × 1 080 et le contrôle de tous les canaux retrouvent 1 339 200 pixels identiques à la maquette validée. Une première version différait de six unités au maximum sur les tuiles teintées. Le calcul préalable avec le même arrondi entier corrige ce point.
- Le [banc Java](../../tools/android/tests/PlayerDungeonCheck.java) vérifie séparément les deux origines de carte, le clignotement, les marqueurs transparents, la disparition de la carte, les quatre voies de portrait et le rejet de 36 paquets invalides.
- Les essais de parcours utilisent le moteur réel, le même appel `PlayerActivity.frame` que sur l’appareil, le SDK 33 de Robolectric et son implémentation native de Canvas. Les images et les entrées personnelles restent hors du dépôt.

---

## TLDR

- Le panneau inférieur suit les deux cartes contrôlées et adapte les fiches à la taille de l’équipe.
- L’écran de référence à quatre portraits correspond exactement à la maquette à sa taille native.
- Les portraits fournis complètent les visages de la cartouche. Leur disponibilité varie par espèce et par expression.
