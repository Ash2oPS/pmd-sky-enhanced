# QOL-005 · Temps réel tactique en donjon

**30 décembre 2026 · Édition européenne C2SP révision 0, français.** Sur le lecteur, ouvrir **L3 + R3**, choisir **Rythme en donjon** et valider avec **A**. Sous Windows, **F1** ou **Options** puis les flèches et **Entrée** produisent le même choix. **B** ou **Échap** annule. Le tour par tour est le réglage initial. Le choix reste local au lecteur et vaut pour les parties suivantes.

## Expérience de jeu

Le meneur se déplace dans les huit directions de la grille. Les autres acteurs peuvent agir quand il ne bouge pas. Taper A déclenche une attaque ordinaire. Une pression maintenue ne donne pas une série d’attaques. Laisser le héros immobile ne sélectionne pas le repos. Maintenir explicitement B + A le soigne selon les règles du jeu et vide progressivement son Estomac.

En maintenant R2, RT ou Maj, le joueur choisit une capacité [dans le losange](QOL-004-losange.md), sans changer de direction. La récupération des autres acteurs continue pendant une action confirmée. Garder la gâchette enfoncée permet de rouvrir le choix après cette action, avec une pression distincte par capacité. La carte détaillée, le sac, les dialogues et les autres décisions ont la priorité. La perte de focus suspend le lecteur. Le retrait de la manette active en donjon ouvre les options en temps réel.

La lueur orange signale la préparation de certaines attaques. Un pas de côté peut sortir le meneur de la ligne. Le partenaire peut alors renoncer à le suivre dans la trajectoire, mais une zone déjà occupée et un effet de salle restent dangereux. Les attaques spéciales à préparation native conservent leurs propres règles.

## Protocole du cœur

