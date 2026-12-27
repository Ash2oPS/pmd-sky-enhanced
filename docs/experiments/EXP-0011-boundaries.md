# EXP-0011 · Interruptions, sauts indirects et modules superposés

**VERIFIED · Windows x64 et Thor ARM64, 27 décembre 2026.** Les deux parcours Rust donnent les mêmes traces sur **376 704 scénarios synthétiques** sur chaque appareil. Le contrôle par état final seul aurait laissé passer deux des cinq erreurs injectées. Dans cet essai avec traces, le parcours par blocs est plus lent sur les deux appareils.

## Hypothèse et portée

Un exécuteur qui traite plusieurs instructions d’un coup peut-il s’interrompre à une échéance, reprendre au milieu d’un bloc et reconnaître un changement de code à la même adresse sans doubler une écriture ? L’hypothèse échoue au premier désaccord de date, d’ordre, de registre, de drapeau, de mémoire, de mode, de provenance du code ou de motif d’arrêt.

Ce banc teste une règle d’ordonnancement choisie et explicitée ci-dessous. Elle ne modélise pas les délais réels de la DS. Toutes les adresses, instructions et valeurs proviennent de séquences originales. Le programme n’ouvre aucun fichier de jeu. [EXP-0002](EXP-0002-execution.md) compare séparément les sorties de génération Rust et C. [EXP-0008](EXP-0008-scale.md) mesure la compilation d’objets.

## Deux parcours

- [La référence](../../experiments/exec-probe/src/bin/boundary/reference.rs) avance d’une unité de temps à la fois. Elle lit le mot ARM ou le demi-mot Thumb visible, conserve cette instruction jusqu’à son terme et reconnaît exclusivement les encodages de l’essai. Elle élargit l’arithmétique pour calculer les drapeaux.
- [Le candidat](../../experiments/exec-probe/src/bin/boundary/blocks.rs) sélectionne des blocs prédécodés écrits à la main. Il trie les échéances, traite les événements antérieurs à la fin de chaque instruction, puis rend le contrôle après un événement ou un saut. Il utilise les opérations Rust signalant les débordements. Le nombre maximal d’instructions consécutives vaut six dans le balayage.
- [Le modèle partagé](../../experiments/exec-probe/src/bin/boundary/model.rs) fixe l’état, la règle de changement de mode, la mutation provoquée par chaque événement et la forme des observations. Chaque trace conserve les instructions terminées, leur adresse initiale, le module et sa génération en Thumb, les écritures, l’état après chaque opération et chaque événement externe. Les deux algorithmes d’ordonnancement sont distincts. Une erreur commune au modèle partagé reste possible.
- [Les contrôles](../../experiments/exec-probe/src/bin/boundary/checks.rs) comparent les traces à la première différence et l’état final. Ils comprennent des réponses calculées à la main, des erreurs attendues et des mutations délibérées. Le binaire échoue sur une assertion, y compris en profil optimisé.

## Règles du modèle

Le compteur d’instruction, ou PC, désigne l’adresse de l’instruction à traiter. Les instructions mémoire durent deux unités. Les autres durent une unité. Les accès aux données se produisent à la fin de l’instruction. On conserve le mot d’instruction choisi au départ, même si sa zone est remplacée entre-temps. Ce choix est une hypothèse du banc.

- `R0` porte la valeur de travail. `R1` reçoit la cible indirecte stockée à l’offset 4. `R2` contient l’adresse de retour, initialement `0x1100`, puis chargée à `0x1200` depuis l’offset 8. `R7` représente une base constante nulle. L’offset 0 désigne un mot partagé.
- `BX` choisit Thumb quand le bit faible de la cible vaut un. L’adresse réellement sélectionnée perd ce bit. La cible `0x2003` commence donc à `0x2002` et saute la première lecture du module. Le retour par `R2` repasse en ARM. Les cibles ARM non alignées sont hors du modèle.
- Les modules A et B occupent la même plage à partir de `0x2000` et partagent leur première instruction. A ajoute 23 puis 3. B soustrait 29 puis 17. Chaque calcul Thumb actualise les drapeaux de signe, zéro, retenue et débordement signé. Les additions ARM de ce programme laissent ces drapeaux inchangés.
- Un second acteur observe le mot partagé puis le remplace par sa rotation gauche de trois bits combinée par OU exclusif à `0xA5A5A5A5`. Cet acteur constitue une transaction programmée. Il ne simule pas un deuxième processeur.
- Un rechargement remplace le module actif et incrémente sa génération, même à contenu identique. Le chemin par blocs initialise son cache avant les événements. Il doit donc aussi gérer une invalidation avant le premier saut.
- Une requête d’interruption, ou IRQ, reste en attente jusqu’à la fin de l’instruction en cours. Le service abstrait consomme zéro unité, ajoute 16 au mot partagé et conserve le PC de reprise, le mode, les registres et les drapeaux. Aucune entrée dans un vrai vecteur d’exception n’est simulée.

