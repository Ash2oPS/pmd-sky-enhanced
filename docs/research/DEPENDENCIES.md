# Bibliothèques et outils candidats

**VERIFIED · métadonnées publiques, 27 décembre 2026.** Les 46 versions comparées ci-dessous sont celles relevées sur [crates.io](https://crates.io/). Chaque ligne renvoie au dépôt, à la documentation versionnée et à la publication. La date de publication sert d’indice d’activité. Elle ne mesure ni les délais de correction ni le support garanti. Les dates, licences et versions minimales sont déclaratives. « M/A » signifie MIT ou Apache-2.0, « n.c. » que la fiche ne déclare pas de minimum.

**Portée.** Le [verrou Cargo](../../Cargo.lock) fait foi pour le code compilé. Une publication candidate peut être plus récente. « Lié » ou « transitif » est vérifié sur le graphe. Les autres usages et réserves relèvent de l’évaluation **INFERRED**. Un outil hôte s’exécute pendant le développement. Il n’a pas à être inclus sur la Thor. Pour les bibliothèques portables non compilées ici, l’aptitude en production Android est **UNKNOWN**. Le [tableau des chaînes natives](RUST_TOOLCHAIN.md) complète ces fiches.

## Plateforme et accès Android

| Candidat et API | Publication · date | Licence · Rust minimum | Évaluation pour le projet |
|---|---|---|---|
| [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) · [API](https://docs.rs/cargo-ndk/4.1.2/) | [4.1.2](https://crates.io/crates/cargo-ndk/4.1.2) · 2025-08-09 | M/A · 1.86 | Outil hôte retenu. Lie l’APK et les exécutables ARM64. Pour les tests Cargo bruts, contourner les variables privées non exportées avec Clang ciblé. |
| [android-activity](https://github.com/rust-mobile/android-activity) · [API](https://docs.rs/android-activity/0.6.2/) | [0.6.2](https://crates.io/crates/android-activity/0.6.2) · 2026-12-18 | M/A · 1.90.0 | Hôtes NativeActivity ou GameActivity. Écarter du laboratoire qui doit piloter Presentation et le cycle de vie Java. Revoir si un hôte Rust unique simplifie vraiment les deux sorties. |
| [ndk](https://github.com/rust-mobile/ndk) · [API](https://docs.rs/ndk/0.9.0/) | [0.9.0](https://crates.io/crates/ndk/0.9.0) · 2024-04-26 | M/A · 1.66 | Bibliothèque Android liée. La fenêtre native acquise est libérée par durée de vie Rust. Contrôler chaque changement de handle. |
| [ndk-sys](https://github.com/rust-mobile/ndk) · [API](https://docs.rs/ndk-sys/0.6.0+11769913/) | [0.6.0+11769913](https://crates.io/crates/ndk-sys/0.6.0+11769913) · 2024-04-26 | M/A · 1.60 | Transitif Android. Expose les signatures C du NDK. Aucun appel direct dans le cœur. |
| [jni](https://github.com/jni-rs/jni-rs) · [API](https://docs.rs/jni/0.22.5/) | [0.22.5](https://crates.io/crates/jni/0.22.5) · 2026-12-15 | M/A · 1.85.0 | Enveloppes typées pour Java. À comparer au passage direct si les références locales et exceptions se multiplient. Vérifier la compatibilité des versions de jni-sys. |
| [raw-window-handle](https://github.com/rust-windowing/raw-window-handle) · [API](https://docs.rs/raw-window-handle/0.6.2/) | [0.6.2](https://crates.io/crates/raw-window-handle/0.6.2) · 2024-05-17 | M/A OR Zlib · 1.64 | Lié pour la création de surface. Aucune propriété de l’objet Java par un pointeur brut. L’objet Rust maintient la fenêtre en vie. |
| [winit](https://github.com/rust-windowing/winit) · [API](https://docs.rs/winit/0.30.13/) | [0.30.13](https://crates.io/crates/winit/0.30.13) · 2026-03-02 | Apache-2.0 · 1.70.0 | Candidat pour les fenêtres Windows et Linux. Son intégration android-activity ne résout pas la destination Presentation. Attendre les exigences des fenêtres interactives. |
| [sdl3](https://github.com/vhspace/sdl3-rs) · [API](https://docs.rs/sdl3/0.24.0/) | [0.24.0](https://crates.io/crates/sdl3/0.24.0) · 2026-12-24 | MIT · n.c. | Bindings d’un runtime natif multiplateforme. Entrées et audio intéressants sur PC. Intégrer le port Android et une activité supplémentaire demanderait de réévaluer les deux surfaces. |

## Rendu, interfaces et audio

| Candidat et API | Publication · date | Licence · Rust minimum | Évaluation pour le projet |
|---|---|---|---|
| [wgpu](https://github.com/gfx-rs/wgpu) · [API](https://docs.rs/wgpu/31.0.1/) | [31.0.1](https://crates.io/crates/wgpu/31.0.1) · 2026-12-05 | M/A · 1.87.0 | Épinglé exactement. Vulkan et WGSL, sans les fonctions par défaut. Exécuté sur Windows et Android. Mesurer les blocages à la recréation de surface. |
| [naga](https://github.com/gfx-rs/wgpu) · [API](https://docs.rs/naga/31.0.1/) | [31.0.1](https://crates.io/crates/naga/31.0.1) · 2026-12-05 | M/A · 1.87 | Transitif du rendu. Analyse WGSL et génère le format attendu par le backend. Vérifier les erreurs et durées avant tout shader tiers. |
| [ash](https://github.com/ash-rs/ash) · [API](https://docs.rs/ash/0.38.0+1.3.281/) | [0.38.0+1.3.281](https://crates.io/crates/ash/0.38.0+1.3.281) · 2024-04-01 | M/A · 1.69.0 | Accès Vulkan de bas niveau utilisé indirectement par wgpu. Un chemin direct augmenterait le code non sûr et le travail de synchronisation. À justifier par des traces sur Thor. |
| [pollster](https://github.com/zesterer/pollster) · [API](https://docs.rs/pollster/1.0.3/) | [1.0.3](https://crates.io/crates/pollster/1.0.3) · 2026-11-18 | M/A · 1.69 | Exécuteur bloquant réduit pour initialisation GPU. Retenu sur fil de rendu du test. À exclure des rappels audio, d’entrée et des sections critiques. |
| [egui](https://github.com/emilk/egui) · [API](https://docs.rs/egui/0.38.1/) | [0.38.1](https://crates.io/crates/egui/0.38.1) · 2026-12-15 | M/A · 1.95 | Interface immédiate, candidate au diagnostic PC. Raccord fenêtre, tactile et coût par image à tester. Valider les versions egui-wgpu et wgpu avant intégration. |
| [slint](https://github.com/slint-ui/slint) · [API](https://docs.rs/slint/1.19.1/) | [1.19.1](https://crates.io/crates/slint/1.19.1) · 2026-11-24 | GPL-3.0-only OR LicenseRef-Slint-Royalty-free-2.0 OR LicenseRef-Slint-Software-3.0 · 1.95 | Interface déclarative, port Android disponible. Variante à tester avec second écran, rendu et licence adaptés. Aucun choix de licence spécifique effectué. |
| [cpal](https://github.com/RustAudio/cpal) · [API](https://docs.rs/cpal/0.18.2/) | [0.18.2](https://crates.io/crates/cpal/0.18.2) · 2026-08-16 | Apache-2.0 · 1.85 | Candidat Rust AAudio Android et WASAPI Windows. Vérifier versions, tailles de rafales et changements de route. Aucun flux réel ouvert. |
| [oboe](https://github.com/katyo/oboe-rs) · [API](https://docs.rs/oboe/0.6.1/) | [0.6.1](https://crates.io/crates/oboe/0.6.1) · 2024-03-03 | Apache-2.0 · n.c. | Enveloppe Rust Android de la bibliothèque C++. Publication ancienne, comparer le code natif associé à l’amont maintenu et le support 16 Kio avant usage. |

## Services partagés et outils de données

| Candidat et API | Publication · date | Licence · Rust minimum | Évaluation pour le projet |
|---|---|---|---|
| [serde](https://github.com/serde-rs/serde) · [API](https://docs.rs/serde/1.0.230/) | [1.0.230](https://crates.io/crates/serde/1.0.230) · 2026-12-08 | M/A · 1.71 | Lié sous Windows et ARM64. Métadonnées strictes, champs et versions vérifiés. Ne pas sérialiser l’état mémoire complet. |
| [serde_json](https://github.com/serde-rs/json) · [API](https://docs.rs/serde_json/1.0.157/) | [1.0.157](https://crates.io/crates/serde_json/1.0.157) · 2026-12-07 | M/A · 1.71 | Lié. Entrées plafonnées avant décodage. Contrôle du schéma des slots et des vues de travail sur l’hôte. |
| [toml](https://github.com/toml-rs/toml) · [API](https://docs.rs/toml/1.2.3+spec-1.1.0/) | [1.2.3+spec-1.1.0](https://crates.io/crates/toml/1.2.3+spec-1.1.0) · 2026-11-25 | M/A · 1.85 | Candidat pour les réglages édités à la main. Le JSON déjà utilisé évite de doubler les moteurs de migration au premier jalon. |
| [tracing](https://github.com/tokio-rs/tracing) · [API](https://docs.rs/tracing/0.1.45/) | [0.1.45](https://crates.io/crates/tracing/0.1.45) · 2026-12-14 | MIT · 1.71.0 | Événements structurés envisageables sur les deux plateformes. Tester filtrage, coût désactivé et export Android sans données sensibles. |
| [thiserror](https://github.com/dtolnay/thiserror) · [API](https://docs.rs/thiserror/2.0.24/) | [2.0.24](https://crates.io/crates/thiserror/2.0.24) · 2026-12-23 | M/A · 1.77 | Deux versions transitives. Simplifier les erreurs si le travail manuel croît. Types du domaine propres au projet pour l’instant. |
| [anyhow](https://github.com/dtolnay/anyhow) · [API](https://docs.rs/anyhow/1.0.105/) | [1.0.105](https://crates.io/crates/anyhow/1.0.105) · 2026-11-23 | M/A · 1.68 | Contexte d’erreur pratique pour les outils hôtes. Le cœur doit conserver des échecs discriminables. Non ajouté. |
| [clap](https://github.com/clap-rs/clap) · [API](https://docs.rs/clap/4.6.10/) | [4.6.10](https://crates.io/crates/clap/4.6.10) · 2026-11-24 | M/A · 1.85 | Analyse de commandes côté hôte. Les quelques formes actuelles sont exhaustives et testables sans générateur de commandes. |
| [rayon](https://github.com/rayon-rs/rayon) · [API](https://docs.rs/rayon/1.12.0/) | [1.12.0](https://crates.io/crates/rayon/1.12.0) · 2026-04-14 | M/A · 1.80 | Traitements parallèles indépendants hors simulation. Tester la saturation des cœurs hétérogènes et l’ordre des résultats avant usage Android. |
| [crossbeam](https://github.com/crossbeam-rs/crossbeam) · [API](https://docs.rs/crossbeam/0.8.5/) | [0.8.5](https://crates.io/crates/crossbeam/0.8.5) · 2026-09-05 | M/A · 1.61 | Files et primitives concurrentes. Aucun besoin prouvé sur le chemin critique. Ne déduire aucune garantie temps réel de l’existence d’une file non bloquante. |
| [parking_lot](https://github.com/Amanieu/parking_lot) · [API](https://docs.rs/parking_lot/0.13.0/) | [0.13.0](https://crates.io/crates/parking_lot/0.13.0) · 2026-10-21 | M/A · 1.95 | Transitif 0.12.5. Comparer les temps d’attente sur appareil. Éviter les verrous dans la simulation et les rappels avant de changer de primitive. |
| [rustc-hash](https://github.com/rust-lang/rustc-hash) · [API](https://docs.rs/rustc-hash/2.1.5/) | [2.1.5](https://crates.io/crates/rustc-hash/2.1.5) · 2026-12-15 | M/A · 1.77 | Transitif 1.1.0. Ne pas construire une empreinte persistante ou un ordre de simulation sur le parcours de tables de hachage. |
| [tempfile](https://github.com/Stebalien/tempfile) · [API](https://docs.rs/tempfile/3.27.0/) | [3.27.0](https://crates.io/crates/tempfile/3.27.0) · 2026-03-11 | M/A · 1.63 | Lié. Dossiers temporaires dans le parent du slot pour la publication locale. Contrôle sur PC et sous Android shell, aucun droit implicite sur un fournisseur externe. |
| [sha2](https://github.com/RustCrypto/hashes) · [API](https://docs.rs/sha2/0.11.3/) | [0.11.3](https://crates.io/crates/sha2/0.11.3) · 2026-11-30 | M/A · 1.88 | Version liée 0.10.9 pour inventaire, cohérence et identité de contexte. Les cas connus sont recoupés par un second outil. Évaluer la branche 0.11 séparément. |

## Analyse, compilation et interopérabilité

| Candidat et API | Publication · date | Licence · Rust minimum | Évaluation pour le projet |
|---|---|---|---|
| [cc](https://github.com/rust-lang/cc-rs) · [API](https://docs.rs/cc/1.16.0/) | [1.16.0](https://crates.io/crates/cc/1.16.0) · 2026-12-25 | M/A · 1.65.0 | Outil de build Windows vers MSVC et Clang NDK. Compile le témoin C uniquement. Pas de compilateur dans l’APK. |
| [bindgen](https://github.com/rust-lang/rust-bindgen) · [API](https://docs.rs/bindgen/0.73.2/) | [0.73.2](https://crates.io/crates/bindgen/0.73.2) · 2026-09-08 | BSD-3-Clause · 1.71.0 | Outil hôte, nécessite libclang et un triple de cible exact. Peu de signatures actuelles. Éviter un générateur additionnel pour les cinq points d’entrée de laboratoire. |
| [cbindgen](https://github.com/mozilla/cbindgen) · [API](https://docs.rs/cbindgen/0.29.4/) | [0.29.4](https://crates.io/crates/cbindgen/0.29.4) · 2026-06-09 | MPL-2.0 · 1.74 | Produit des en-têtes C depuis Rust. Vérifier licence du générateur et contenu exact des sorties avant un contrat multiplateforme publié. |
| [object](https://github.com/gimli-rs/object) · [API](https://docs.rs/object/0.41.1/) | [0.41.1](https://crates.io/crates/object/0.41.1) · 2026-12-08 | M/A · 1.85 | Lecteur et producteur d’objets. Candidat pour analyser relocations et symboles côté hôte. llvm-readelf et llvm-size suffisent aux sondes actuelles. |
| [llvm-sys](https://gitlab.com/taricorp/llvm-sys.rs) · [API](https://docs.rs/llvm-sys/231.0.6/) | [231.0.6](https://crates.io/crates/llvm-sys/231.0.6) · 2026-12-14 | MIT · 1.65.0 | Accès C à LLVM. Contraintes de version, distribution et FFI. Rustc produit déjà AArch64 sur l’hôte et le projet évite un LLVM embarqué. |
| [cranelift-codegen](https://github.com/bytecodealliance/wasmtime) · [API](https://docs.rs/cranelift-codegen/0.139.1/) | [0.139.1](https://crates.io/crates/cranelift-codegen/0.139.1) · 2026-12-22 | Apache-2.0 WITH LLVM-exception · 1.98.0 | Autre générateur natif x64 et ARM64. À isoler sur l’hôte si le temps de compilation devient limitant. Traitement des objets Android et des échéances à valider. |
| [ds-rom](https://github.com/AetiasHax/ds-rom) · [API](https://docs.rs/ds-rom/0.8.0/) | [0.8.0](https://crates.io/crates/ds-rom/0.8.0) · 2026-07-21 | MIT · n.c. | Référence de structures de cartouche côté hôte. Le besoin est une inspection bornée sans extraction. Ne pas exécuter de fonctions de transformation inutiles. |
| [nds_cart](https://gitlab.com/gemarcano/libnds_header-rs) · [API](https://docs.rs/nds_cart/0.4.1/) | [0.4.1](https://crates.io/crates/nds_cart/0.4.1) · 2026-03-29 | MPL-2.0 OR LGPL-2.1-or-later OR GPL-2.0-or-later · n.c. | Autre lecteur de cartouches. Licence et périmètre à revoir pour tout nouvel usage. Aucun emprunt de code. |
| [unarm](https://github.com/AetiasHax/unarm) · [API](https://docs.rs/unarm/2.3.0/) | [2.3.0](https://crates.io/crates/unarm/2.3.0) · 2026-10-18 | MIT · n.c. | Candidat à une contre-vérification du décodage ARM/Thumb sur PC. Ne fournit pas les services DS. Pas de dépendance au cœur. |
| [armv5te](https://github.com/AetiasHax/armv5te) · [API](https://docs.rs/armv5te/0.3.0/) | [0.3.0](https://crates.io/crates/armv5te/0.3.0) · 2024-05-17 | MIT · n.c. | Comparaison de décodage hors appareil. Maturité et instructions effectivement couvertes à tester indépendamment. |
| [armv4t_emu](https://github.com/daniel5151/armv4t_emu) · [API](https://docs.rs/armv4t_emu/0.1.3/) | [0.1.3](https://crates.io/crates/armv4t_emu/0.1.3) · 2025-07-25 | MIT · n.c. | Référence potentielle d’exécution ARM7. Ne valide ni ARM946E-S ni les périphériques ni les timings de l’édition EU. |

## Qualité et mesures

| Candidat et API | Publication · date | Licence · Rust minimum | Évaluation pour le projet |
|---|---|---|---|
| [cargo-nextest](https://github.com/nextest-rs/nextest) · [API](https://docs.rs/cargo-nextest/0.9.154/) | [0.9.154](https://crates.io/crates/cargo-nextest/0.9.154) · 2026-12-14 | M/A · 1.91 | Ordonnancement et isolation des tests hôtes. Revoir si les temps ou la recherche de tests intermittents le justifient. Garder les doctests Cargo. |
| [criterion](https://github.com/criterion-rs/criterion.rs) · [API](https://docs.rs/criterion/0.8.2/) | [0.8.2](https://crates.io/crates/criterion/0.8.2) · 2026-02-04 | M/A · 1.86 | Microbenchmarks statistiques côté hôte. Les exécutables autonomes permettent de conserver le même chemin sur Android sans environnement Cargo sur appareil. |
| [proptest](https://github.com/proptest-rs/proptest) · [API](https://docs.rs/proptest/1.12.0/) | [1.12.0](https://crates.io/crates/proptest/1.12.0) · 2026-10-10 | M/A · 1.88 | Cas génératifs avec réduction côté hôte. Prochaine extension lorsque le nombre de structures combinées dépassera les permutations et mutations déjà testées. |
| [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz/) · [API](https://docs.rs/cargo-fuzz/0.13.2/) | [0.13.2](https://crates.io/crates/cargo-fuzz/0.13.2) · 2026-06-09 | M/A · n.c. | Pilote libFuzzer sur une chaîne adaptée, notamment Linux. À séparer de la chaîne stable. Les mutations bornées exécutées ici ne sont pas un fuzzing continu. |
| [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) · [API](https://docs.rs/cargo-deny/0.22.3/) | [0.22.3](https://crates.io/crates/cargo-deny/0.22.3) · 2026-12-03 | M/A · 1.95.0 | Installé localement sous target. Vérifie licences, sources et doublons hors ligne. Hors application Android. |
| [cargo-audit](https://github.com/rustsec/rustsec) · [API](https://docs.rs/cargo-audit/0.23.0/) | [0.23.0](https://crates.io/crates/cargo-audit/0.23.0) · 2026-11-10 | M/A · 1.88 | Analyse RustSec complémentaire sur l’hôte. L’audit effectué utilise l’archive publique OSV sans créer de copie de dépôt. Ne pas assimiler ces couvertures. |

## Écarts entre catalogue et graphe réel

- La liaison de la sonde utilise [jni-sys 0.3.1](https://docs.rs/jni-sys/0.3.1/) et sa dépendance [0.4.1](https://docs.rs/jni-sys/0.4.1/), MIT ou Apache-2.0. Les pointeurs JNI ne sortent pas de l’appel Rust. [Contrat FFI](../architecture/FFI.md).
- [sha2 0.10.9](https://docs.rs/sha2/0.10.9/) est déjà vérifié dans les trois modules consommateurs. Une montée de version impose de conserver les identités binaires existantes. Les versions transitives de thiserror, parking_lot et rustc-hash ne sont pas un choix d’API publique.
- La date récente d’une version ne suffit pas pour l’adopter. Voir le [passage de wgpu 30 à 31](../experiments/EXP-0007-gpu.md), les [frontières audio](../architecture/AUDIO.md), les [conditions de licence](LICENSES.md) et les [méthodes de compilation](../experiments/EXP-0008-scale.md).
- Revoir le graphe normal et le graphe de build séparément avec `cargo tree --locked -e normal -p android-lab --target aarch64-linux-android` et `cargo tree --locked -e build --workspace --target all`. La présence d’un paquet dans le verrou ne prouve pas sa présence dans l’APK.

---

## TLDR

- Le laboratoire s’appuie sur Rust stable, wgpu, le NDK et une petite couche Java.
- Le stockage et les outils utilisent les mêmes briques de sérialisation et d’empreinte sur PC et ARM64.
- Les autres candidats restent des options à éprouver lorsqu’un besoin précis le justifie.
