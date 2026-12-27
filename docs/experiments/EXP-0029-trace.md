# EXP-0029 · Premiers écarts et remise en main ARM9

**VERIFIED, Windows x64, 27 décembre 2026.** Les deux sondes refusent quatre mutations du même témoin. Les 789 parcours européens et les 789 parcours de l’entrée synthétique concordent avec et sans collecte. Le lecteur privé détecte la première valeur erronée d’une série de cinq observations. La fidélité du contexte matériel de démarrage reste inconnue.

## EXEC-004 · Comparer des événements ordonnés

Le [contrat v1](../../crates/sky-core/src/trace.rs) conserve en mémoire l’acteur, le mode, la position, la génération du code prélevé, la date, le stade, l’effet et un éventuel échantillon. L’ordre dans la tranche départage les égalités de date. Deux unités incompatibles ou une version inconnue sont refusées. Seuls une instruction terminée ou un événement extérieur peuvent contribuer au compte des accès effectifs. Les attentes, projections et refus ont des compteurs distincts. Aucune instruction brute, export de mémoire ou restauration. Les positions et échantillons restent locaux.

Les lecteurs [entrée](../../experiments/entry-probe/src/trace.rs) et [frontières](../../experiments/exec-probe/src/bin/boundary/trace.rs) contrôlent le témoin non modifié, puis quatre versions à observation finale inchangée. Le premier écart est indexé à partir de zéro.

| Mutation sur six étapes | Verdict attendu et observé sur les deux lecteurs |
|---|---|
| Répétition de l’écriture de l’étape 1 | 2 · `Duplicate` |
| Échange de l’acteur et du remplacement à même date | 2 · `Reversed` |
| Écriture annoncée en attente | 1 · `Unfinished` |
| Première instruction Thumb prise dans l’ancienne génération | 4 · `StaleGeneration` |

Le banc de [frontières](EXP-0011-boundaries.md) injecte aussi les défauts dans les blocs exécutés. Une écriture doublée est détectée à 3 et une entrée périmée après réinstallation du même module à 15. L’état final reste égal dans les deux cas. Un transfert déjà engagé garde la génération prélevée. Les tests comparent également les changements d’acteur, de mode, d’adresse, de largeur d’accès, de date et la disparition d’une valeur nulle.

### Campagnes PC

[Le modèle d’entrée](../../experiments/entry-probe/src/machine.rs) parcourt 263 positions initiales avec 1, 3 ou 11 lectures par ligne. Le programme synthétique original attend la ligne 7. Le parcours européen attend zéro. Une exécution à une seule lecture fixe la forme de base. Pour chaque départ, le témoin reconstruit les répétitions à partir des lignes prescrites. Il exige trois instructions et une attente par lecture supplémentaire. Les comparaisons portent sur chaque événement, le point d’arrêt et les comptes, avec et sans instrumentation. Le test de ligne constante hors cible doit atteindre la limite. La [projection](../../experiments/entry-probe/src/control.rs) reste conditionnelle, sans effet CP15. Les compteurs de la collecte désactivée proviennent du résultat natif de la sonde, les événements individuels de la collecte activée.

| Entrée ARM9 | Cas | Terminées | Lectures | Écritures | Attentes | Projections | Refus |
|---|---:|---:|---:|---:|---:|---:|---:|
| Synthétique | 789 | 1 555 908 | 517 584 | 789 | 517 584 | 2 367 | 789 |
| Européenne vérifiée localement | 789 | 1 555 119 | 517 584 | 789 | 517 584 | 2 367 | 789 |

Sur l’entrée européenne, l’intégrateur a contrôlé l’empreinte avant et après lecture sur PC. Les observations retrouvent [EXP-0015](EXP-0015-entry.md) et [EXP-0017](EXP-0017-control.md). Les attentes incluent la première lecture de contrôle suspendue dans chaque parcours. Chaque refus final précède l’écriture projetée. L’unité de date est ici le nombre d’instructions terminées. Aucune durée de bus ne s’en déduit.

