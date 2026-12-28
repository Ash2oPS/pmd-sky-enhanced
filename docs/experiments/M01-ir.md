# EXEC-007 · Une opération commune aux deux voies de la sonde

**VERIFIED · Windows x64, 28 décembre 2026.** Les 565 056 parcours synthétiques donnent les mêmes effets ordonnés et les mêmes états que le témoin indépendant. L’expérience qualifie les cinq blocs de [la sonde](../../experiments/exec-probe/src/bin/boundary/translation/templates.rs). Le [traducteur du lecteur](EXP-0025-recomp.md) conserve son propre contrat.

## Contrat v1

Le [décodeur](../../experiments/exec-probe/src/bin/boundary/ir.rs) transforme le mode et un mot synthétique en opération. Le [générateur Rust](../../experiments/exec-probe/src/bin/boundary/translation/emit.rs) et le [chemin précis](../../experiments/exec-probe/src/bin/boundary/translation/driver.rs) consomment ce même résultat. Une assertion à la compilation lie le code émis à la version du contrat. Le [témoin](../../experiments/exec-probe/src/bin/boundary/reference.rs) conserve ses propres adresses, mots, calculs élargis des drapeaux et coûts. Il partage le format de comparaison, sans appeler le décodeur.

| Entrée reconnue | Effet à la fin de l’opération | Coût synthétique |
|---|---|---:|
| ARM ADD, Thumb ADDS ou SUBS | R0 et, en Thumb, les quatre drapeaux NZCV | 1 |
| ARM ou Thumb LDR, STR | Lecture ou écriture de 32 bits à l’adresse 0. En ARM, deux lectures de cibles à 4 et 8 sont aussi admises. | 2 |
| ARM BX R1, Thumb BX R2 | Cible indirecte, mode et sortie du bloc | 1 |

Seuls les encodages des blocs et la modification Thumb prévue sont admis. Un mot inconnu arrête le chemin précis avant son effet. La trace distingue chaque accès par l’opération observée, y compris les lectures dont la valeur resterait identique.

Une entrée résolue doit encore correspondre au contexte, au mode et à l’adresse. En Thumb, vérifier aussi la banque, sa génération et tous ses mots. Une interruption en attente interdit l’entrée. La prise de l’interruption et chaque bascule de mode périment les entrées déjà résolues, même après un retour au même compteur. Le contenu immuable peut être réutilisé après une nouvelle résolution. Le compteur de contexte est borné à 48 instructions et une interruption par essai.

En absence de modèle, sur cible intérieure ou sur entrée refusée, le chemin précis relit le mot visible. À l’échéance exacte, traiter les événements avant de continuer. Si une opération chevauche l’échéance, le code généré la laisse entière au chemin précis. Celui-ci conserve le mot déjà prélevé et termine son seul effet, même en cas de remplacement de page. Le test du remplacement au temps 12 vérifie l’unique écriture au temps 13 issue de la génération 1 alors que la génération 2 est déjà visible.

## Reproduction et observations

Windows build 26200, Ryzen 7 5800X, Rust 1.100.1 MSVC. Aucune entrée personnelle.

```powershell
cargo test --locked -p exec-probe
cargo test --locked --release -p exec-probe
cargo clippy --locked -p exec-probe --all-targets -- -D warnings
cargo build --locked --release -p exec-probe --bin boundary-probe
& target/release/boundary-probe.exe
& target/release/boundary-probe.exe --trace
& target/release/boundary-probe.exe --generated
```

Les 23 tests passent dans chaque profil. Le banc [EXP-0011](EXP-0011-boundaries.md) retrouve 376 704 parcours et cinq mutations. La trace commune retrouve 789 parcours identiques. Le balayage [EXP-0020](EXP-0020-generated.md) conserve les 3 390 336 écritures et les deux sommes finales, avec et sans collecte. Chaque événement collecté est comparé dans l’ordre.

| Observation sur les 565 056 parcours | Total |
|---|---:|
| Instructions ARM / Thumb | 6 215 616 / 6 309 024 |
| Unités de temps simulées | 19 398 720 |
| Instructions générées / précises en mode mixte | 7 085 088 / 5 439 552 |
| Sorties exactes / avant chevauchement | 499 292 / 403 032 |
| Prises d’interruption / changements de mode | 549 456 / 2 260 224 |
| Remplacements de page / entrées sans modèle | 549 456 / 92 416 |

Les neuf [mutations](../../experiments/exec-probe/src/bin/boundary/translation/mod.rs) du parcours généré divergent à l’indice attendu, à partir de zéro. Une mauvaise lecture apparaît à 0, une interruption prématurée à 1, une égalité mal ordonnée et un dépassement à 2, une double écriture à 3, puis quatre réutilisations périmées à 15. Le test d’erreur commune de bus produit deux traces candidates identiques et le bon état final. Seul le témoin indépendant détecte alors la divergence.

## Mesures et portée

Sur le profil mixte, 24 mesures de 4 096 parcours après trois chauffes. Médianes en nanosecondes par parcours. Sans trace, le témoin prend 200,06 ns, le chemin précis 250,37 ns et le mode généré 102,41 ns. Avec trace, les médianes sont respectivement de 247,05, 375,24 et 268,23 ns. Ces mesures ponctuelles ne qualifient aucune cadence de jeu.

Comparaison avec le banc avant modification au commit `b51c0c8`. Dans le même dossier, après génération Cargo, compilation directe du binaire par `rustc --edition=2024 -O -Cdebuginfo=line-tables-only`, avec le même `sky_core`, les dépendances release et `OUT_DIR` du générateur. Une chauffe puis cinq processus par état. Le temps inclut l’édition de liens et exclut le générateur et les dépendances. Les charges concurrentes ne sont pas contrôlées.

| Mesure | Avant | Avec IR v1 | Variation |
|---|---:|---:|---:|
| Source générée en octets | 6 385 | 6 593 | +3,26 % |
| Exécutable hors symboles en octets | 291 328 | 311 808 | +7,03 % |
| Compilation médiane en ms | 1 424 | 1 532 | +7,58 % |

Les plages de compilation se chevauchent (1 219 à 1 834 ms et 1 456 à 1 671 ms). La variation inclut les nouvelles mutations et les compteurs. Elle ne permet pas d’isoler le coût du décodeur. Le maintien du témoin indépendant reste indispensable. Aucun changement de chemin par défaut dans le lecteur. Les temps de bus physiques, la séquence J01 complète et une session prolongée demeurent hors du banc. Android et Thor non rejoués dans cette série PC.
