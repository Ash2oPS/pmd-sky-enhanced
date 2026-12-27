# EXP-0030 · Frontières mémoire et ordre des deux processeurs

**État au 27 décembre 2026.** Les 19 témoins synthétiques passent sur PC. Une fenêtre TCM de 4 Gio perdait tous ses octets après les premiers 4 Kio. Le correctif conserve les tailles légales en 64 bits. Les essais temporels reproduisent encore des décalages et une priorité liée à l’ordre des processeurs. La réussite de ces essais ne valide donc pas la précision au cycle près.

Fiches MEM-002, MEM-003, TIME-002 et SIM-002. Les contrats sont dans [Mémoire](../architecture/MEMORY.md), [Temps](../architecture/TIME_MANAGEMENT.md) et [Simulation](../architecture/SIMULATION.md). Les témoins prolongent [l’horloge](EXP-0005-time.md), [les frontières](EXP-0011-boundaries.md) et [l’exécution ARM](EXP-0022-cpu.md).

## Rejouer

Le filtre `busproof` couvre 5 essais mémoire, 5 sur le cache, 4 sur le balayage et la dette, 5 sur l’ordre. Le [constructeur de test](../../crates/sky-nds/src/machine/tests.rs) assemble en RAM deux suites d’instructions originales. Aucune entrée externe. Les horodatages du bus et les valeurs attendues sont entiers. Seuls les chronométrages hôtes varient.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release busproof -- --test-threads=1 --nocapture
cargo +1.100.1 test -p sky-nds --lib --locked --offline -- memory:: machine::tests:: --test-threads=1
cargo +1.100.1 clippy -p sky-nds --lib --tests --offline --locked -- -D warnings
```

Windows x86-64, Rust 1.100.1. Les 30 tests du filtre élargi passent en debug et en release. Clippy passe avec les avertissements interdits. Les durées ci-dessous sont les médianes et les extrêmes de cinq exécutions release consécutives, à un fil de test, après un premier passage. La série exclut la compilation. Les fenêtres internes utilisent `Instant` et mesurent le temps écoulé sur la machine hôte, interruptions comprises. Aucun compteur matériel de temps CPU, aucune mesure d’autonomie. Pour comparer une autre cible, conserver le filtre, l’ordre séquentiel et les sorties numériques. Vérifier les états avant de comparer les durées.

## MEM-002 · Décodage des adresses

Le [témoin mémoire](../../crates/sky-nds/src/memory/busproof.rs) a deux voies. Une table indépendante décrit des intervalles semi-ouverts, le premier octet physique et le pas de répétition. Elle résout chaque octet par reste de division. L’autre voie passe par `Memory::offset` puis `load` ou `store` de [memory.rs](../../crates/sky-nds/src/memory.rs). Les lectures de données sont aussi confrontées à `peek`. Un motif dépend des octets de poids faible, moyen et fort de l’indice physique. Les écritures ont une valeur dépendant de l’adresse et seules les cellules attendues sont rétablies après lecture. La comparaison finale porte sur toute la RAM et toutes les générations.

Les deux processeurs parcourent les quatre partages WRAM, le démarrage, une DTCM déplacée à `0x027e0000` avec ITCM de 32 Kio et les TCM désactivées. Les TCM sont les mémoires locales de l’ARM9 dédiées aux instructions et aux données. Les accès DMA, transferts directs sans exécution d’instruction, contournent ces fenêtres. Le balayage vise les octets voisins des bornes et des répétitions pour 1, 2 et 4 octets. L’accès d’un octet à la vue instruction sert à contrôler le stockage. Le processeur lit des instructions de 2 ou 4 octets. Un test [par les véritables ports du processeur](../../crates/sky-nds/src/machine/tests/busproof_cache.rs) complète cette vérification.

| Voie | Opérations acceptées |
| --- | ---: |
| Instruction | 300 764 |
| Lecture de données | 300 798 |
| Écriture de données | 300 798 |
| Lecture DMA | 230 928 |
| Écriture DMA | 230 928 |

Sur 2 176 254 opérations, la vue stricte en refuse 812 038, dont 316 668 écritures. Un second lot isole 61 refus d’écriture et conserve tous les octets ainsi que les générations. Les catégories possibles sont la largeur, le débordement, l’alignement, l’absence de zone, le chevauchement local et la discontinuité. La vue stricte existe seulement en test. Le bus invité conserve ses propres règles pour les rotations, les alignements et les accès sans mémoire. Les ports de périphérique et l’ensemble des adresses 32 bits ne sont pas soumis à ce balayage exhaustif des bornes RAM.

### Défaut reproduit et corrigé

Le [manuel ARM946E-S DDI 0201D, tables 2-22 et 2-23](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=54) autorise les codes de taille de 3 à 23. Le code 23 représente 4 Gio à la base zéro. Un décalage de 512 sur 23 positions était autorisé en `u32` mais donnait zéro. Le repli à 4 Kio rejetait alors `0x1000`. La comparaison large corrige ce cas. L’essai couvre les 21 codes légaux et cinq réservés, puis les extrémités `0` et `0xffffffff` et quatre adresses intérieures pour chaque TCM activée séparément. ARM7 et DMA gardent leur vue. Les codes réservés conservent le repli local à 4 Kio. Aucune conclusion sur une base mal alignée ou le mode de chargement.

Si les deux TCM se chevauchent, la vue stricte refuse la donnée ambiguë. Le moteur privilégie encore DTCM pour les données et ITCM pour les instructions. Le doute sur la priorité matérielle demeure. Les descriptions de [WRAMCNT](https://mgba-emu.github.io/gbatek/#4000247h---nds9---wramcnt---8bit---wram-bank-control-rw) et du [registre TCM](https://mgba-emu.github.io/gbatek/#c9c10---data-tcm-sizebase-rw) de GBATEK complètent le manuel.

### Coût d’un million d’accès par voie

Les adresses changent de page avec un pas de 67 modulo 1 024 et parcourent les quatre miroirs de RAM principale. Les lectures donnent toutes deux la somme 18 926 402 912. Les écritures suivies invalident 1 000 000 de références de page. Les adresses sont générées et consommées dans les boucles. Le chronométrage inclut les contrôles présents dans chaque boucle, sans l’initialisation des tables.

| Voie | Médiane en ms par million | Min–max en ms |
| --- | ---: | ---: |
| Résolution instruction ARM9 et chargement 32 bits | 1,814 | 1,797–2,125 |
| `peek` ARM9 de 32 bits | 3,822 | 3,818–3,908 |
| Écriture DMA ARM7 sans page suivie | 1,492 | 1,472–1,516 |
| Écriture, contrôle et renouvellement de la référence | 3,993 | 3,875–4,241 |

La quatrième voie inclut le contrôle de validité et le nouvel abonnement. La différence ne mesure donc pas le seul incrément d’un compteur. Le motif répète un mot par page et favorise la réutilisation des caches.

## MEM-003 · Générations, fragmentation et évictions

Le plan physique occupe 4 341 760 octets sur 1 060 pages de 4 Kio. Les générations prennent 8 480 octets et la structure `Memory` 56 octets sur cet hôte, hors allocations et marge de l’allocateur. Les 1 056 pages accessibles comme code excluent les quatre pages de DTCM. Modifier 512 pages paires par le dernier miroir en laisse précisément 544 valides. Une génération ou un compteur de remappage saturé empêche de créer une nouvelle référence. Le cœur exécute les octets frais par son chemin de repli.

Les [tests intégrés](../../crates/sky-nds/src/machine/tests/busproof_cache.rs) exécutent un programme à cheval sur deux pages et un second bloc dans la page haute. Une mutation par chacun des quatre miroirs invalide chaque fois les deux blocs de cette page, en préservant la page basse. Bilan de 11 compilations, 8 invalidations, 0 éviction et registre `r5` final à 15. À la même adresse, ARM, Thumb, ARM7, ARM9 et deux instances avec des contenus différents gardent les résultats attendus. La référence de page appartient à une session et à son cache. Cet essai ne valide ni la sérialisation des références ni la réutilisation entre profils de mods.

Le [cache](../../crates/sky-nds/src/cpu/translate.rs) reçoit trois passages sur 1 024 pages par pas de 193. Au deuxième passage, une écriture DMA par miroir modifie les pages paires. Chaque résultat est relu. Deux voies par ensemble, compteurs de l’ARM9 uniquement, tailles cumulées des deux tables déclarées par le moteur.

| Entrées par processeur | Octets des tables | Compilations | Invalidations rencontrées | Évictions |
| ---: | ---: | ---: | ---: | ---: |
| 64 | 28 736 | 3 072 | 0 | 3 008 |
| 256 | 114 944 | 3 072 | 0 | 2 816 |
| 1 024 | 459 776 | 2 891 | 61 | 2 319 |

Une page modifiée peut avoir déjà quitté le cache avant la recherche suivante. La valeur de chaque instruction exécutée est donc le contrôle décisif. Ces accès dispersés montrent une forte pression même à 1 024 entrées. Le choix de capacité pour une charge réelle reste à mesurer.

## TIME-002 · Balayage, pause du compteur et présentation

Le [témoin vidéo](../../crates/sky-nds/src/machine/tests/busproof_timing.rs) injecte les changements de ligne et de blanc horizontal au calendrier nominal, puis vérifie les lectures des [ports](../../crates/sky-nds/src/hardware/ports.rs) et les demandes d’interruption. Le calendrier de [DISPSTAT et VCOUNT](https://mgba-emu.github.io/gbatek/#dispstatvcount) prévoit 263 lignes de 2 130 cycles, le blanc vertical de 192 à 261 inclus et le blanc horizontal à 1 606 pour ARM9 puis 1 613 pour ARM7. Les phases 0, 1, 1 605, 1 606, 1 607, 1 612, 1 613, 1 614 et 2 129 couvrent les deux côtés des transitions. Deux lectures supplémentaires suivent le retour à zéro. Les 2 369 points passent jusqu’au cycle 560 191. Chaque processeur demande 1 interruption verticale, 263 horizontales et 1 de comparaison, à la ligne 260 ou 192 selon le processeur.

Un second essai utilise le [balayage réel du moteur](../../crates/sky-nds/src/machine.rs). Deux programmes copient en RAM chaque changement du couple état vidéo et numéro de ligne. Sur 8 images et 4 481 520 cycles, chacun consigne les 4 208 mots attendus dans l’ordre. Les registres finaux concordent, avec 4 977 129 et 2 487 396 instructions et des crédits de −1 et 0 cycles locaux. Le rendu de chaque image prend 4,828 ms par image simulée en médiane (4,741–5,291). Le rendu de la dernière sur huit prend 4,890 ms (4,755–5,528). Ces durées sont celles de la boucle entière du moteur sans présentation par le système hôte. Le recouvrement des séries ne permet pas de conclure à un gain. Ce groupement ne mesure pas une accélération murale ×8.

Sans événement vidéo pendant 6 390 cycles, les deux journaux restent à une entrée et indiquent la ligne 205. Les deux reprennent à la ligne 206. L’écriture de synchronisation à 210 depuis la ligne 205 est ignorée. La synchronisation de liaison par écriture de VCOUNT demeure absente.

## SIM-002 · Ordre et dettes

Le [témoin d’ordre](../../crates/sky-nds/src/machine/tests/busproof_order.rs) distingue deux unités. Les lots abstraits comptent des opérations. Le moteur découpe des cycles de bus.

- La référence rejoue 134 opérations de deux sources en demi-cycles de bus. Les premiers instants sont 1, 2, 8 et 9. À 8, deux demandes d’interruption indépendantes et une écriture peuvent coexister. Chaque lot de 1, 2, 6 ou 64 opérations est injecté dans les deux ordres. Un instant ne devient publiable que lorsque les deux sources l’ont dépassé. À chaque arrivée, tout le préfixe publiable doit correspondre à la référence. Une écriture concurrente déplacée de 9 à 8 par miroir ou une écriture répétée avec le même identifiant arrête la publication à 8. Seuls les deux premiers événements sont alors acceptés.
- Le moteur exécute deux programmes qui écrivent au même mot physique à 8 demi-cycles avec les demandes de minuterie et de FIFO en attente. L’entrée dans l’interruption reste masquée. ARM9 en premier laisse `0x77` en RAM. ARM7 en premier laisse `0x99`. Le témoin signale un ordre indéterminé pour ce cas. Il n’établit aucune priorité matérielle. L’ordonnanceur en production conserve ARM9 en premier et des intervalles de 32 cycles au plus.
- Deux boucles ne contenant qu’un branchement pris coûtant 3 cycles locaux vérifient après chaque tranche les identités `2t = 3n9 + crédit9` et `t = 3n7 + crédit7`. Au cycle 1 013, les compteurs valent 676 et 338, les crédits −2 et −1. Les deux ordres et les chemins interprété et traduit concordent. Les 64 cycles non découpés sont un essai de contrainte dans le harnais.

Les programmes de minuterie de référence déclenchent leur écriture aux cycles 8 et 16, avec un délai de 64. Les demandes idéales du modèle fin sont donc 72 et 80. La minuterie actuelle facture toute la tranche qui contient l’écriture. Le premier drapeau apparaît à `(⌊départ / pas⌋ + ⌈64 / pas⌉) × pas`. L’acquittement est constaté en fin de tranche. Les deux processeurs se rendorment après une interruption chacun et 21 et 23 instructions. Dans l’essai séparé FIFO, les temps de lecture indiquent le début de la tranche où le mot disparaît de la file. Ils ne résolvent pas le cycle interne de l’instruction.

| Pas en cycles | Demandes ARM9 / ARM7 | Écarts | Acquittements vus | Lecture FIFO si ARM9 puis ARM7 | Lecture si ARM7 puis ARM9 |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 72 / 80 | 0 / 0 | 80 / 96 | 7 | 6 |
| 2 | 72 / 80 | 0 / 0 | 80 / 96 | 8 | 6 |
| 6 | 72 / 78 | 0 / −2 | 84 / 96 | 12 | 6 |
| 32 | 64 / 64 | −8 / −16 | 96 / 96 | 32 | 0 |
| 64 | 64 / 64 | −8 / −16 | 128 / 128 | 64 | 0 |

L’ARM7 émet un seul mot dans la première tranche. Faire passer le destinataire ARM9 avant l’émetteur retarde l’entrée dans le gestionnaire et la lecture d’une tranche entière. Un autre essai remplit les 16 places, refuse le 17e mot, vérifie l’ordre, la dernière valeur relue à vide, les erreurs effaçables et la nouvelle interruption au remplissage suivant. Voir [IPCFIFOCNT](https://mgba-emu.github.io/gbatek/#4000184h---nds9nds7---ipcfifocnt---ipc-fifo-control-register-rw) et les [conditions d’interruption](https://mgba-emu.github.io/gbatek/#ipcfifo-notes).

La référence se limite à des écritures de mots alignés en RAM principale et à deux bits d’interruption indépendants. Un arbitrage plus fin des périphériques, la simultanéité matérielle, les temps d’attente mémoire et la fidélité aux cycles physiques restent ouverts. Le même lot a ensuite été rejoué sur ARM64 par `tools/android/probes.ps1 -Mode Test` au sein des 203 tests du moteur du 27 décembre 2026. La comparaison de la partie en cours figure dans [EXP-0032](EXP-0032-play.md).

---

## TLDR

- Le débordement de la taille TCM de 4 Gio est corrigé et testé aux deux extrémités.
- Les miroirs invalident les traductions attendues et les deux processeurs voient les 263 lignes dans l’ordre.
- Les tranches peuvent avancer la minuterie ou retarder la file de messages. Les tests isolent ces écarts sans modifier la priorité des processeurs.
