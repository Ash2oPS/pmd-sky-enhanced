# EXP-0008 · Coût de génération de 32 à 1 024 blocs

**VERIFIED · Windows 11 x64, 27 décembre 2026.** La comparaison concerne la construction d’objets destinés à Windows et Android. Seuls les objets x64 sont exécutés. Aucun accès à une ROM ou à un appareil. [EXP-0002](EXP-0002-execution.md) traite séparément de l’exécution sur la Thor.

## Question et critères

Une émission Rust monolithique reste-t-elle praticable quand la quantité de code augmente ? Le C produit-il systématiquement un code machine plus compact ou une compilation plus rapide ? Les mêmes blocs, dimensions et vérifications s’appliquent aux deux sorties.

- **Correction.** La série complète échoue si une compilation échoue, si le format cible ne correspond pas, si un bloc ou un symbole manque, si un symbole externe reste requis ou si une sortie Windows diffère de la réponse attendue. Un échec ne permet pas de publier la mesure comme complète.
- **Taille.** Séparer taille de source, somme des sections de code et longueur du fichier objet. Une égalité ou une inversion à une seule taille suffit à réfuter l’avantage systématique annoncé.
- **Temps.** Comparer les médianes et les plages des trois répétitions à taille et cible identiques. Une plage commune rend une préférence de temps fragile. L’essai ne fixe pas de budget acceptable pour une chaîne complète.

## Ce qui est produit

[Le générateur indépendant](../../experiments/exec-probe/src/bin/scale/units.rs) produit une unité Rust `no_std` et une unité C11 autonome. Il n’utilise ni les instructions, ni le décodeur du premier banc. Chaque bloc porte deux constantes propres à son indice. Il transforme deux mots de 32 bits regroupés dans un état de 64 bits selon un paramètre externe. Les deux chemins calculent des rotations, additions, soustractions et opérations bit à bit. Le choix du bloc passe par une table logique `match` ou `switch`. Un indice invalide restitue l’état inchangé.

Les symboles publics uniques et la directive empêchant l’intégration des fonctions dans leurs appelants préservent les frontières mesurées. Les objets des deux langages utilisent les mêmes noms et la même convention C. Le pilote de validation en lie un seul à la fois. Ses arguments et résultats sont des entiers sans pointeur. Le bloc `unsafe extern` de ce pilote généré suppose exactement cette signature. Les attributs Rust `unsafe(no_mangle)` reposent sur l’unicité des symboles dans chaque binaire. Aucune entrée utilisateur ne participe au code source.

[Le contrôleur](../../experiments/exec-probe/src/bin/scale/tools.rs) vérifie l’en-tête COFF AMD64 ou ELF64 AArch64 sur les objets émis. `llvm-nm` doit retrouver les `N` fonctions, l’entrée de sélection et aucune dépendance non résolue. `llvm-size` au format System V doit donner `N + 1` sections de code non vides. Additionner `.text`, `.text.*` et `.text$*`, y compris les noms répétés en COFF. Une nouvelle convention de sections demandera de revoir ce contrôle. Il ne garantit pas une instruction de branchement physique par condition du programme.

**Comparaison fonctionnelle x64.** Un pilote Rust séparé, lié à l’objet réellement chronométré sans optimisation à l’édition de liens, reçoit les vecteurs par l’entrée standard. Chaque bloc traite quatre états limites ou mixtes, chacun avec deux paramètres ne différant que par leur bit faible. Les deux branches sont donc empruntées pour chaque état. Le contrôleur précalcule aussi 2 048 cas où l’état attendu détermine l’entrée suivante, puis deux indices hors plage. L’oracle emploie une arithmétique élargie, des divisions et les deux parties de chaque rotation. Il partage les constantes. Les sorties de 64 bits sont comparées une par une. Le décompte vaut `8 × N + 2 050` réponses par objet Windows.

## Reproduction du protocole

