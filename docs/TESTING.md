# Valider la fondation

Le [banc du temps réel](experiments/QOL-005-temps-reel.md) compare les deux modes avant la première échéance, puis les deux moteurs de calcul en activité. Distinguer les parcours joués par commandes, les attaques et vitesses préparées uniquement dans la mémoire de test et les contrôles du menu sur hôte.

Le [parcours du lecteur Windows](experiments/M05-desktop.md) ouvre uniquement des fenêtres masquées et publie dans un dossier de test neuf. Il compare le premier donjon puis deux reprises, en conservant la référence en lecture seule.

Le [test de progression](experiments/M05-progress.md) part d’une partie neuve puis de la première génération pour le parcours de défaite. Il faut les deux commandes, les images de confirmation, les deux historiques de test et les captures de reprise. Comparer les indicateurs à état de dialogue identique.

Le [contrôle des tours](experiments/M05-turns.md) compare les deux modes d’exécution sur une branche de 200 tours et sur le combat final. Il utilise les captures du parcours original et celles de la carte détaillée. Inclure les 27 trames entre le dernier K.O. observé et la dépense de PP.

Le [test de publication Windows](experiments/M04-normal.md) suit une partie neuve, la reprise, une défaite et une deuxième sauvegarde normale. Il injecte un refus de partage sur les métadonnées de laboratoire. L’essai échoue si une écriture est confirmée à tort ou si l’historique change au refus.

Pour la [génération du premier étage](experiments/M05-floor.md), rejouer les deux origines avec et sans traduction. Contrôler les écritures du générateur avant la comparaison des terrains. Les données sous le brouillard restent privées.

La [reprise normale et la partie continue](experiments/M04-resume.md) se comparent à six points. Le [rejeu isolé](experiments/M04-isolated-replay.md) vérifie séparément une reprise normale et une interruption consommable. Garder les références en lecture seule et utiliser des emplacements vierges pour les mesures d’écriture.

Le [contrôle de la première invite](experiments/M04-story.md) rejoue deux parties neuves à partir de commandes privées. Il faut les rapports du lecteur, les captures et les deux générations d’origine en lecture seule. La campagne contrôle la pause, les marqueurs de progression et les sorties.

Les [deux débuts de partie](experiments/M04-start.md) demandent une paire d’entrées et de captures par branche. Le témoin compare les gestes, les variables de scène et les occupants des cases sans toucher au slot du lecteur.

Pour [TEST-004](experiments/M03-regression.md), séparer l’enregistrement initial du rejeu. Le contrôle utilise une référence existante et le dossier de captures privées. Un journal manquant ou divergent arrête la vérification.

Les [commandes de la fenêtre PC](experiments/M03-input.md) et les [essais du menu français](experiments/M03-game.md) sont indépendants du slot Windows normal. Les tests privés utilisent les chemins absolus des captures et de la séquence de commandes.

Les [mutations de cartouche](experiments/M01-mutations.md) sont incluses dans les tests ordinaires. Pour la [comparaison des deux processeurs](experiments/M01-contract.md), le filtre `busproof` utilise des entrées synthétiques sauf demande privée explicite. Le [banc ARM64](experiments/M01-arm64.md) exécute uniquement le lot synthétique sous Linux émulé.

Commencer dans le dépôt existant après la [préparation](BUILD.md). Les [critères de fin](planning/ACCEPTANCE_CRITERIA.md) distinguent compilation, exécution et portée d’une preuve. Une commande interrompue, un essai optionnel omis et un résultat négatif se signalent séparément.

**M01.** Pour rejouer les contrôles M01, suivre les procédures de [trace et temps](experiments/M01-timing.md), [CPU et entrées](experiments/M01-cpu.md), [catalogue et mémoire](experiments/M01-memory.md), [coupures](experiments/M01-save.md) et [composition Vulkan](experiments/M01-graphics.md). Les essais privés demandent une source et une empreinte explicites.

## Windows sans ROM

```powershell
cargo xtask validate
cargo xtask test --release
cargo xtask run
cargo xtask benchmark
cargo xtask benchmark --gpu
```

Le dernier appel nécessite Vulkan. La [liste des expériences](performance/BENCHMARKS.md) détaille les commandes non incluses dans les parcours globaux. Ajouter les contrôles ciblés suivants après changement du sous-système indiqué.

| Domaine | Contrôle immédiat | Ce qui doit échouer |
|---|---|---|
| Structure et entrée | `cargo test --locked -p sky-inspect -p entry-probe` | Plages incohérentes, lecture impossible, instruction non couverte, boucle figée au-delà du budget. |
| Moteurs et interfaces | `cargo test --locked -p exec-probe` puis [grille avec génération](experiments/EXP-0020-generated.md) | Toute écriture répétée, tout effet après expiration, toute entrée invalidée acceptée. Comparer les effets intermédiaires. |
| Cœur et réglages | `cargo test --locked -p sky-core` puis [comparaison des faits](experiments/EXP-0019-events.md) | Mauvais contexte, profil incompatible, contact périmé, fait contradictoire ou substitution non autorisée. Vérifier la conservation de l’état précédent. |
| Historique | `cargo test --locked -p sky-saves` puis [injection d’erreurs](experiments/EXP-0003-saves.md) | Confusion d’enveloppe, écriture concurrente, schéma illisible ou adoption silencieuse d’une tête corrompue. |
| Outillage | `cargo test --locked -p xtask`, `cargo xtask flags`, `cargo xtask plan`, `cargo xtask docs` | Liens et références manquants, cycles, incohérences, fichiers privés, rapport incomparable ou régression provoquée. |

