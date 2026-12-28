# TEST-005 · Parcours du premier donjon avec le lecteur Windows

**Contrôle préparatoire · Windows x86-64, Rust 1.100.1, release.** Le [banc Windows](../../apps/desktop-player/src/session/tests/desktop.rs) réunit les commandes du lecteur, les fenêtres Win32 masquées, les deux images de chaque pas, les échantillons stéréo et la publication native. Ce contrôle reste distinct des prérequis GAME-007 et PERF-003.

## Parcours et témoins

Le départ utilise une cartouche européenne vérifiée et un répertoire temporaire neuf sous la sortie de compilation. Le gestionnaire de sauvegarde crée un slot jetable. Le fichier privé de référence est lu avec le [contrôle des données natives](../../crates/sky-nds/src/storage.rs) et n'est jamais donné au gestionnaire de publication. Les commandes et les images proviennent du [premier parcours rapide](M04-story.md) et de la [reprise normale](M04-isolated-replay.md). Le [lecteur des intervalles et des BMP](../../apps/desktop-player/src/session/tests/menu.rs) est commun à l'essai de menu et à cette campagne.

1. Démarrer avec l'EEPROM effacée, dans une fenêtre combinée masquée à l'échelle entière 1. Les intervalles privés sont convertis en pressions et relâchements clavier et en contacts de souris localisés sur le panneau tactile. Aucun événement n'est envoyé à Windows. Chaque échantillon de commande parvenu à la machine doit reproduire celui du lecteur de référence.
2. À chaque échéance, interroger le [calendrier du lecteur](../../crates/sky-nds/src/pacing.rs), effectuer exactement un pas, confirmer la réservation, traiter les écritures invitées et présenter les deux panneaux dans les tampons clients. Le temps monotone fourni au calendrier est synthétique. Le banc n'attend pas l'écran physique.
3. Simuler une perte de focus de deux secondes avant la première commande et avant la confirmation de sauvegarde. Une touche en attente doit être annulée. La tentative de pas pendant l'absence ne doit ni consommer de commande ni avancer la machine. À la reprise, seules les entrées de la trame suivante sont réadmises.
4. Après le premier parcours, attendre la confirmation finale et fermer la session. Recréer une machine, des commandes, un calendrier, des fenêtres et un gestionnaire de sauvegarde depuis le slot publié. Recommencer une deuxième fois. La première reprise emploie la disposition verticale, la seconde deux fenêtres séparées. Seule la génération 1 doit exister après chaque fermeture. La copie de travail de l'EEPROM et le fichier relu du slot doivent correspondre intégralement aux 131 072 octets de référence.

## Contrôles et périmètre

Le témoin reprend les 52 points de contrôle de la partie neuve et les dix de chaque reprise. Il vérifie d'abord les deux panneaux de la machine puis chaque rangée visible des tampons des fenêtres par rapport aux mêmes BMP. Le premier écart donne la trame et le panneau. Le [contrôle de fidélité du menu](M03-video.md) vérifie séparément la composition de trois états.

Les repères de donjon exigent deux pointeurs concordants et le module attendu. Les numéros d'étage sont lus dans la scène. Les liens de l'acteur principal et sa perte de points de vie sont contrôlés aux trames 27 401 et 27 857, suivant [GAME-002](M04-start.md). Les captures de la rencontre, de la sortie et du retour sont reprises dans l'ordre. Le suivi des révisions repère la première et la dernière écriture. Une erreur de simulation, de présentation ou de publication interrompt le test.

À chaque pas, une sortie fictive consomme immédiatement les paires stéréo dans l'ordre et ne conserve qu'une empreinte. Toutes les 60 trames, le banc relève aussi les pixels des deux panneaux, les cycles, les accès à la cartouche, les registres visibles des deux processeurs, les interruptions et leurs états de veille. Les totaux et les quatre empreintes cumulées, images, son, états et EEPROM finale, sont comparés aux rapports privés de [sky-run](../../crates/sky-nds/src/bin/sky-run.rs). La comparaison aux mêmes références vérifie la chaîne d'intégration. Elle n'établit pas à elle seule la fidélité matérielle du cœur commun.

Le contrôle synthétique distingue une inversion stéréo d'un déplacement de lots. Le second contrôle parcourt les douze bits clavier en maintenant puis déplaçant un contact et vérifie leur annulation à la perte de focus. Les [altérations volontaires](M03-regression.md) et les [pertes de sortie sonore simulées](M03-route.md) restent testées séparément.

## Résultats sur le poste très chargé

**VERIFIED · 28 décembre 2026.** Les trois parcours totalisent 76 150 pas et 1 267 contrôles périodiques. Les 72 paires de BMP correspondent intégralement aux images natives et aux tampons des fenêtres. Les rapports privés concordent pour les images, les observations des processeurs, le son et les sauvegardes. Aucun arrêt du moteur, aucune perte de commande ni divergence de publication n'a été observé.

| Parcours | Pas | Captures | Contrôles périodiques | Paires stéréo | Durée de boucle |
|---|---:|---:|---:|---:|---:|
| Partie neuve | 70 050 | 52 | 1 167 | 56 202 896 | 647,042 s |
| Reprise verticale | 3 050 | 10 | 50 | 2 447 092 | 31,338 s |
| Reprise séparée | 3 050 | 10 | 50 | 2 447 092 | 29,257 s |

