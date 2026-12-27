# EXP-0022 · Interprétation ARM9 et ARM7

**VERIFIED, Windows x64, 27 décembre 2026.** Les 24 tests CPU passent en développement et en optimisation. Clippy strict passe. La compilation des tests produit aussi un objet ARM64 Android. Cette expérience isolée ne lance ni ROM ni application. Elle ne démontre ni la remise en main du BIOS ni la cadence réelle d’une machine DS.

## Hypothèse et périmètre de CORE-001

Une interface unique doit pouvoir exécuter une instruction lue sur le bus ou prélevée à l’avance, revenir d’interruption au bon endroit et distinguer les règles ARMv4T et ARMv5TE. Un résultat incorrect, une écriture en double, un mode ou un drapeau erroné invalident le cas essayé.

Le [CPU](../../crates/sky-nds/src/cpu.rs) possède les registres, les banques et les états de programme. Son compteur public donne l’adresse de la prochaine instruction. Les décodeurs [ARM](../../crates/sky-nds/src/cpu/arm.rs) et [Thumb](../../crates/sky-nds/src/cpu/thumb.rs) appellent les opérations [arithmétiques](../../crates/sky-nds/src/cpu/alu.rs) et les [transferts](../../crates/sky-nds/src/cpu/memory.rs). Les accès physiques sont alignés. Une lecture de mot non alignée tourne la valeur lue. Un demi-mot impair distingue les deux architectures.

Le démarrage direct en mode système est un contrat fourni par l’hôte. Les interruptions entrent en ARM avec les vecteurs demandés pour chaque processeur. Les services BIOS passent par le bus. Le rejet d’un appel ne publie aucun registre et le fournisseur doit préserver le bus. Les transferts CP15 reconnus sont délégués. Le CPU ne choisit aucune valeur initiale du contrôleur. Une instruction refusée restitue l’adresse, le mot et le motif. Les instructions conditionnelles non retenues ne déclenchent pas de transfert.

## Contrôles indépendants

| Essai | Oracle et observation |
|---|---|
| [Arithmétique et conditions](../../crates/sky-nds/src/cpu/vectors.rs) | 8 000 cas arithmétiques sur les deux cœurs. Calculs signés et non signés élargis indépendants, registres visibles et état comparés. Les seize configurations NZCV traversent toutes les conditions ARM de l’ARM7 et les quatorze branches conditionnelles Thumb. |
| Décalages et multiplication | 43 840 tests de décalage par itérations élémentaires, dont rotations de multiples de 32, comptage par octet et retenue entrante. Vérification des produits longs avec entiers de 128 bits, multiplications de demi-mots signés, saturation intermédiaire et drapeau Q persistant. |
| [Contrôle](../../crates/sky-nds/src/cpu/control_tests.rs) | Appels avec changement de mode, banques de registres, masque d’interruption et retour par restauration du statut. Un retour par transfert multiple met à jour la pile du mode sortant. Le banc refuse les instructions ARM9 ciblées sur ARM7. |
| [Mémoire](../../crates/sky-nds/src/cpu/memory_tests.rs) | Quatre directions de transfert multiple, registre de base inclus, accès impairs, mots doubles, échange, pile, lecture littérale et chargement du compteur. Un bus témoin vérifie chaque alignement physique. |
| [Parcours](../../crates/sky-nds/src/cpu/tests.rs) | Aller-retour ARM → Thumb → ARM avec valeur finale 13 en mémoire. Retour IRQ par `SUBS pc,lr,#4` sur les quatre couples cœur et mode. Un drapeau V volontairement inversé à l’indice 1 est détecté malgré un état final égal. |

**Recoupement LLVM.** Clang 18.0.3 du NDK r27c a assemblé des vecteurs originaux pour `armv5te-none-eabi` et les deux boucles pour `armv4t-none-eabi`. Le désassembleur `llvm-objdump -d` retrouve les douze mots des boucles. Il signale les six produits classiques avec mise à jour des drapeaux comme inconnus en sélection ARM946E-S. Avec `--mcpu=arm1176jzf-s` il les identifie sur le même objet. Leur validation ARMv5 s’appuie sur les tables et les résultats numériques. Le décodage sous un autre processeur ne démontre pas leur comportement ARM9.

