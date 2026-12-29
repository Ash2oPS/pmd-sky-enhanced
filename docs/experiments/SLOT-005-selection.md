# SLOT-005 · Choisir une sauvegarde au lancement

**29 décembre 2026, édition européenne C2SP révision 0, lecteur Windows x64 et Android sur hôte.** Les contrôles portent sur le sélecteur commun. La qualification physique du lecteur sur Thor reste dans SLOT-002.

## Parcours retenu

La maquette a été validée avec un titre générique. L’écran **Sauvegardes** s’ouvre après la vérification de la cartouche. La sélection montre la fiche. A ouvre le menu du jeu et lui laisse notamment le choix d’un épisode. Y lance une partie vierge. X donne accès au changement de nom, à la duplication, à la version précédente et aux archives. B revient en arrière. Avec une seule dalle, R passe de la liste à la fiche, puis alterne entre la fiche et le profil. Le [guide des commandes](../../README.md) décrit le retour depuis le menu principal.

Le [catalogue](../architecture/SAVE_SLOTS.md#catalogue-du-lecteur) conserve l’ancien emplacement et les générations natives. La consultation n’exécute aucun pas. Les confirmations sensibles s’ouvrent sur **Annuler**. Un changement depuis la consultation impose de relire la fiche. Une copie utilise un nouveau numéro et une génération normale relue. L’historique ne peut pas ressusciter une interruption. L’archivage est réversible. L’effacement définitif est absent du sélecteur.

## Lits et sommeil

Le [choix de la halte](SLOT-005-lecture.md) suit les étapes de la sauvegarde, sans changer l’endroit où le jeu reprendra. Les [fonds de donjon](SLOT-005-haltes.md) et les cartes ordinaires sont lus dans la cartouche vérifiée. Le [décor](../../crates/sky-nds/src/selection/art/rest.rs) ajoute deux vrais objets de couchage, même en expédition et dans le futur. Chaque paillasse vient des deux pièces de `h02p99a1.wan` ou de sa variante nocturne `h02p99c1.wan`. Le refuge et deux vues de la période à trois lits conservent la place libre à la Falaise Sharpedo. Une halte inconnue garde ses deux lits sur fond neutre. Un membre non identifié reste absent. Une fiche indisponible affiche le motif du refus.

Les [groupes d’animation](https://wiki.skytemple.org/index.php/Animation_ID) et le [format WAN](https://projectpokemon.org/home/docs/mystery-dungeon-nds/wanwat-file-format-r50/) ont guidé la lecture. Le [décodeur](../../crates/sky-nds/src/selection/art/room.rs) vérifie localement les deux poses, les durées, les directions et les pièces de chaque personnage. Il cherche EventSleep (13) puis Sleep (5) pour une forme dépourvue de la séquence de scène. Le héros est à droite et le partenaire à gauche. Les deux poses du duo de référence durent 501 et 585 ms. Le rythme du héros synchronise le duo si les séquences diffèrent. Aucune pose debout ne sert de repli.

## Observations sur le poste

- **Présentation.** Les deux surfaces de 1 920 × 1 080 et 1 240 × 1 080 ont été rapprochées de la maquette à taille identique. Sur 26 panneaux, 16 restent identiques à la première référence. Les dix autres incluent le changement demandé de scène ou de pose. Après cette retouche, les 26 panneaux concordent au pixel près à la première pose. La comparaison porte sur des fiches de présentation, y compris liste vide, une partie, homonymes, défilement, mono-écran, gestion, annulation et récupération.
- **Animation.** Le [banc de rendu](../../crates/sky-nds/src/selection/view/tests/sleep.rs) parcourt 44 vues de 17 contextes et un fond neutre. Il essaie sur les deux places 25 formes initiales et 46 évolutions, avec les deux séries d’identifiants. Les 6 390 combinaisons gardent chaque paillasse entière dans le cadre, sans chevauchement entre lits. Les 891 pixels opaques de chaque objet sont présents avant les acteurs et au moins 320 restent visibles aux deux poses. Deux exécutions ont produit les mêmes 190 sorties de sommeil et 30 panneaux du menu. Les situations tardives et les évolutions sont simulées.
- **Stockage.** Les 26 tests de `sky-saves` et les 17 [tests du catalogue](../../crates/sky-nds/src/storage/catalog/tests.rs) passent. Ils couvrent entre autres verrou réel, processus interrompu, état périmé, erreurs d’accès et de publication, identité du profil et dossiers hors inventaire. Le manque d’espace est simulé. Sur 20 mesures en release avec 12 parties et 24 générations, la médiane et le P95 valent 19,609 et 20,981 ms pour l’inventaire, 14,874 et 17,863 ms pour l’ouverture de la dernière ligne. Sur 25 dessins à chaud, les deux panneaux prennent 1,695 et 2,232 ms hors présentation.
- **Windows.** Le [parcours en fenêtres masquées](../../apps/desktop-player/src/session/tests/desktop.rs) passe désormais par le sélecteur pour une création de 70 050 trames et deux reprises de 3 050 trames chacune. Les quatre étages, les 72 paires d’images et les 131 072 octets de la sauvegarde concordent. Les [essais complémentaires](../../apps/desktop-player/src/session/tests/desktop/slots.rs) renomment deux parties de façon identique, annulent puis confirment l’archivage, désarchivent et jouent la seconde mission sur la copie pendant 49 397 trames. Les deux réouvertures retrouvent leurs octets respectifs. Abandonner une création laisse la liste intacte. Une corruption volontaire de la copie permet de récupérer une génération normale sous un autre numéro en préservant les deux sources. Une reprise de 2 651 trames consomme l’interruption une seule fois.
- **Commandes et transitions.** Quatre [contrôles du sélecteur Windows](../../apps/desktop-player/src/session/picker/tests.rs) couvrent notamment le pointage, la saisie française, le passage à un écran et l’arrêt de l’horloge hors focus. Le fondu réutilise les 110 ms du lecteur. Le [banc Android](../../tools/android/tests/selection-host.ps1) passe 12 contrôles Robolectric API 35, dont le fondu de 125 ms, la perte de focus, le clavier, les boutons maintenus, le glissement et le retrait d’une dalle. Le moteur JNI sur Windows retrouve les 11 paires d’images, la duplication et la reprise. Trois tests avec l’activité et le dessin hors écran passent. Retour au menu à la trame 666, reprise contrôlée à 903. Sur les deux dispositions, 4 032 pixels changent à gauche et 5 056 à droite entre les poses. Aucun changement hors de la bande, même après mise à l’échelle.

## Rejouer

Le banc utilise les références privées du [prologue Windows](M05-desktop.md), de la [seconde mission](M04-normal.md) et de [l’interruption](M04-isolated-replay.md). Indiquer les chemins des entrées en lecture seule et l’empreinte indépendante de la cartouche. Les profils de travail sont temporaires. Chaque dossier de captures doit être neuf sous `target`. Les fichiers de la cartouche, des commandes et des sauvegardes témoins ont conservé leurs empreintes.

```powershell
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_FRAMES = Join-Path $reference 'target/evidence/frames'
$env:SKY_MENU_INPUTS = $menuCommands
$env:SKY_NATIVE_INPUTS = $resumeCommands
$env:SKY_NORMAL_INPUTS = $prologueCommands
$env:SKY_SECOND_INPUTS = $secondCommands
$env:SKY_NORMAL_SAVE = $first
$env:SKY_SECOND_SAVE = $second
$env:SKY_CUT_SAVE = $quick
cargo test --locked --offline --release -p sky-saves
cargo test --locked --offline --release -p sky-nds --lib storage::catalog::tests:: -- --test-threads=1 --nocapture
$env:SKY_SLOT_OUTPUT = Join-Path $PWD 'target/selector-panels'
cargo test --locked --offline --release -p sky-nds --lib selection::view::tests::private_selection -- --exact --ignored --nocapture
$env:SKY_SLOT_OUTPUT = Join-Path $PWD 'target/selector-beds'
cargo test --locked --offline --release -p sky-nds --lib selection::view::tests::sleep:: -- --ignored --test-threads=1
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop session::picker:: -- --include-ignored --test-threads=1
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop session::tests::desktop::private_desktop_full_route -- --exact --ignored
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop session::tests::desktop::slots:: -- --ignored --test-threads=1
./tools/android/tests/selection-host.ps1 -Image $image -ExpectedSha256 $sha256 -Reference $reference -FirstInputs $menuCommands -ResumeInputs $resumeCommands -Capture
```

Les commandes `cargo xtask build-desktop`, `cargo xtask run`, `cargo xtask validate --android` et `cargo xtask test --release` ont réussi. La suite ordinaire compte 1 021 réussites, zéro échec et 52 essais sur demande, dont certains rejoués ci-dessus. Compilation du lecteur ARM64 avec NDK 27.2, contrôle des 11 entrées JNI et des segments ELF alignés sur 16 Kio. Compilation Java stricte avec JDK 17 et SDK 36, puis DEX pour API 26 minimum. L’APK de validation concerne uniquement le diagnostic.

**Non exécuté sur Thor.** Aucun appareil connecté, aucun APK joueur produit ni installé pour cette tâche. Les deux premiers chapitres fournissent les sauvegardes jouées. Le ressenti des commandes physiques, la cadence et le stockage sur la console, la coupure électrique, une session prolongée, les autres régions et les profils modifiés restent à vérifier. Le sélecteur n’ajoute aucune règle de jeu ni option de mod.
