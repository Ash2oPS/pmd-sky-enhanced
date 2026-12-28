# Rejeu isolé de deux générations natives

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les deux reprises du lecteur européen concordent avec leurs captures et leurs journaux privés à chaque passage. Le contrôle constitue une preuve partielle pour REPLAY-002 et GAME-004. Il ne valide pas les prérequis Android ni la comparaison de la progression à une partie continue.

## Origine et droits

Le [banc isolé](../../crates/sky-nds/src/machine/tests/isolated_replay.rs) reçoit deux chemins explicites vers les générations 1 du lecteur. Chaque entrée est une EEPROM brute de 131 072 octets. La première correspond à une sauvegarde normale, la seconde à une interruption native. Le lecteur ne sélectionne jamais automatiquement la génération la plus récente.

1. Vérifier la structure native avec le [contrôle de copie sans mutation](../../crates/sky-nds/src/storage.rs). Reconstituer la déclaration canonique du schéma 1 et contrôler son identité intégrale, y compris le profil, le slot, le contexte de cartouche, la génération, le format et le SHA-256. La génération 2 de la reprise interrompue est vérifiée séparément comme résultat attendu.
2. Créer une machine neuve. Seule sa mémoire de sauvegarde reçoit les données validées. Aucun gestionnaire de slot, verrou de publication, répertoire temporaire ou état instantané n'est utilisé par la simulation. Les écritures invitées n'atteignent jamais le dossier source.
3. Contrôler l'arborescence avant et après chaque rejeu. Les noms, types, tailles, attributs, dates de création et de modification ainsi que les contenus sont comparés. Sous Windows, un relevé PowerShell indépendant a également comparé les identifiants de fichiers via `fsutil file queryfileid` et les descripteurs de sécurité via `Get-Acl`. Les 13 fichiers et dossiers des deux slots concordent. Les dates de dernier accès ne servent pas à juger une lecture.

## Rejeu et témoins

Le [journal v1](M02-replay.md) lie la source, le profil local, la version de démarrage et le numéro de génération à l'empreinte de l'EEPROM d'origine. Le banc refuse un autre contenu, un profil différent, une génération périmée ou un contenu de sauvegarde différent. Le test synthétique vérifie ces quatre refus sans donnée privée.

La capture en mémoire contient un masque de boutons complet par pas, de rang et de temps partant de zéro, puis une fin. Les commandes cessent après la trame 891. Les deux relectures complètes alimentent la simulation uniquement depuis les actions validées du journal. Aucun fichier de commandes n'est consulté pendant ces relectures.

Les [observations](../../crates/sky-nds/src/machine/tests/isolated_replay/observation.rs) suivent les touches effectivement visibles au registre invité, les cycles, les accès cartouche, les registres et interruptions des deux processeurs, la révision de l'EEPROM et les échantillons audio dans l'ordre. Toutes les 60 trames, elles intègrent aussi les deux panneaux natifs. Les observations par pas utilisent les huit premiers octets de SHA-256. Les empreintes cumulées complètes sont comparées à celles du [lecteur en ligne de commande](../../crates/sky-nds/src/bin/sky-run.rs). Aux points des captures de reprise, chaque pixel est également comparé directement. Les captures antérieures de la partie neuve, présentes dans le même dossier privé, sont exclues.

| Mesure release | Normale | Interruption native |
|---|---:|---:|
| Trames par parcours | 3 050 | 2 650 |
| Paires BMP comparées intégralement par parcours | 10 | 9 |
| Points de contrôle des images et états | 50 | 44 |
| Taille du journal en mémoire | 91 694 octets | 79 694 octets |
| Exécution et enregistrement des deux variantes | 15,732 s | 13,978 s |
| Vérification des journaux hors simulation | 230 µs | 175 µs |
| Rejeu complet 1 | 13,138 s | 13,191 s |
| Rejeu complet 2 | 14,752 s | 13,460 s |
| Écritures invitées terminées après l'import | 0 | 1 |

La vérification hors simulation comprend l'ouverture des deux journaux, le repérage de l'entrée altérée et les refus de contexte. Les mesures d'exécution incluent le rendu complet, les empreintes et les lectures des témoins, hors ouverture de l'image. Le temps total de la campagne privée atteint 86,49 s. Les durées de publication d'un slot réel ne sont pas mesurées ici.

**Résultats.** Les 57 paires comparées sur les deux captures et les quatre relectures complètes concordent. La sauvegarde normale reste identique à la génération 1. Pour l'interruption, la consommation en mémoire donne exactement les 131 072 octets de la génération 2. À chaque origine, l'inversion d'un seul bit de la première commande active est localisée à la trame 55, temps 54. La comparaison des journaux signale l'entrée fautive. Le rejeu du journal altéré s'arrête sur le premier effet divergent au même instant.

## Reproduction

Les deux chemins de sauvegarde désignent les fichiers de génération 1 sous les dossiers privés de preuve du lecteur. Le banc attend la structure locale d'origine avec les BMP de reprise et le rapport de la commande de vérification à intervalle 60. Toutes les sorties du rejeu restent en mémoire.

```powershell
cargo test --locked --offline --lib -p sky-nds bind_native_identity
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_NATIVE_INPUTS = $commands
$env:SKY_NORMAL_SAVE = $normal
$env:SKY_CUT_SAVE = $interruption
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --release --locked --offline --lib -p sky-nds private_native_replay -- --ignored --nocapture --test-threads=1
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Replay check failed' }
```

**Limites.** Le contrôle porte sur ces deux origines produites par le lecteur. Aucune sauvegarde externe, aucun trajet continu indépendant, aucun scénario avec aléa externe ou horloge civile variable, aucun contrôle Android ou Thor. L'équivalence du parcours ne prouve pas l'égalité de toute la RAM.

---

## TLDR

- Deux relectures par origine, un premier écart provoqué à la trame 55 et aucune modification des slots.
- L'interruption consommée en mémoire concorde intégralement avec la deuxième génération privée.
