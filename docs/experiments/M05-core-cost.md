# PERF-009 · Coût du premier donjon

## Protocole

Windows x64, Ryzen 7 5800X, Rust 1.100.1 MSVC, profil release le 29 décembre 2026. Le [banc existant](../../crates/sky-nds/src/machine/tests/dungeon_cost.rs) démarre sans slot et sans fenêtre avec la source EU vérifiée et les 2 430 intervalles de commandes du [premier parcours](M04-story.md). Il avance sans présentation jusqu'à la trame 26 499 puis chronomètre chaque appel de simulation et de rendu des deux écrans jusqu'à la trame 42 682 incluse. Le calcul des empreintes reste en dehors du chronométrage.

Le témoin est le binaire de test de `01ec023`. Le candidat comprend les [attentes des processeurs](../architecture/GAME_EXECUTION.md) et le [rendu natif](../architecture/RENDERER.md). Des travaux parallèles portent sur les options et la présentation adaptative. Le banc appelle directement `Machine::frame`, sans passer par ces fonctionnalités. La charge du poste varie avec les compilations et les autres essais. Une même version témoin lancée seule parmi ces travaux a donné 7,695 puis 10,154 ms par trame. Les comparaisons retenues lancent les deux exécutables ensemble, en inversant l'ordre de démarrage à la répétition.

## Résultats sur 16 183 trames

Sur chacun des deux passages, les huit empreintes cumulées et les compteurs d'exécution concordent exactement avec le témoin. Les observations comprennent les deux images et les échantillons audio à chaque trame, les registres et compteurs des processeurs, les cycles et les lectures de cartouche. La RAM principale et la mémoire de sauvegarde sont aussi comparées à chaque fin d'étape. Aucune révision de sauvegarde sur cette portion du jeu.

| Passage | Temps cumulé des pas avant → après | Moyenne avant → après | Réduction | Pas au-delà de 16,67 ms avant → après |
|---|---:|---:|---:|---:|
| Candidat lancé en premier | 168,106 → 107,989 s | 10,388 → 6,673 ms | 35,8 % | 1 430 → 568 |
| Témoin lancé en premier | 158,077 → 109,296 s | 9,768 → 6,754 ms | 30,9 % | 842 → 429 |

Le temps CPU du processus entier, démarrage et empreintes compris, passe de 253,91 à 198,95 s puis de 260,47 à 206,80 s. Le pic de mémoire résidente observé reste entre 153,8 et 154,3 Mo pour ces quatre processus.

| Étape | Trames | P50 du premier passage en ms | P95 du premier passage en ms | P50 du second passage en ms | P95 du second passage en ms |
|---|---:|---:|---:|---:|---:|
| Entrée | 751 | 8,35 → 6,78 | 14,23 → 12,84 | 9,26 → 7,43 | 15,59 → 13,73 |
| Début | 1 026 | 8,51 → 5,71 | 10,98 → 9,39 | 9,24 → 6,20 | 16,72 → 11,14 |
| Escaliers | 1 106 | 8,76 → 5,27 | 14,15 → 9,25 | 8,57 → 5,71 | 12,72 → 10,54 |
| Sac | 4 970 | 9,05 → 5,79 | 23,26 → 8,51 | 9,24 → 6,09 | 14,24 → 9,32 |
| Étages | 2 145 | 10,19 → 5,40 | 40,30 → 13,21 | 9,80 → 5,41 | 25,48 → 13,45 |
| Scène | 1 871 | 8,59 → 4,81 | 24,70 → 14,12 | 8,18 → 5,09 | 15,27 → 12,38 |
| Combat | 2 423 | 8,63 → 5,90 | 14,18 → 21,47 | 8,77 → 6,27 | 16,86 → 16,13 |
| Sortie | 1 891 | 7,76 → 5,70 | 12,54 → 28,28 | 7,98 → 5,88 | 14,84 → 23,43 |

Les médianes baissent dans les huit étapes. Le P95 de sortie augmente lors des deux passages simultanés et celui du combat augmente sur un passage. Les versions n'atteignent pas la même scène au même instant. Lors d'un troisième essai du candidat sans le témoin en parallèle, les huit empreintes concordent à nouveau. La moyenne atteint 5,896 ms, le P95 du combat 6,581 ms et celui de sortie 11,643 ms. D'autres travaux restaient en cours sur le poste. Une campagne au calme reste nécessaire pour attribuer les pointes.

