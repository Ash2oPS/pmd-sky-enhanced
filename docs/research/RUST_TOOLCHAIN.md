# Chaîne de compilation Rust et intégration native

**VERIFIED · Inventaire du 27 décembre 2026.** Les commandes de [construction](../BUILD.md) utilisent le répertoire courant et le [verrou](../../Cargo.lock). Le tableau distingue le matériel constaté de la compatibilité publiée. Les conditions de redistribution d’outils tiers ou de leurs bibliothèques liées exigent une [revue séparée](LICENSES.md).

## Cibles et versions

| Étage | Version observée, activité ou source | Usage et limite |
|---|---|---|
| Poste | Windows 11 Pro build 26300, Ryzen 7 7745HX, 16 processeurs logiques, 32 703 516 Kio visibles. RTX 4070 Laptop, pilote 596.36. Un autre adaptateur AMD est présent. | Établir le GPU réellement retenu pour chaque mesure. Charge du poste non verrouillée. |
| Outils d’hôte | Git 2.56.1.windows.1, PowerShell 7.6.9, outils MSVC de Visual Studio Community 18 et SDK Windows. | Liaison MSVC, compilation du témoin C11. Pas de dépendance à un moteur de jeu installé. |
| Gestionnaire | [rustup](https://github.com/rust-lang/rustup) 1.29.3, edbc831ce du 2 novembre 2026, MIT ou Apache-2.0. | Profil minimal, deux bibliothèques standard installées. La cible Android s’ajoute à la demande. |
| Compilateur | [rustc](https://github.com/rust-lang/rust/tree/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf) 1.100.1, 20ddd0171 du 25 novembre 2026. LLVM intégré 23.1.5. Rust principalement MIT ou Apache-2.0, composants avec notices propres. | Édition 2024 et version exacte dans [rust-toolchain.toml](../../rust-toolchain.toml). Le seuil 1.100 des manifestes locaux ne vaut pas essai des versions antérieures. |
| Paquets | [Cargo](https://doc.rust-lang.org/cargo/reference/workspaces.html) 1.100.1, 3acc79c0c du 5 novembre 2026, MIT ou Apache-2.0. | Workspace virtuel, résolveur 3, [Cargo.lock versionné](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html). Les versions exactes des dépendances viennent du verrou. |
| Formatage et analyse | [rustfmt](https://github.com/rust-lang/rustfmt) 1.11.0-stable, [Clippy](https://github.com/rust-lang/rust-clippy) 0.1.100 du même canal, MIT ou Apache-2.0. | Contrôles sur l’hôte. Vérifier aussi la cible ARM64, puisque le code Android peut être éliminé par compilation conditionnelle sur Windows. |
| Outils LLVM | [llvm-tools-preview](https://doc.rust-lang.org/rustc/profile-guided-optimization.html) de la chaîne active. [LLVM](https://llvm.org/docs/DeveloperPolicy.html#copyright-license-and-patents) sous Apache-2.0 avec exceptions LLVM pour les composants concernés. | Fusion de profils avec llvm-profdata de même version. Ne jamais substituer celui du NDK sans vérifier son format. |
| Android | SDK API 36, Build Tools 36.0.0, platform-tools 37.0.1, ADB 1.0.41. OpenJDK Temurin 17.0.21+9. [Conditions du SDK](https://developer.android.com/studio/terms), [OpenJDK](https://openjdk.org/legal/gplv2+ce.html) GPLv2 et exception Classpath selon fichiers. | Assemblage Java, D8, AAPT2, zipalign et apksigner. Le laboratoire reste installable uniquement comme diagnostic sur l’appareil prévu. |
| Natif Android | NDK r27c 27.2.12479018, Clang Android 18.0.3. [cargo-ndk 4.1.2](https://github.com/bbqsrc/cargo-ndk/tree/v4.1.2), licence et date dans [le catalogue](DEPENDENCIES.md). | Clang du NDK pour AArch64 API 26, Android 13 API 33 réel. L’outillage SDK et le chargeur ne sont pas distribués avec le laboratoire. |

**DOCUMENTED.** Les [cibles Rust Android](https://doc.rust-lang.org/rustc/platform-support/android.html) utilisent la bibliothèque standard et des objets ELF. [La classification officielle](https://doc.rust-lang.org/rustc/platform-support.html) place `aarch64-linux-android` dans le groupe Tier 2 sans outils hôte. Elle ne remplace pas des tests matériels. Architecture hôte `x86_64-pc-windows-msvc`. La [plateforme](../architecture/PLATFORM.md) traite Linux et WSL2 comme possibilités de développement, sans validation physique dans cette campagne.

## Décisions d’intégration

- **VERIFIED.** La préparation locale vient du SDK, du NDK et du JDK présents sur le poste, sans appel à l’éditeur qui les a installés. Les variables de processus explicites priment. Les versions sont relevées par `cargo xtask doctor --android`.
- **VERIFIED.** Passer `--platform 26` à cargo-ndk. Utiliser `-p` seulement après la commande Cargo qui choisit le paquet. Une syntaxe ambiguë a entraîné un diagnostic interne trop verbeux. Ne pas publier de journal brut de configuration. Le [code d’environnement](https://github.com/bbqsrc/cargo-ndk/blob/v4.1.2/src/cli/env.rs) et le [pilote](https://github.com/bbqsrc/cargo-ndk/blob/v4.1.2/src/bin/cargo-ndk.rs) distinguent les variables privées du lanceur de celles exportées.
- **VERIFIED.** Un appel direct à Cargo pour obtenir les exécutables de test via les messages JSON a révélé l’absence des variables nécessaires au wrapper. Le [script ARM64](../../tools/android/probes.ps1) réemploie la configuration exportée, sélectionne explicitement Clang et son triple Android et restitue les variables dans un bloc de fin. Il refuse un binaire attendu absent de la construction. Les applications ordinaires utilisent toujours cargo-ndk.
- **DOCUMENTED et VERIFIED.** Les [prescriptions de pages de 16 Kio](https://developer.android.com/guide/practices/page-sizes) pour r27 demandent des options d’édition de liens. [common.ps1](../../tools/android/common.ps1) fixe les deux tailles à 16 384. [build.ps1](../../tools/android/build.ps1) vérifie les segments de chargement et l’alignement dans le ZIP, puis le manifeste et les entrées autorisées. Le noyau de la Thor utilise des pages de 4 Kio. Tester un vrai environnement 16 Kio avant livraison, y compris les bibliothèques de tiers.
- **INFERRED.** Garder les bibliothèques de plateforme à la périphérie. JNI est une convention d’appel et de références gérées par la VM. L’actuel [contrat](../architecture/FFI.md) n’exige ni JNI par sprite ni objet Java dans le simulateur. Les exceptions et la propriété doivent rester vérifiables.

## Options natives non intégrées

| Option | Version ou révision étudiée | Décision et preuve manquante |
|---|---|---|
| [SDL3](https://github.com/libsdl-org/SDL/releases/tag/release-3.4.22) | 3.4.22, C, [zlib](https://github.com/libsdl-org/SDL/blob/release-3.4.22/LICENSE.txt) | Entrées, fenêtres et audio de bureau à comparer à des composants séparés. Vérifier coût Android, contrôle de la seconde fenêtre et compatibilité des bindings Rust avant adoption. |
| [Oboe](https://github.com/google/oboe/releases/tag/1.11.2) | 1.11.2, C++, [Apache-2.0](https://github.com/google/oboe/blob/1.11.2/LICENSE) | Candidat audio Android. Les bindings Rust et la bibliothèque amont n’évoluent pas au même rythme. Mesurer latence réelle, changements de route et coût des rappels avant de trancher face à cpal. |
| LLVM direct et Cranelift | Révisions et licences recensées dans [l’audit](EXISTING_PROJECTS.md), API de crates séparées dans [le catalogue](DEPENDENCIES.md). | Candidats hôtes pour émission d’objets hors ligne. À rouvrir si la compilation des unités de source, malgré découpage, limite les itérations. |
| [Miri](https://github.com/rust-lang/miri) | Outil expérimental lié à un canal nightly compatible, MIT ou Apache-2.0. Non installé dans la chaîne épinglée. | Dédié aux comportements indéfinis du code Rust testé. Isoler les cas Rust purs. Les bibliothèques système, pilotes et appels FFI réels demandent un autre témoin. Aucune exécution Miri revendiquée. |

Le [catalogue](DEPENDENCIES.md) examine les autres candidats, dont bindgen, cbindgen, les fenêtres, le rendu et les outils d’assurance qualité. [EXP-0012](../experiments/EXP-0012-profiles.md) compare sept configurations sur le PC. Vérifier séparément les coûts de compilation et d’exécution sur la cible avant toute optimisation générale.

---

## TLDR

- Le poste produit du code x64 et ARM64, teste les deux domaines et assemble un APK signé de diagnostic.
- Le verrou fixe les dépendances. Les composants de plateforme et les pilotes se contrôlent séparément.
- Les fenêtres, le disque privé et la simulation synthétique ont été éprouvés sur la Thor. La sortie audio réelle et les noyaux 16 Kio restent ouverts.