Les tests d’arrêt utilisent des processus de test et des dossiers temporaires. Ne jamais diriger une injection vers un répertoire de joueur. Les seuils de [non-régression](performance/REGRESSIONS.md) s’appliquent après les tests fonctionnels. Les outils de [profilage](performance/PROFILING.md) et les expériences précisent les réglages.

## Lecture locale facultative sur PC

Utiliser uniquement l’image autorisée. Vérifier son empreinte connue indépendamment, conserver les variables et la sortie en privé. La comparaison avant et après détecte une modification pendant l’essai. À elle seule, elle ne prouve pas l’origine de la source.

```powershell
$image = Read-Host 'Chemin local de l’image autorisée'
$sha256 = (Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash
cargo build --locked --release -p sky-inspect -p entry-probe
$dir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
& "$dir/release/sky-inspect.exe" $image $sha256
if ($LASTEXITCODE) { throw 'Inspection failed' }
& "$dir/release/entry-probe.exe" $image $sha256
if ($LASTEXITCODE) { throw 'Entry failed' }
& "$dir/release/entry-probe.exe" --control $image $sha256
if ($LASTEXITCODE) { throw 'Control projection failed' }
if ((Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash -ne $sha256) { throw 'Image changed' }
```

Confronter à [l’inventaire](experiments/EXP-0001-cartridge.md), [l’arrêt à CP15](experiments/EXP-0015-entry.md) et [l’analyse symbolique](experiments/EXP-0017-control.md). Ne jamais mettre ces variables dans un script versionné, une demande distante ou une commande de test sur la console.

## Android générique

1. Construire via `cargo xtask validate --android`. La sortie ne qualifie ni l’appareil ni une fréquence de présentation. Vérifier aussi [Clippy ARM64](BUILD.md#laboratoire-arm64).
2. Sur un appareil de test explicitement disponible, identifier la cible avec `adb devices -l` depuis le SDK. Définir `$serial` avec le seul identifiant autorisé. Aucun choix automatique quand plusieurs appareils sont branchés.
3. Vérifier l’API, l’ABI, la taille de page, les capacités et les chemins privés. Sur un appareil à une seule sortie, le mode `-Single` est requis pour la mire. Rejouer les tests ci-dessous. Des pages de 16 Kio et des API différentes de 33 restent à qualifier.

## Thor physique

Éviter toute interférence. Pour la mire, attendre que la console soit éveillée sur l’accueil. L’essai de stockage sans fenêtre est aussi autorisé en veille. En présence d’une session active, suspendre les essais physiques et continuer sur PC. Ne pas réveiller, fermer une autre application, forcer une fréquence ou changer les réglages système.

```powershell
$serial = Read-Host 'Identifiant ADB de la console de test'
./tools/android/display.ps1 -Serial $serial -CheckIdle
./tools/android/probes.ps1 -Serial $serial -Mode Test
./tools/android/display.ps1 -Serial $serial -IfIdle -Storage -Install -Repeat 9
./tools/android/display.ps1 -Serial $serial -IfIdle -Run -Seconds 10
```

Lancer les lignes séparément et s’arrêter à chaque refus. Le [pilote ARM64](../tools/android/probes.ps1) exécute des binaires dans le shell de test. L’[APK](../tools/android/display.ps1) a sa propre identité. `-Install` remplace uniquement la version de laboratoire signée par la même clé. Vérifier le retour signé, l’identité et les durées [du stockage](experiments/EXP-0021-sandbox.md). Les neuf passages n’exigent aucune sauvegarde privée. Le contact réel avec la mire rend la main.

Pour les essais visuels, appliquer le [protocole physique](experiments/EXP-0004-thor.md) avec `-Single`, `-Cycle`, `-Recreate` et `-PrimaryHz 120` lors de passages distincts. Mesurer chaque couche. Une reprise complète requiert un même processus, une veille et un retour explicitement observés, une horloge sans rattrapage et des surfaces reconstituées. Distinguer une nouvelle activité, une reprise et un démarrage à froid.

## Qualification ultérieure

- **Robustesse.** Conserver les plus petits contre-exemples synthétiques des parseurs. Étendre par propriétés et mutations sur tailles, offsets, tableaux, encodages, profondeurs et durées. Borner allocations et temps. Rejouer sur x64 et ARM64. Le fuzzing continu reste à établir.
- **Fidélité.** Fixer l’origine, la langue, les versions et les entrées. Comparer à un témoin indépendant au même instant simulé. Arrêter à la première divergence. Pour les captures privées, comparer les pixels natifs à l’identique puis les vues améliorées par régions avec tolérance motivée et contrôle humain des différences. Tester le comparateur avec une erreur volontaire.
- **Données.** Effectuer le [cycle WatermelonDS](research/SAVE_FORMATS.md#protocole-dacceptation-watermelonds) sur copies. Étendre aux [cinq niveaux de modifications](research/MOD_COMPATIBILITY.md), au retour Vanilla, aux paires d’options, à la restauration après défaut et aux profils incompatibles.
- **Usage quotidien.** Vérifier les contrôles physiques et haptiques, le retrait d’une manette, les changements de route audio, dix alternances de veille et reprise, le retrait d’un écran et les [parcours en charge puis en endurance](performance/BENCHMARKS.md#endurance). Conserver un verdict par appareil et par scénario.

---

## TLDR

- Le contrôle automatique ne lance aucune fenêtre sur la Thor et ne requiert aucune donnée du jeu.
- Tester à part le matériel, le programme européen et l’interopérabilité des sauvegardes. Une partie complète reste hors des essais actuels.
