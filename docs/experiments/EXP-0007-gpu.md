# EXP-0007 · Mesurer le coût des appels de dessin

**VERIFIED · Windows et Thor · 27 décembre 2026.** Sur les deux GPU, 2 appels instanciés donnent la même mire aux points vérifiés que 128 ou 4 096 appels. La commande de dessin est une unité de travail soumise à l’API graphique. L’instanciation lui permet de représenter de nombreuses tuiles en une fois.

## Protocole

[Code Rust](../../experiments/gpu-probe/src/main.rs) et [shader original](../../experiments/gpu-probe/src/tiles.wgsl). Deux textures RGBA8 hors écran de 1 920 × 1 080 et 1 240 × 1 080, 2 048 rectangles opaques par texture. Les sommets sont calculés dans le shader. Aucun atlas, transfert de sprites, test de transparence, effet ou ressource propriétaire. Un calcul CPU reproduisant les pixels d’une scène réelle reste à faire.

1. `cargo build --release --locked -p gpu-probe`. Exécuter `target/release/gpu-probe.exe`, puis avec `--reverse`, puis sans option. Refaire sur la console avec `./tools/android/probes.ps1 -Serial $serial -Mode Gpu -Repeat 3`. Aucun écran de l’utilisateur n’est ouvert.
2. Pour chaque lot, ignorer 30 passages, puis en mesurer 1 200. Deux points dans des tuiles de couleurs différentes sont relus sur chaque texture à chaque passage. La moindre différence échoue. L’essai utilise les horodatages du GPU aux bornes des deux passes. Le temps CPU avant soumission comprend aussi la préparation de la relecture. Le délai complet inclut l’attente synchrone et n’est pas le débit en pipeline.
3. Trois processus par machine en release, Vulkan via wgpu 31.0.1. Ordre des lots alterné pour limiter le biais de chauffe. PC en charge variable, RTX 4070 Laptop, pilote 596.36. Thor sur alimentation, Adreno 740, pilote 69e13475cb. Fréquences non verrouillées.

## Mesures

Médianes des trois médianes de processus, en microsecondes. La colonne GPU additionne les deux passes. CPU désigne le délai écoulé jusqu’au retour de la soumission, y compris les attentes du pilote. Les temps se chevauchent et ne s’additionnent pas.

| Machine | Appels | GPU | Plage des médianes GPU | CPU | Total avec relecture |
|---|---:|---:|---:|---:|---:|
| Windows | 2 | 81,92 | 81,92–81,92 | 122,70 | 302,80 |
| Windows | 128 | 81,92 | 81,92–81,92 | 139,70 | 329,10 |
| Windows | 4 096 | 86,02 | 86,02–86,02 | 603,90 | 816,00 |
| Thor | 2 | 184,06 | 183,91–184,37 | 882,40 | 1 716,98 |
| Thor | 128 | 364,74 | 363,02–366,51 | 1 122,29 | 2 130,26 |
| Thor | 4 096 | 2 139,58 | 2 130,99–2 149,74 | 6 679,27 | 9 376,46 |

Distribution des deux passes du premier processus Thor, en microsecondes. Le P99,9 dépend ici de deux observations en queue. Il faut une série plus longue pour conclure à une régression rare.

| Appels | Moyenne | P50 | P95 | P99 | P99,9 | Maximum |
|---|---:|---:|---:|---:|---:|---:|
| 2 | 183,92 | 183,91 | 184,37 | 184,69 | 185,21 | 185,52 |
| 128 | 358,97 | 363,02 | 365,57 | 367,97 | 369,48 | 386,82 |
| 4 096 | 2 133,52 | 2 130,99 | 2 170,57 | 2 178,39 | 2 228,18 | 2 305,16 |

La création de l’appareil a pris 91–143 ms sur Thor et 327–2 299 ms sur Windows. La création du pipeline a pris respectivement 4,33–4,76 ms et 0,87–9,83 ms. Le cache du pilote n’a pas été purgé. Distinguer à l’avenir démarrage froid et démarrage chaud.

## Corrections et décision

Le premier shader interpolait 0,5 avant conversion en octets. La lecture a renvoyé 127 sur le GPU Windows au lieu de 128. Des valeurs cibles entières divisées par 255 et une interpolation constante suppriment la demi-unité ambiguë. La comparaison reste exacte. Un premier essai wgpu 30.0.2, 300 passages par cas, donnait 184,01 et 2 114,64 µs sur Thor aux deux extrêmes. Le passage à [31.0.1](https://github.com/gfx-rs/wgpu/tree/c1581b33f57e9fa48a2fa9dcaa2f7d367abd4951) répond aux risques de [création Android](https://github.com/gfx-rs/wgpu/pull/9806) et de [destruction de surface](https://github.com/gfx-rs/wgpu/pull/10230). Les conditions CPU ne permettent pas d’attribuer un gain à cette mise à jour.

**INFERRED.** Privilégier les lots sans réordonner les couches transparentes. La différence médiane sur la Thor est d’environ 1,96 ms de GPU pour cette mire. Tester une scène représentative, les échanges de textures, la transparence, l’overdraw et les files du compositeur avant de fixer un budget définitif. Les deux sorties physiques relèvent de l’essai séparé EXP-0004.
