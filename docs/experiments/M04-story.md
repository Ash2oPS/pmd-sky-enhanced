# GAME-003 · Contrôle partiel du prologue et de la première invite

**Windows x64, C2SP révision 0, 28 décembre 2026.** Ce contrôle de J07 porte sur deux chemins du simulateur. La qualification de la sortie audio native sur Android reste ouverte dans AUDIO-003. La campagne utilise les échantillons générés par le cœur et les images du lecteur local. Elle ne constitue pas un relevé de latence ou un témoin matériel indépendant.

**VERIFIED.** Les deux parcours atteignent la première invite puis la sauvegarde et le réveil. La pause de 200 trames supplémentaires ne résout pas le choix. Les écritures commencent et se terminent exactement 200 trames plus tard. Les sorties de chaque parcours concordent avec sa référence.

## Origines et commandes

Le [banc de progression](../../crates/sky-nds/src/machine/tests/story.rs) part à chaque fois du démarrage direct avec une EEPROM effacée. Il n’attache aucun slot, ne restaure aucun état et n’écrit aucun fichier de partie. Le jeu effectue lui-même les choix reçus par ses ports, les changements de scène, la distribution des objets et la programmation de la mémoire de sauvegarde. Les fichiers de la première génération sont ouverts uniquement pour comparer le résultat.

Les deux journaux contiennent chacun 2 430 intervalles, dont 22 avec coordonnées de stylet. Le banc vérifie que les entrées par trame sont identiques jusqu’au choix, que les 200 trames supplémentaires ne portent aucune commande et que chaque entrée suivante est exactement décalée de 200 trames. La confirmation de la première route arrive à la trame 68 696, la seconde à 68 896. Ces bornes désignent les actions enregistrées. Elles ne fixent pas la première trame théorique à laquelle le bouton aurait été accepté.

Les essais synthétiques refusent le changement d’une entrée antérieure, une touche ou un contact ajouté pendant l’attente, une confirmation absente, une entrée modifiée ensuite, une pause placée sur une trame déjà inactive et un dépassement de longueur.

## Points de passage

| Contrôle | Repères de trames | Observation |
|---|---|---|
| Menu, questionnaire et partenaire | 1 180 à 9 483 | Même parcours initial et mêmes réponses. Les branches distinctes sont contrôlées dans [GAME-002](M04-start.md). |
| Prologue et nom | 10 469 à 26 500 | Scènes de présentation, saisie et confirmation, retour à la plage |
| Premier donjon | 27 401, 29 382, 31 450, 35 006, 35 905 | Entrée, inventaire et succession des étages |
| Rencontre et retour | 36 497 à 42 682 | Transition, combat, sortie et retour en scène |
| Générique et guilde | 49 225 à 63 791 | Nouvelle carte, arrivée, dialogue, choix du nom et remise du matériel |
| Invite normale | 68 638 à la confirmation | Aucune commande, zone fixe du texte conservée indépendamment du clignotement du curseur, progression stable et révision de sauvegarde nulle |
| Écriture et réveil | Jusqu’à 70 050 ou 70 250 | Progression après le choix et comparaison locale du résultat |

