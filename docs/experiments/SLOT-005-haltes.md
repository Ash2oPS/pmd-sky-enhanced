# SLOT-005 · Décors des haltes

**Vérifié sur Windows x64, cartouche européenne C2SP révision 0.** Le [lecteur de cartes](../../crates/sky-nds/src/selection/art/map.rs) reconnaît 62 plans qui partagent un graphisme jaune de travail. Le [sélecteur](../../crates/sky-nds/src/selection/art/map/camp.rs) restitue les 20 haltes identifiées et écarte les 42 plans non qualifiés. Il ne crée ni étage ni sauvegarde.

Les indications sur les [niveaux](https://projectpokemon.org/home/docs/mystery-dungeon-nds/level-system-in-the-pmd-explorers-games-r43/) et le [conteneur de ressources](https://projectpokemon.org/home/docs/mystery-dungeon-nds/pmd2-pack-file-format-r42/) ont été recoupées sur le matériel fourni. Le [contrôle local](../../crates/sky-nds/src/selection/art/map/camp/tests.rs) relit la table ARM9, le module 11 et les étages de `BALANCE/mappa_s.bin`. À la Faille Spatiale, les plans 97 et 98 renvoient ainsi aux thèmes 55 et 56. Le plan 102 du Cratère Obscur utilise le thème 57.

Le terrain de chaque bloc de 24 × 24 pixels et ses huit voisins déterminent les motifs possibles dans `DUNGEON/dungeon.bin`. Le menu conserve la première palette et choisit une variante stable par carte et par bloc. La [position des acteurs](https://projectpokemon.org/home/docs/mystery-dungeon-nds/pmd2-ssa-r48/) est distincte du fond. Les [scènes de retour après défaite](https://wiki.skytemple.org/index.php/List_of_Script_Locations) montrent souvent le duo allongé au sol. À la Falaise Sharpedo, les paillasses sont des objets séparés.

Le [sélecteur de sauvegardes](SLOT-005-selection.md) compose toujours deux paillasses avant d’y dessiner les acteurs endormis. Cette règle de présentation vaut aussi pour les haltes où le scénario laisse les acteurs au sol. Elle ne modifie aucun placement en jeu.

Les cinq tests ciblés passent en release. Avec le même choix de motifs, les 4 268 160 pixels des haltes concordent avec le décodeur de laboratoire indépendant. Les 2 290 752 pixels de neuf fonds ordinaires concordent avec les témoins locaux. Sur une lecture par halte, la médiane est de 508 µs et le P95 de 715 µs, hors chargement de la cartouche et dessin du menu.

La répartition des variantes décoratives est propre à l’aperçu. Ces comparaisons ne mesurent ni la fidélité à une scène jouée ni les performances sur Thor. La simulation reste à zéro trame, zéro cycle et zéro écriture native.

## Rejouer

Fournir le chemin de la cartouche et son empreinte connue indépendamment. La variable facultative `SKY_CAMP_OUTPUT` désigne un dossier neuf sous `target` pour les images BGRA.

```powershell
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
cargo test --locked --offline --release -p sky-nds --lib selection::art::map:: -- --include-ignored --test-threads=1 --nocapture
```