Le deuxième banc emploie les mêmes 789 couples pour varier le calendrier synthétique de l’acteur, du remplacement de module et de l’IRQ. Il compare le pas à pas et les blocs, chacun avec et sans collecte. On obtient 26 832 unités synthétiques, 8 679 instructions ARM et 8 682 Thumb, 5 526 lectures, 5 523 écritures et 3 156 événements extérieurs. Le pair effectue une lecture et une écriture dans le même événement. Les cas qui commencent à l’intérieur du module sautent une lecture à chacun des deux passages.

### Coût de collecte

Ryzen 7 7745HX, Windows 11, Rust 1.100.1, profil release. Millisecondes par campagne de 789 cas, une chauffe et cinq mesures alternées par mode, médiane de chaque processus. Le banc de blocs regroupe 64 campagnes par mesure. Le chronométrage inclut le calcul de la projection d’entrée dans les deux modes. Il exclut lecture du fichier, vérification initiale et comparaison des traces.

| Campagne | Sans collecte | Avec collecte |
|---|---|---|
| Entrée synthétique | 3,428 · 3,410 · 3,577 | 6,371 · 6,362 · 6,599 |
| Entrée européenne, un processus | 3,525 | 8,569 |
| Blocs synthétiques | 0,141 · 0,124 · 0,128 | 0,183 · 0,170 · 0,179 |

**INFERRED.** Limiter la collecte aux diagnostics. Ces temps dépendent de la charge concurrente et des programmes réduits. Ils ne mesurent pas la cadence du jeu ni les coûts du bus de la machine intégrée. Le témoin à une lecture partage le décodage de la sonde. Il peut manquer une erreur identique à chaque passage.

## TEST-002 · Témoin de démarrage indépendant

Le [lecteur](../../crates/sky-core/src/trace/witness.rs) accepte uniquement un JSON privé de 4 096 octets au plus, version 1. L’origine (`synthetic`, `simulator` ou `hardware`), la révision, la phase `before_entry`, la ligne de 0 à 262 et la clôture explicite sont obligatoires. Les deux origines peuvent différer et leur égalité est signalée. Cette mention déclarative ne certifie pas la provenance. Garder la correspondance avec l’image et le contexte matériel dans le dossier privé de la campagne.

Les cinq lectures ordonnées sont le compteur ARM9 avant première instruction, le statut CPSR, la pile du mode système, le mot CP15 c1 et le registre de région de mémoire locale de données c9. Le lecteur exige cinq entiers non signés de 32 bits. Une lecture indisponible empêche la comparaison. Les [valeurs synthétiques](../../crates/sky-core/src/trace/witness/synthetic.json) sont définies indépendamment du moteur. Le [second témoin](../../crates/sky-core/src/trace/witness/divergent.json) change la pile puis la région. La commande refuse dès `SystemSp`, indice 2. Les données observées ne pilotent jamais le CPU.

**VERIFIED.** Rejet de chaque coupure avant la fin du document, d’une clôture fausse, d’une version ou phase différente, d’une ligne différente, d’un ordre incorrect, d’une valeur absente ou nulle au sens JSON, d’un entier hors plage, d’un champ inconnu ou dupliqué. Le zéro explicite du témoin est valide. La comparaison d’un même témoin réussit.

### Deux démarrages publics confrontés

