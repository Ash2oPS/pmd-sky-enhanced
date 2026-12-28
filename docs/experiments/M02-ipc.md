# CORE-003 · Premier échange entre ARM7 et ARM9

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Le [témoin de démarrage](../../crates/sky-nds/src/machine/tests/boot_ipc.rs) borne l'attente de la première réponse. Les trois essais synthétiques et la vérification locale EU passent en debug et release. Les essais PC utilisent le [contrat des deux processeurs](M01-contract.md) et les deux granularités de [MEM-004](M01-registers.md). Le diagnostic est isolé du lecteur.

## Protocole contrôlé

Le témoin lit les événements des [ports](../../crates/sky-nds/src/hardware/ports.rs) et reconstruit les états sans consulter les files internes. Les adresses de synchronisation, de contrôle et de transfert suivent la [carte des registres DS](https://mgba-emu.github.io/gbatek/#ds-inter-process-communication-ipc). L'ordre ci-dessous décrit uniquement la phase observée.

1. Chaque processeur configure sa file et efface une demande antérieure possible. Ces deux écritures de remise à zéro ont d'abord provoqué un faux refus au huitième accès du journal. Elles sont maintenant contrôlées séparément. Aucune ne vaut acquittement d'un envoi futur.
2. ARM7 actualise le champ de synchronisation. ARM9 renvoie huit confirmations décroissantes. Les répétitions durant l'attente sont autorisées. Chaque lecture doit reproduire les deux champs visibles au moment observé.
3. ARM9 envoie le premier mot. ARM7 constate la demande de réception, acquitte le bit 18 puis lit le mot. La réponse suit le chemin inverse. Le témoin impose l'ordre de ces six effets, vérifie les indicateurs de file, les masques d'interruption et l'égalité de chaque mot envoyé et reçu. Seuls les deux mots envoyés pendant la première exécution locale servent de référence de contenu pour la seconde. Ils restent opaques et en mémoire.

## Attentes et erreurs provoquées

Deux programmes ARM originaux utilisent les véritables registres de file et de demandes. Avec une attente courte, le témoin termine après 23 cycles et 21 instructions ARM9 et 8 ARM7. Un retard de 48 cycles de l'envoi décale la fin à 72 cycles, avec 63 instructions ARM9 et 8 ARM7. Le même essai, avec un débordement de TM0 au cycle du premier envoi, conserve les six dates. Le bit de minuterie demeure en attente après l'acquittement séparé de la file.

Une réponse absente et une réponse trop tardive produisent toutes deux `Timeout` au cycle 256, indice 3, avant le quatrième effet. Un identifiant de service synthétique inconnu est refusé avec sa valeur. Une répétition d'envoi, un acquittement sans demande préalablement lue, un second acquittement, un mauvais mot et une lecture exactement à l'échéance échouent à leur premier indice. Les délais sont des bornes du banc, sans substitution ni interruption forcée du jeu.

## Contrôle local sur six trames

Source EU révision 0 vérifiée par empreinte avant et après essai. Aucun rendu, commande ou fichier de progression. Chaque exécution est limitée à 3 361 140 cycles. La trace en mémoire reste inférieure à son plafond de 200 000 événements. Les deux modes vérifient le même dialogue, une interruption ARM9, quatre ARM7 et 39 accès de minuterie ARM7. Une différence de cadence de sondage subsiste.

| Pas maximal | Accès enregistrés | Lectures de synchronisation | Cycles du premier envoi à la lecture de réponse | Instructions ARM9 / ARM7 | Temps avec / sans trace |
|---|---:|---:|---:|---:|---:|
| 32 cycles | 94 926 | 3 199 | 1 605 | 2 986 589 / 427 903 | 45,81 / 52,15 ms |
| 1 cycle | 93 702 | 3 198 | 1 609 | 2 988 535 / 431 632 | 100,78 / 121,68 ms |

Un passage release, hors ouverture et vérification de l'image. Le mode avec trace interprète les instructions. Le mode sans trace autorise la traduction. À granularité identique, les deux chemins donnent les mêmes registres visibles, état CPSR, compteurs, masques, demandes restantes et état de veille. Les durées isolées ne permettent pas d'attribuer un gain à la collecte ou à la traduction.

## Rejouer

```powershell
cargo test --locked --offline -p sky-nds --lib boot_ipc -- --nocapture --test-threads=1
```

Le quatrième test est exclu par défaut. Utiliser uniquement le chemin local autorisé et l'empreinte connue. Retirer `--release` pour répéter la campagne complète en debug.

```powershell
$env:SKY_IPC_IMAGE = $image
$env:SKY_IPC_SHA = $sha256
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --locked --offline --release -p sky-nds --lib boot_ipc -- --include-ignored --nocapture --test-threads=1
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'IPC check failed' }
```

**Limites.** La correspondance des mots ne prouve ni le rôle des services EU ni la fidélité des dates à une DS physique. Les échanges ultérieurs, les files saturées et la session prolongée restent hors de ce premier dialogue. Aucun contrôle privé sur Android ou Thor.

---

## TLDR

- Huit confirmations et un aller-retour complet sont vérifiés dans les deux modes.
- Le témoin distingue réponse tardive, absence de réponse et acquittement incorrect.
