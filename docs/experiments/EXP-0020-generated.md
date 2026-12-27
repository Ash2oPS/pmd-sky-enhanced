# EXP-0020 · Blocs Rust générés, échéances et code modifié

**VERIFIED · Windows x64 et Thor ARM64, 27 décembre 2026.** Les trois voies du banc s’accordent sur **565 056 parcours synthétiques par lancement**. La génération Rust prend moins de temps sur le cas mixte sans trace. Avec trace, son coût dépasse celui de la référence sur les deux appareils. Les entrées au milieu d’un bloc changent le résultat selon l’hôte. Aucun débit de jeu n’est déduit de ces mesures.

## Question et critère de refus

[EXP-0002](EXP-0002-execution.md) mesure des blocs générés sans échéance interne. [EXP-0011](EXP-0011-boundaries.md) vérifie des interruptions et sauts avec des blocs écrits à la main. Que reste-t-il du gain de génération si une sortie au milieu d’un bloc, une cible indirecte ou une modification du code impose un retour précis à l’interprétation ?

**HYPOTHESIS.** Le bloc peut terminer un préfixe jusqu’à la prochaine échéance. Toute instruction qui franchirait cette limite doit revenir au chemin précis **avant** de produire un effet. Une entrée invalidée doit être refusée avant sa première opération. Un seul écart d’ordre, de temps simulé, de provenance du code, d’état ou de résultat invalide le candidat pour le cas observé.

## Trois voies sur les mêmes séquences originales

| Voie | Mise en œuvre |
|---|---|
| `tick`, référence | [Interprétation indépendante](../../experiments/exec-probe/src/bin/boundary/reference.rs) à chaque unité de temps. Carte d’adresses et mots séparés du générateur. Calculs élargis des drapeaux. Une instruction lue reste en cours jusqu’à son terme. |
| `precise`, génération désactivée | [Ordonnanceur par événements](../../experiments/exec-probe/src/bin/boundary/translation/driver.rs) et décodage du mot visible à chaque opération. Les [effets élémentaires](../../experiments/exec-probe/src/bin/boundary/blocks.rs) proviennent du premier banc de frontières. Aucun appel de bloc généré. |
| `generated`, génération activée | Même ordonnanceur. Sur une entrée admise, exécuter des affectations Rust générées avant compilation. En cas de sortie partielle, cible intérieure ou mot modifié, utiliser le chemin précis à la prochaine instruction nécessaire. |

Le [modèle commun](../../experiments/exec-probe/src/bin/boundary/model.rs) contient l’état et la convention de saut `BX`, les effets de l’acteur externe, la génération du module et le service abstrait d’interruption. La référence ne lit ni le décodeur du générateur, ni les tableaux de ses blocs. Les effets communs restent une source possible d’erreur partagée. Les deux voies du candidat partagent leur repli. Les comparer entre elles ne suffit donc pas.

