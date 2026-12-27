# EXP-0012 · Coût des profils Rust et détection de régression

**VERIFIED · Windows 11 x64, Ryzen 7 7745HX, rustc 1.100.1 MSVC, LLVM 23.1.5, 27 décembre 2026.** Les sept configurations donnent le même résultat des tests d’exécution et de rejeu. Aucun réglage ne domine toutes les colonnes. Garder `release` comme point de comparaison.

## Question et méthode

Les optimisations globales du lien (LTO), le nombre d’unités de génération et l’optimisation guidée par profil (PGO) peuvent changer la taille et la vitesse. Les comparer avant de les généraliser. [Options Cargo](https://doc.rust-lang.org/cargo/reference/profiles.html), [méthode rustc pour PGO](https://doc.rust-lang.org/rustc/profile-guided-optimization.html) et [code de l’expérience](../../tools/xtask/src/measurements/profiles.rs).

- Utiliser `rustup component add llvm-tools-preview` puis `cargo xtask profile --pgo`. Sans l’option, les six premières lignes sont reproduites sans les outils LLVM additionnels. L’expérience crée un dossier neuf par variante sous `target/evidence`. Aucun nettoyage du projet ou changement des sources.
- Construire uniquement les deux programmes de [calcul de blocs](EXP-0002-execution.md) et de [rejeu](EXP-0005-time.md), avec la même cible explicite. Chronométrer une compilation à partir d’un répertoire de résultats vide puis une compilation inchangée. Sources de dépendances déjà en cache. Temps de la commande complète, par exécution unique. Mesurer les exécutables liés, sans leurs PDB.
- Lancer cinq fois chaque programme. Comparer les médianes de leurs médianes en nanosecondes par transition ou bloc. Une erreur sur les 8 192 comparaisons ou le rejeu arrête la mesure. Les colonnes Rust et C concernent un seul bloc par appel. Les deux dernières amortissent un appel sur 64 blocs.
- PGO Rust entraîne et mesure le même scénario synthétique. Le compilateur C séparé n’utilise pas cette instrumentation. Collecter les deux profils dans un répertoire neuf et les fusionner avec `llvm-profdata` du même Rust. Le coût de l’entraînement s’ajoute à celui de la dernière ligne. La mesure favorise volontairement PGO. Elle ne permet pas de choisir le profil d’une distribution.

## Observations

| Variante | Construction / inchangé (ms) | Rejeu / exécution (octets) | Étape | Interprété | Rust | C | Rust ×64 | C ×64 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Release, lignes de débogage | 6 832 / 233 | 174 080 / 202 240 | 7,153 | 29,311 | 7,934 | 11,065 | 1,015 | 5,449 |
| Une unité | 6 819 / 219 | 174 080 / 195 584 | 7,056 | 29,470 | 7,703 | 13,978 | 0,919 | 5,219 |
| Une unité, ThinLTO | 7 891 / 227 | 173 568 / 201 216 | 7,422 | 29,355 | 8,058 | 14,038 | 1,108 | 5,422 |
| Une unité, LTO complet | 9 320 / 217 | 161 792 / 188 416 | 7,227 | 29,166 | 7,902 | 13,903 | 0,980 | 5,249 |
| Taille, sans symboles | 5 811 / 252 | 171 008 / 192 512 | 5,176 | 29,992 | 11,760 | 16,068 | 2,346 | 5,910 |
| Incrémental | 5 706 / 218 | 174 080 / 207 360 | 8,105 | 26,759 | 7,838 | 11,370 | 1,023 | 5,282 |
| PGO, seconde compilation | 7 177 / 460 | 176 128 / 202 752 | 6,250 | 30,132 | 9,709 | 12,237 | 1,567 | 7,340 |

L’instrumentation PGO a demandé 6 024 ms de compilation supplémentaires avant apprentissage. Le LTO complet réduit la somme des deux exécutables de 26 112 octets, environ 6,9 %. Cette variation ne prédit pas la taille d’un APK. La compilation inchangée n’évalue pas une édition d’un bloc. L’option de taille change à la fois le niveau d’optimisation et les symboles. Charge concurrente, fréquence, ordre fixe et exécution synthétique limitent les comparaisons. Répéter en ordre alterné et sur ARM64 avant de choisir un profil produit.

## Vérification de l’outil

`cargo xtask benchmark` écrit 16 séries CPU. `cargo xtask benchmark --gpu` ajoute 24 séries sur les deux cibles hors écran. Cinq passages par série. Les sorties brutes et le JSON sont privés. Les 40 séries d’un rapport comparé à lui-même ont été acceptées. Un autre rapport de test, dont les cinq médianes d’étape avaient été remplacées par 150 à 180 ns, a bien été refusé. Les tests de l’outil refusent aussi un changement de processeur, l’absence d’une série et les valeurs non finies.

La série GPU à deux dessins donne une médiane de 81,92 µs sur les cinq passages. À 4 096 dessins, la plage des médianes atteint 86,02–628,74 µs, avec une médiane centrale à 86,02. Cette dispersion impose une répétition contrôlée des anomalies. Une variation de plus de 15 % avec séparation de toutes les médianes sert d’alerte préliminaire, sans valeur de test de significativité. Les percentiles élevés restent visibles indépendamment.
