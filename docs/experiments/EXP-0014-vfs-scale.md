# EXP-0014 · Coût du montage et des recherches dans le VFS

**VERIFIED · 27 décembre 2026 · Windows 11 x64 et [Thor ARM64](EXP-0004-thor.md).** Avec 65 536 noms de 240 octets et un seul remplacement, 65 537 octets de contenu suffisent à faire croître la mémoire résidente du processus de **76,78 Mio sur Thor**. Ce cas conserve l’inventaire d’entrée, deux vues et une table de références. Le budget des seuls contenus ne borne donc pas le coût total du montage.

La [sonde](../../experiments/trace-probe/src/bin/vfs-probe.rs) exerce le [résolveur](../../crates/sky-core/src/vfs.rs) de [l’expérience fonctionnelle](EXP-0006-vfs.md). Les mesures ci-dessous décrivent la version initiale de `vfs.rs` au commit `5d4c8b18fbb8e81a3b597de52d6ee75f1935ecbc`, avant contrôle préalable du budget. Cette référence permet de comparer une correction ultérieure. Les entrées sont intégralement synthétiques.

## Protocole

- Reprendre uniquement le nombre de fichiers nommés observé dans [EXP-0001](EXP-0001-cartridge.md), puis le plafond par couche. Les 8 728 et 65 536 chemins sont créés en mémoire, dans l’ordre croissant des identifiants. Le cas court emploie `SYN/item-00000.x` à `SYN/item-65535.x` au maximum. Le cas long ajoute trois segments communs de 100, 100 et 21 caractères, respectivement `a`, `b` et `c`, et trois séparateurs. La longueur et le préfixe commun varient ensemble.
- Chaque chemin référence son propre octet dans un tableau continu. À l’indice `i`, cet octet vaut `((193 × i) mod 256) XOR floor(i / 256)`. La couche `patch` de version 1 dépend de `base` de version 1. Elle inverse le bit de poids fort du seul octet d’indice `n / 2`. Tous les rôles sont `Graphics`. Aucun décodage de fichier, accès disque ou chargement du jeu.
- Monter la base avec un budget de `n` octets, puis reconstruire la base et la couche de remplacement avec `n + 1`. Garder la première vue vivante. Résoudre toutes les références en ordre croissant. Comparer les adresses et longueurs des tranches avec celles des sources attendues, y compris le remplacement. Cela vérifie l’emprunt des données exposées.
- Faire trois parcours en avançant de 8 191 positions modulo `n`. Le test vérifie que chaque indice est rencontré une fois par passage. Lire d’abord par chemin avec `Profile::get`, puis par indice dans le tableau de tranches. Chaque lecture contribue à une somme vérifiée. Le choix de l’indice passe par [`black_box`](https://doc.rust-lang.org/stable/std/hint/fn.black_box.html), une aide à la mesure dont l’effet dépend du compilateur.
- Détruire la vue substituée puis la reconstruire avec un octet de budget en moins. La version initiale refuse au dernier fichier avec `TooLarge`. Le temps de refus inclut la destruction de l’index provisoire. La base conserve sa valeur précédente.
- Exécuter un échauffement complet puis sept répétitions par scénario, dans le même processus, en profil `release`. `Instant` encadre chaque opération. La préparation des inventaires et la vérification exhaustive des références sont hors chronomètre. L’ordre est fixe, la fréquence CPU et la charge concurrente sont libres. Les mesures de mémoire ont leurs propres processus, sans chronométrage exploité.

## Durées

Médianes en millisecondes. **Substitution** comprend le remontage complet des deux couches. **Résolution** construit une seule fois la table de références. Les deux colonnes de lecture couvrent chacune 26 184 ou 196 608 accès selon le nombre de fichiers. Le refus correspond au dépassement tardif d’un octet.

| Hôte | Fichiers × octets du nom | Base | Substitution | Résolution | Lectures par chemin | Lectures par indice | Refus |
|---|---|---:|---:|---:|---:|---:|---:|
| Windows | 8 728 × 16 | 5,136 | 5,606 | 2,010 | 8,529 | 0,146 | 5,169 |
| Windows | 8 728 × 240 | 16,493 | 16,903 | 8,306 | 28,718 | 0,148 | 17,122 |
| Windows | 65 536 × 16 | 45,422 | 47,944 | 17,890 | 103,293 | 1,096 | 52,677 |
| Windows | 65 536 × 240 | 127,818 | 125,037 | 57,853 | 265,985 | 1,070 | 135,213 |
| Thor | 8 728 × 16 | 3,103 | 3,098 | 1,203 | 5,280 | 0,080 | 3,427 |
| Thor | 8 728 × 240 | 15,626 | 15,530 | 5,142 | 19,457 | 0,084 | 15,947 |
| Thor | 65 536 × 16 | 24,908 | 24,952 | 9,653 | 59,208 | 0,522 | 27,640 |
| Thor | 65 536 × 240 | 121,969 | 122,821 | 40,721 | 212,208 | 0,520 | 126,217 |

Sur Thor à 65 536 noms longs, le remontage varie de 122,591 à 123,692 ms. Les trois parcours par chemin varient de 211,320 à 212,654 ms. Le coût médian de préparation de 40,721 ms précède les 0,520 ms de lecture par indice. Ces lectures supposent des identifiants déjà connus. Sur Windows à 65 536 noms courts, les trois parcours par chemin varient de 72,746 à 139,658 ms. Sept échantillons ne suffisent pas à caractériser les latences extrêmes, un démarrage à froid ou la tenue thermique.

## Mémoire, bornes et estimations

**Capacités mesurées.** Sur les deux cibles 64 bits, les noms sources ont exactement la capacité demandée. Les tableaux contiennent `n` descripteurs `String` de 24 octets, `n` descripteurs `Asset` de 40 octets et `n` octets de données. Le remplacement ajoute un octet sur la pile. Chaque référence `&[u8]` de la table résolue représente 16 octets. [`size_of`](https://doc.rust-lang.org/stable/std/mem/fn.size_of.html) mesure 56 octets pour la valeur `Profile` elle-même. Ses allocations indirectes s’y ajoutent.

**Borne et approximation.** Une vue contient `n` noms normalisés distincts, soit au moins `n × largeur` octets de caractères. Estimer les champs de chaque entrée par `size_of::<String>() + size_of::<(&str, &[u8], Kind)>()` donne 64 octets sur ces cibles. C’est une approximation du contenu des cases occupées. Les [nœuds de BTreeMap](https://doc.rust-lang.org/stable/std/collections/struct.BTreeMap.html), cases libres, pointeurs internes, alignements, arrondis et coûts de l’allocateur restent en dehors de cette estimation.

Valeurs en octets. Les descripteurs sources additionnent les tableaux `String` et `Asset`. Les deux colonnes d’index concernent **une seule vue**. Les deux vues partagent les octets sources et possèdent chacune leur index.

| Fichiers × largeur | Noms sources | Données sources | Descripteurs sources | Caractères d’index minimum | Champs d’index estimés | Table résolue |
|---|---:|---:|---:|---:|---:|---:|
| 8 728 × 16 | 139 648 | 8 728 | 558 592 | 139 648 | 558 592 | 139 648 |
| 8 728 × 240 | 2 094 720 | 8 728 | 558 592 | 2 094 720 | 558 592 | 139 648 |
| 65 536 × 16 | 1 048 576 | 65 536 | 4 194 304 | 1 048 576 | 4 194 304 | 1 048 576 |
| 65 536 × 240 | 15 728 640 | 65 536 | 4 194 304 | 15 728 640 | 4 194 304 | 1 048 576 |

Au plus grand format, le modèle donne environ 19,06 Mio d’entrée, deux fois 19 Mio d’index et 1 Mio de références, soit 58,06 Mio. Ce calcul ne constitue pas un plafond. Chaque couche peut déclarer 65 536 fichiers. Les 128 couches autorisées représentent théoriquement jusqu’à 8 388 608 déclarations et 1 920 Mio de caractères présentés au résolveur si chacune réutilise tous les noms longs. Cette borne de travail cumulé ne suppose ni autant de clés simultanées dans l’index final, ni un essai à cette taille.

## Mémoire du processus observée de l’extérieur

Une exécution par format. Chaque phase dure deux secondes après émission immédiate du marqueur. `empty` précède l’inventaire. `input` inclut les sources et descripteurs. `base` ajoute la première vue. `overlay` conserve les deux vues. `resolved` ajoute la table de références. `released` suit la vérification et la destruction de toutes les structures dans la portée Rust. Tous les chiffres du tableau sont des **valeurs absolues en Kio**.

| Hôte et compteur | Fichiers × largeur | empty | input | base | overlay | resolved | released |
|---|---|---:|---:|---:|---:|---:|---:|
| Windows privé | 8 728 × 16 | 628 | 1 552 | 2 956 | 4 508 | 4 652 | 1 560 |
| Windows privé | 8 728 × 240 | 624 | 3 640 | 6 804 | 10 472 | 10 612 | 1 284 |
| Windows privé | 65 536 × 16 | 628 | 7 168 | 17 652 | 28 112 | 29 148 | 1 556 |
| Windows privé | 65 536 × 240 | 624 | 21 976 | 47 060 | 72 308 | 73 340 | 1 696 |
| Thor RSS | 8 728 × 16 | 2 836 | 3 908 | 5 296 | 6 960 | 6 960 | 6 140 |
| Thor RSS | 8 728 × 240 | 2 888 | 6 204 | 9 888 | 13 556 | 13 556 | 13 540 |
| Thor RSS | 65 536 × 16 | 2 796 | 9 140 | 20 388 | 31 452 | 32 248 | 22 496 |
| Thor RSS | 65 536 × 240 | 2 760 | 25 512 | 53 144 | 80 584 | 81 380 | 77 588 |

- **Windows.** Après chaque marqueur, le processus parent appelle `Refresh()` et lit [`PrivateMemorySize64`](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.privatememorysize64) et [`WorkingSet64`](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.workingset64). Entre `empty` et `resolved`, le cas maximal ajoute 71,01 Mio privés et 69,36 Mio résidents. L’ajout de la deuxième vue représente à lui seul 24,66 Mio privés.
- **Thor.** Les 24 relevés attendus sont présents dans l’ordre, six par processus. La sonde shell ne lit que `/proc/<pid>/status` de son enfant environ 300 ms après chaque marqueur. Dans le cas maximal, la mémoire résidente anonyme passe de 508 à 78 832 Kio et le maximum résident déclaré atteint 81 380 Kio. Sur les quatre cas, `RssAnon ≤ VmRSS ≤ VmHWM`. Les [compteurs du noyau](https://docs.kernel.org/filesystems/proc.html) sont asynchrones. Le plateau `overlay → resolved` des petits cas ne permet pas de déduire une table gratuite.
- **Interprétation.** Le RSS inclut des pages partagées. Les compteurs privés Windows et résidents Android ne sont pas interchangeables. Le dernier relevé Thor reste élevé malgré la fin de vie des structures. Une série de montages et démontages dans un processus long doit établir si le niveau se stabilise. Un seul cycle ne démontre ni une fuite ni la restitution immédiate des pages. Aucun compteur ici ne dénombre les allocations.

## Invalidation et refus

Une seconde construction avec les mêmes données garde sa clé aux sept répétitions. À couches, versions, dépendances et chemin identiques, changer un seul octet dans la couche `patch` change la clé. La sonde ne publie aucune vue à la place d’une autre. La validité du cache de décodage ou le changement de profil en cours de jeu restent à vérifier.

Deux vecteurs entièrement artificiels testent le protocole `sky-vfs-v1` de [l’architecture VFS](../architecture/VIRTUAL_FILESYSTEM.md). Un second sérialiseur en mémoire sous Node.js 24.22.3 a alimenté SHA-256 en ordre explicite avec les longueurs sur 64 bits, les versions et décomptes sur 32 bits en petit-boutiste, les noms canoniques minuscules et le rôle `1`. Les résultats de référence sont inscrits dans les tests pour les inventaires substitués 8 728 × 16 et 65 536 × 240. Les cinq tests passent en mode développement et optimisé sous Windows, ainsi qu’en mode optimisé sur la Thor. Les deux cibles produisent les deux clés de référence exactes.

La sonde accepte 65 536 fichiers, 128 couches et des chemins de 240 octets avec segments de 100. Elle refuse 65 537 entrées distinctes ou 129 couches par `BadLayer`, 241 octets de chemin ou un segment de 101 par `BadPath`, et un budget insuffisant par `TooLarge`. Un test dédié refuse aussi un contenu de 16 Mio plus un octet. Les arguments de mémoire se limitent aux quatre formats. Les essais Windows `--memory 8729 16` et `--memory 65536 241` rendent le code 1.

## Reproduction

Windows 11 Professionnel 10.0.26300, Ryzen 7 7745HX, Rust 1.100.1 MSVC x64. La commande sans argument imprime les minima, médianes et maxima en nanosecondes.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-vfs'
cargo +1.100.1 test -p trace-probe --bin vfs-probe --locked --offline
cargo +1.100.1 test -p trace-probe --bin vfs-probe --release --locked --offline
cargo +1.100.1 run -p trace-probe --bin vfs-probe --release --locked --offline
```

Pour reproduire les instantanés Windows, lire la sortie du seul processus enfant sans créer de fichier de traces.

```powershell
$start = [Diagnostics.ProcessStartInfo]::new((Resolve-Path 'target/worker-vfs/release/vfs-probe.exe').Path)
$start.UseShellExecute = $false
$start.RedirectStandardOutput = $true
$start.CreateNoWindow = $true
$start.WindowStyle = [Diagnostics.ProcessWindowStyle]::Hidden
foreach ($count in 8728, 65536) {
    foreach ($width in 16, 240) {
        $start.Arguments = "--memory $count $width"
        $child = [Diagnostics.Process]::Start($start)
        try {
            while ($null -ne ($line = $child.StandardOutput.ReadLine())) {
                if ($line -match '^phase=(\w+)$') {
                    $child.Refresh()
                    "$count $width $line private=$($child.PrivateMemorySize64) resident=$($child.WorkingSet64)"
                }
            }
            $child.WaitForExit()
            if ($child.ExitCode -ne 0) { throw 'probe failed' }
        } finally { $child.Dispose() }
    }
}
```

Sur la Thor Android 13, exécuter le [lanceur ARM64](../../tools/android/probes.ps1) avec l’identifiant choisi en local. Les mesures proviennent d’un exécutable autonome dans le shell Android. Les coûts de l’application, de ses écrans et de ses autres bibliothèques s’ajouteront.

```powershell
./tools/android/probes.ps1 -Serial $serial -Mode Test
./tools/android/probes.ps1 -Serial $serial -Mode Vfs
./tools/android/probes.ps1 -Serial $serial -Mode VfsMemory
```

## Correction après mesure

**VERIFIED.** Après la mesure initiale, `MountBudget` compte les octets de données, les octets des chemins et le nombre de déclarations cumulées. Le contrôle parcourt les descripteurs avant de construire l’index, de normaliser les noms ou de lire les contenus. Les remplacements consomment aussi le budget. Les limites de laboratoire sont 16 Mio de noms et 131 072 déclarations par empilement en plus du plafond de données fourni par l’appelant. Elles admettent le plus grand cas du protocole et un remplacement. Elles restent à calibrer sur des packs fournis. Le chemin en minuscules est désormais emprunté lors d’une recherche.

Nouvelle série sans changement du générateur ou des critères, mêmes sept mesures sous Windows et sur Thor. Temps médians en millisecondes. Le PC exécutait d’autres travaux. Les plages très dispersées ne sont pas un test de débit soutenu.

| Fichiers × largeur | Refus Thor avant | Refus Thor après | Montage valide Thor après | Refus PC après |
|---|---:|---:|---:|---:|
| 8 728 × 16 | 3,427 | 0,0072 | 2,860 | 0,0160 |
| 8 728 × 240 | 15,947 | 0,0078 | 15,077 | 0,0162 |
| 65 536 × 16 | 27,640 | 0,0848 | 24,446 | 0,1227 |
| 65 536 × 240 | 126,217 | 0,0977 | 127,010 | 0,0980 |

Une déclaration de trop ou un seul octet excédentaire, dans les chemins ou les données, produit un refus sans masquer la vue existante. Les vecteurs indépendants restent identiques. Le montage valide maximal valait initialement 121,969 ms sur la Thor. Cette passe de vérification ne réduit pas la mémoire d’une vue admise. Une entrée d’archive devra borner ses allocations **avant** de construire les descripteurs.

## Suites proposées

1. **Dès le manifeste.** Transposer les compteurs d’admission en amont de la décompression et de l’allocation des descripteurs. Mesurer les tampons temporaires et l’amplification des archives.
2. **Lors du chargement.** Résoudre les ressources fréquemment utilisées vers des identifiants associés à leur vue immuable. Tester qu’un identifiant périmé est refusé après échange de vue. Mesurer la préparation réelle pour le sous-ensemble utilisé dans une scène.
3. **Lors d’une substitution.** Mesurer une base partagée et un index de différences face au remontage complet. Exiger la même clé, le même propriétaire, les mêmes refus et la même visibilité des anciennes tranches. Vérifier les doublons en fin de couche, le remplacement répété et le retour au profil initial avant de retenir cette optimisation.