## Reproduction et coût

Depuis la racine Windows, [outils Rust](../BUILD.md) 1.100.1. Les commandes isolent le CPU du reste de la machine.

```powershell
$src = 'crates/sky-nds/src/cpu.rs'
rustc --edition 2024 --test $src --crate-name cpu -o target/cpu-test.exe
./target/cpu-test.exe --skip translate::
rustc --edition 2024 --test $src --crate-name cpu -O -o target/cpu-optimized.exe
./target/cpu-optimized.exe --skip translate::
clippy-driver --edition 2024 --test $src --crate-name cpu --emit=metadata -o target/cpu-test.rmeta -D warnings
rustc --edition 2024 --test $src --crate-name cpu -O --target aarch64-linux-android --emit=obj -o target/cpu-test-arm64.o
$env:SKY_CPU_BENCH = '1'
1..3 | ForEach-Object { ./target/cpu-optimized.exe --nocapture fetched_and_prefetched }
```

Ryzen 7 7745HX, Windows 11, profil `rustc -O`. Chaque boucle charge un mot, ajoute le compteur, écrit la somme, accumule un XOR, décrémente et branche. 65 536 tours, 393 216 instructions et 720 894 cycles conventionnels par série. Contrôles après chaque série, somme 2 147 516 416 et XOR 915 144 704. Deux chauffes puis 17 séries en ordre alterné pour chaque mode. Médianes des trois processus en nanosecondes par instruction.

| Mode | Lecture sur bus, trois médianes | Mot prélevé, trois médianes |
|---|---|---|
| ARM | 7,494 · 7,492 · 7,511 | 7,283 · 7,274 · 7,257 |
| Thumb | 6,311 · 6,289 · 6,305 | 6,065 · 6,071 · 6,077 |

**INFERRED.** Sur cette boucle résidente dans une mémoire synthétique de 1 Kio, la seule suppression de la lecture du code gagne peu. Les deux voies partagent le décodage et la sémantique. Les mesures dépendent de la compilation, de l’ordre des essais et de la charge concurrente non maîtrisée. [EXP-0025](EXP-0025-recomp.md) compare les blocs spécialisés à effets identiques.

**UNKNOWN.** Coûts réels des accès, exceptions mémoire, concurrence avec les transferts, cas architecturaux imprévisibles et comportement exact du multiplicateur ARM7 sur les drapeaux indéterminés. Les coûts entiers sont provisoires. Les erreurs mémoire doivent être relevées par le bus. Les instructions inconnues et les points d’arrêt produisent un diagnostic. Le banc ne simule pas leurs gestionnaires. La comparaison de la machine intégrée et les essais sur appareil sont distincts.

## Sources consultées le 27 décembre 2026

[ARM946E-S DDI 0201D](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82), modèle ARMv5TE et attente d’interruption, [ARM7TDMI](https://documentation-service.arm.com/static/5e8e1323fd977155116a3129), registres et exceptions, [GBATEK, miroir Markdown](https://mgba-emu.github.io/gbatek/), tableaux d’encodage, alignement, writeback et BIOS. Le site d’origine ne répondait pas à la consultation. [Déclarations publiques des appels BIOS libnds](https://github.com/blocksds/libnds/blob/master/include/nds/bios.h) pour vérifier la convention d’immédiat ARM et Thumb. Aucun code de ces projets n’est intégré.

---

## TLDR

- Les 24 tests CPU réussissent sur Windows. La compilation ARM64 est vérifiée séparément.
- Le retour d’interruption restaure mode, registres et adresse sur les quatre cas testés.
- Les temps sont ceux d’une boucle synthétique. Le démarrage et le débit du jeu demandent une validation intégrée.
