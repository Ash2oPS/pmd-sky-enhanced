# GAME-007 · Inventaire, étages et deux reprises

**Contrôle préalable sur PC.** Le [banc](../../crates/sky-nds/src/machine/tests/dungeon_progress.rs) suit une progression réussie puis une défaite à partir de la sauvegarde précédente. Les commandes sont celles des parcours privés, dans leur ordre d’origine. La mémoire de sauvegarde évolue uniquement par les opérations du programme. Le banc n’ouvre aucun gestionnaire de slot en écriture et ne publie aucune partie.

## Parcours comparés

Windows x64, Rust 1.100.1 MSVC. Chaque route recommence avec une machine neuve. Pour les deux reprises, le chargement de l’EEPROM native intervient avant la première instruction. Le chemin par blocs et l’interpréteur sont confrontés trame par trame. L’observation conserve les changements des champs contrôlés et leur date, avec une comparaison distincte des révisions de sauvegarde. Une paire de captures inclut les deux écrans complets.

| Route | Origine | Trames | Paires par mode | Révisions observées |
|---|---|---:|---:|---|
| Succès | Partie neuve | 70 050 | 52 | 68 734 à 68 884 |
| Défaite | Première génération du parcours précédent | 49 397 | 34 | 49 106 à 49 256 |
| Reprise après défaite | Deuxième génération | 3 050 | 11 | Aucune écriture |

La première route utilise les mêmes 52 témoins que [le prologue](M04-story.md). Dans les deux répertoires suivants, les 45 témoins se répartissent entre le second donjon et sa reprise. Les 11 images de reprise ne sont pas attribuées au parcours du donjon. Les contrôles de génération suivent les [règles natives](../../crates/sky-nds/src/storage.rs) de lecture des 131 072 octets, de cohérence des deux enregistrements et de la page de contrôle.

## Champs et limites de lecture