**Ordre à date égale.** Terminer d’abord l’instruction éventuelle. Faire ensuite agir le second acteur, recharger le module, signaler l’IRQ et la traiter si aucune instruction n’est en cours. Prendre enfin l’instruction suivante dans la nouvelle vue. À la date zéro, les événements précèdent la première lecture. Les événements à la date d’arrêt sont traités avant la sortie.

### Chronologie contrôlable

Voici le parcours avec `R1 = 0x2001`. Les dates indiquent la fin de chaque action.

| Adresse de départ | Opérations successives et dates |
|---|---|
| `0x1000`, ARM | Lecture à 2, addition de 5 à 3, écriture à 5, lecture de la cible à 7, saut vers Thumb à 8. |
| `0x2000`, Thumb | Lecture à 10, calcul à 11, écriture à 13, calcul à 14, écriture à 16, retour à 17. |
| `0x1100`, ARM | Nouvelle adresse de retour à 19, cible à 21, deuxième saut vers Thumb à 22. |
| `0x2000`, Thumb | Lecture à 24, calcul à 25, écriture à 27, calcul à 28, écriture à 30, retour à 31. |
| `0x1200`, ARM | Lecture à 33, addition de 7 à 34, écriture à 36. `0x120C` marque la fin du scénario. |

Pour `0x2003`, supprimer les lectures à 10 et 24. Avancer de deux unités les actions qui suivent chaque lecture retirée. Le parcours passe de 23 à 21 instructions et de 36 à 32 unités.

**Vérifications ponctuelles.** Avec le mot initial zéro et A actif, sans événement, le mot final vaut 64. Un changement vers B à la date 12 laisse l’écriture de 28 déjà engagée se terminer à 13 avec la provenance A. Le calcul à 14 appartient à B. La valeur finale vaut −28 modulo 2³². Si le changement n’a lieu qu’à 17, le résultat vaut −8 modulo 2³². Un acteur à 4 observe zéro, tandis qu’à 5 il observe 5. Une IRQ à 1 est traitée à 2 après la première lecture. L’écriture à 5 peut déjà en masquer l’effet.

## Protocole reproductible