## Contrôles complémentaires

- Le [test des minuteurs](../../crates/sky-nds/src/machine/tests/busproof_registers.rs) compare 350 intervalles de durées variées au pas fixe de 32 horloges. Il couvre les cascades, les réveils, les transactions, le son et les traces. Les essais complémentaires couvrent le changement de diviseur, la dette et la faute. Le mode précis garde son pas d'une horloge.
- Les trois passages du [démarrage court](M05-dispatch.md) retrouvent chacun 807 085 observations concordantes en cinq trames entre blocs et interprétation. L'instrumentation compte désormais les tranches réellement exécutées. Le banc du démarrage court exprime encore le coût par unité nominale de 32 horloges pour conserver un dénominateur commun.
- Les [trois états du menu](M03-video.md) correspondent aux captures et à la prédiction scalaire sur 294 912 pixels. Les propriétaires et la géométrie concordent également. Les essais synthétiques confrontent les tuiles et sprites aux lectures individuelles. Ils changent aussi le routage, la luminosité, les banques et les données du second écran entre deux balayages de la même ligne.

## Choix mesurés

Les [groupes de taille constante en Rust](https://doc.rust-lang.org/std/primitive.slice.html#method.as_chunks) permettent de lire les tuiles sans code non sûr. Le regroupement des périodes de repos suit le principe du [budget borné par la prochaine échéance](https://www.qemu.org/docs/master/devel/tcg-icount.html) avec les règles temporelles propres au cœur. Aucun moteur externe ou code tiers ajouté.

Sur la scène synthétique fixe `two_engine_frames_reproduce_identically`, cinq processus par variante mesurent chacun 120 images après chauffe. La médiane des P50 passe de 6,166 à 2,232 ms et celle des P95 de 6,432 à 2,394 ms. Le second panneau stable favorise la réutilisation. Les clés des 192 lignes occupent 21 120 octets et les marques de validité 192 octets. Aucun tampon de pixels supplémentaire.

Une variante inspirée de la [conversion des conditions dans LLVM](https://llvm.org/docs/Vectorizers.html#if-conversion) réécrivait les deux niveaux de couleur à chaque pixel, même transparent. Ses cinq P50 sont supérieurs à ceux de la variante retenue, avec une médiane de 2,316 ms. Le compositeur garde donc le saut des pixels transparents.

## Portée et suite

Les deux profils Windows totalisent chacun 904 tests réussis, 36 ignorés et aucun échec de test unitaire lors de la reprise. Un premier délai d'attente du test audio simulé a disparu en rejeu isolé puis en suite complète. Après un échec de résolution de bibliothèque dans rustdoc pendant les compilations concurrentes, les vérifications documentaires du workspace passent séparément dans les deux profils. Le banc CPU synthétique et les sept simulations passent également.

Le lecteur Windows et la bibliothèque du lecteur Android ARM64, API 26, ont été compilés. Les contrôles de formatage du dépôt et Clippy restent ouverts sur d'autres travaux en cours, notamment les décors et les ambiances. Refaire la validation globale après leur intégration. Aucun essai sur appareil, aucune mise à jour de la Thor. Le rendu adaptatif, le relief, les sorties réelles, la consommation et la cadence soutenue restent à mesurer. La comparaison porte sur la portion accessible du premier donjon et ne clôt pas PERF-003.

## Reproduction

Conserver hors de Git le binaire de test produit par `cargo test --locked --offline --release -p sky-nds --lib --no-run --message-format json` avant chaque changement. Pour chaque version, exécuter `machine::tests::dungeon_cost::private_dungeon_cost` avec `--ignored --exact --nocapture --test-threads=1`. Reprendre les variables du [lanceur](../../tools/performance/dungeon.ps1) avec le trajet `normal`, le mode `base` et le décalage 53. Vérifier les empreintes des entrées locales et comparer les huit lignes `effect` et `work` de chaque passage avant d'exploiter les durées. Pour le banc synthétique, définir `SKY_VIDEO_BENCH=1` et utiliser le filtre `two_engine_frames_reproduce_identically` avec `--nocapture`.
