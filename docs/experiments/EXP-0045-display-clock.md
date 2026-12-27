# EXP-0045 · Présentation indépendante du pas de jeu sur Android

**VERIFIED, Thor ARM64, 27 décembre 2026.** Le banc passe par le véritable adaptateur JNI, le lecteur de cartouche, une racine de sauvegarde indépendante, la publication Java et le GPU. Les échéances de présentation sont simulées sur une surface EGL hors écran. Aucun haut-parleur, changement de fréquence système ou écran physique ne participe à cet essai.

## Fonctionnement

Les références Android sur [les rappels de trame](https://developer.android.com/reference/android/view/Choreographer.FrameCallback), [les demandes de fréquence](https://developer.android.com/media/optimize/performance/frame-rate), [la durée de vie de SurfaceHolder](https://developer.android.com/reference/android/view/SurfaceHolder.Callback) et [le rythme de présentation des jeux](https://developer.android.com/games/sdk/frame-pacing) distinguent l’horodatage, la soumission et l’affichage. La bibliothèque de synchronisation des jeux Android ne s’insère pas directement dans les deux sorties actuelles dont une utilise le canevas Android. Cette expérience mesure d’abord la chaîne complète avant la fenêtre, sans dépendance de jeu externe.

- [Le propriétaire du moteur](../../apps/android-player/src/PlayerActivity.java) échantillonne une horloge monotone. [Le planificateur Rust](EXP-0036-pacing.md) accorde zéro, un ou deux pas. Une seule lecture des commandes et une soumission audio par pas, y compris lors d’un rattrapage. Chaque lot reçoit ses échéances théoriques, sans addition répétée d’une période arrondie. La fin de l’intervalle actif est horodatée à la suspension. La fermeture de la piste ne crédite pas de temps supplémentaire.
- [Le pont JNI](../../apps/android-player/src/lib.rs) valide les longueurs et les coordonnées avant le pas. La VM garde la propriété des six tableaux. Les appels sur une autre session ou hors réservation échouent. Un échec après mutation arrête la session, sans répétition du pas. Les échantillons stéréo sont déposés dans la [file audio bornée](EXP-0044-audio-queue.md).
- [Le paquet éphémère](../../apps/android-player/src/packet.rs) porte version, échéance, périodes écartées, dimensions de l’atlas, nombre de rectangles, type de scène, mouvement, boîte d’origine, carte, équipe et observations de fenêtres. La version 1 réserve 64 entiers d’en-tête, 40 par fenêtre et 7 par glyphe. Aucun pointeur de la machine ou de la VM ne quitte son propriétaire. Les préfixes initialisés sont contrôlés, les autres données ne sont jamais interprétées. Ne pas conserver les contenus personnels.
- [Cinq jeux de tampons](../../apps/android-player/src/PlayerFeed.java) bornent la mémoire. Deux publications consécutives peuvent être consultées, deux lectures plus anciennes peuvent finir, un propriétaire prépare le pas suivant. Le verrou protège uniquement les références et les emprunts. Une pause vide les publications et change de génération. Le moteur ne patiente ni sur un dessin ni sur la disponibilité du GPU.
- La [surface principale](../../apps/android-player/src/PlayerSurface.java) demande le prochain rappel au fil de rendu. La surface auxiliaire avance à chaque nouvelle publication disponible. La marge de 11 ms avant interpolation est un point de départ à réévaluer sur les fenêtres réelles. Chaque phase dépend du temps du rappel, de la dernière échéance et de deux états consécutifs. Le [dessin GLES](../../apps/android-player/src/PlayerBlitter.java) charge une seule texture par pas, puis ne modifie que les positions. Un écart de génération, de taille ou de suite force l’image courante. Sur perte de contexte, l’hôte tente le canevas et le cadrage d’origine.

## Contrôles distribuables

Exécuter depuis la racine avec le JDK 17. Les tests ne demandent aucun contenu de jeu.

```powershell
cargo test --locked --release -p sky-player --test presentation
$files = 'PlayerFeed','PlayerFrame','PlayerLayout','PlayerClock' | ForEach-Object { "apps/android-player/src/$_.java" }
javac --release 8 -Xlint:all -Werror -encoding UTF-8 -d target/feed-check @files tools/android/tests/PlayerFeedCheck.java
java -cp target/feed-check org.skyfoundation.player.PlayerFeedCheck
```

Les deux tests Rust valident le transport sans VM. [Le contrôle Java](../../tools/android/tests/PlayerFeedCheck.java) a tenu 100 000 publications avec deux lecteurs sur Windows et Android. Les 228 975 instants vérifiés correspondent à la fraction de période attendue. Une génération expirée, une taille de texte invalide et une double libération sont refusées.

## Contrôle privé de reprise

[Le pilote de test](../../tools/android/tests/PlayerEngineCheck.java) reste en dehors de l’APK. Compiler les sources du lecteur et ce pilote ensemble pour l’API 26 avec le JDK et les outils du [script de construction](../../tools/android/build.ps1). Compiler la bibliothèque de production en mode optimisé pour ARM64 et vérifier les empreintes des fichiers locaux avant exécution. Dans le bac à sable de développement, créer une racine neuve sous le cache, isolée du dossier actif. Lier en lecture seule l’image vérifiée, son identité et la source de test, sans hériter de la tête de sauvegarde de la partie. Le pilote refuse une racine en dehors de la forme de test prévue. Retirer les seuls fichiers de test après contrôle. Ne jamais déposer une image utilisateur dans un répertoire partagé.

Lancer avec `app_process` sous l’utilisateur du lecteur de développement, avec le DEX comme chemin de classes. Les arguments sont la racine de test, les noms de bibliothèque et de parcours placés dans le parent, le nombre de pas, la fréquence, la largeur et la hauteur. Deux bornes facultatives activent les relectures complètes de pixels sur un intervalle. Chaque exécution teste aussi une demande hors réservation, une destination trop courte, une pause virtuelle de neuf secondes et un identifiant fermé. La lecture audio est désactivée. Les 30 contrôles vidéo et les 985 897 paires stéréo de chaque reprise de 1 800 pas concordent avec la référence PC. Les 641 occurrences de listes ont toutes un texte exact. Les 55 803 glyphes émis ont tous une entrée de couleur disponible.

| Surface | Rappels simulés par seconde | Rappels | Soumissions | Phases supplémentaires | Dessin médian | P99 | Dessins > 8,33 ms |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 920 × 1 080 | 60 | 1 806 | 1 800 | 0 | 1,143 ms | 1,232 ms | 0 |
| 1 920 × 1 080 | 90 | 2 708 | 1 854 | 54 | 1,176 ms | 1,323 ms | 0 |
| 1 920 × 1 080 | 120 | 3 611 | 1 907 | 107 | 1,162 ms | 1,449 ms | 0 |
| 3 840 × 2 160 | 120 | 3 611 | 1 907 | 107 | 3,179 ms | 3,569 ms | 0 |
| 5 120 × 2 160 | 120 | 3 611 | 1 907 | 107 | 4,007 ms | 4,420 ms | 1 |
| 7 680 × 2 160 | 120 | 3 611 | 1 907 | 107 | 5,398 ms | 5,894 ms | 2 |

Le coût de dessin inclut le transfert éventuel, la soumission et `glFinish`. Le pilote exécute en série calcul et dessin pour les mesurer. Les mesures d’une ligne correspondent à un seul passage sur charge partagée. Les 106 pas avec déplacement sont peu nombreux dans ce scénario. Éviter de déduire une fréquence de mouvement d’une moyenne sur les écrans fixes.

## Contrôle de déplacement continu

Un second parcours de 2 820 pas contient 1 800 pas de marche avec demi-tours. Les 47 contrôles vidéo et les 1 544 572 paires audio concordent à 60 et 120 Hz en 1080p et à 120 Hz en 5 120 × 2 160. Chaque exécution à 120 Hz donne 4 656 soumissions pour 5 657 possibilités, dont 1 836 phases supplémentaires sur le trajet entier. Une suspension volontaire au milieu interrompt l’historique.

Sur la fenêtre de marche `[1001, 2801[` en 1080p, un passage distinct relit tous les pixels après chaque échange. 3 607 images sur 3 608 diffèrent de leur prédécesseur immédiat. Les 1 808 phases supplémentaires diffèrent toutes de l’image précédente. La comparaison complète ralentit fortement l’expérience. Le test mesure la diversité des images sous horloge contrôlée. Les panneaux visibles dépendent aussi du compositeur, des transitions et du rythme réel des fils.

La relecture exhaustive en 5 120 × 2 160 donne aussi 3 607 changements sur 3 608 et 1 808 phases distinctes sur 1 808. Elle prend 755,65 s. Avec la synchronisation forcée, le dessin médian prend 11,224 ms et dépasse 8,33 ms sur 3 609 soumissions. Cette définition est une preuve de couverture et de diversité, sans qualification à 120 Hz.

---

## TLDR

- Le GPU de la Thor a produit des positions intermédiaires différentes en 1080p sans modifier le son, les commandes ou la vitesse de jeu.
- Le passage hors écran va jusqu’à 7 680 × 2 160. Il ne garantit pas la cadence sur un écran externe.
- Contrôler les fenêtres réelles et les intervalles physiques avant de qualifier le 120 Hz visible.