Le [manuel français, p. 12–15 et 26–27](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_FR.pdf#page=14) décrit la dépendance au tour du joueur, le repos, la santé et l’Estomac. Une [attente automatique après inactivité](https://quasistellar.itch.io/hollow-dungeon/devlog/181030/realtime) aurait imposé ces coûts au meneur. Le [combat sur grille de Legend of Grimrock](https://store.steampowered.com/app/207170/Legend_of_Grimrock/) illustre le maintien des cases en temps réel. Ces exemples ont servi à comparer les gestes et le rythme.

Les [symboles publics du module 29](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L2481-L2511), les [phases](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon.h#L558-L581) et les [champs des actions](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L303-L343) ont orienté les observations. Les sites ont été vérifiés dans la machine locale, sur une reprise et sur la plage. Aucun code tiers de jeu, aucune instruction de cartouche ni extrait de sauvegarde ne sont incorporés au lecteur.

1. Le [contrôleur](../../crates/sky-nds/src/machine/shortcuts.rs) prête au moteur son horloge pour un pas. Les [contrôles de contexte](../../crates/sky-nds/src/machine/realtime/room.rs) vérifient le module, le couple de pointeurs, le lieu, le meneur actif, le numéro d’apparition et les liens entre les entités et leurs fiches. Les sites utilisés sont comparés aux octets de la source vérifiée. Aucune liste de donjons ou de coordonnées de scénario ne commande l’activation.
2. Le [moteur de blocs](../../crates/sky-nds/src/hardware/ports.rs) s’arrête avant les points de décision ARM9. Le [traitement commun](../../crates/sky-nds/src/machine/realtime/dispatch.rs) sert aussi à l’interpréteur. Le programme peut accepter la commande du joueur avant toute décision autonome. À l’attente suivante, le contrôleur peut faire terminer la lecture sans action du meneur. Il ne simule aucun bouton de repos. Le retour à cette même décision ne donne pas un second tick de régénération, même après une bascule pendant une animation.
3. Le [calendrier](../../crates/sky-nds/src/machine/realtime.rs) retient une échéance par apparition. Une occasion refusée par le jeu reste interdite. Une décision précoce est différée pour ce seul acteur. Les disponibilités sont évaluées à l’instant de début du groupe d’actions, pour éviter qu’une animation longue ajoute les attaques de tous les autres acteurs. Aucun rattrapage de veille ou de menu. Les résolutions, les collisions, les tirages, les PP et les sorties d’étage restent natifs.
4. Le [contrôle de capacité](../../crates/sky-nds/src/world/moves.rs) consulte le type, la portée effective, les frappes, l’état de l’acteur et les PP. Pour une attaque directe, le seuil de puissance est de 6 jusqu’à 40 PV maximum de base du meneur et de 8 ensuite. Les frappes multiples et certaines attaques de zone ou à distance sont également annoncées. La décision reste chez l’attaquant. Une nouvelle vérification protège sa direction, sa case, sa capacité et son identité. Le programme résout ensuite les cibles présentes. La préparation ne dépense pas de PP et ne relance pas le choix aléatoire.
5. Le [signal](../../crates/sky-nds/src/video/warnings.rs) ne colore que les pixels visibles du corps associé à l’attaquant. Il disparaît si cette association est incertaine. Une décision autonome sans urgence ne doit pas intercaler de nouvelles animations dans le délai d’esquive. Pour le [journal de combat](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L11535-L11557), attendre la fin du défilement suffit. La pause de lecture supplémentaire n’est retirée que si la seule fenêtre est le journal passif.

### Réglages de départ

Les valeurs sont des pas de simulation actifs à la [cadence nominale](../performance/BUDGETS.md), indépendants des sorties à 60 ou 120 Hz. Elles ne garantissent pas la durée réelle sur une console en charge.

| À vitesse normale | Pas | Durée indicative |
|---|---:|---:|
| Première décision autonome à l’arrêt | 54 | 0,90 s |
| Marche du partenaire | 24 | 0,40 s |
| Marche adverse, repos volontaire répété | 36 | 0,60 s |
| Récupération de l’attaque ordinaire du meneur | 40 | 0,67 s |
| Récupération d’une attaque de l’IA | 48 | 0,80 s |
| Avertissement de frappe | 33 | 0,55 s |

## Essais sur PC

**Parcours sans modification des personnages.** Le [pilote de test](../../crates/sky-nds/src/machine/tests/realtime/pilot.rs) démarre chaque machine à neuf. Après les commandes du prologue ou de la reprise, il choisit ses déplacements depuis le terrain et envoie uniquement des commandes normales et des raccourcis. Le pilote reste exclu des lecteurs. Un trajet perdant pendant la mise au point a également atteint la sortie de défaite. Les parcours retenus ont donné les résultats suivants.

| Origine | Étages franchis | Directions observées | Résultat |
|---|---:|---:|---|
| Début du jeu | 4 | 8 | Combat de la plage remporté et retour en scène |
| Interruption au deuxième étage | 3 | 7 | Même combat remporté après reprise |
| Sauvegarde normale, mission suivante | 6 | 8 | Sortie du deuxième donjon |

**Combat préparé en mémoire de laboratoire.** Le [test de trajectoire](../../crates/sky-nds/src/machine/tests/realtime/combat.rs) place un adversaire sur une case libre avec une frappe frontale. Les deux variantes partent de 27 PV. Sur le dernier passage, le héros termine à 17 PV sur place et à 28 PV après le pas de côté, qui permet la régénération ordinaire. Le partenaire reste à 32 PV sur l’esquive. Les trois parcours, dont un avec 260 trames de réflexion sous R2, débitent un seul PP. Le test couvre aussi la désactivation pendant la préparation et pendant le tour de l’adversaire.

**Temps et contrôles.** Le [test de vitesse](../../crates/sky-nds/src/machine/tests/realtime/speed.rs) prépare les compteurs d’effet en mémoire. Sur 242 pas, le même ennemi a changé de case 3, 6, 11, 16 et 21 fois aux vitesses ½, 1, 2, 3 et 4. Le refus temporaire d’une phase n’efface pas son échéance. Le [test des commandes](../../crates/sky-nds/src/machine/tests/realtime/inputs.rs) ferme le menu avec B tout en maintenant R2, vérifie le retour du losange et déclenche trois capacités distinctes. Les autres acteurs bougent entre les choix. La carte détaillée et le menu conservent les positions. Un maintien de A sur 116 pas donne un seul coup. Les pressions répétées ont donné six débits en 245 pas. Le maintien volontaire de B + A a donné trois repos en 85 pas, sans coup supplémentaire au relâchement de B.

**Interruptions.** Pendant la préparation d’une attaque, le [test de sauvegarde](../../crates/sky-nds/src/machine/tests/realtime/interruption.rs) ouvre le menu du jeu et effectue une nouvelle interruption. Les trois régions de contrôle sont valides. Une machine neuve charge l’EEPROM de travail, consomme l’interruption une seule fois et retrouve les PV et les PP contrôlés. Le choix de rythme, l’imminence d’un coup et l’entrée en attente ne sont pas sérialisés. Aucun accès en écriture au slot source.

**Signal visuel.** Sur la plage, le premier essai intégré gardait la teinte pendant 328 trames, avec plusieurs animations étrangères. Après correction, le [test de rendu](../../crates/sky-nds/src/machine/tests/warnings.rs) relève 33 trames visibles sur les 33 prévues pour le premier avertissement naturel. Un test complémentaire active séparément puis ensemble les deux alertes pendant 41 trames et vérifie sept refus, dont les silhouettes cachées. Le même balayage est comparé en vue native, adaptée et en relief.

**Coût et concordance.** Sur [48 pas identiques](../../crates/sky-nds/src/machine/tests/realtime/parity.rs) avant la première décision autonome, les médianes de calcul et de dessin natif du lecteur sans fenêtre valent 3,487 ms en mode classique et 3,406 ms avec le temps réel armé. Les P95 valent 4,696 et 4,660 ms. L’échantillon ne permet pas de conclure à un gain de vitesse. Sur 680 pas supplémentaires en temps réel, l’interpréteur et le moteur de blocs concordent à chaque étape sur les processeurs, la mémoire, les panneaux et le son.

### Lecteurs et interfaces

- **Windows.** Le [test du panneau](../../apps/desktop-player/src/session/options/tests.rs) utilise des fenêtres masquées, les gestes XInput simulés, le clavier et la souris. L’ouverture suspend le moteur. Le débranchement en jeu et en sortie de pause force une décision explicite. Le réglage est retrouvé après réouverture. Les dispositions combinées et séparées, les inversions et les deux échelles sont comparées. Les seuls écarts par rapport à la maquette Thor sont les valeurs et flèches des quatre lignes fixes propres au lecteur Windows.
- **Android sur hôte.** Les [deux états du panneau](../../tools/android/tests/OptionsPaintCheck.java) à 1 240 × 1 080 sont identiques aux canevas approuvés. Les tests utilisent la police de la cartouche et le rendu de repli, les fondus de 95 et 85 ms, le mode DS dès l’ouverture et le mode adaptatif. Les suites passent 30 contrôles de manette, 17 d’options, 7 de toucher et 13 du sélecteur. Elles couvrent les deux sticks d’une même manette, les touches et axes simultanés, les annulations tactiles, le retrait de panneau et la reprise. Le [rejeu JNI](../../tools/android/tests/MovesCheck.java) garde le losange ouvert pendant 900 pas sur quatre dispositions DS et une disposition adaptative. Après 180 pas immobiles en mode classique, une nouvelle entrée du journal est visible 61 pas après la bascule. Les onze paires de panneaux du sélecteur concordent et les quatre essais de dessin de la sélection passent.
- **Limites.** La simulation peut terminer une animation avant de redonner la main. Le temps réel ne rend pas les résolutions simultanées. Les deux premiers donjons ont été parcourus. Les épisodes tardifs, toutes les combinaisons de statuts et l’endurance sur console n’ont pas été parcourus. Aucun essai physique sur Thor pour cette modification.

### Vérifications générales

Le lecteur Windows et [Preview Android 0.4.0-local](M06-preview.md) ont été construits. Les commandes `cargo xtask validate --android` et `cargo xtask test --release` donnent chacune 1 043 réussites, aucun échec et 70 cas sur demande. Les 15 cas privés du temps réel et des avertissements ont été exécutés séparément, ainsi que les cinq contrôles Windows du panneau. Le banc synthétique CPU et Vulkan et les sept relectures du laboratoire passent sur PC. Le paquet produit par la validation générale est celui du diagnostic. La construction de Preview est distincte.

## Reproduire

Rust 1.100.1, Windows x64, JDK 17 et banc Android API 35. Utiliser uniquement la source vérifiée et les commandes des [parcours de référence](M05-desktop.md), de la [seconde mission](M04-normal.md) et de [l’interruption](M04-isolated-replay.md). Le dossier des références de pause est `private/rythme-donjon/approved`. Chaque sortie doit être neuve. Les tests privés restent exclus de la suite ordinaire.

```powershell
$env:SKY_QOL_IMAGE = $image
$env:SKY_QOL_SHA = $sha256
$env:SKY_QOL_INPUT = $normalInputs
$env:SKY_NORMAL_SAVE = $normalGeneration
$env:SKY_SECOND_INPUTS = $secondInputs
$env:SKY_CUT_SAVE = $interruptionGeneration
$env:SKY_NATIVE_INPUTS = $resumeInputs
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_NORMAL_INPUTS = $normalInputs
$env:SKY_MENU_FRAMES = Join-Path $reference 'target/evidence/frames'
$env:SKY_DESKTOP_OPTIONS = Join-Path $PWD 'target/rythme-panneaux'
$env:SKY_DESKTOP_OPTIONS_SCENE = Join-Path $PWD 'target/rythme-scenes'
cargo test --locked --offline --release -p sky-nds --lib machine::realtime::
cargo test --locked --offline --release -p sky-nds --lib machine::tests::realtime:: -- --ignored --nocapture --test-threads=1
cargo test --locked --offline --release -p sky-nds --lib machine::tests::warnings:: -- --ignored --nocapture --test-threads=1
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop session::options:: -- --include-ignored --test-threads=1
./tools/android/tests/options-host.ps1
./tools/android/tests/controller-host.ps1
./tools/android/tests/displays-host.ps1
./tools/android/tests/options-paint.ps1 -Image $image -ExpectedSha256 $sha256 -InputPath $resumeInputs -ReferencePath $env:SKY_MENU_FRAMES -CompareApproved
./tools/android/tests/selection-host.ps1 -Image $image -ExpectedSha256 $sha256 -Reference $reference -FirstInputs $menuInputs -ResumeInputs $resumeInputs
./tools/android/tests/moves-host.ps1 -Image $image -ExpectedSha256 $sha256 -InputPath $normalInputs -CompareApproved
```

Le test du sélecteur attend les commandes du menu jusqu’à la trame 1 302. Le journal de reprise, terminé à 891, ne contient pas les deux dernières commandes du menu. Les comparaisons de rendu sur le poste ne qualifient ni les gâchettes physiques ni la latence de la Thor.
