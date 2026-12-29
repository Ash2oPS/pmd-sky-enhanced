# QOL-004 · Capacités rapides du meneur

**29 décembre 2026 · Édition européenne en français.** La maquette du losange a été validée sur la plage. La précision suivante retire le cadre de cible et toute commande de visée. Le contrôle porte sur les entrées, la règle de tour et le rendu des deux lecteurs sur PC. La sensation des gâchettes et la cadence physique sur Thor restent à vérifier.

## Utilisation

Le [manuel d’Explorateurs du Ciel](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_FR.pdf#page=11) décrit le favori L + A. Le [manuel de Méga Donjon Mystère, section 12](https://csassets.nintendo.com/noaext/image/private/t_KA_PDF/manual-3DS-pokemon-super-mystery-dungeon-en?_a=DATC1RAAZAA0#page=31) documente la combinaison d’un modificateur et des quatre boutons. La gâchette droite laisse les combinaisons d’origine disponibles.

| Situation | Résultat |
|---|---|
| Tour du meneur sur Android en affichage adaptatif | R2 affiche les quatre cases. A, B, X et Y reprennent les lignes 1 à 4 de la liste des capacités. |
| Windows | RT avec les boutons XInput, ou Maj avec les positions 1 à 4 de la rangée numérique. |
| Case vide, PP épuisés, attaque scellée ou interdite | Le refus reste sur la case. Les autres emplacements restent à leur place. Les capacités liées gardent l’accès par le menu. |
| Croix avec la gâchette | Aucune marche ni rotation. Le jeu conserve l’orientation du meneur. |
| Relâchement sans choix | Fermeture sans dépense. Un bouton encore baissé est retenu jusqu’à son relâchement. |
| Pression prolongée | Aucun second lancement automatique. Une nouvelle pression est requise au tour suivant. |
| Menu ou dialogue | Les commandes de la fenêtre restent prioritaires. Une décision commencée avant son ouverture ne peut pas la valider. |

## Règles et mesure

Le [lecteur de données](../../crates/sky-nds/src/world/moves.rs) confronte le groupe actif, les deux pointeurs de scène, l’équipe, l’acteur, sa case, les tables de capacités et les états reconnus. Le catalogue des libellés français est préparé depuis les données locales contrôlées. Ni le nom du joueur ni les informations sur des adversaires cachés n’entrent dans le dessin.

Le [contrôleur commun](../../crates/sky-nds/src/machine/shortcuts.rs) relit la proposition avant engagement. Il présente au programme le raccourci natif pour le seul emplacement demandé pendant un pas. Le bit de favori est rendu avant observation de la sauvegarde, sans toucher au dernier coup utilisé ni aux PP. La règle native reste responsable du résultat, même si le coup manque sa cible. Une commande ordinaire et les écrans DS conservent leur chemin d’origine.

Le [banc de combat](../../crates/sky-nds/src/machine/tests/shortcut.rs) démarre chaque machine à neuf, sans slot. Il compare deux chemins d’origine et le losange. Sur le premier étage, un quatrième emplacement de test est rempli de façon identique dans les trois machines et le favori initial est fixé au premier. Aucun ajout n’est enregistré. Chaque commande retire un PP au bon emplacement et un seul tour. Les quatre comparaisons retrouvent les mêmes acteurs, PV, positions, capacités et 40 octets de l’état aléatoire du donjon. Le curseur du menu reste sur la ligne précédente entre deux ouvertures.

Le compteur général diffère dès la trame suivant X dans le trajet menu, avant la sélection. À entrées natives équivalentes, les 1 600 valeurs de ce compteur concordent entre le losange et L + A. Aucun tirage n’est forcé. Le traitement natif retient la commande dès la trame du bouton. L’impact et le débit du PP peuvent intervenir plus tard.

Sur la plage, la référence utilise un favori préparé pour le test. Le losange part des trois capacités réelles sans favori. Une diagonale pendant R2 ne change ni la position ni la direction. Le même adversaire de face subit le premier impact au même pas. Le voisin en diagonale reste indemne à cet instant. Les observations après 600 trames concordent, à l’exception de l’affectation du favori délibérément différente au départ. La révision de stockage reste nulle.

## Affichage

Le [dessin commun](../../crates/sky-nds/src/video/diamond.rs) reprend la police résidente et la géométrie validée à 1 920 × 1 080. Le calque 920 × 540 occupe 1 987 200 octets. Un changement de contenu ou de disposition le renouvelle. L’apparition prend 95 ms, la fermeture 85 ms, sans attendre la fin d’une transition pour consommer un appui.

La [vue Android](../../apps/android-player/src/PlayerMoves.java) reste sur le panneau de jeu. Le journal de combat passif dispose de la partie inférieure gauche pendant le choix. Les [événements Android](https://developer.android.com/games/sdk/game-controller/controller-input) d’axe et de bouton sont regroupés par connexion. Le profil de référence est celui de la Thor. Sur Windows, les indications suivent la rangée de chiffres ou les [boutons XInput](https://learn.microsoft.com/windows/win32/api/xinput/ns-xinput-xinput_gamepad). Quand le journal est visible, le lecteur Windows place les capacités au-dessus. À l’échelle 1× il emprunte le panneau d’aide.

## Vérifications sur hôte

- **Données.** Au premier étage et sur la plage, dix lectures des trois capacités connues et de leurs PP concordent avec les pixels du menu. Les 520 noms exploitables du catalogue fourni tiennent dans les cadres. Les bonus de maximum de PP ont un témoin synthétique. La lecture d’un meneur placé ailleurs que dans le premier emplacement est également couverte en simulation.
- **Android sur PC.** Les 20 tests de manette, les 7 tests de contacts et les contrôles de projection passent. Le rejeu JNI exerce l’ouverture, la fermeture, une touche maintenue, une diagonale, le refus de la quatrième case vide et une sélection tactile. La pression demeure traitée pendant l’apparition. Le retour après un appui annulé a un cas de test sur contact maintenu jusqu’au geste suivant.
- **Conformité visuelle.** Le contrôle à 1 920 × 1 080 utilise le calque réel de la trame 38 382 sur le fond de référence pour isoler l’interface. L’écart maximal est d’une unité par canal après composition. Aucun changement hors du losange. La capture complète de la même trame montre également le journal. Son déport initial laissait un rectangle éclairé différemment en 2D. La projection conserve maintenant les priorités de décor sous la fenêtre et retrouve l’alpha uniquement quand le mélange d’origine est reproductible. Les comparaisons des calques, le rendu Canvas et le rendu OpenGL hors écran sont des preuves distinctes.
- **Windows.** Les [deux parcours masqués](../../apps/desktop-player/src/session/tests/attacks.rs) vérifient le premier étage et la plage. L’inversion et les dispositions donnent six configurations. Les chiffres et les boutons de manette sont lus sur le panneau qui reçoit le geste. Après correction de l’échantillonnage, les douze traits horizontaux des six lettres P restent visibles aux deux échelles.
- **Coût indicatif sur PC.** Pour 100 compositions du client Windows de 1 024 × 412 au premier étage, les médianes sans puis avec calque déjà peint sont de 186 et 304 µs. Les P95 sont de 196 et 312 µs. Ces mesures excluent la simulation et la présentation Win32. Le premier dessin du panneau est distinct de ces compositions. Le catalogue prend 13 416 octets hors en-tête. Le lecteur Android garde un tampon de transfert et une image en plus du calque Rust.
- **Limites.** La bibliothèque du lecteur est compilée en ARM64, API 26, et son export JNI contrôlé. Pas d’installation, d’intervention sur les sauvegardes du joueur, de manette réelle ni de mesure des écrans physiques.

Les contrôles ont utilisé Windows x64, Rust 1.100.1, JDK 17 et les outils Android 36. Le rendu en relief est une composition hors écran de la scène OpenGL et des calques de l’hôte issus du même pas. La maquette et l’interface ont été comparées côte à côte, y compris sans cadre sur le terrain. Les images et les données de test restent privées. La vérification du lecteur n’utilise pas le paquet de diagnostic produit par `cargo xtask validate --android`.

## Reproduire sur PC

Utiliser la source privée fournie, son empreinte connue et les commandes normales du prologue. Tous les rendus et journaux restent dans les dossiers ignorés.

```powershell
$env:SKY_QOL_IMAGE = $image
$env:SKY_QOL_SHA = $sha256
$env:SKY_QOL_INPUT = $normalInputs
cargo test --locked --offline --release -p sky-nds --lib 'machine::tests::shortcut::' -- --ignored --nocapture
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_NORMAL_INPUTS = $normalInputs
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop session::tests::attacks -- --ignored --nocapture
./tools/android/tests/controller-host.ps1
./tools/android/tests/displays-host.ps1
./tools/android/tests/moves-host.ps1 -Image $image -ExpectedSha256 $sha256 -InputPath $normalInputs -CompareApproved
```

Le [contrôle de rendu](../../tools/android/tests/MovesCheck.java) utilise la bibliothèque JNI Windows, les événements Android simulés et le dessin Canvas natif de Robolectric API 35. L’option de comparaison requiert les deux images privées de la scène et de la maquette sans viseur. La portée physique, les profils personnalisés, la progression tardive et les effets encore inconnus relèvent des contrôles complémentaires de QOL-001 et INPUT-003.
