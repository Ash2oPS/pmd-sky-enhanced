# GAME-005 · Observation indépendante du premier étage

**Contrôle préalable sur Windows x64, 28 décembre 2026.** Les deux parcours neufs de [GAME-002](M04-start.md) aboutissent à deux étages distincts. Pour chaque parcours, le moteur par blocs et l’interpréteur reproduisent le même état observé avant le premier déplacement. Cette preuve couvre les deux entrées privées locales, sans ouvrir de slot.

## Ce qui est comparé

La [sonde](../../crates/sky-nds/src/machine/tests/floor_origin.rs) se limite aux tests. Les commandes déjà acquises constituent ses seules entrées après l’ouverture de la cartouche. Elle ne modifie aucun registre, graine, placement ou choix du jeu. Les valeurs privées ne quittent pas la mémoire du test. Aucun aperçu, nom, position, objet identifié, empreinte ou tirage n’est imprimé ou projeté dans une interface.

- Les [descriptions européennes du générateur général](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17179-L17188) indiquent un compteur sur 16 bits. Il est lu à chaque fin de trame depuis le démarrage. Il n’identifie pas tous les tirages intermédiaires.
- Les [dix mots du donjon](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L13211-L13238) couvrent l’état principal, la sélection et les cinq valeurs secondaires. La fenêtre instrumentée commence à la trame 26 500, avant le module de donjon. Le banc observe les écritures physiques de 8, 16 et 32 bits dans cette plage, avec cycle, ordre, processeur, indicateur DMA, déplacement et valeur. La [relation arithmétique publiée](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L2094-L2124) distingue les mises à jour ARM9 de 32 bits compatibles avec un tirage. Cette identification ne prouve pas l’appelant de chaque transition.
- Deux pointeurs indépendants de scène doivent concorder, le module et l’étage doivent être actifs et les lectures bornées à la RAM attendue. La [description des cases](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L804-L855) sert de repère. Le contrôle parcourt les 1 792 cases sans demander au rendu lesquelles il connaît. Il sépare terrain, pièces et déplacements autorisés, visibilité et textures, occupation et positions de départ et de sortie.
- Les [tables d’entités](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L716-L778) sont parcourues sur 149 emplacements. Aux trames 27 251 et 27 401, chaque occupation doit renvoyer à une seule entité active et réciproquement. Les liens vers les fiches des acteurs et des objets sont également contrôlés. Les empreintes des acteurs couvrent les 32 premiers octets de chaque fiche active. Les 64 enregistrements d’objets et les positions correspondantes sont contrôlés, y compris hors champ.

## Reproduction

PowerShell 7, Rust 1.100.1 MSVC. Les deux fichiers de commandes restent dans les répertoires privés de l’essai. Affecter à `$inputsA` et `$inputsB` les deux parcours décrits dans [M04-start](M04-start.md). Deux fils de calcul au maximum, sans affichage. Chaque branche recommence depuis une machine indépendante pour chaque mode, avec le même pas de bus. L’horloge avance de 560 190 cycles par trame. La révision de sauvegarde doit rester nulle.

```powershell
$env:SKY_START_IMAGE = $image
$env:SKY_START_SHA = $sha256
$env:SKY_START_A = $inputsA
$env:SKY_START_B = $inputsB
cargo test --locked --offline -p sky-nds --lib floor_observer -- --test-threads=1
cargo test --locked --offline --release -p sky-nds --lib floor_origin::private_floors -- --ignored --nocapture --test-threads=1
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --lib --tests -- -D warnings
```

Les [contre-exemples synthétiques](../../crates/sky-nds/src/machine/tests/floor_origin/tests.rs) modifient une case invisible à chaque extrémité de la carte, le dernier emplacement d’objet, le dernier emplacement d’entité et une fiche d’acteur. Ils vérifient séparément les inversions, altérations transitoires et troncatures du journal de hasard.

## Premiers écarts entre origines

| Observation | Trame |
|---|---:|
| Compteur général différent | 8 516 |
| Première identification de la scène, identique pour A et B | 27 124 |
| État du générateur de donjon différent, 21e écriture de sa plage | 27 142 |
| Sixième transition arithmétique reconnue, après exclusion du temps de l’événement | 27 148 |
| Terrain et empreinte des cases encore inconnues | 27 226 |
| Indicateurs de visibilité et textures, placements | 27 227 |
| Fiches des objets et des acteurs | 27 232 |

Les contrôles de plan s’effectuent en fin de trame. L’écart de visibilité porte sur deux champs groupés et ne date pas à lui seul la découverte d’une case. Une empreinte distincte couvre les cases dont le champ de découverte vaut zéro, en conservant leur indice et tous leurs champs. Le test vérifie que les deux branches diffèrent encore pour ces cases à la trame 27 251.

**Contre-épreuve.** Avec les seules écritures de 32 bits, reconstituer les 40 octets de l’état à partir de leur valeur précédente échouait sur deux trames de chaque origine. La prise en compte de toutes les largeurs récupère 15 écritures courtes par branche. La reconstitution est effectuée sur une copie d’observation locale et comparée à la RAM en fin de trame. Aucun résultat n’est réinjecté dans la simulation.

## Reproductibilité et limites

| Origine | Écritures observées | Transitions compatibles avec la récurrence | Pic d’événements de bus par trame | Blocs | Interpréteur |
|---|---:|---:|---:|---:|---:|
| A | 4 528 | 2 258 | 209 415 | 94,636 s | 122,378 s |
| B | 4 178 | 2 089 | 207 851 | 94,460 s | 123,469 s |

Quatre flux ont des transitions reconnues par origine. Aucun écart de reconstitution sur les quatre exécutions. À origine identique, aucune différence sur les observations, y compris les temps et l’ordre des écritures. Les 109 604 trames se terminent sans modification de sauvegarde. Deux altérations supplémentaires, sur un tirage observé et sur l’empreinte des cases inconnues, sont localisées au premier indice modifié. L’image privée reste inchangée. Les deux tests synthétiques et Clippy strict passent.

Ces durées ponctuelles comprennent les observations et excluent l’ouverture initiale. La collecte réutilise la mémoire du bus à chaque trame, avec la limite de deux millions d’événements du banc. Le journal des écritures du générateur s’arrête à un million d’entrées. Le coût de présentation, la cadence soutenue, Android et la comparaison avec une console indépendante restent à vérifier. Les deux voies partagent le même modèle de périphériques et de calcul du temps.
