# EXP-0002 · Exécuter quatre blocs ARM et Thumb synthétiques

**VERIFIED · 27 décembre 2026 · Windows 11 x64.** Sur ces blocs, les trois moteurs donnent les mêmes résultats. Les mesures justifient un essai Rust à plus grande échelle. Elles ne déterminent ni la cadence du jeu ni le meilleur moteur sur la Thor.

## Questions et critère d’échec

Peut-on décoder une fois, comparer interprétation et génération Rust ou C, puis remplacer un module chargé à la même adresse sans réutiliser de code périmé ? Un écart de registres, drapeaux, mémoire ou erreur invalide le cas. Un appel refusé ne doit pas modifier l’état. Si une instruction échoue après des instructions valides, leurs effets doivent rester visibles.

Le [relevé de la cartouche](EXP-0001-cartridge.md) motive le test des adresses partagées. L’expérience utilise uniquement [quatre séquences originales](../../experiments/exec-probe/src/isa.rs), sans lecture de fichier de jeu. Aucun processeur, script ou service du jeu n’est lié à ce programme.

## Construction de l’essai

- **Entrée.** Deux modules, chacun testé en ARM et en Thumb, ont la même entrée fictive `0x1000`. Les deux blocs ARM partagent aussi leur première instruction. Huit instructions par bloc. Registres R0 à R7, quatre drapeaux N, Z, C, V et seize mots de mémoire de 32 bits. Les adresses de données sont des décalages en octets.
- **Sous-ensemble.** `ADDS` et `SUBS` à immédiat non tourné, `LDR` et `STR` de mots à décalage positif ou nul sans réécriture de la base. Les conditions ARM admises sont AL, NE, CS, CC et VS. En Thumb, seules les formes immédiates courtes de ces quatre opérations sont acceptées. Toute autre instruction arrête le chargement. Les accès désalignés ou hors mémoire sont des erreurs du modèle synthétique.
- **Génération.** [build.rs](../../experiments/exec-probe/build.rs) décode et produit deux séries de blocs dans `OUT_DIR` avant la compilation. [cc](https://docs.rs/cc/1.16.0/cc/) pilote un compilateur C11. Le [préambule C](../../experiments/exec-probe/src/native.c) et [les moteurs Rust](../../experiments/exec-probe/src/backends.rs) font les calculs de drapeaux de trois façons. L’interpréteur élargit en 64 bits, le Rust généré utilise les opérations signalant les débordements, le C des identités sur des valeurs non signées. La frontière C échange un état de 100 octets par référence exclusive et un code d’erreur. Le C et le Rust vérifient chacun la disposition mémoire à la compilation.
- **Sélection.** Le [résolveur](../../experiments/exec-probe/src/dispatch.rs) exige les mots complets, le mode et l’identifiant du module pour employer un bloc généré. Un mot changé mais reconnu passe à l’interprétation. Un rechargement, même raté ou identique, invalide l’ancienne génération. Une entrée au milieu du bloc est refusée. Ce test n’implémente ni la copie réelle en mémoire de la DS, ni les écritures concurrentes.
- **Oracles.** Les [contrôles](../../experiments/exec-probe/src/checks.rs) incluent des réponses calculées à la main. Ils vérifient les 65 536 encodages Thumb contre les plages admises, des formes ARM refusées, les lots hors limites et les accès conditionnels, y compris les fautes tardives. Les deux moteurs générés sont comparés à l’interpréteur sur 4 × 1 024 états reproductibles, avec des valeurs limites et des adresses qui se recouvrent. On obtient 8 192 comparaisons par passage. Le décodeur partagé reste une source possible d’erreur commune.

## Reproduire sur la machine de développement

Prévoir Rust 1.100.1, un compilateur C11 et les dépendances du verrou déjà en cache pour le mode hors ligne. Depuis la racine, dans PowerShell, avec un dossier cible séparé si l’intégration compile en parallèle.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-exec'
cargo +1.100.1 test -p exec-probe --locked --offline
cargo +1.100.1 test -p exec-probe --release --locked --offline
cargo +1.100.1 clippy -p exec-probe --locked --offline --all-targets -- -D warnings
cargo +1.100.1 run -p exec-probe --release --locked --offline
```

Répéter la dernière commande trois fois. Vérifier la sortie complète et le code de retour. L’exécutable relance les contrôles avant les mesures puis compare chaque état final au résultat interprété. Une assertion échouée donne un code non nul, même en mode optimisé.

## Résultats sur trois lancements consécutifs

**VERIFIED.** Windows 11 Professionnel 10.0.26300, Ryzen 7 7745HX, cible x86_64 MSVC, compilateur C installé 19.52.37029.0, `cc` 1.16.0. Quatre tests réussis en debug et quatre en release. Clippy strict et contrôle rustfmt réussis. L’exécutable des trois moteurs ensemble pèse 202 240 octets lors du relevé. Les sorties de génération font 940 octets de Rust et 4 042 octets de C, préambule C inclus. Ces tailles ne comparent pas deux exécutables autonomes.

Le [banc de mesure](../../experiments/exec-probe/src/main.rs) utilise 131 072 blocs par variante et par série. Il exécute les quatre blocs dans le même ordre, 64 fois chacun avant de changer de bloc, sur 512 tours. Une variante fait 64 appels distincts, l’autre passe le lot entier par appel. Deux séries de chauffe, puis 24 séries chronométrées par lancement, avec rotation de l’ordre des six variantes. Le contrôle arithmétique réalise une rotation et une addition par appel, sans mémoire invitée. Le code sollicite [black_box](https://doc.rust-lang.org/std/hint/fn.black_box.html) aux frontières.

Chaque ligne rapporte des **nanosecondes par bloc**, ou par appel pour les deux contrôles. Chaque valeur chronométrée est une moyenne sur les 131 072 unités. Les colonnes centrales donnent la médiane des trois moyennes, des trois médianes et des trois P95 respectifs. Le P95 correspond au 23ᵉ résultat trié sur 24 par lancement.

| Variante | Lot | Moyenne | Médiane | P95 | Étendue des trois médianes |
|---|---:|---:|---:|---:|---:|
| Interpréteur, instructions prédécodées | 1 | 34,460 | 33,165 | 44,527 | 27,020–35,083 |
| Rust généré | 1 | 10,283 | 10,624 | 13,300 | 6,997–12,085 |
| C généré, appel depuis Rust | 1 | 14,216 | 14,805 | 18,736 | 10,473–16,093 |
| Interpréteur, instructions prédécodées | 64 | 29,343 | 30,451 | 37,962 | 21,235–30,681 |
| Rust généré | 64 | 1,410 | 1,206 | 1,915 | 1,040–1,763 |
| C généré, appel depuis Rust | 64 | 6,623 | 6,257 | 8,930 | 5,133–7,827 |
| Fonction témoin Rust sans inlining | 1 | 2,273 | 2,293 | 2,638 | 2,087–2,331 |
| Fonction témoin C appelée depuis Rust | 1 | 2,301 | 2,283 | 2,792 | 2,073–2,296 |

## Réplication sur la Thor

**VERIFIED · Android 13 ARM64, Clang NDK r27c, Rust 1.100.1, release.** Trois processus indépendants sur console alimentée, sans contrôle de fréquence. Refaire avec `./tools/android/probes.ps1 -Serial $serial -Mode Exec -Repeat 3`. Chaque processus a vérifié les mêmes 8 192 comparaisons, puis deux échauffements et 24 passages par cas de 131 072 blocs ou appels. Les quatre tests du module passent aussi sur cette cible. Le code ARMv5 invité est simulé ou traduit en amont. L’appareil exécute du code hôte AArch64.

| Chemin | Lot | Médiane des trois médianes (ns) | Plage des médianes (ns) |
|---|---:|---:|---:|
| Interpréteur | 1 | 18,578 | 18,539–18,604 |
| Rust généré | 1 | 3,950 | 3,949–4,131 |
| C généré | 1 | 4,523 | 4,512–4,533 |
| Interpréteur | 64 | 17,081 | 17,059–17,143 |
| Rust généré | 64 | 2,032 | 2,032–2,032 |
| C généré | 64 | 2,042 | 2,042–2,042 |
| Témoin Rust | 1 | 2,368 | 2,368–2,368 |
| Témoin C | 1 | 2,319 | 2,316–2,329 |

Les deux chemins générés groupés sont très proches sur ARM64. Les écarts x64 ne se transposent pas. Le choix reste ouvert, notamment parce que le coût d’un véritable bus mémoire et des interruptions manque à l’essai.

## Interprétation et décision

**INFERRED.** Les plages des médianes des témoins se recouvrent sur PC. Sur la Thor, leurs médianes sont séparées de moins de 0,05 ns. Attribuer l’écart entre les blocs C et Rust au seul passage de la frontière serait injustifié. Le lot réduit les validations et appels. Il laisse aussi le compilateur simplifier les écritures et les calculs entre itérations. Le résultat très bas du Rust groupé mérite un contrôle avec des interruptions et des accès observables avant toute projection.

**UNKNOWN.** La machine effectuait d’autres travaux. Les fréquences, la température et les interruptions du système n’étaient pas contrôlées. Les mesures excluent le décodage, les changements de module, le rendu et les périphériques. Les P99 et P99,9 de durée d’image, la consommation et l’endurance ne se déduisent pas de ces moyennes. Aucune séquence n’a été exécutée directement sur les processeurs d’une DS.

**HYPOTHESIS.** Conserver l’interprétation comme référence de développement. Étendre l’essai à des transferts indirects, une échéance d’interruption au milieu d’un bloc et une mémoire modifiable par un autre acteur. Comparer les traces à une source indépendante. Mesurer aussi la taille et la compilation de deux sorties séparées, sur des corpus croissants, avant de préférer un générateur. L’activation de l’exécution native reste conditionnée à l’absence d’écart observé sur le périmètre retenu.

**Suite expérimentale.** [EXP-0008](EXP-0008-scale.md) mesure les objets compilés. [EXP-0011](EXP-0011-boundaries.md) puis [EXP-0020](EXP-0020-generated.md) testent les échéances et la reprise, y compris sur une sortie Rust générée. Les traces expliquent une partie du coût et détectent des écarts invisibles en fin de parcours.

Repères de sémantique consultés le 27 décembre 2026 auprès d’[Arm, ARM7TDMI DDI 0210C](https://documentation-service.arm.com/static/5f4786a179ff4c392c0ff819#page=42), [Arm, opérations arithmétiques](https://documentation-service.arm.com/static/6a43e2f40dbd565e822f3880#page=21) et [GBATEK, ARM et Thumb](https://problemkaputt.de/gbatek.htm). Le modèle n’inclut aucun branchement, changement de mode par instruction, registre de contrôle, chronométrage matériel ou comportement non défini.

---

## TLDR

- Sur PC et Thor, les trois moteurs s’accordent sur les quatre séquences. Sur la Thor, le Rust et le C groupés sont presque à égalité.
- Le passage en C n’explique pas à lui seul l’écart. Les lots favorisent les optimisations.
- La prochaine validation doit inclure du code modifié, des branchements et des interruptions au cours de l’exécution.
