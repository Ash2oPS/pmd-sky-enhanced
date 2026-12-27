# EXP-0080 · Mise à jour locale et deux cadences

**VERIFIED, Thor ARM64, C2SP, 27 décembre 2026.** La version `0.3.0-local` (5) conserve l'identifiant et la signature du lecteur. Le code livré reste séparé des données du joueur. La console a accepté la mise à jour en place. Au dernier remplacement de cette version, la comparaison avant et après installation a confirmé les 20 fichiers suivis, dont les trois générations de la partie principale.

## Contenu privé

Le [script de transfert](../../tools/android/player.ps1) accepte séparément les dessins locaux et leur fichier de crédits. Il vérifie les noms, les tailles et les en-têtes avant installation. Un flux Base64 évite la fin prématurée du transfert de données binaires sous Windows. Le fichier temporaire privé est vérifié sur l'appareil avant publication sans écrasement. Un paquet déjà installé n'a pas à être renvoyé à chaque mise à jour. La console de test lit les portraits fournis localement. Les archives privées, le jeu et les sauvegardes restent hors du dépôt et de l'APK.

## Relecture reproductible

Le [banc Android](../../tools/android/tests/PlayerEngineCheck.java) utilise la bibliothèque ARM64 et les classes de l'APK, dans un espace d'essai séparé du profil actif. Une surface EGL hors écran reçoit la sortie. Sur un même départ et une même suite de commandes, comparer chaque fois le nombre de pas, les empreintes des panneaux natifs et du son, les changements de caméra et les coûts. Activer le rendu élargi et la lecture des fenêtres. Cette série mesure le compositeur 2D.

| Surface | Cadence demandée | Pas du moteur | Présentations | Intermédiaires | Moteur p95 | Rendu p95 |
|---|---:|---:|---:|---:|---:|---:|
| 1 920 × 1 080 | 60 Hz | 6 822 | 6 808 | 0 | 6,440 ms | 1,309 ms |
| 1 920 × 1 080 | 120 Hz | 6 822 | 7 990 | 1 182 | 7,322 ms | 1,301 ms |
| 5 120 × 2 160 | 120 Hz | 6 822 | 7 990 | 1 182 | 12,154 ms | 4,553 ms |

Le 95e centile indique la durée sous laquelle se trouvent 95 % des observations de la colonne. Les panneaux natifs et les 5 473 464 paires d'échantillons sonores concordent entre les cadences. À 120 Hz, dix pas en mouvement donnent vingt sorties distinctes dans la fenêtre contrôlée. Les vues immobiles peuvent être réutilisées.

Le parcours compte 3 909 vues de donjon, 3 888 bandeaux ancrés, 21 pas de sprint, 3 891 vues avec ombrage, 15 509 contours et 17 785 ombres. Le nombre de pixels de contact passe de 12 593 100 à 13 754 084 sur la surface plus large. Les compteurs de préparation ne prouvent pas à eux seuls la présence de chaque effet dans le mode relief.

## Limites

Le banc ne mesure ni les délais du compositeur Android ni le maintien de la fréquence une fois la console chaude. Les intervalles irréguliers observés en marche demandent un témoin de continuité image par image. Un gain de fluidité ne peut pas se déduire du seul nombre de présentations. Les réglages système de l'écran restent à la main du joueur.
