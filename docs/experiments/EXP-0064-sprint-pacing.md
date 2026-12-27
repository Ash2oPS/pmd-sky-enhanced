# EXP-0064 · Lisser les pas doubles du sprint

**Vérifié en local sur Windows le 27 décembre 2026.** Le moteur et les commandes de course de la partie d’essai produisent quatre passages où le décor reste à la même position avant de sauter de 24 pixels logiques. La [sonde de défilement](EXP-0055-scroll.md) le confirme avant la publication du nouvel état. En 1 920 × 1 080, ce sont 120 pixels physiques par case. L’ancienne limite de déplacement écartait même cette interpolation.

## Essai à horloge constante

La bibliothèque du lecteur exécutée via JNI sur PC a produit les 5 905 premiers pas du trajet. Deux échantillons de [présentation](../../apps/android-player/src/PlayerFeed.java) ont été demandés aux quarts et trois quarts de chaque période invitée. Le jeu reste cadencé par le [planificateur Rust](EXP-0036-pacing.md). Aucun bouton supplémentaire, pas simulé, réveil du moteur ou décalage audio n’est injecté par le fil d’affichage.

| Pas du jeu | Déplacement invité | Échantillons du fond, depuis la position de départ de la case |
|---|---|---|
| 5 890 | Attente confirmée | 0, 0 |
| 5 891 à 5 898 | Quatre cases en huit pas | −15, −45, −75, −105 pour chacune |
| 5 899 et 5 900 | Fin des deux dernières cases | −30, −90 pour chacune |
| 5 901 | Arrêt | Position finale |

Les six cases couvrent 720 pixels. On observe vingt positions intermédiaires différentes en dix périodes au lieu des six positions d’arrivée brutes. Il s’agit d’échantillons du programme, sans mesure du rafraîchissement physique. Les dessins des poses restent ceux fournis par le jeu. Les menus, la logique à tour de rôle et les images fixes ne produisent pas de nouvelles poses à 120 Hz.

## Coût et garde-fous

Une position répétée ne suffit pas. Le marqueur d’attente doit être actif en sprint, la caméra fixe, la publication adjacente, et le périmètre de la scène inchangé. Sur la sortie interpolée, le second pas occupe le temps d’un doublon. Le retard supplémentaire maximal est une période invitée, environ 16,72 ms, pendant cette séquence. La fin de la course ne tronque pas le dernier pas. La sortie à 60 et la carte utilisent directement la dernière publication.

Trois générations de présentation, deux lecteurs et un producteur nécessitent six emplacements réservés, un de plus qu’avant. Les données restent empruntées, sans copie complète côté affichage. Un changement de génération, de taille ou de scène ou une perte du planificateur casse la continuité. [Le test JVM](../../tools/android/tests/PlayerFeedCheck.java) vérifie les vingt phases, les ruptures, l’échantillon juste antérieur à chaque publication et 100 000 publications avec deux lecteurs actifs. [Android](https://developer.android.com/games/sdk/frame-pacing) décrit le rôle du rythme de publication. Les [indications de fréquence](https://developer.android.com/media/optimize/performance/frame-rate) laissent la décision finale à la plateforme.

---

## TLDR

- Le sprint testé donne quatre positions régulières par case lorsqu’une case prend deux pas.
- La vitesse du jeu reste celle du moteur Rust. Le coût inclut un tampon et jusqu’à un pas de retard visuel en course.
- Il reste à mesurer la régularité des présentations sur la Thor avec cette version.