**VERIFIED par lecture, 27 décembre 2026.** Dans [melonDS 068ef390](https://github.com/melonDS-emu/melonDS/blob/068ef39083b4983819ee4ee25c748ff4be59f049/src/NDS.cpp#L338-L383), le démarrage direct installe notamment une pile ARM9 à `0x03002f7c` et affecte `0x00052078` à c1. Dans [DeSmuME b549f71b](https://github.com/TASEmulators/desmume/blob/b549f71b83287f265b6d74b9e77ef5d98a617190/desmume/src/NDSSystem.cpp#L2366-L2476), le démarrage simulé initialise séparément les deux cœurs et place la pile utilisateur ARM9 à `0x00803ec0`. Son [initialisation CP15](https://github.com/TASEmulators/desmume/blob/b549f71b83287f265b6d74b9e77ef5d98a617190/desmume/src/cp15.cpp#L24-L43) contient `0x00012078`. Ce dernier point de lecture ne prouve pas la valeur à la remise en main. La divergence des piles justifie d’en contrôler la valeur et la banque. Aucune routine tierce n’est reprise.

**DOCUMENTED.** Le [manuel ARM946E-S DDI 0201D, §2.3.5, tableau 2-9](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=39) décrit c1 à la réinitialisation. La remise au programme intervient ensuite. Chaque champ reste **UNKNOWN** sur le matériel de référence à cette seconde phase.

| Bits c1 | Fonction | À la réinitialisation |
|---|---|---|
| 19 | Chargement mémoire locale d’instructions | 0 |
| 18 | Activation mémoire locale d’instructions | Signal INITRAM |
| 17 | Chargement mémoire locale de données | 0 |
| 16 | Activation mémoire locale de données | 0 |
| 15 | Inhibition du passage Thumb par chargement de PC | 0 |
| 14 | Remplacement circulaire du cache | 0 |
| 13 | Vecteurs hauts | Signal VINITHI |
| 12 | Cache d’instructions | 0 |
| 7 | Ordre des octets | 0 |
| 2 | Cache de données | 0 |
| 0 | Unité de protection | 0 |
| 31–20, 11–8, 6–3, 1 | Réservés | Lecture non déduite des conventions d’écriture |

**UNKNOWN.** Restent à relever séparément les régions et permissions c2 à c6, l’état des accès et synchronisations c7, les verrouillages et régions locales c9, les banques IRQ et superviseur, le calendrier des deux processeurs et la vidéo. Un accord sur les cinq champs ne prouve pas tous ces états. Le lecteur n’exige aucun micrologiciel externe.

## Reproduction et plateformes

Sous Windows, 69 tests passent en développement et en version optimisée sur les trois paquets, dont 36 dans sky-core, 13 dans entry-probe et 20 dans exec-probe. Formatage et Clippy strict réussis.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-exec'
cargo fmt -p sky-core -p entry-probe -p exec-probe -- --check
cargo test --locked --offline -p sky-core -p entry-probe -p exec-probe
cargo test --release --locked --offline -p sky-core -p entry-probe -p exec-probe
cargo clippy --locked --offline --all-targets -p sky-core -p entry-probe -p exec-probe -- -D warnings
cargo build --release --locked --offline -p entry-probe -p exec-probe --bin entry-probe --bin boundary-probe
$entry = './target/worker-exec/release/entry-probe.exe'
& $entry --trace
./target/worker-exec/release/boundary-probe.exe --trace
$w = 'crates/sky-core/src/trace/witness'
& $entry --witness "$w/synthetic.json" "$w/synthetic.json"
if ($LASTEXITCODE -ne 0) { throw 'Témoin valide refusé' }
& $entry --witness "$w/synthetic.json" "$w/divergent.json"
if ($LASTEXITCODE -ne 1) { throw 'Divergence non détectée' }
```

Le passage privé demande `& $entry --trace "$image" "$sha256"` avec les contrôles d’identité et d’immutabilité d’[EXP-0017](EXP-0017-control.md). Ne jamais joindre le fichier ni sa trace aux résultats publics.

**VERIFIED, Android ARM64, API minimale 26, Thor sous Android 13.** Les deux exécutables de test ont été vérifiés après transfert puis lancés avec `--trace` au repos. Les 789 cas par sonde ont reproduit les comptes synthétiques PC et les quatre écarts. La sonde de frontières a aussi détecté les deux injections. Avec une chauffe et cinq mesures alternées, médianes sans puis avec collecte de 4,046 et 6,525 ms pour l’entrée, 0,111 et 0,349 ms pour les frontières. Pas de ROM dans cet essai Android. Les [tests du lanceur](../../tools/android/probes.ps1) et le [protocole physique](../TESTING.md#thor-physique) complètent ces deux commandes.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-exec'
. ./tools/android/common.ps1
cargo ndk --target arm64-v8a --platform 26 build --release --locked --offline -p entry-probe -p exec-probe --bin entry-probe --bin boundary-probe
./tools/android/probes.ps1 -Serial $serial -Mode Test
```

---

## TLDR

- Sur PC, les deux lecteurs reconnaissent les quatre mutations au bon indice. Les 789 cas européens concordent avec et sans collecte.
- Le lecteur de remise en main refuse les données manquantes et localise la première différence de pile.
- Les deux sondes reproduisent les témoins synthétiques sur Thor. La remise en main matérielle reste inconnue.
