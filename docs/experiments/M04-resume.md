# GAME-004 · Comparaison de la première reprise normale sur PC

**Contrôle préparatoire · Windows x86-64, Rust 1.100.1, release, 28 décembre 2026.** Le [banc de reprise](../../crates/sky-nds/src/machine/tests/resume_story.rs) confronte la partie poursuivie après la première sauvegarde normale aux départs depuis des EEPROM générées par le lecteur. Les prérequis matériels du parcours complet restent ouverts.

## Origines

Les trois générations privées sont lues en tant qu'images brutes, sans ouverture de leurs slots en écriture. Les [contrôles natifs](../../crates/sky-nds/src/storage.rs) vérifient la structure, les sommes, l'égalité des deux enregistrements et la page de contrôle. Les versions issues du parcours rapide avec et sans traduction coïncident sur les 131 072 octets. L'origine tardive reprend les mêmes commandes avec 200 pas sans entrée avant confirmation, comme dans la [campagne du prologue](M04-story.md).

**VERIFIED.** Quatorze octets diffèrent entre les deux délais. Dans chacun des deux enregistrements, trois appartiennent au [mot de contrôle](EXP-0009-integrity.md), deux occupent les positions relatives `0x30` et `0x31` et deux les positions `0x9960` et `0x9961`. Lus comme des mots de quatre octets en petit-boutiste aux deux derniers débuts de plage, les écarts arithmétiques sont respectivement de 37 688 et 216. Aucun autre octet ne change.

**UNKNOWN.** Cette expérience n'attribue ni nom ni unité aux deux champs. Une [observation communautaire ancienne](https://projectpokemon.org/home/forums/topic/14355-pokemon-mystery-dungeon-explorers-of-sky-save-research-revival/) évoque une association possible entre la seconde zone et la durée de jeu. Le retard de 200 trames ne démontre pas cette interprétation. Les essais ne normalisent aucun octet et n'ignorent aucune divergence brute.

## Contrôle en mémoire

Les captures de la [reprise isolée](M04-isolated-replay.md) et les captures du parcours du matin sont des témoins privés. La comparaison porte sur les écrans complets de chaque reprise. Pour rapprocher deux rythmes de dialogue différents, le banc relève aussi le masque de premier plan blanc du texte sur la dalle inférieure. Un masque identique n'est pas assimilé à une égalité de tout l'écran.

