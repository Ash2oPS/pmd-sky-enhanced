# EXP-0025 · Recompilation dynamique ARM et Thumb

**VERIFIED, Windows x64, 27 décembre 2026.** Les 14 essais de traduction et les 24 de [l’interpréteur](EXP-0022-cpu.md) réussissent avec et sans optimisation. Compilation des tests en objet Android ARM64, Clippy strict et formatage vérifiés. Ce banc autonome utilise exclusivement du code invité synthétique.

## Question et contrat

Peut-on traduire à la demande les opérations entières fréquentes, réduire le coût du décodage et garder les mêmes effets à chaque échéance ? Une différence de registre, banque, mémoire, accès au bus, arrêt, coût ou motif d’erreur réfute le cas.

Le [traducteur](../../crates/sky-nds/src/cpu/translate.rs) construit des blocs de 16 instructions au maximum, bornés à une page de 4 Kio et à un mode ARM ou Thumb. Le [décodage](../../crates/sky-nds/src/cpu/translate/lower.rs) produit une représentation intermédiaire (IR) de données exécutée par du Rust spécialisé pour chaque cœur. Il précalcule les constantes tournées, les cibles directes, les champs de transfert et les déplacements des listes de registres. Les valeurs des registres, conditions et retenues restent dynamiques. Aucune page de code natif généré, bibliothèque d’émulation ou persistance des blocs.

- La voie spécialisée traite notamment l’arithmétique, les décalages immédiats, les branches, les octets et demi-mots signés ou non, les transferts indexés et les listes usuelles, y compris les retours par chargement du compteur.
- Une forme non abaissée termine le bloc par un appel précis à `step_decoded`. Cela couvre en particulier les registres bancarisés, les transferts doubles, les listes avec base incluse, CP15, les services du BIOS et les retours d’exception. Une erreur conserve l’adresse fautive et les effets des instructions déjà terminées.
- La lecture du code doit être pure. Le [bus](../../crates/sky-nds/src/hardware/ports.rs) consulte la cartographie des instructions. La [mémoire](../../crates/sky-nds/src/memory.rs) identifie la page physique, sa version et la génération de cartographie. La consultation du cache contrôle l’adresse complète, le mode et ces versions. Tout accès au bus ou repli les revérifie avant l’effet suivant. Une page inaccessible ou devenue impossible à surveiller rend la main. Changer de machine exige de vider le cache.
- Le [planificateur](../../crates/sky-nds/src/machine.rs) fournit un budget en cycles locaux. La dernière instruction engagée se termine, y compris ses transferts multiples. Le planificateur reporte le dépassement sur la tranche suivante. Un événement synchrone ou une mise en attente coupe la suite. Les coûts sont conventionnels et supposent des acteurs sérialisés aux frontières prévues.

## Validation différentielle

Les [tests](../../crates/sky-nds/src/cpu/translate/tests.rs) confrontent chaque mot prélevé à l’interpréteur sur deux bus identiques. Ils comparent les registres visibles et inactifs, les statuts, la suspension, les écritures, l’ordre des accès et les erreurs. Chaque mode Thumb parcourt ses 65 536 encodages. Chaque mode ARM échantillonne 32 fois les 4 096 combinaisons des bits 27–20 et 7–4 en faisant varier opérandes et conditions.

| Cœur et mode | Instructions spécialisées | Replis terminés | Refus concordants |
|---|---:|---:|---:|
| ARM7 Thumb | 53 385 | 6 648 | 5 503 |
| ARM9 Thumb | 53 490 | 7 687 | 4 359 |
| ARM7 ARM | 59 561 | 32 144 | 39 367 |
| ARM9 ARM | 60 073 | 28 558 | 42 441 |

Les refus incluent des services volontairement absents du bus. Les 393 216 essais couvrent aussi les instructions conditionnelles sans effet. Une seconde matrice ajoute 16 128 essais mémoire ciblés. Ces décomptes mesurent une couverture synthétique. Ils ne donnent pas la fréquence des instructions dans une partie.

- Pour les budgets de 0 à 96, une boucle ARM → Thumb → ARM subit une IRQ, un retour par restauration du statut puis une reprise sur 11 cycles. Les registres et le mode à la reprise concordent.
- Une écriture via une adresse miroir remplace l’instruction suivante. Le nouveau mot s’exécute ou déclenche l’erreur à son adresse. Un transfert multiple remplace deux mots. Si le premier accès déclenche un événement, le second a lieu exactement une fois avant restitution du contrôle.
- Les essais couvrent aussi remappage, fin de page, saturation de version, conflit de cache, bascule ARM/Thumb à adresse identique, réveil après événement et refus d’appel BIOS. Clang 18.0.3 et `llvm-objdump` ont recoupé les encodages synthétiques des transferts indexés, de la pile et des retours indirects.

## Reproduction

Depuis la racine Windows, [Rust](../BUILD.md) 1.100.1 et cible `aarch64-linux-android` installée. Les chronométrages sont facultatifs.

```powershell
$src = 'crates/sky-nds/src/cpu.rs'
rustc --edition 2024 --test $src --crate-name cpu -o target/cpu-test.exe
./target/cpu-test.exe
rustc --edition 2024 --test $src --crate-name cpu -O -o target/cpu-optimized.exe
./target/cpu-optimized.exe --nocapture
clippy-driver --edition 2024 --test $src --crate-name cpu --emit=metadata -o target/cpu-test.rmeta -D warnings
rustc --edition 2024 --test $src --crate-name cpu -O --target aarch64-linux-android --emit=obj -o target/cpu-test-arm64.o
$env:SKY_CPU_BENCH = '1'
1..3 | ForEach-Object { ./target/cpu-optimized.exe --nocapture --test-threads=1 hot_loops timed_layouts }
```