Les 22 contacts et toutes les commandes clavier de la partie neuve concordent aussi dans le contrôle isolé des entrées. Le parcours retrouve les quatre étages, les dégâts du premier combat et les images de sortie. Les 367 révisions natives se situent entre les trames 68 734 et 68 884. Les deux reprises relisent la génération 1 et n'en créent aucune autre. Les empreintes de l'image source et de la sauvegarde externe restent inchangées. Les dossiers de test sont supprimés à la fermeture.

| Parcours | Médiane par pas | P95 par pas | Maximum | Pas au-delà de 16,666 ms | P95 de présentation |
|---|---:|---:|---:|---:|---:|
| Partie neuve | 8,217 ms | 17,320 ms | 118,438 ms | 3 941 | 216 µs |
| Reprise verticale | 8,027 ms | 21,438 ms | 60,003 ms | 333 | 221 µs |
| Reprise séparée | 7,826 ms | 18,947 ms | 36,872 ms | 247 | 263 µs |

Les durées par pas comprennent les commandes, la simulation, le suivi de la sauvegarde, la sortie fictive avec son empreinte et la présentation. Elles excluent la lecture des BMP et les contrôles d'état et d'images. La boucle complète les inclut. Le temps de présentation couvre la préparation des tampons et la copie GDI dans les fenêtres masquées. Le `flush` terminal trouve la publication déjà confirmée. Pour une mesure dédiée de publication, voir la [campagne de reprise](M04-resume.md).

**Ces durées ont été relevées sur un poste très chargé, pendant des campagnes concurrentes.** Elles décrivent exclusivement cette exécution. Une mesure isolée est nécessaire avant toute conclusion sur les pertes de cadence ou les écarts entre modes.

## Reprises sans observation intermédiaire

Une série complémentaire dépose une copie validée de la sauvegarde de référence dans un autre dossier temporaire neuf et la reprend deux fois. Le chronomètre encadre la boucle des 3 050 pas, avec calendrier, lecture des commandes, rendu et présentation à chaque trame. Les échantillons sonores sont consommés sans calcul d'empreinte. Aucun relevé intermédiaire ni lecture de BMP ne s'insère dans cette boucle. L'image finale, les deux tampons clients et l'EEPROM relue sont contrôlés après chronométrage.

| Disposition | Temps de boucle | Moyenne par pas |
|---|---:|---:|
| Verticale | 25,921 s | 8,498 ms |
| Deux fenêtres | 30,456 s | 9,985 ms |

Sur ces deux exécutions, la génération 1 reste inchangée. La charge du poste a varié et d'autres bancs tournaient simultanément. Ces mesures n'isolent pas le coût des observations par différence et ne prédisent pas la cadence en fenêtre visible.

## Répétition avec moins de tâches concurrentes

Une deuxième campagne du même exécutable release réussit en 652,17 s. Les cinq tests passent, dont les trois contrôles privés. Même entrée, même génération et même référence de rendu. D'autres travaux étaient encore actifs, notamment la comparaison ARM64 et le banc de coût du donjon. Les 1 707 pas au-dessus de 16,67 ms représentent 2,44 % du premier parcours. Les 13 présentations en dépassement ne suffisent pas à les expliquer.

| Parcours | Durée de boucle | P50 du pas | P95 du pas | Maximum | Pas > 16,67 ms | P95 présentation |
|---|---:|---:|---:|---:|---:|---:|
| Partie neuve | 565,950 s | 7,520 ms | 13,568 ms | 132,107 ms | 1 707 | 213 µs |
| Reprise verticale | 20,847 s | 6,566 ms | 12,528 ms | 20,560 ms | 29 | 136 µs |
| Reprise séparée | 21,179 s | 6,668 ms | 12,862 ms | 19,116 ms | 19 | 178 µs |

Sans les contrôles intermédiaires, les reprises prennent 21,472 s en verticale et 21,440 s avec deux fenêtres. La dispersion entre les campagnes dépasse la différence entre les mesures avec et sans observation. Aucun gain ne peut être attribué à un changement de code.

## Rejouer

Fournir le chemin de l'image autorisée, son empreinte connue, les deux fichiers de commandes, le dossier des BMP et le fichier brut de la première génération de référence. Le dossier des BMP conserve la structure du pilote local avec les rapports de partie et de reprise à la racine de l'essai.

```powershell
cargo test --locked --offline --bin sky-desktop -p sky-desktop session::tests::desktop:: -- --test-threads=1
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_FRAMES = $frames
$env:SKY_NORMAL_SAVE = $normal
$env:SKY_NORMAL_INPUTS = $normalCommands
$env:SKY_NATIVE_INPUTS = $initialCommands
$before = Get-FileHash -LiteralPath $image,$normal
cargo test --release --locked --offline --bin sky-desktop -p sky-desktop session::tests::desktop:: -- --include-ignored --nocapture --test-threads=1
$status = $LASTEXITCODE
$after = Get-FileHash -LiteralPath $image,$normal
if ($status -or ($before.Hash -join '|') -ne ($after.Hash -join '|')) { throw 'Desktop check failed' }
```

Cette campagne ne lance aucune fenêtre visible. La file de messages système, l'interaction physique au clavier, le pilote sonore, les délais de présentation visibles et la tenue de l'appareil Android ne sont pas qualifiés. Les comparaisons portent sur les points observés. Elles ne couvrent pas toute la RAM, chaque accès de périphérique ou chaque chemin de repli du processeur.

---

## TLDR

- Le lecteur Windows masqué a parcouru les quatre étages, publié la première sauvegarde puis repris deux fois sans écart observé.
- Le poste était très chargé. Les durées ne permettent pas de conclure sur la fluidité réelle.