- Les [variables du scénario](M04-start.md) couvrent le chapitre, les espèces, les noms, les voix, les indicateurs principaux, les conversations, les états d'ouverture, d'entrée et d'arrivée et la destination. Le banc confronte aussi les deux champs de [carte et lieu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L53-L56).
- Les [deux premières fiches de l'équipe](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/common.h#L226-L258) doivent être valides et correspondre aux espèces du scénario. Les champs comparés vont du niveau à l'expérience, avec les statistiques et les PV maximaux. Les noms individuels et le nom d'équipe sont comparés séparément. Le premier octet de drapeaux est relevé à part.
- Les [coordonnées mémoire européennes](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/ram.yml) sont recoupées avec les pointeurs des variables, de la table d'équipe et du sac. Les 300 octets du sac, ses 50 emplacements, son niveau et les deux montants, porté et déposé, sont contrôlés.

Les reprises depuis le fichier rapide et le fichier tardif retrouvent toutes deux les trois paires d'images de la commande initiale aux trames 930, 1 588 et 3 050 puis les cinq paires du parcours du matin aux trames 1 046, 1 450, 2 130, 3 054 et 3 325. Les huit comparaisons entre délais concordent sur tous les champs observés, y compris les drapeaux des deux fiches. Trois emplacements du sac sont occupés. Les quatorze octets différents ne produisent donc aucun écart à ces points précis. Cela ne démontre pas qu'ils sont inutiles ou qu'ils peuvent être remplacés.

Le test synthétique altère successivement un drapeau de conversation, l'expérience du partenaire, un nom individuel, le lieu, le dernier octet du sac, le montant déposé, le niveau du sac et le nom de l'équipe. Chacune des huit variations est refusée.

## Comparaison avec la partie continue

Une machine neuve reçoit les commandes rapides jusqu'à la trame 70 050. Elle ne recharge jamais de sauvegarde. Le banc confirme le résultat sur les huit paires d'images de la fin de ce parcours et compare intégralement l'EEPROM produite aux deux premières générations des essais rapides. Pour retrouver les répliques suivantes, il prolonge le parcours par une impulsion de validation de cinq pas toutes les 24 trames, pendant 4 200 pas au plus, sans toucher à la mémoire invitée. Le dernier point attendu apparaît à la trame 71 661.

| Partie continue | Après reprise | Contrôle d'image |
|---:|---:|---|
| 69 010 | 930 | Deux écrans complets |
| 69 032 | 1 588 | Deux écrans complets |
| 69 728 | 1 450 | Masque de dialogue |
| 70 439 | 2 130 | Masque de dialogue |
| 71 405 | 3 054 | Masque de dialogue |
| 71 661 | 3 325 | Masque de dialogue |

Les six rapprochements concordent sur les sept groupes contrôlés, scénario, lieu, caractéristiques des deux personnages, noms, sac, argent et niveau du sac. Pour les quatre derniers rapprochements, la comparaison porte sur les intensités blanches du texte dans 224 × 42 points du panneau inférieur, hors décor et marqueur de page. Le banc compare les empreintes des masques avant de confronter les observations de simulation.

**Différence de session vérifiée.** Pour chacun des deux personnages et aux six points, le premier octet de la fiche diffère uniquement au bit de poids 2. La [description du champ de recrutement](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/common.h#L229-L238) associe ce bit aux recrutements de la session en cours. L'observation est compatible avec cette description. Le contrôle synthétique distingue cette variation commune d'un changement d'un autre bit. Aucune correspondance avec les deux positions de l'EEPROM n'est déduite.

## Ouverture et publication

Vingt slots neufs sont créés dans un répertoire temporaire privé sous la sortie de compilation avant le départ de la machine. Chaque slot reçoit une seule publication par `NativeStore::flush` après validation complète de la première sauvegarde. Les vingt réouvertures utilisent chacune une machine neuve. La génération doit valoir 1 et les 131 072 octets doivent correspondre à la partie continue. Le répertoire entier est fermé et supprimé à la fin de l'essai. Les trois slots de référence ne sont jamais ouverts par le gestionnaire de publication. Les empreintes des trois sources et de l'image du jeu sont inchangées.

| Mesure locale, 20 observations | Médiane | P95 | Maximum |
|---|---:|---:|---:|
| Publication et attente de confirmation | 12,477 ms | 15,476 ms | 15,982 ms |
| Réouverture de la génération | 1,155 ms | 1,418 ms | 1,493 ms |

Le P95 correspond à la 19e observation triée. La mesure d'ouverture exclut la construction de la machine et la validation de la cartouche. La publication porte sur la même génération dans vingt destinations indépendantes. Elle ne mesure pas vingt nouvelles sauvegardes invitées ni une séquence de mises à jour successives du même slot.

Une deuxième campagne complète, après durcissement des contrôles sur les quatre masques et les drapeaux individuels, retrouve les six points et les mêmes écarts de session. Sur cette seconde série de vingt essais, les P95 atteignent 16,903 ms pour la publication et 2,023 ms pour l'ouverture. Une publication synchrone peut donc dépasser le budget d'une trame à 60 Hz. Ce contrôle attend explicitement la confirmation finale.

## Rejouer

L'essai long exige les trois copies brutes des générations de test déjà constituées. Les commandes et dossiers d'images sont ceux des deux parcours de reprise et de la [comparaison du prologue](M04-story.md). Les captures de la commande initiale sont regroupées dans le même dossier que les captures de la première route rapide. Les chemins doivent viser des sources locales immuables.

```powershell
cargo test --locked --offline --lib -p sky-nds busproof_story_roster
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_NORMAL_SAVE = $normal
$env:SKY_SECOND_SAVE = $interpreted
$env:SKY_LATE_SAVE = $delayed
$env:SKY_NATIVE_INPUTS = $initialCommands
$env:SKY_MORNING_INPUTS = $morningCommands
$env:SKY_NORMAL_INPUTS = $fastCommands
$env:SKY_LATER_INPUTS = $delayedCommands
$env:SKY_NORMAL_FRAMES = $normalFrames
$env:SKY_GUILD_FRAMES = $morningFrames
$sources = @($image, $normal, $interpreted, $delayed)
$before = Get-FileHash -LiteralPath $sources
cargo test --release --locked --offline --lib -p sky-nds resume_story:: -- --include-ignored --nocapture --test-threads=1
$status = $LASTEXITCODE
$after = Get-FileHash -LiteralPath $sources
if ($status -or ($before.Hash -join '|') -ne ($after.Hash -join '|')) { throw 'Resume check failed' }
```

Le [contrôle de la sauvegarde rapide](M04-isolated-replay.md) vérifie séparément sa consommation en mémoire sur une autre origine. La comparaison présente ne couvre pas la totalité de la RAM, l'ensemble des listes de recrutement, les autres chapitres, les coupures physiques ou la reprise Android.

---

## TLDR

- Six points après sauvegarde concordent sur la progression, les deux membres, le lieu, le sac et les fonds.
- Un drapeau de session diffère sur les deux fiches. Les champs variables du fichier brut restent sans interprétation confirmée.