**Génération effective.** Le [script Cargo](../../experiments/exec-probe/build.rs) lit cinq [blocs synthétiques](../../experiments/exec-probe/src/bin/boundary/translation/templates.rs). Le [générateur](../../experiments/exec-probe/src/bin/boundary/translation/emit.rs) emploie le [décodeur limité](../../experiments/exec-probe/src/isa.rs) pour les accès mémoire et les calculs avec drapeaux. Il reconnaît séparément les additions ARM sans changement de drapeaux et les deux sauts indirects du banc. Tout autre ajout non couvert doit faire échouer la construction. Le fichier `OUT_DIR/boundary.rs` est inclus par Rust et reste hors Git. La [documentation de Cargo](https://doc.rust-lang.org/cargo/reference/build-scripts.html) précise l’emplacement des sorties et le suivi des entrées.

**VERIFIED par inspection.** La sortie de la construction Windows mesure 6 385 octets de source Rust. Elle contient cinq entrées, 23 tests d’échéance et 23 validations de fin d’instruction. Elle contient les calculs et les affectations du prochain compteur de programme. Aucun appel de décodage ou d’interprétation par instruction dans ce fichier. Sa taille ne mesure ni les instructions machine finales ni la taille d’un moteur complet. La [mesure de croissance](EXP-0008-scale.md) répond à une autre question. Le paquet conserve la compilation C11 d’EXP-0002. Cette expérience isole le coût de la génération Rust, sans nouvelle frontière C.

## Échéance, transfert et remplacement

Les dates suivent la [chronologie synthétique d’EXP-0011](EXP-0011-boundaries.md). Un accès mémoire dure deux unités et les autres instructions une unité. À date égale, terminer l’effet déjà engagé, faire intervenir l’acteur externe, publier la nouvelle région de code, lever la demande d’interruption puis la servir si aucune instruction n’est en cours. Les registres et la mémoire sont visibles dans la trace à chaque étape. Les interruptions et l’acteur sont fictifs.

1. Identifier la prochaine échéance strictement future, dans la limite de 48 unités. Un bloc ne peut commencer qu’à son adresse prévue et dans son mode. Pour le module Thumb actif, comparer aussi banque, génération et tous les mots de la région. La suite ARM est immuable dans cette expérience.
2. Avant chaque opération générée, comparer sa date de fin à la limite absolue. Si elle peut terminer exactement à l’échéance, rendre son effet observable avant le traitement de l’événement. Si elle ne peut pas commencer, revenir à l’adresse de cette opération. Ne jamais reprendre au début du bloc.
3. Quand une échéance coupe un accès mémoire, le chemin précis lit l’instruction et sa provenance, traite les événements intermédiaires puis termine cet unique accès. Une écriture déjà engagée termine avec sa provenance initiale. La prochaine instruction est lue dans la nouvelle génération.
4. Le saut indirect `0x2001` choisit l’entrée Thumb à `0x2000`. Avec `0x2003`, la cible réelle est `0x2002` à l’intérieur du même bloc. Cette seconde cible passe à l’interprétation jusqu’au retour vers une entrée qualifiée. Une mauvaise combinaison de mode et d’adresse produit un refus.
5. Le rechargement retire l’entrée active avant de publier le module. Même une recharge identique change la génération. Une modification remplace réellement le quatrième demi-mot de la zone Thumb par une addition de 41 dans le tampon synthétique. Le premier mot, le mode et l’adresse restent identiques. Le bloc ne correspond plus. Une variante injecte un mot hors sous-ensemble. L’exécution s’arrête à sa lecture, sans l’exécuter.

**Cas contrôlable.** Avec la banque A, départ à zéro et cible en début de bloc, le résultat final ordinaire vaut 64. Si la modification survient à 12, la première écriture en cours publie 28 à 13 avec la génération 1. La région est déjà en génération 2. Le nouveau calcul à 14 s’applique deux fois dans le parcours et le résultat vaut 140. Une modification à 14 arrive après le calcul de cette date et produit 102. À 28, elle arrive après les deux calculs et laisse 64. Un mot inconnu installé à 12 arrête le parcours après l’écriture à 13, avant le calcul suivant.

**Contrôle de l’entrée.** Les tests appellent aussi le bloc directement avec l’ancienne référence après rechargement identique, rechargement différent, modification reconnue et mot inconnu. Un identifiant de génération correct associé à des mots différents échoue également. L’état et la trace doivent rester inchangés. Des limites à 0, 1, 2 et 4 unités vérifient la sortie avant la première écriture, attendue à 5. Le test à zéro porte sur un appel direct. L’ordonnanceur ordinaire n’enchaîne pas des appels sans progrès.

## Résultats de correction

Le [balayage](../../experiments/exec-probe/src/bin/boundary/translation/mod.rs) réutilise les quatre triplets de départ et de remplacement d’EXP-0011. Deux cas supplémentaires modifient un mot en conservant la banque, A avec zéro et B avec `0xFFFFFFF8`. Chaque événement peut être absent ou survenir une fois, depuis zéro jusqu’à la fin incluse. Cela donne `6 × (38³ + 34³)` combinaisons. Les refus sur mot inconnu et les fautes injectées sont des essais séparés.

À chaque cas, la référence avec trace est comparée aux traces du chemin précis et du chemin généré, ce dernier avec puis sans compteurs détaillés. Le code confronte aussi les sorties des trois voies sans trace. Les états finaux comprennent le temps, le compteur de programme, le mode, la banque et sa génération, les registres, les drapeaux, le mot partagé et la demande d’interruption. La trace ajoute l’ordre et la provenance de chaque effet. Les assertions sont actives dans les binaires optimisés.

| Indicateur pour un balayage | Résultat |
|---|---:|
| Scénarios concordants | 565 056 |
| Instructions terminées | 12 524 640 |
| Écritures par instruction | 3 390 336 |
| Appels admis de blocs générés, y compris ceux interrompus avant le premier effet | 2 261 216 |
| Instructions réellement terminées par le code généré | 7 085 088 |
| Instructions terminées par le chemin précis avec génération active | 5 439 552 |
| Sorties partielles exactement à l’échéance avant la suite du bloc | 499 292 |
| Sorties avant une instruction qui franchirait l’échéance | 403 032 |
| Cibles indirectes intérieures | 471 648 |
| Invalidations de région | 549 456 |
| Entrées de début de région sans bloc après modification | 92 416 |
| Somme des mots finaux des cas de rechargement | 831 725 968 340 420 |
| Somme des mots finaux des cas de modification | 323 084 627 234 960 |

**Recoupement indépendant.** Une énumération JavaScript a parcouru les dates de fin des cinq segments, sans décoder d’instructions ni appeler Rust. Pour chaque segment, compter le préfixe se terminant au plus tard au premier événement qui suit son entrée. Classer le reste en interprétation. L’entrée intérieure et la région déjà modifiée ont un préfixe généré nul. Pour chaque opération arithmétique, choisir le mot actif à sa date de début. Appliquer les changements du mot partagé et les demandes d’interruption selon la chronologie. Tous les compteurs et les deux sommes concordent. Les bornes des combinaisons garantissent que les sommes entières restent exactes dans ce calcul.

Deux contrôles combinatoires sont directs. Les cibles intérieures apparaissent deux fois dans les parcours courts, soit `2 × 6 × 34³`. Pour les deux triplets avec modification d’un mot, seules les entrées en début de bloc à 8 et à 22 peuvent manquer de code généré. Il y a `2 × (9 + 23) × 38²` entrées sans bloc. Le taux de 56,57 % d’instructions générées dépend de cette grille artificiellement dense en événements.

### Témoins négatifs

| Défaut injecté | Première différence dans la trace, à partir de zéro | Sortie finale inchangée |
|---|---:|---|
| Répéter une écriture du même mot | 3 | Oui |
| Franchir l’échéance de l’acteur à 4 | 2 | Oui |
| Réutiliser A après chargement de B à 17 | 15 | Non |
| Réutiliser la vieille génération de A après rechargement identique à 17 | 15 | Oui |
| Réutiliser l’ancien bloc après modification d’un mot à 17 | 15 | Non |
| Exécuter l’ancien bloc malgré un mot inconnu publié à 17 | 15 | Non |

Trois fautes seraient invisibles avec le seul état final. La première différence à 15 provient déjà de la génération source de l’instruction. Il n’est pas nécessaire d’attendre le calcul altéré pour détecter le défaut.

## Reproduction

Rust 1.100.1, profil release, compilateur C11 déjà requis par le paquet, dépendances du verrou présentes localement. Un lancement sans option garde le banc d’EXP-0011. L’exécutable `exec-probe` sans option garde celui d’EXP-0002.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-exec'
cargo +1.100.1 fmt -p exec-probe -- --check
cargo +1.100.1 test --locked --offline -p exec-probe
cargo +1.100.1 test --release --locked --offline -p exec-probe
cargo +1.100.1 clippy --all-targets --locked --offline -p exec-probe -- -D warnings
cargo +1.100.1 build --release --locked --offline -p exec-probe --bin boundary-probe
1..3 | ForEach-Object {
  & './target/worker-exec/release/boundary-probe.exe' --generated
  if ($LASTEXITCODE -ne 0) { throw 'Échec du banc généré' }
}
```

Sur Android, utiliser le [lanceur contrôlé](../../tools/android/probes.ps1) depuis une session PowerShell normale avec le numéro local autorisé dans `$serial`. La cible utilisée est `arm64-v8a` avec la plateforme 26 du NDK. Le lancement `Generated` appelle le même binaire avec `--generated`.

```powershell
./tools/android/probes.ps1 -Serial $serial -Mode Test
./tools/android/probes.ps1 -Serial $serial -Mode Generated -Repeat 3
```

**VERIFIED.** Windows exécute les 19 tests du paquet en développement et en release, dont les dix tests de `boundary-probe`. Formatage et analyse Clippy stricte réussis. L’option inconnue renvoie le code 2. Les modes antérieurs conservent leurs 376 704 parcours et 8 192 comparaisons respectifs. Les dix tests de `boundary-probe` réussissent sur la Thor en release. Les rapports des trois processus de chaque plateforme présentent les mêmes compteurs, les deux sommes du balayage et les sommes des lots chronométrés. Aucun désaccord fonctionnel observé. Les traces sont comparées **localement** à la référence sur chaque hôte. Aucun transfert ou rapprochement octet par octet de traces complètes entre les appareils.

**Encodage.** Les mots des cinq blocs d’origine sont ceux vérifiés avec Clang dans EXP-0011. Le nouvel immédiat Thumb a été vérifié séparément avec Clang et LLVM objdump 18.0.3 pour ARMv4T. Le témoin synthétique `adds r0,#41` s’encode en `0x3029`. Le mot inconnu est une entrée de rejet, sans hypothèse sur le traitement d’une exception réelle.

## Protocole de temps

Le [banc chronométré](../../experiments/exec-probe/src/bin/boundary/translation/bench.rs) est distinct du balayage de correction. Chacun des trois profils contient huit scénarios et s’exécute 512 fois par série. Cela donne 4 096 parcours par série. Chaque processus commence par trois séries de chauffe, puis en mesure 24 par variante. L’ordre des six variantes tourne à chaque série. Chaque variante occupe quatre fois chacune des six positions chronométrées.

| Profil | Scénarios | Instructions générées / interprétées par groupe de huit avec génération active |
|---|---|---:|
| Début de bloc | Deux banques, quatre valeurs initiales et une cible indirecte en début de bloc. Aucun événement externe. | 184 / 0 |
| Entrée intérieure | Mêmes banques et valeurs initiales, cible au deuxième demi-mot de la région. Deux sauts intérieurs par cas. | 88 / 80 |
| Mixte | Un parcours simple et sept parcours perturbés, dont des événements simultanés, un saut intérieur, un changement de banque et des mutations. | 126 / 56 |

Le mode sans trace compile un consommateur vide. Le mode avec trace conserve chaque observation dans un vecteur réutilisé. Les compteurs de diagnostic détaillés restent coupés pendant les mesures. Chaque état de sortie et le consommateur sont présentés à [`black_box`](https://doc.rust-lang.org/std/hint/fn.black_box.html). La somme des mots de sortie de chaque série est contrôlée après chronométrage. L’initialisation de la machine, le choix des entrées, les changements de région et la vérification des échéances font partie du coût. La compilation et le balayage préalable en sont exclus.

**Lecture des tableaux.** Nanosecondes par parcours complet. Chaque cellule centrale donne moyenne, médiane et P95, séparés par des barres obliques. Un échantillon est la durée de toute une série divisée par 4 096. Le P95 prend le 23ᵉ des 24 échantillons triés. Chaque statistique présentée est la médiane des trois résultats correspondants obtenus dans des processus différents. La dernière colonne indique la plage des trois médianes de la voie générée. Un P95 de série ne donne pas la latence extrême d’une instruction.

### Windows x64, Ryzen 7 7745HX

Mesure MSVC après la fin des compilations actives. Aucun autre processus de compilation ou banc surveillé aux six relevés de début et fin. Charge CPU totale indiquée par Windows avant et après chacun des trois passages, 9 % et 9 %, 4 % et 22 %, 7 % et 20 %. Ces relevés ponctuels ne prouvent pas l’absence de toute interruption pendant les séries.

| Profil | Trace | Référence | Interprétation | Génération Rust | Médianes générées, min–max |
|---|---|---:|---:|---:|---:|
| Début de bloc | Non | 103,249 / 103,650 / 106,348 | 195,956 / 195,325 / 204,297 | 38,005 / 37,903 / 38,574 | 37,573–39,453 |
| Début de bloc | Oui | 194,099 / 194,250 / 197,803 | 290,699 / 290,344 / 298,340 | 202,415 / 201,758 / 208,887 | 198,315–218,494 |
| Entrée intérieure | Non | 94,479 / 94,751 / 96,533 | 178,758 / 178,979 / 182,153 | 96,275 / 95,984 / 99,902 | 94,629–104,297 |
| Entrée intérieure | Oui | 179,117 / 175,427 / 183,228 | 272,265 / 271,631 / 274,878 | 241,463 / 236,853 / 245,581 | 227,979–243,201 |
| Mixte | Non | 103,554 / 101,782 / 109,277 | 209,902 / 209,131 / 220,923 | 83,701 / 80,957 / 84,375 | 80,493–87,756 |
| Mixte | Oui | 204,688 / 204,419 / 218,506 | 308,762 / 308,704 / 315,991 | 263,503 / 263,208 / 274,536 | 255,103–269,580 |

### Thor ARM64, Android 13

Trois processus release exécutés par le lanceur Android sans prise de focus. Au début et à la fin de la campagne, batterie à 100 %, sonde de batterie à 25 °C et statut thermique Android 0. Une application de l’utilisateur pouvait rester active. La charge concurrente n’était pas maîtrisée. La sonde de batterie ne mesure pas la température du processeur. Il s’agit d’essais courts sur la [console identifiée](EXP-0004-thor.md).

| Profil | Trace | Référence | Interprétation | Génération Rust | Médianes générées, min–max |
|---|---|---:|---:|---:|---:|
| Début de bloc | Non | 111,921 / 110,308 / 118,103 | 197,080 / 197,519 / 206,044 | 39,541 / 38,522 / 41,211 | 38,230–39,686 |
| Début de bloc | Oui | 221,589 / 215,975 / 232,925 | 267,840 / 261,230 / 280,266 | 250,223 / 244,872 / 263,405 | 244,090–245,419 |
| Entrée intérieure | Non | 102,652 / 99,831 / 107,778 | 179,451 / 175,196 / 188,077 | 89,477 / 88,113 / 94,147 | 86,536–94,210 |
| Entrée intérieure | Oui | 204,774 / 204,716 / 212,873 | 248,461 / 251,465 / 257,530 | 230,189 / 235,577 / 241,699 | 221,170–236,880 |
| Mixte | Non | 111,379 / 113,907 / 115,979 | 203,149 / 206,769 / 211,182 | 82,770 / 84,089 / 86,123 | 83,650–85,926 |
| Mixte | Oui | 238,558 / 243,766 / 246,302 | 291,043 / 298,125 / 302,760 | 299,966 / 301,774 / 310,974 | 293,528–309,931 |

## Décision pour le moteur

**INFERRED.** Garder un chemin de référence autonome et qualifier les entrées générées une par une selon [ADR-0002](../decisions/ADR-0002-execution.md). Séparer le diagnostic détaillé du chemin ordinaire. Les temps suivants comparent les médianes de parcours complets à celles de la référence `tick` sur le même appareil.

- Sans trace et avec des entrées en début de bloc, le temps baisse de 63,4 % sous Windows et de 65,1 % sur la Thor. Les programmes sont courts, fixes et répétés. Le compilateur peut simplifier le travail entre deux effets observables.
- Avec des entrées intérieures sans trace, la médiane Windows augmente de 1,3 %. Les plages des médianes se recouvrent, de 91,162 à 95,007 ns pour la référence et de 94,629 à 104,297 ns pour le candidat. Sur Thor, la durée baisse de 11,7 %. Les plages observées sont disjointes, de 99,831 à 103,385 ns et de 86,536 à 94,210 ns. Trois processus ne permettent pas d’attribuer cet écart à l’architecture seule.
- Dans le profil mixte, le temps baisse de 20,5 % sous Windows et de 26,2 % sur Thor sans trace. Avec trace, il augmente de 28,8 % et de 23,8 %. Le choix du témoin importe. Face au **même ordonnanceur sans génération**, le profil mixte sans trace réduit le temps de 61,3 % et 59,3 %. Cette comparaison inclut notamment le coût du décodage fréquent du repli.
- L’activation de la trace multiplie le temps médian de la voie générée mixte par 3,25 sous Windows et 3,59 sur Thor. Le stockage des observations et les optimisations que leur présence empêche sont confondus dans ce résultat. Les traces complètes restent nécessaires pour les campagnes de fidélité.

**UNKNOWN.** Cette expérience ne qualifie ni l’ordre réel du bus, ni les durées des accès, ni la visibilité du code à travers des caches ou des miroirs de mémoire. Le seul écrivain de la région exécutable est planifié et s’exécute hors appel généré. Une instruction interprétée peut rester engagée durant la modification. Les écritures internes au bloc vers une page de code, les transferts concurrents, les changements de cartographie et les demandes multiples d’interruption sont encore hors modèle. La génération n’est pas évaluée sur un programme commercial.

**Prochaine réfutation.** Ajouter une deuxième vue de la même zone mémoire et une écriture du programme dans cette vue au milieu d’un bloc. Le prochain effet dépendant doit consulter la version devenue visible selon une règle indépendante. Injecter une adresse cachée incorrectement, une reprise après effet et une réutilisation après deux modifications successives. Refaire la comparaison avec puis sans traces avant d’admettre ce nouveau domaine. Une qualification du [temps invité](../architecture/TIME_MANAGEMENT.md) exige également des durées et échéances établies indépendamment de ce banc.

**Références techniques consultées le 27 décembre 2026.** [QEMU décrit le budget d’un bloc face à la prochaine échéance](https://www.qemu.org/docs/master/devel/tcg-icount.html) et [l’invalidation de code traduit](https://www.qemu.org/docs/master/devel/tcg.html). Ces principes ont servi à définir les questions d’essai. Les cinq blocs, le mécanisme de sortie, les événements et les témoins négatifs sont propres à ce projet. Aucun générateur externe n’est intégré.

---

## TLDR

- Les cinq blocs Rust générés et le repli interprété reproduisent les effets de référence sur 565 056 parcours synthétiques par lancement.
- Les invalidations précèdent les nouveaux effets. Trois des six fautes injectées auraient échappé à une comparaison du seul état final.
- Sur Thor, le parcours mixte demande 26,2 % de temps en moins sans trace et 23,8 % de plus avec trace. Le gain en jeu reste inconnu.