Windows 11 Professionnel 10.0.26300, Ryzen 7 7745HX, Rust 1.100.1 MSVC. Le [binaire](../../experiments/exec-probe/src/bin/boundary-probe.rs) interdit le Rust non sûr et emploie la bibliothèque standard. Le paquet partagé conserve le script de construction C11 nécessaire au premier banc. Ce parcours n’appelle aucun bloc C. Dépendances du verrou déjà en cache pour le mode hors ligne.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-exec'
cargo +1.100.1 test -p exec-probe --bin boundary-probe --locked --offline
cargo +1.100.1 test -p exec-probe --bin boundary-probe --release --locked --offline
cargo +1.100.1 clippy -p exec-probe --bin boundary-probe --tests --locked --offline -- -D warnings
1..3 | ForEach-Object {
  cargo +1.100.1 run -p exec-probe --bin boundary-probe --release --locked --offline
  if ($LASTEXITCODE -ne 0) { throw 'Boundary comparison failed.' }
}
```

**Réplication Android.** Sur Thor sous Android 13, le [lanceur](../../tools/android/probes.ps1) utilise `cargo ndk --target arm64-v8a --platform 26` et le profil release. Utiliser le numéro de l’appareil local autorisé dans `$serial`. Le parcours `Test` inclut cinq tests de ce binaire. Le parcours `Boundary` répète le balayage complet et les mesures.

```powershell
./tools/android/probes.ps1 -Serial $serial -Mode Test
./tools/android/probes.ps1 -Serial $serial -Mode Boundary -Repeat 3
```

**Recoupement indépendant.** Les 23 emplacements d’instructions des trois segments ARM et des deux variantes Thumb ont été assemblés avec Clang 18.0.3 du NDK puis désassemblés en flux local sous PowerShell 7.6.9. Les mots obtenus correspondent à ceux de la référence. Ce contrôle facultatif demande un [flux binaire préservé entre les outils natifs](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_pipelines). L’ordre dans l’objet de contrôle sert à vérifier les encodages, sans reproduire les adresses de chargement.

```powershell
$llvm = Join-Path $env:ANDROID_NDK_HOME 'toolchains/llvm/prebuilt/windows-x86_64/bin'
@'
.syntax unified
.arm
entry:
ldr r0,[r7]
add r0,r0,#5
str r0,[r7]
ldr r1,[r7,#4]
bx r1
resume:
ldr r2,[r7,#8]
ldr r1,[r7,#4]
bx r1
finish:
ldr r0,[r7]
add r0,r0,#7
str r0,[r7]
.thumb
first:
ldr r0,[r7]
adds r0,#23
str r0,[r7]
adds r0,#3
str r0,[r7]
bx r2
second:
ldr r0,[r7]
subs r0,#29
str r0,[r7]
subs r0,#17
str r0,[r7]
bx r2
'@ | & (Join-Path $llvm 'clang.exe') --target=armv4t-none-eabi -c -x assembler -o - - | & (Join-Path $llvm 'llvm-objdump.exe') -d -
```

## Résultats de correction

Le balayage croise quatre triplets `(module initial, remplacement, mot de départ)` et les deux cibles indirectes. Les triplets sont `(A,B,0)`, `(B,A,0xFFFFFFF8)`, `(A,A,0x7FFFFFF0)` et `(B,B,0x80000011)`. Chacun des trois événements peut survenir une fois à toute date de zéro à la fin incluse, ou être absent. Le total est donc `4 × (38³ + 34³) = 376 704`. Le test couvre exhaustivement cette grille, sans prétendre couvrir toutes les valeurs mémoire ou tous les ordres matériels possibles.

| Observation par lancement | Résultat par parcours |
|---|---:|
| Scénarios concordants | 376 704 |
| Instructions terminées | 8 349 760 |
| Écritures par instruction | 2 260 224 |
| Sauts avec changement de mode | 1 506 816 |
| Transactions du second acteur | 366 304 |
| Rechargements | 366 304 |
| IRQ servies | 366 304 |
| IRQ différées d’une unité | 125 952 |
| Somme des mots observés par l’acteur | 793 516 681 946 904 |
| Somme des mots finaux | 831 725 968 340 420 |

Les sommes servent au rapprochement rapide entre appareils. Un calcul indépendant sur la chronologie ci-dessus a retrouvé les deux sommes et les compteurs d’instructions, d’écritures et d’IRQ différées. Les comparaisons du binaire portent sur toutes les observations. La durée maximale d’attente d’une unité découle des accès de deux unités. Le nombre d’IRQ différées vaut `4 × (13 × 38² + 11 × 34²)`.

**VERIFIED.** Les cinq tests passent en debug et en release sur Windows et en release sur la Thor. Les compteurs et les sommes concordent sur les six lancements. Les essais de découpage imposent aussi des limites d’une à six instructions pour les 37 dates de coïncidence du parcours long. Les cibles de mauvais mode, non alignées ou hors bloc, l’instruction hors sous-ensemble, le budget nul, une boucle dépassant 48 unités et l’épuisement de génération provoquent les refus attendus. Clippy strict et rustfmt passent sur les fichiers concernés.

### Mutations qui doivent être détectées

| Erreur délibérée | Première différence, indice à partir de zéro | État final identique |
|---|---:|---|
| Traiter l’IRQ à 1 avant la fin de la lecture | 1 | Non |
| Faire passer l’acteur avant l’écriture à 5 | 2 | Non |
| Écrire deux fois la même valeur | 3 | Oui |
| Réutiliser A après chargement de B à 17 | 15 | Non |
| Réutiliser la précédente génération de A après rechargement de A à 17 | 15 | Oui |

Le dernier cas dépend de la trace de provenance. Le programme n’aurait vu aucune différence numérique dans ses registres. Cette observation permet de vérifier la validité d’une entrée indépendamment de la présence d’une différence immédiatement visible.

## Mesure de temps sur PC et Thor

Trois processus release consécutifs par appareil, hors balayage de correction. Deux séries de chauffe et 24 séries chronométrées par parcours, ordre alterné. Une série exécute 256 fois huit scénarios fixes, soit 2 048 parcours complets. Les traces restent actives et leur stockage est réutilisé. Chaque mesure est une moyenne de série ramenée à un parcours, en nanosecondes. Le P95 prend la 23ᵉ valeur sur 24 après tri. Les colonnes moyenne, médiane et P95 rapportent les médianes des trois statistiques respectives.

| Appareil | Parcours | Moyenne | Médiane | P95 | Étendue des médianes |
|---|---|---:|---:|---:|---:|
| Windows x64 | Unité par unité | 378,530 | 324,902 | 561,426 | 322,192–398,950 |
| Windows x64 | Blocs prédécodés | 600,793 | 594,287 | 668,701 | 585,522–644,629 |
| Thor ARM64 | Unité par unité | 192,526 | 191,663 | 198,771 | 191,002–191,676 |
| Thor ARM64 | Blocs prédécodés | 344,630 | 343,755 | 351,359 | 334,422–364,978 |

**INFERRED.** Sur ces blocs courts, le regroupement n’apporte pas de gain dans les conditions mesurées. Le tri de trois échéances, la résolution des entrées, la prise en charge des fautes injectables et les traces contribuent au coût. Leur part respective n’a pas été isolée. L’exécutable x64 pesait 203 776 octets. Fréquences, température et autres charges non contrôlées. Ni le débit du jeu, ni une durée d’image ne se déduisent de ces temps.

## Décision et limites

Conserver la comparaison ordonnée et l’identité complète du code actif dans le [contrat d’exécution](../architecture/GAME_EXECUTION.md). Toute optimisation d’accès doit respecter les [règles de visibilité du bus](../architecture/MEMORY.md). Une reprise au début d’un bloc déjà partiellement exécuté peut doubler une écriture.

**UNKNOWN.** Le banc ne reproduit ni pipeline, ni caches matériels, arbitrage du bus, masques et priorités d’interruption, sauvegarde des registres d’exception, temporisation DMA, ordonnancement réel ARM7/ARM9 ou chargement matériel d’un module. Les dates, la priorité à date égale et le comportement de l’instruction engagée demandent des observations indépendantes. Les blocs testés ici sont prédécodés, sans émission native automatisée.

**HYPOTHESIS.** Tester ensuite plusieurs demandes rapprochées, des masques d’interruption, une instruction dont les accès intermédiaires sont visibles et une écriture via un miroir du même stockage. Comparer les sorties générées sur les mêmes échéances, avec puis sans traces, avant d’en tirer un budget pour le moteur.

Repères consultés le 27 décembre 2026 auprès de GBATEK pour [les sauts ARM](https://problemkaputt.de/gbatek.htm#armopcodesbranchandbranchwithlinkbblbxblxswibkpt), [les opérations Thumb et BX](https://problemkaputt.de/gbatek.htm#thumbopcodesregisteroperationsalubx), [les drapeaux](https://problemkaputt.de/gbatek.htm#armcpuflagsconditionfieldcond) et [les exceptions](https://problemkaputt.de/gbatek.htm#armcpuexceptions). Ces sources ne valident pas les durées synthétiques de l’expérience.

---

## TLDR

- Les deux parcours respectent les mêmes règles sur les 376 704 cas du banc.
- Une écriture répétée et une entrée périmée peuvent laisser le même état final. La trace de chaque effet est nécessaire pour les détecter.
- Le regroupement est plus lent ici sur PC et Thor. La fidélité matérielle et le gain sur de véritables blocs générés restent à établir.