Hôte Windows x64, Rust 1.100.1 MSVC avec cible `aarch64-linux-android` installée, outils de construction Visual C++ et NDK Android r27c. Les dépendances du verrou sont en cache. `ANDROID_NDK_HOME` doit désigner le chemin absolu du NDK. [Le script de configuration du laboratoire](../../tools/android/common.ps1) peut renseigner ce chemin sur ce poste. Le binaire de mesure ne requiert ni ADB ni connexion à la console.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-exec'
cargo +1.100.1 test -p exec-probe --bin scale-probe --locked --offline
cargo +1.100.1 test -p exec-probe --bin scale-probe --release --locked --offline
cargo +1.100.1 clippy -p exec-probe --bin scale-probe --tests --locked --offline -- -D warnings
cargo +1.100.1 run -p exec-probe --bin scale-probe --release --locked --offline -- --require-all
```

[La commande](../../experiments/exec-probe/src/bin/scale-probe.rs) affiche le répertoire `output` sous `target/worker-exec/scale-probe/`, exclu de Git. Chaque lancement utilise un nouveau dossier. Conserver localement `tools.txt` et `report.csv`. Le marqueur `COMPLETE` n’est produit qu’après validation de toutes les lignes prévues. `--smoke` réduit l’essai à 32 blocs sans chauffe. Sans `--require-all`, une cible Rust Android ou un outil NDK absent autorise une série partielle explicitement signalée. Une mesure manquante n’est pas une valeur nulle.

### Conditions de mesure

- Ryzen 7 7745HX, Windows 11 Professionnel 10.0.26300. Rust 1.100.1, LLVM 23.1.5. Clang et outils LLVM 18.0.3 du NDK 27.2.12479018. Les deux compilateurs ne partagent pas la même version de LLVM.
- Une unité par corpus et langage. Rust en édition 2024, `--emit=obj`, optimisation 3, une unité de génération, `panic=abort`, sans LTO, information de débogage ni bitcode incorporé. C11 en `-O3 -ffreestanding -ffunction-sections -fno-lto -g0 -c`. Clang emploie `-target x86_64-pc-windows-msvc` ou `-target aarch64-linux-android26 -fPIC`. Rust emploie les cibles correspondantes sans version d’API Android dans le triplet.
- Une chauffe à huit blocs par combinaison. Trois passages mesurés. Ordre des tailles 32, 256, 1 024, puis 256, 1 024, 32, puis 1 024, 32, 256. Rotation de l’ordre des quatre compilations à chaque groupe. Processus séquentiels, sorties neuves, aucun cache de compilation incrémentale demandé.
- Temps mural autour du processus compilateur, démarrage, lecture de la source et écriture de l’objet compris. Exclure la construction de l’outil Cargo, la génération des sources, l’inspection des objets, la liaison et l’exécution des pilotes. Le système peut conserver des fichiers en cache. Les fréquences et les autres activités du poste ne sont pas contrôlées.

## Résultats

**VERIFIED.** 36 objets mesurés après les quatre objets de chauffe. Les tailles restent identiques entre passages pour chaque configuration. Les 18 objets Windows donnent **99 876 réponses conformes**, répétitions incluses. Les objets Android sont compilés et inspectés uniquement. Cinq tests du nouvel outil réussissent dans chaque profil de test, dont la détection d’un octet de résultat erroné et d’un symbole manquant. Clippy strict et rustfmt passent sur les fichiers concernés. L’essai court sans NDK annonce une couverture partielle et le mode strict la refuse.

Tailles en octets, temps en millisecondes par compilation. Les deux dernières colonnes donnent la médiane et l’étendue des trois passages.

| Blocs | Cible | Sortie | Source | Objet | Code `.text` | Médiane | Min–max |
|---:|---|---|---:|---:|---:|---:|---:|
| 32 | x64 | Rust | 17 767 | 7 511 | 2 751 | 256,3 | 194,5–267,1 |
| 32 | x64 | C | 12 869 | 7 647 | 2 815 | 192,0 | 150,1–280,4 |
| 32 | ARM64 | Rust | 17 767 | 11 368 | 2 860 | 231,6 | 214,5–330,0 |
| 32 | ARM64 | C | 12 869 | 9 224 | 2 860 | 170,4 | 142,8–273,3 |
| 256 | x64 | Rust | 141 541 | 56 502 | 21 794 | 1 264,9 | 992,9–1 521,9 |
| 256 | x64 | C | 102 371 | 57 086 | 22 306 | 786,3 | 757,1–2 035,8 |
| 256 | ARM64 | Rust | 141 541 | 82 112 | 22 564 | 1 110,9 | 1 040,2–1 913,6 |
| 256 | ARM64 | C | 102 371 | 66 240 | 22 564 | 886,2 | 822,5–2 405,5 |
| 1 024 | x64 | Rust | 566 691 | 224 718 | 87 074 | 4 257,9 | 3 995,4–4 284,7 |
| 1 024 | x64 | C | 410 017 | 226 838 | 89 122 | 3 986,7 | 3 595,0–6 261,3 |
| 1 024 | ARM64 | Rust | 566 691 | 324 800 | 90 124 | 4 564,2 | 4 219,2–8 130,4 |
| 1 024 | ARM64 | C | 410 017 | 262 104 | 90 124 | 3 643,3 | 2 841,4–5 916,8 |

**Lecture.** À 1 024 blocs, la sortie Rust x64 comporte 2 048 octets de code en moins, soit deux octets par bloc sur ce corpus. Les tailles de code ARM64 sont identiques aux trois dimensions. Une égalité de taille n’implique ni des octets identiques ni la même vitesse. Les temps médians de Clang sont inférieurs dans les six comparaisons, mais les intervalles se recouvrent dans chaque cas. L’ampleur des variations ne permet pas de fixer un gain assuré pour une autre machine ou le futur programme.

### Contrôle de l’écart entre les objets ARM64

Pour 1 024 blocs, le code occupe la même taille en Rust et en C. Les fichiers objets diffèrent pourtant de **62 696 octets**. La sortie Rust comprend une section `.eh_frame` de 20 520 octets. L’objet C initial n’en a pas. Cette section porte des informations de déroulement de pile. Relancer la même compilation C avec la seule option supplémentaire `-funwind-tables` donne les observations suivantes.

| Variante ARM64 | Code | Table `.rodata.scale_run` | Section `.eh_frame` | Objet complet |
|---|---:|---:|---:|---:|
| Rust initial | 90 124 | 2 048 | 20 520 | 324 800 |
| C initial | 90 124 | 2 048 | absente | 262 104 |
| C avec tables de déroulement | 90 124 | 2 048 | 20 520 | 332 000 |

**VERIFIED.** La lecture par `llvm-readelf --file-header --sections --wide` du NDK sur ces objets détaille l’écart initial. Les tailles ci-dessous sont en octets. Les en-têtes de section font 64 octets chacun. Le résidu correspond à la taille du fichier moins l’en-tête ELF de 64 octets, les en-têtes de section et les tailles de toutes les sections. Les éléments communs ne figurent pas dans le tableau.

| Éléments différents | Rust | C initial | Rust moins C |
|---|---:|---:|---:|
| Informations de déroulement `.eh_frame` | 20 520 | 0 | +20 520 |
| Relocalisations `.rela.eh_frame` | 24 600 | 0 | +24 600 |
| Symboles `.symtab` | 73 944 | 49 320 | +24 624 |
| Chaînes `.strtab` | 22 580 | 29 644 | −7 064 |
| Commentaires du compilateur `.comment` | 46 | 159 | −113 |
| En-têtes de section | 66 240 | 66 112 | +128 |
| Résidu | 10 | 9 | +1 |
| **Écart total** | | | **+62 696** |

**INFERRED.** Cette seule option inverse le classement par taille d’objet. Elle ne modifie pas le total du code relevé. On ne peut attribuer les 62 696 octets au seul contenu de `.eh_frame`. Aucun des objets Android n’a été lié dans un APK pour cette expérience.

### Contrôler les mesures et refaire la variante

Dans PowerShell 7, affecter à `$run` le chemin exact imprimé après `output=`. Ce premier contrôle affiche la source, l’objet, le code, les trois durées triées en microsecondes et le nombre de réponses vérifiées. Le passage zéro est la chauffe.

```powershell
$ErrorActionPreference='Stop'
if ((Get-Content (Join-Path $run 'COMPLETE') -Raw).Trim() -ne 'series') { throw 'Expected a full series.' }
if (-not (Select-String -Quiet -LiteralPath (Join-Path $run 'tools.txt') -Pattern '^coverage=full ')) { throw 'Expected both compilers and LLVM tools.' }
$rows = Import-Csv -LiteralPath (Join-Path $run 'report.csv') | Where-Object { [int]$_.pass -gt 0 }
$groups = $rows | Group-Object -Property blocks,target,language
if ($groups.Count -ne 12) { throw 'Expected 12 combinations.' }
foreach ($g in $groups) {
  $set = $g.Group
  if (($set.pass | Sort-Object -Unique) -join ',' -ne '1,2,3') { throw 'Missing pass.' }
  $times = @($set | ForEach-Object { [long]$_.compile_us } | Sort-Object)
  $one = $set[0]
  $shape = @($set | Group-Object source_bytes,object_bytes,text_bytes,verified_rows)
  if ($times.Count -ne 3 -or $shape.Count -ne 1) { throw 'Unstable sizes or missing result.' }
  $expected = if ($one.target -eq 'x86_64-pc-windows-msvc') { 8 * [int]$one.blocks + 2050 } else { 0 }
  if ([int]$one.verified_rows -ne $expected) { throw 'Wrong verification count.' }
  "$($g.Name) $($one.source_bytes) $($one.object_bytes) $($one.text_bytes) $($times -join '/') $expected"
}
```

Pour la variante C, garder le même NDK et travailler dans le dossier du premier passage de 1 024 blocs.

```powershell
$llvm = Join-Path $env:ANDROID_NDK_HOME 'toolchains/llvm/prebuilt/windows-x86_64/bin'
Push-Location -LiteralPath (Join-Path $run 'pass-1-blocks-1024')
try {
  & (Join-Path $llvm 'clang.exe') -target aarch64-linux-android26 -O3 -std=c11 -ffreestanding -ffunction-sections -fno-lto -g0 -c blocks.c -fPIC -funwind-tables -o c-unwind.o
  if ($LASTEXITCODE -ne 0) { throw 'Clang failed.' }
  foreach ($obj in 'rust-aarch64-linux-android-1024.o','c-aarch64-linux-android-1024.o','c-unwind.o') {
    $parts = & (Join-Path $llvm 'llvm-size.exe') --format=sysv --radix=10 $obj
    if ($LASTEXITCODE -ne 0) { throw 'llvm-size failed.' }
    $text = ($parts | ForEach-Object { if ($_ -match '^\.text(?:\S*)\s+(\d+)') { [int]$Matches[1] } } | Measure-Object -Sum).Sum
    "$obj $((Get-Item $obj).Length) $text"
    $parts | Where-Object { $_ -match '^(\.eh_frame|\.rodata|\.comment|Total)' }
  }
} finally { Pop-Location }
```

## Limites et décision

**INFERRED.** La taille de code sur ce corpus ne donne aucun motif d’imposer du C au moteur. L’[approche progressive](../architecture/GAME_EXECUTION.md) peut garder la sortie Rust comme premier candidat. L’expérience établit une capacité à construire un millier de petites fonctions sans dépendance d’exécution externe dans les objets. Elle laisse ouverte la [recompilation statique complète](../research/RECOMPILATION.md).

**UNKNOWN.** Le test ne mesure ni les interruptions, ni le bus, ni une instruction de jeu réelle, ni le coût de compilation incrémentale, les pics de mémoire du compilateur, les liens d’une application, le chargement ou le débit en jeu. Les conditions du générateur forcent des fonctions séparées. La taille des sources inclut la syntaxe, les commentaires et les annotations de chaque langage. Ne pas extrapoler linéairement au nombre de fonctions annoncé par un autre projet.

**HYPOTHESIS.** Comparer ensuite plusieurs unités de traduction au même corpus monolithique. Mesurer une reconstruction complète et la modification d’un seul bloc, la mémoire maximale, les symboles de diagnostic, la taille du binaire lié et les optimisations à l’édition de liens. Refaire la comparaison avec des appels de bus et des sorties sur échéance. Réexaminer la sortie C ou la génération directe d’objets seulement si le coût observé devient réellement limitant et si les contrôles de correction restent satisfaits.

## Références techniques

Consultées le 27 décembre 2026. [Options de génération rustc](https://doc.rust-lang.org/rustc/codegen-options/index.html), [compilation croisée avec le NDK](https://developer.android.com/ndk/guides/other_build_systems), [options Clang](https://clang.llvm.org/docs/ClangCommandLineReference.html), [llvm-size](https://llvm.org/docs/CommandGuide/llvm-size.html), [llvm-nm](https://llvm.org/docs/CommandGuide/llvm-nm.html), [identifiants de machine COFF](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format), [ELF pour AArch64](https://github.com/ARM-software/abi-aa/blob/main/aaelf64/aaelf64.rst) et [informations de déroulement de pile](https://sourceware.org/binutils/docs/as/CFI-directives.html). Les versions des outils locaux sont indiquées plus haut.

---

## TLDR

- Les deux sorties ont été contrôlées sur Windows. Les objets Android ont été inspectés sans être exécutés.
- Sur ARM64, la taille du code est identique aux trois dimensions. Une option sur les tables de pile inverse le classement par taille de fichier.
- Les compilations C ont des médianes plus basses avec une forte dispersion. Ce résultat ne justifie pas à lui seul un changement de langage.