## Mesures synthétiques

Ryzen 7 7745HX, Windows 11, `rustc -O`. Le témoin lit et décode chaque instruction du même bus. Celui-ci diffère du banc EXP-0022. Les durées se comparent à l’intérieur de cette expérience. La charge concurrente n’était pas maîtrisée.

**Boucle résidente.** Même calcul et résultats que dans EXP-0022. Chaque série comprend 65 536 tours, 393 216 instructions et 720 894 cycles conventionnels. Deux chauffes puis 17 séries en ordre alterné. Trois processus indépendants. Une compilation par mode et processus, aucun repli ni remplacement.

| Mode | Interpréteur, trois médianes en ns/instruction | IR, trois médianes en ns/instruction |
|---|---|---|
| ARM | 8,329 · 8,357 · 8,347 | 4,508 · 4,501 · 4,511 |
| Thumb | 6,723 · 6,760 · 6,716 | 4,528 · 4,543 · 4,523 |

**Conflits de cache.** La même boucle de quatre instructions est visible à 8 192 adresses. Sept tirages sur huit en moyenne ciblent 1 024 adresses fréquentes. Le banc réoriente le compteur à chaque appel et débite la dette précédente. Il découpe 256 lignes de 1 606, 7 et 517 cycles de bus en tranches de 32 au plus, à raison de deux cycles ARM9 par cycle de bus. Chaque configuration traite 17 664 appels et 732 674 instructions. Registres, statut, dette finale et compte concordent avec le témoin. Cache vidé avant chaque série, coût de vidage exclu, compilations incluses. Deux chauffes puis sept séries, médiane des médianes des trois processus.

| Entrées totales | Voies | Octets du banc | Compilations | Évictions | ns/instruction |
|---:|---:|---:|---:|---:|---:|
| 2 048 | 1 | 442 368 | 6 513 | 4 999 | 3,870 |
| 2 048 | 2 | 443 392 | 5 008 | 3 270 | 3,872 |
| 2 048 | 4 | 442 880 | 3 697 | 1 779 | 3,826 |
| 8 192 | 1 | 1 769 472 | 4 288 | 2 305 | 3,711 |
| 8 192 | 2 | 1 773 568 | 2 851 | 247 | 3,679 |
| 8 192 | 4 | 1 771 520 | 2 756 | 65 | 3,701 |
| 16 384 | 1 | 3 538 944 | 4 046 | 1 982 | 3,687 |
| 16 384 | 2 | 3 547 136 | 2 835 | 218 | 3,652 |
| 16 384 | 4 | 3 543 040 | 2 719 | 0 | 3,632 |

Une voie fixe le bloc à un seul emplacement. Deux ou quatre voies donnent autant d’emplacements possibles dans le groupe, remplacés à tour de rôle. `Engine::with_layout` exige 64 à 131 072 entrées totales en puissance de deux. Le constructeur par défaut réserve 2 048 entrées à une voie. `cache_bytes()` mesure les tables du cœur concerné. Le type de version synthétique occupe 16 octets, celui de la machine 24 sur x64. Utiliser `Machine::configure_cache` pour le total réel des deux cœurs.

Les statistiques distinguent compilations, blocs exécutés, invalidations de version, évictions par conflit, instructions spécialisées et replis terminés. Le profil de repli facultatif répartit les mots ARM en huit catégories et les mots Thumb selon leurs cinq bits de poids fort. Le refus de compilation sans insertion ne compte aucune éviction.

## Portée et sources

**INFERRED.** Sur les boucles résidentes, les branches de retour vers le même bloc et le calcul préalable réduisent le coût. Sur le parcours dispersé, doubler la capacité depuis 8 192 entrées à deux voies économise seulement 29 évictions. Il faut mesurer la répartition des blocs et le budget mémoire sur chaque cible.

**UNKNOWN.** Une erreur partagée par les deux voies peut échapper à la comparaison, notamment dans les primitives de calcul et d’alignement. Le contrôle arithmétique indépendant d’EXP-0022 reste nécessaire. La compilation ARM64 ne mesure ni le débit sur Thor, ni la précision temporelle des périphériques, ni la jouabilité. Il reste à comparer des parcours intégrés à entrées et échéances égales.

Consultés le 27 décembre 2026, [QEMU, principes de traduction](https://www.qemu.org/docs/master/devel/tcg.html) pour les hypothèses par bloc et les invalidations, [QEMU, comptage](https://www.qemu.org/docs/master/devel/tcg-icount.html) pour les frontières temporelles et [gem5, indexation](https://www.gem5.org/documentation/general_docs/memory_system/indexing_policies/) pour les conflits de placement. Ces documents servent de points de comparaison. L’IR, les règles de budget, le cache et les tests sont propres au projet.

---

## TLDR

- Les 38 tests passent sur Windows. Les deux voies concordent sur 393 216 cas généraux et 16 128 variantes mémoire.
- La boucle ARM coûte environ 4,5 ns par instruction traduite contre 8,3 ns pour le témoin.
- Les gains du cache dépendent des adresses visitées. Le débit réel et la marge mémoire se vérifient sur le parcours intégré et sur Thor.
