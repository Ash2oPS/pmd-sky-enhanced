# SAVE-004 et SLOT-001 · Deux sauvegardes normales dans un emplacement isolé

**Vérifié sur Windows x64, 28 décembre 2026.** Après un échec en fin de deuxième sauvegarde, une nouvelle session a retrouvé exactement la première partie. La répétition du même parcours sans faute a produit une deuxième génération distincte et conservé la première. Deux nouveaux processus ont rouvert la seconde sans écriture. Les prérequis matériels du prologue restent ouverts.

## Parcours et contrôles

Le [banc Windows](../../tools/tests/normal-save.ps1) crée un dossier neuf sous `target/evidence`. Il construit [sky-run](../../crates/sky-nds/src/bin/sky-run.rs) en release avec Rust 1.100.1 MSVC. Chaque processus reçoit la même cartouche C2SP révision 0 vérifiée, une seule suite d’entrées et un nom de slot de laboratoire fixe dans ce dossier. Les options héritées `SKY_*` sont retirées. Aucun import de partie, aucun instantané de machine, aucune modification du lecteur installé ou de la ROM. Les deux générations privées sont conservées hors Git.

Le [prologue](M04-story.md) commence avec la mémoire de sauvegarde vide. La première séquence comprend 2 430 intervalles, dont 22 contacts. La deuxième, 972 intervalles dont quatre contacts, repart de la progression acquise. Elle traverse une autre mission, la défaite, le retour à la guilde et une nouvelle confirmation au lit. La courte séquence de reprise compte 17 intervalles et laisse les commandes neutres après la trame 891.

| Processus | Trames demandées | État durable | Dernière écriture observée | Temps |
|---|---:|---|---:|---:|
| Partie neuve | 70 050 | 0 → 1 | 68 884 | 287,170 s |
| Témoin de reprise | 3 050 | 1 → 1 | Aucune | 8,357 s |
| Nouvelle mission avec publication refusée | 49 397 | 1 → 1 | 49 256 | 220,025 s |
| Reprise après refus | 3 050 | 1 → 1 | Aucune | 12,052 s |
| Nouvelle mission sans faute | 49 397 | 1 → 2 | 49 256 | 282,365 s |
| Première reprise de la seconde génération | 3 050 | 2 → 2 | Aucune | 12,242 s |
| Deuxième reprise de la seconde génération | 3 050 | 2 → 2 | Aucune | 13,381 s |

Le troisième processus se termine à l’erreur de stockage. La durée inclut le démarrage et le contrôle de cartouche. La charge du poste a varié et le rendu est demandé toutes les 60 trames. Ces temps ne représentent pas la latence du stockage ni la cadence du lecteur. Voir les [P95 de synchronisation et de réouverture](M04-resume.md).

**Injection de faute.** Une fois la première génération chargée, le banc garde un descripteur en lecture sur ses seules métadonnées avec [FileShare.None](https://learn.microsoft.com/en-us/dotnet/api/system.io.fileshare). Lorsque le rédacteur vérifie la tête du slot, Windows refuse sa nouvelle ouverture. Le banc exige deux enregistrements internes valides en mémoire, une reprise rapide vierge, le [code 32](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-), l’échec du processus et l’absence de confirmation. Il vérifie ensuite le nombre de générations ainsi que les empreintes des données et des métadonnées. Cette faute ne simule ni une panne de courant ni toutes les fautes d’écriture. Les [coupures aux étapes de publication](EXP-0003-saves.md) et [l’isolation entre profils](M04-slot-isolation.md) sont contrôlées séparément.

## Vérification croisée

Deux autres répertoires neufs ont reçu une copie isolée de la première génération de laboratoire par `SKY_TRIAL`. L’exécution par blocs et l’interpréteur ont chacun parcouru toute la deuxième mission. Les 99 relevés d’état ponctuels, les 823 contrôles périodiques, les 34 paires d’images, les 39 632 469 paires stéréo et les deux générations concordent. Les révisions du second enregistrement sont observées entre les trames 49 106 et 49 256. La réouverture de la deuxième génération avec chacun des deux moteurs retrouve les 11 paires d’images, les 50 contrôles et les deux fichiers inchangés.

Le contrôle natif `sky-run --check-trial` accepte les deux fichiers de 131 072 octets. Les générations 1 et 2 diffèrent sur 230 octets. Chaque génération concorde intégralement sur les trois emplacements, y compris celui de la campagne avec faute et nouvelle tentative. L’identité de la source est vérifiée à la fin de chaque parcours. Cette preuve ne qualifie ni WatermelonDS ni une reprise sur Android.

## Reproduire

Dans le dépôt préparé, fournir explicitement la ROM locale, son empreinte connue et les trois journaux privés dans l’ordre indiqué. Une empreinte étrangère a été rejetée avant la construction du répertoire.

```powershell
./tools/tests/normal-save.ps1 -Image $image -ExpectedSha256 $sha256 -FirstInputs $normal -SecondInputs $mission -ResumeInputs $initial
```

---

## TLDR

- Une publication refusée préserve les octets, les métadonnées et la reprise de la première partie.
- Une deuxième sauvegarde puis deux reprises réussissent dans le même emplacement.
- Aucun test de matériel Android, d’interruption électrique ou d’export d’un autre émulateur.