- À partir de la trame 1 180 du départ neuf ou 930 des reprises, le banc relit les [variables vérifiées du scénario](M04-start.md), le sac entier, sa capacité, les deux soldes et la [zone du client en attente](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/ram.yml#L652-L660). Il reprend les emplacements du [contrôle de reprise](M04-resume.md). Les assertions évitent de révéler le contenu des objets, textes, montants, positions et identités.
- Dans le donjon, deux pointeurs et le groupe actif identifient la scène. Les [champs du donjon](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon.h#L544-L569) donnent le couple lieu et étage, le descripteur de mission de 30 octets et deux compteurs liés aux tours. Un changement de compteur n’équivaut pas nécessairement à un tour entier. Le banc contrôle les 64 fiches au sol, les [objets tenus et actions des deux équipiers](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L377-L383) et, aux captures, les caractéristiques du terrain sur les 1 792 cases selon [le premier étage](M05-floor.md).
- Les [rapprochements d’objets](../../crates/sky-nds/src/machine/tests/dungeon_progress/checks.rs) distinguent une disparition au sol, l’acquisition d’un objet de même type et une consommation possible. Dans le dernier cas, ils exigent une [action compatible](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L552-L592), la disparition d’une entrée portée sans dépôt compensatoire et une progression de l’un des compteurs dans les 120 trames suivantes sur le même étage. Cette fenêtre sert à associer des observations. Elle n’établit ni la causalité exacte ni le traitement de toute pile partiellement consommée.

## Résultats de la campagne principale

**VERIFIED, 28 décembre 2026.** Les 194 paires de captures concordent. Les deux modes concordent aussi pour chaque changement de contenu ou de date des observations et chaque révision de l’EEPROM. La première génération locale et les deux premières générations d’essai coïncident à l’octet près. Les deux images de seconde génération coïncident entre elles, sont différentes de la première et correspondent au résultat de la défaite. Les historiques d’origine restent respectivement `[1]`, `[2, 1]` et `[2, 1]`.

| Mesure | Succès | Défaite | Reprise après défaite |
|---|---:|---:|---:|
| États distincts successifs | 235 | 308 | 1 |
| Contrôles de terrain aux captures | 13 | 9 | 0 |
| Variations des compteurs sur un même étage | 141 | 244 | 0 |
| Blocs, secondes | 384,661 | 283,282 | 14,355 |
| Interpréteur, secondes | 403,312 | 305,816 | 13,728 |

Durées ponctuelles, sous charge concurrente, lecture des commandes et comparaisons incluses. La défaite comprend aussi 600 trames d’attente après le dernier contrôle. Les temps ne mesurent pas la cadence d’affichage ou la durée d’une session sur console.

**Progression réussie.** Le premier étage est reconnu à 27 124. Le couple lieu et étage change à 29 106, 34 520 et 35 623. La scène de donjon cesse d’être reconnue à 36 127. La séquence suivante est reconnue de 37 819 à 40 859. Le sac est vide à 29 382 puis occupé sur une entrée à 30 900. Le [contrôle de collecte](../../crates/sky-nds/src/machine/tests/dungeon_progress/pickup.rs) vérifie séparément les 64 liens entre case, entité et fiche de l’objet. À 30 900, une occupation du même type que le nouveau contenu du sac disparaît et un équipier occupe la case dans la fenêtre contrôlée. La variation de compteur la plus proche date de 30 876. La fiche de six octets seule ne détectait pas la disparition.

À 40 900 et 63 791, une entrée reste occupée. Après les changements à 64 208 et 64 364, trois entrées sont présentes à 68 638. Le contenu exact, la capacité, les soldes et la zone du client concordent avant et après sauvegarde puis aux trois points de reprise. Les indicateurs principaux diffèrent encore pendant l’écriture. Les huit groupes de scénario concordent à la fin de la route avec la reprise.

**Défaite.** Le second donjon est reconnu à 13 830. Le couple lieu et étage change à 18 151 et 27 196. Une action d’utilisation est observée à 30 129, le sac passe de trois entrées à deux à 30 188. La scène se termine à 41 084 et une entrée supplémentaire disparaît à 41 085. Une entrée est encore présente à 49 397. Le contenu exact du sac, sa capacité, les soldes et la zone du client concordent également avant, après sauvegarde et après chargement de la seconde génération.

**Limite de mission.** Aucun des deux parcours ne présente d’indicateur de destination de mission actif aux points observés, ni de variation du client en attente. L’état des listes de donjons et des drapeaux du scénario est comparé. Les remises d’objets observées dans le scénario ne démontrent pas le paiement d’une mission secondaire. Les soldes ne changent pas sur ces deux parcours.

## Utilisation et retour au jeu

**Contre-épreuve sur la consommation.** La fenêtre exploratoire de 120 trames ne confirme aucune utilisation. Le [contrôle ciblé](../../crates/sky-nds/src/machine/tests/dungeon_progress/pickup.rs) élargit l’observation des compteurs de 29 900 à 32 500. La variation précédente est à 29 947. Entre l’action à 30 129 et la disparition d’une entrée du sac à 30 188, 59 trames s’écoulent. L’occupation effective des cases par les objets est identique juste avant et juste après cette disparition. Le changement de compteur suivant se produit à 30 306, soit 177 trames après le début de l’action. La fenêtre courte aurait donc omis la fin du tour. Les deux modes concordent sur cette séquence.

**Contre-épreuve sur la reprise.** La trame 49 397 montre encore l’invite de fin d’enregistrement. Deux bits du groupe de drapeaux principaux diffèrent alors de la reprise normale. Même après 600 trames sans saisie, aucune observation identique à la reprise n’apparaît. Le dernier écran d’enregistrement et le jeu libre ne sont donc pas des points de comparaison interchangeables.

Dans une nouvelle exécution depuis la première génération, le banc applique le bouton A aux trames 49 398 à 49 401 incluses, uniquement par le port d’entrée, puis le relâche pendant 600 trames. La fermeture visuelle à 49 402 et les trames 49 457, 49 579 et 50 001 sont vérifiées sur les deux panneaux du pilote. Cela ajoute huit paires de contrôles. À 49 405, l’ensemble des champs observés rejoint l’état de la machine rechargée à 3 050. La comparaison porte sur les champs de progression et d’inventaire, pas sur l’égalité de toute la RAM. La révision reste 23 et l’EEPROM finale concorde intégralement avec la seconde génération.

Les [tests de divergence](../../crates/sky-nds/src/machine/tests/dungeon_progress/tests.rs) modifient seulement des observations synthétiques. Ils injectent notamment un élément au dernier emplacement, un changement de solde, de mission, de terrain ou d’équipement et une écriture manquante. Ils vérifient aussi un dépôt compensatoire et le dépassement du délai d’association. Le contrôle de case rejette six liens ou champs individuellement altérés. Les trois tests synthétiques et Clippy strict passent.

## Reproduction privée

Placer les chemins explicites dans un processus PowerShell dédié. Les trois répertoires de référence contiennent chacun leurs propres captures et leur historique sous `target/evidence`. Choisir respectivement le départ neuf, le second parcours par blocs et son témoin interprété. Le fichier du second parcours commence au redémarrage depuis la première génération. `$controlFrames` désigne directement le répertoire des quatre captures après confirmation.

```powershell
$env:SKY_PROGRESS_IMAGE = $image
$env:SKY_PROGRESS_SHA = $sha256
$env:SKY_PROGRESS_FIRST = $firstRoot
$env:SKY_PROGRESS_A = $secondRootA
$env:SKY_PROGRESS_B = $secondRootB
$env:SKY_PROGRESS_NORMAL = $normalInputs
$env:SKY_PROGRESS_SECOND = $secondInputs
$env:SKY_PROGRESS_INITIAL = $resumeInputs
$env:SKY_PROGRESS_CONTROL = $controlFrames
cargo test --locked --offline -p sky-nds --lib dungeon_progress -- --test-threads=1
cargo test --locked --offline --release -p sky-nds --lib dungeon_progress -- --ignored --nocapture --test-threads=1
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --lib --tests -- -D warnings
```

Le parcours reste partiel. La validation de la fidélité à une référence matérielle indépendante, l’observation d’une vraie mission secondaire et l’attribution de chaque changement d’inventaire à une récompense précise restent ouvertes. Aucun essai Android ou sur console dans cette série.
