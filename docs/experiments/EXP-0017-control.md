# EXP-0017 · Première dépendance au registre de contrôle ARM9

**VERIFIED · Windows x64, C2SP révision 0, 27 décembre 2026.** Les 789 parcours d’[EXP-0015](EXP-0015-entry.md) arrivent à la même lecture de contrôle. Le nouveau mode facultatif `--control` détermine comment la valeur lue serait transformée avant la première tentative d’écriture de ce registre. Huit bits seraient forcés à zéro et 24 resteraient tels que lus. **L’analyse s’arrête avant l’écriture.** Elle n’établit ni la valeur de départ ni un démarrage complet.

## Hypothèse et limite de preuve

**HYPOTHESIS.** Si l’accès au coprocesseur de contrôle CP15 réussit, une courte suite d’opérations logiques peut déterminer une partie du mot suivant sans attribuer de valeur initiale au registre `c1`. Une dépendance à une valeur non établie, à un changement de mémoire ou à une opération système non modélisée impose un arrêt explicite.

**DOCUMENTED.** D’après le [manuel ARM946E-S DDI 0201D, §2.3.5 et tableau 2-9](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=39), la lecture des bits réservés n’a pas une valeur prévisible. Le manuel distingue la réécriture après lecture et les conventions de valeur réservée pour une écriture construite. Certains états de réinitialisation dépendent de signaux matériels. L’entrée du programme après le micrologiciel ne constitue pas un relevé de réinitialisation du processeur.

**Choix de méthode.** La [machine du premier palier](../../experiments/entry-probe/src/machine.rs) continue de s’arrêter **avant** la lecture. Le [second palier](../../experiments/entry-probe/src/control.rs) est une analyse symbolique conditionnelle du flux de données. Le mot inconnu est une variable, jamais le contenu supposé du processeur. La fenêtre est lue en ordre petit-boutiste comme dans le premier palier. Le résultat suppose que cette projection locale des instructions et des constantes correspond aux données vues par le programme, sans exception, remplacement ou modification concurrente. Le mode, les privilèges invités et la correspondance avec la mémoire au démarrage restent à établir.

## Contrat borné

