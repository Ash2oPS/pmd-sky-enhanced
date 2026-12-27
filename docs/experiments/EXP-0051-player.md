# Lecteur local 0.2.0 sur les deux écrans

Le 27 décembre 2026, le paquet ARM64 local de version 4 a été installé à l’accueil. Les contrôles après mise à jour retrouvent le paquet attendu, la même sélection et les mêmes octets de sauvegarde. Aucun réglage système n’a été écrit. Les images, le journal de l’appareil, la partie et la signature restent privés.

## Du pas au panneau

Le [moteur](../../apps/android-player/src/lib.rs) produit deux panneaux natifs et, lorsque la scène le permet, une texture et des commandes. Le [contrat des tableaux](../../apps/android-player/src/packet.rs) appartient au même paquet que [le lecteur](../../apps/android-player/src/PlayerFrame.java). Deux consommateurs empruntent des trames immuables au [producteur](../../apps/android-player/src/PlayerFeed.java). L’affichage principal passe par GLES et le secondaire par Canvas. R3 bascule la disposition DS. L3 sélectionne le lissage. Le pas et le son restent ceux de la machine.

Le [cycle Android](https://developer.android.com/reference/android/view/SurfaceHolder.Callback) et la [présentation secondaire](https://developer.android.com/reference/android/app/Presentation) imposent de traiter chaque surface selon sa propre durée de vie. La [préférence de fréquence](https://developer.android.com/media/optimize/performance/frame-rate) de l’application laisse le système décider du mode réel. Voir [EXP-0045](EXP-0045-display-clock.md) pour le contrôle des mouvements, [EXP-0049](EXP-0049-layers.md) pour les plans et [EXP-0050](EXP-0050-projection.md) pour le tactile.

## Résultats distincts

- **Hors écran sur la Thor.** Via la bibliothèque et les classes de l’APK, sur 1 800 pas à horloge contrôlée, 985 897 paires audio, 30 contrôles vidéo et 641 listes sur 641 concordent avec la référence. À 1 920 × 1 080, 1 907 soumissions dont 107 phases supplémentaires. Le calcul médian prend 6,729 ms et le 99e centile 11,685 ms. Le dessin médian prend 1,236 ms et le 99e centile 3,872 ms. Aucun dessin au-delà de 8,33 ms. Ce banc ne mesure ni les fenêtres visibles ni le haut-parleur.
- **Écrans physiques.** La partie a été reprise dans l’application. Avec le mode rapide activé sur l’appareil par son propriétaire, 529 présentations du panneau du haut pendant le déplacement correspondent à 114,976 Hz sur un intervalle d’environ 4,59 s. Une fenêtre de 127 présentations atteint 118,03 Hz. Les autres séquences descendent à environ 60 Hz. Ce sont des horodatages du compositeur, sans preuve de diversité de chaque image. La mesure distincte sur 300 pas produits dure 5,015 s, avec 276 publications supplémentaires et aucun pas perdu signalé.
- **Contrôle local.** Le test de l’interface utilise les classes de production, la bibliothèque Windows et Canvas natif sous Robolectric en API 33. La comparaison à même taille couvre le menu de départ, la carte, le menu d’exploration, le sac et les commandes de donjon. Le sous-menu des objets suit le bord droit de la liste. La compilation et le test JVM des règles géométriques restent indépendants des données privées.

## Limites reproduites après utilisation

Sur le parcours à quatre, le mode équipe et carte conserve un panneau natif entouré de noir. Le bandeau d’étage reste attaché à l’origine du rectangle central. L’ouverture des capacités recale le plan A2 et place un indicateur sur une case. La course de six cases désynchronise momentanément la caméra logique et le défilement A3. Les refus de ces deux cas font alterner les dispositions. Certains acteurs et effets coupés avant émission n’ont pas de commande graphique à prolonger. Le retour utilisateur indique que le gain de fluidité se remarque peu en donjon. Ces défauts sont à compter séparément de la cadence de présentation.

---

## TLDR

- Le lecteur local a produit des images sur les deux dalles de la Thor et repris une partie existante.
- La mesure physique confirme des présentations au-delà de 60 Hz sur le haut. La continuité de la course, les menus en donjon et le contrôle de tous les effets restent à traiter dans cette version.