Le témoin reprend les [contrôles des variables de scénario](../../crates/sky-nds/src/machine/tests/french_start.rs), les identifiants de carte et lieu, les propriétés initiales de l’équipe, son nom, la capacité et les 50 enregistrements du sac ainsi que l’argent porté et stocké. Les [symboles publics européens](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/ram.yml#L150-L172) orientent la lecture. Chaque transition est mémorisée dans le processus et comparée aux mêmes instants jusqu’à la confirmation, puis aux instants décalés. La caméra des cartes de surface est suivie lorsque les deux coordonnées de la [scène](../../crates/sky-nds/src/world/ground.rs) concordent. Les changements d’animation sont observés par les sorties vidéo.

## Comparaisons privées

Le [contrôle des sorties](../../crates/sky-nds/src/machine/tests/story/outputs.rs) exige exactement 560 190 horloges de bus par trame depuis le début et aucune trame simulée manquante. Les pixels sont calculés aux points de contrôle, à chaque trame de la pause et toutes les 60 trames. Les échantillons sonores sont tous pris en compte. Les registres, statuts, compteurs, interruptions et lectures de cartouche sont contrôlés toutes les 60 trames. Pour chaque branche, le résultat est comparé au journal de référence de la ligne de commande et aux 131 072 octets de la sauvegarde correspondante.

Les références de départ incluent deux passages aux mêmes dates de confirmation, dont un en interprétation. Les empreintes de ces deux journaux et leurs images de sauvegarde concordent. Les 36 paires de captures communes jusqu’à l’invite sont identiques entre réponse initiale et tardive. Les sept contrôles communs après décalage sont également identiques. La capture de l’invite concorde avec un troisième relevé local. La sauvegarde tardive est comparée à sa propre origine. L’attente modifie les octets sauvegardés et les deux fichiers ne sont pas interchangeables pour une comparaison exacte.

| Mesure | Réponse initiale | Réponse tardive |
|---|---:|---:|
| Trames simulées | 70 050 | 70 250 |
| Trames inactives contrôlées à partir de 68 638 | 58 | 258 |
| Première et dernière révision EEPROM | 68 734 à 68 884 | 68 934 à 69 084 |
| Nombre final de révisions | 367 | 367 |
| Paires de captures exactes | 52 | 51 |
| Contrôles périodiques de l’état et de la vidéo | 1 167 | 1 170 |
| Échantillons stéréo produits | 56 202 896 | 56 363 361 |
| Durée, secondes | 285,683 | 284,640 |

Les 76 relevés distincts de progression, dont l’état initial, concordent en contenu et en ordre avec le décalage prévu. Les deux parcours comptent chacun 3 174 relevés distincts de caméra de surface. Les positions et leurs dates sont comparées avant confirmation. Le pointeur de sac concorde avec la zone observée aux 52 contrôles de la première route. Le sac est vide à la trame 29 382, contient un objet à la trame 31 450 et toujours un à 63 791. Trois emplacements sont occupés à l’invite. Les octets du sac, le niveau de capacité et les soldes demeurent inchangés entre l’invite et la fin. Cette observation établit l’évolution du contenu sur ce chemin. Elle n’attribue pas chaque modification à une instruction de récompense particulière.

Le test privé et le témoin synthétique passent en release. Le témoin synthétique passe aussi en développement. La source conserve son SHA-256. Les deux branches s’exécutent en parallèle. Les durées incluent la simulation et les observations, hors chargement initial et comparaison finale de la génération. La vitesse d’exécution sur PC ne modifie pas la durée virtuelle.

## Reproduire

Rust 1.100.1 MSVC. Dans un processus PowerShell dédié, choisir les deux fichiers d’entrées privés et les deux dossiers de référence. Chaque dossier contient le rapport de la commande et son arborescence de captures et de sauvegarde. Utiliser les seules données locales autorisées.

```powershell
$env:SKY_STORY_IMAGE = $image
$env:SKY_STORY_SHA = $sha256
$env:SKY_STORY_FAST = $normalInputs
$env:SKY_STORY_LATE = $lateInputs
$env:SKY_STORY_FAST_RUN = $normalEvidence
$env:SKY_STORY_LATE_RUN = $lateEvidence
cargo test --locked --offline --release -p sky-nds --lib 'tests::story::' -- --include-ignored --nocapture
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
```

Sans les entrées et références privées, omettre `--include-ignored`. Le parcours contrôlé fournit un cas de pause explicite. La temporisation des autres réponses possibles, les autres embranchements et le rendu sur appareil restent hors de cette preuve.

---

## TLDR

- La pause conserve le choix et la progression tant que la confirmation n’est pas donnée.
- Les fichiers de la première génération correspondent exactement à leur parcours respectif.
- La sortie sonore Android reste à qualifier avant clôture de GAME-003.