- La [commande](../../experiments/entry-probe/src/main.rs) garde les vérifications de profil et de SHA-256, la fenêtre de 4 096 octets et le plafond initial de 12 000 instructions. L’analyse supplémentaire accepte au plus **16 opérations en ligne droite** à partir de la première lecture. Les registres généraux antérieurs sont volontairement indisponibles.
- Seule la forme exacte de lecture de `c1` est admise à l’entrée du second palier. Chaque lecture reçoit une identité distincte. Un mot de contrôle se représente par deux masques disjoints. Un bit de sortie conserve le bit correspondant de cette lecture, vaut zéro ou vaut un. Une valeur constante n’établit pas la provenance d’une lecture.
- Le sous-ensemble accepte le chargement d’un mot littéral aligné dans la fenêtre, à décalage positif ou négatif depuis le compteur de programme, un déplacement immédiat, `BIC` sans décalage de registre ou avec immédiat tourné et `ORR` immédiat. La [référence ARM DDI 0100I](https://documentation-service.arm.com/static/5f8dacc8f86e16515cdb865a) précise la base de lecture du compteur en état ARM, huit octets après l’instruction. Le calcul refuse dépassement et accès incomplet. Les formes conditionnelles, le changement de drapeaux, les branchements et le compteur comme destination sont exclus.
- Une tentative d’écriture de `c1` exige une lecture encore courante. Refuser toute modification forcée d’un bit réservé, toute demande portant sur la commande de protection et tout autre champ hors des deux champs isolés ci-dessous. **Le contexte d’image ne peut valider aucune écriture de contrôle ni opération de synchronisation**, même si la forme de l’instruction est reconnue.
- Le [§2.3.10, tableau 2-19 et vidage du tampon](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=50) distingue invalidation des caches et attente de fin des écritures engagées. Enregistrer un événement ne prouve pas qu’une écriture en attente a atteint la mémoire. Le test doit établir qu’aucun accès n’est en cours.
- Aucun privilège de l’hôte, accès système invité, chargement de code exécutable ou effet de protection. Les mots sont des données. Le contexte isolé qui peut accepter certaines opérations n’existe que dans les tests Rust. Le rapport compare l’ordre des opérations classées, les transformations symboliques finales et la première limite rencontrée. La sortie ne publie que des classes et des comptes.

## Essais synthétiques indépendants

Le [corpus original](../../experiments/entry-probe/src/control/tests.rs) utilise des registres, transformations et séquences propres aux tests. Dans le contexte isolé, les caches et le tampon d’écriture sont explicitement vides. Aucun chargement vers le compteur de programme n’est possible. Seuls le choix de remplacement du cache et l’option de changement d’état sur chargement du compteur, bits 14 et 15 de `c1`, peuvent être réécrits. On contrôle les relations de bits sans prétendre reproduire le comportement de ces fonctions.

| Contrôle | Résultat observé |
|---|---|
| Mot synthétique composé de toutes les combinaisons des onze champs binaires documentés et de quatre motifs sur les bits réservés | 8 192 comparaisons avec un calcul direct. Effacement du bit 14, établissement du bit 15 et préservation de tous les autres bits du mot lu. Aucun motif n’est présenté comme valeur matérielle. |
| Littéral déplaçant un seul bit sur les 32 positions | Chaque tentative est classée avant modification. Dans le contexte inconnu, aucune écriture acceptée. Dans le contexte isolé, seuls les deux champs autorisés passent. |
| Tous les sélecteurs `opcode1, CRn, CRm, opcode2` sur 3, 4, 4 et 3 bits | 16 384 combinaisons par contexte, soit 49 152 vérifications en état ARM inconditionnel. Une lecture reconnue, une écriture depuis une lecture fraîche et trois opérations depuis une valeur zéro explicite. Les autres sélecteurs sont exclus du modèle. |
| Synchronisation | Vidage du tampon et invalidations globales des caches d’instructions et de données admis uniquement dans les conditions isolées. Exiger zéro même pour le vidage est une restriction du test. Inverser les deux invalidations change la trace malgré le même résultat de contrôle. |
| Erreurs de provenance et de lecture | Source inconnue, lecture périmée ou déjà consommée, constante substituée et masque non établi refusés. Deux écritures autorisées successives depuis des lectures fraîches composent correctement leurs effets sur les champs étudiés. |
| Limites du décodeur | Déplacement négatif valide, adresse mal alignée, fin de fenêtre, débordement, mauvais coprocesseur, drapeaux, attente d’interruption et contrôle du plafond. Les refus précèdent l’effet en cause. |

**Recoupement d’encodage.** Clang et [LLVM objdump](https://llvm.org/docs/CommandGuide/llvm-objdump.html) 18.0.3 du NDK 27.2.12479018 ont assemblé et relu le témoin original `QUIET`. Les neuf mots coïncident avec le tableau du test Rust. Vérification hors appareil avec PowerShell 7.6.9. Le code suivant ne concerne que ce témoin synthétique.

```powershell
$ErrorActionPreference='Stop'
. ./tools/android/common.ps1
$source=@'
.syntax unified
.arm
.arch armv5te
mrc p15,0,r7,c1,c0,0
bic r6,r7,#0x4000
orr r6,r6,#0x8000
mcr p15,0,r6,c1,c0,0
mrc p15,0,r5,c1,c0,0
mov r3,#0
mcr p15,0,r3,c7,c10,4
mcr p15,0,r3,c7,c5,0
mcr p15,0,r3,c7,c6,0
'@
$decoded=$source | & "$llvm/clang.exe" -target armv5te-none-eabi -x assembler -c -o - - | & "$llvm/llvm-objdump.exe" -d --triple=armv5te-none-eabi -
if($LASTEXITCODE -ne 0){throw 'Independent synthesis failed'}
$fixture=Get-Content -Raw 'experiments/entry-probe/src/control/tests.rs'
$fixture=([regex]::Match($fixture,'(?s)const QUIET: .*?= \[(.*?)\];')).Groups[1].Value
$expected=@([regex]::Matches($fixture,'0x([0-9a-f]{4})_([0-9a-f]{4})') | ForEach-Object {$_.Groups[1].Value + $_.Groups[2].Value})
$observed=@($decoded | ForEach-Object { if($_ -match '^\s*[\da-f]+:\s+([\da-f]{8})\s+'){ $Matches[1] } })
if($expected.Count -ne 9 -or ($expected -join ',') -cne ($observed -join ',')){ throw "Synthetic witness encoding mismatch" }
"Mots synthétiques vérifiés $($expected.Count)"
```

## Reproduction Rust

Depuis la racine, avec Rust 1.100.1 et les dépendances du verrou présentes localement. Le contrôle Android exige la cible Rust correspondante. Le répertoire de compilation par défaut convient aux commandes suivantes.

```powershell
cargo fmt -p entry-probe -- --check
cargo test --locked --offline -p entry-probe
cargo test --release --locked --offline -p entry-probe
cargo clippy --all-targets --locked --offline -p entry-probe -- -D warnings
cargo check --target aarch64-linux-android --all-targets --locked --offline -p entry-probe
cargo build --release --locked --offline -p entry-probe
```

**VERIFIED.** Sous Windows, 11 tests passent en développement et en version optimisée, dont les quatre tests du premier palier et sept nouveaux tests. Formatage et analyse Clippy sans erreur. Après le contrôle de types ARM64, les 11 tests synthétiques du binaire en release ont aussi réussi sur la Thor via `./tools/android/probes.ps1 -Serial $serial -Mode Test`. L’image personnelle est restée sur le PC. Aucun changement de dépendance. Pour séparer les sorties du travail parallèle, ces contrôles ont utilisé `CARGO_TARGET_DIR=target/worker-exec`.

### Option locale avec image personnelle

Suivre [EXP-0001](EXP-0001-cartridge.md) pour identifier l’entrée et conserver l’empreinte vérifiée localement. Les variables `$image` et `$sha256` désignent cette entrée et cette référence privée. Le mode sans option conserve les résultats d’EXP-0015. Ne pas rediriger la sortie ordinaire vers un fichier versionné.

```powershell
$dir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
$probe = Join-Path $dir 'release/entry-probe.exe'
if ((Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash -ne $sha256) { throw 'Image inattendue' }
& $probe --control $image $sha256
if ($LASTEXITCODE -ne 0) { throw 'Échec de la sonde' }
if ((Get-FileHash -LiteralPath $image -Algorithm SHA256).Hash -ne $sha256) { throw 'Image modifiée' }
```

**VERIFIED.** Le contrôle initial du mode ordinaire retrouve les quatre lignes de sortie du binaire précédent. Le nouveau mode rejette un SHA-256 tout à zéro. Les empreintes indépendantes avant et après lecture concordent. Les trois premières lignes de résultats restent identiques. Les nombres `retired` concernent exclusivement le premier palier.

## Résultat européen et recoupement

| Indicateur | Valeur |
|---|---|
| Départs et stimulations de la vidéo | 263 positions et trois durées de maintien, soit 789 cas. Même trace abstraite après l’attente dans chaque cas. |
| Projection supplémentaire par parcours | Trois opérations, une lecture symbolique de contrôle, un chargement de constante dans la fenêtre et un masquage. |
| Valeur candidate | 8 bits forcés à zéro, aucun forcé à un, 24 préservés. Aucun bit réservé forcé. |
| Catégories parmi les 8 bits | 1 commande de protection, 2 commandes de cache, 4 commandes de mémoire locale et 1 autre champ documenté. |
| Limite | `ProtectionControl` avant effet. Aucune écriture de contrôle engagée, aucune synchronisation validée. |

**Recoupement indépendant sur PC.** Avant l’analyse Rust, le premier binaire a vérifié l’image et fourni la position de la lecture frontière. Un lecteur local en mémoire a présenté les quatre mots à partir de cette position à `llvm-objdump -d --triple=armv5te-none-eabi --no-show-raw-insn -` via un objet ELF ARM temporaire en mémoire. Un calcul distinct fondé sur les opérandes décodés par LLVM a vérifié l’adresse du littéral dans la même fenêtre, la circulation de la valeur et les comptes de bits par catégorie. Les totaux concordent avec Rust. Aucune instruction de l’image, adresse privée supplémentaire, ressource ou empreinte n’a été conservée dans le dépôt. Ce recoupement partage l’emplacement de départ et les données de la sonde initiale. Il ne valide pas les effets matériels.

**Interprétation.** Ces trois opérations supplémentaires sont projetées sous hypothèses. Les compter comme trois instructions terminées ou leur attribuer des cycles modifierait à tort [la mesure du temps](../architecture/TIME_MANAGEMENT.md). Les 789 cas vérifient que l’arrivée à cette projection est stable dans la campagne vidéo. Ils n’explorent pas 789 configurations matérielles distinctes. Un bit forcé peut déjà avoir la valeur demandée. Le nombre de bits qui changeraient réellement reste inconnu. Le code de sortie zéro signifie que le diagnostic a abouti et que les traces comparées concordent. La valeur de `stop` indique l’obstacle rencontré. Une nouvelle image satisfaisant les contrôles du profil peut présenter une autre limite.

**UNKNOWN · prochaine preuve.** La première écriture demandée est la nouvelle limite. Avant de conclure à son effet, établir indépendamment le contexte remis au programme par le micrologiciel, les lectures et constantes réellement visibles, les opérations en attente et l’état des mémoires locales. Une divergence dans l’ordre des accès ou la provenance de la constante invaliderait la projection. Sans ces observations, conserver l’arrêt. Aucun résultat de cette expérience ne valide le démarrage de l’ARM7, un menu ou l’[exécuteur complet](../architecture/GAME_EXECUTION.md).

Les références techniques ont été consultées le 27 décembre 2026.

---

## TLDR

- Le mode facultatif identifie la première écriture de contrôle envisagée. Il s’arrête avant tout effet.
- Huit bits sont contraints et 24 restent tels que lus. La valeur initiale demeure inconnue.
- Onze tests synthétiques passent sous Windows et sur la Thor. Les opérations de synchronisation sont étudiées uniquement sur un témoin synthétique sans accès en attente.
