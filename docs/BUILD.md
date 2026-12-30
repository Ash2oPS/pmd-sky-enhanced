# Construire sur Windows et pour Android

Toutes les commandes partent de la racine du dépôt sous PowerShell 7. Le développement se fait dans le dossier existant. Les compilations et tests de base se passent de ROM, de sauvegarde, d’Android connecté et de GPU actif. Les bancs graphiques exigent un pilote Vulkan utilisable. La validation Android produit le laboratoire de diagnostic sans icône de jeu. Le lecteur Sky Player se construit séparément.

## Poste de travail

| Besoin | Chaîne éprouvée |
|---|---|
| Outils de base | Git pour Windows, PowerShell 7, rustup, Visual Studio avec outils MSVC x64 et SDK Windows. Le compilateur C sert aux témoins de comparaison. |
| Rust | [Chaîne épinglée](../rust-toolchain.toml) 1.100.1, cible hôte `x86_64-pc-windows-msvc` avec rustfmt et Clippy. Cargo lit [le verrou](../Cargo.lock). |
| Android uniquement | SDK API 36, Build Tools 36.0.0, platform-tools, NDK r27c 27.2.12479018 pour Windows x64, JDK 17, cargo-ndk 4.1.2, bibliothèque standard `aarch64-linux-android`. |
| Profilage et audit facultatif | `llvm-tools-preview` de la même chaîne pour PGO. Voir [gestion des licences et avis](research/LICENSES.md) pour les outils d’audit. |

[Inventaire exact et programmes étudiés](research/RUST_TOOLCHAIN.md). Une première installation peut nécessiter le réseau pour les outils et bibliothèques. Le projet n’a besoin d’aucun service distant pour lancer les sondes locales.

## Sky Player sur Android

La commande `./tools/android/build.ps1 -BuildPlayer` produit `target/android/sky-player.apk`. Si cargo-ndk est installé localement, ajouter le dossier `target/android-tools/bin` au PATH du processus courant. Pour la Thor autorisée à l’accueil, `./tools/android/player.ps1 -Serial $serial -Install` vérifie le paquet et le certificat avant installation. Les [constructions locales et distribuées](experiments/M06-preview.md) ont le même nom et la même identité Android. Préserver la clé installée et sa paire de signature locale.

Le lecteur comprend la [conversion des archives ZIP](experiments/GFX-028-zip.md) sur les deux plateformes. L’installation des visuels choisis sur l’appareil ne nécessite aucun outil externe.

## Démarrage sur PC

Pour le [lecteur Windows](experiments/M03-displays.md), utiliser le dossier de sortie standard de ce dépôt. La commande suivante construit le programme sans l’ouvrir.

```powershell
cargo build --locked --release -p sky-desktop
```

Le lancement habituel inclut les [cinq familles supplémentaires](features/FAMILLES.md) et conserve les parties en cours. Ne pas déplacer les fichiers de sauvegarde. Sur Android, vérifier le paquet installé et son certificat avant la mise à jour.

Le lecteur recherche uniquement `private/game.nds` et la chaîne SHA-256 indépendante de 64 caractères dans `private/game.sha256`, depuis la racine qui contient `target`. Lancer `target/release/sky-desktop.exe` sur une session disponible. Le jeu reste utilisable hors ligne. Le contrôle des [mises à jour](RELEASES.md) utilise HTTPS en arrière-plan. Le téléchargement d’un [pack distant](experiments/GFX-026-visuels.md) reste volontaire. Conserver les deux fichiers privés, les visuels et les générations de `private/desktop` en dehors de Git. Les commandes de laboratoire suivantes ne requièrent pas ces fichiers.

```powershell
cargo xtask setup
cargo xtask doctor
cargo xtask build-desktop
cargo xtask run
cargo xtask validate
```

- L’[alias Cargo](../.cargo/config.toml) lance l’outil `xtask` avec le verrou. `setup` récupère le graphe déjà résolu. Passer `$env:CARGO_NET_OFFLINE = 'true'` dans ce processus une fois les bibliothèques présentes. En cas de paquet manquant, refaire la préparation avec accès aux sources prévues.
- `doctor` affiche les versions et le dossier de compilation. Pour lever un doute sur le compilateur ou l’éditeur de liens C, construire `cargo build --locked -p exec-probe`.
- `build-desktop` compile les outils et expériences en mode optimisé. `run` lance sept relectures synthétiques. Le résultat attendu est documenté dans [EXP-0005](experiments/EXP-0005-time.md). Les outils se trouvent par défaut dans `target/release`.
- `validate` vérifie les vues générées, la cohérence du plan, le contenu destiné à Git, les liens locaux, le formatage, les avertissements et les tests en mode développement. Compléter par `cargo xtask test --release` pour le profil optimisé. Voir [tests et niveaux de preuve](TESTING.md).

## Laboratoire ARM64

Installer cargo-ndk avec `cargo install cargo-ndk --version 4.1.2 --locked` s’il est absent. Aucun éditeur de jeu ni Gradle n’est requis. Les [scripts](../tools/android/common.ps1) donnent priorité à `ANDROID_SDK_ROOT`, puis `ANDROID_HOME` pour le SDK, à `ANDROID_NDK_HOME` pour le NDK et à `JAVA_HOME` pour le JDK. En l’absence d’une variable, ils cherchent les outils installés par Unity Hub sous Program Files. Indiquer explicitement les trois dossiers si plusieurs chaînes sont installées. Un SDK sans `platforms/android-36/android.jar` ou sans les Build Tools attendus ne convient pas.

```powershell
cargo xtask setup --android
cargo xtask doctor --android
cargo xtask build-android
cargo xtask validate --android
```

La dernière commande reprend les contrôles de bureau et reconstruit le paquet. Elle ne l’installe pas. La compilation cible `arm64-v8a`, API minimum 26 et API cible 36. Une version différente de SDK ou de NDK exige de recontrôler ELF, DEX et manifeste. Ne pas remplacer `--platform 26` par `-p 26`. Un contrôle Clippy distinct exerce les blocs Rust conditionnels Android.

```powershell
. ./tools/android/common.ps1
cargo ndk --target arm64-v8a --platform 26 clippy --locked -p android-lab --release -- -D warnings
```

Le [script de construction](../tools/android/build.ps1) vérifie les segments ELF, l’alignement ZIP à 16 Kio, la signature, les fichiers embarqués, les restrictions d’appel, l’ABI et l’absence de permission demandée. Il réutilise ou crée une clé **jetable** de laboratoire dans `private/android`. Elle ne doit jamais servir à une livraison. Conserver cette clé locale pour remplacer une installation signée avec elle. Si elle manque, refuser une désinstallation ou un effacement automatique.

La sortie par défaut est `target/android/sky-lab.apk`. Pour isoler les résultats, fixer `CARGO_TARGET_DIR` à un dossier absolu neuf sous `target` avant les commandes. Ce choix déplace aussi les rapports et le paquet. Il conserve les sources en place. Ne pas comparer des APK construits dans deux environnements uniquement par leur taille. [Procédure d’essai matérielle](TESTING.md#thor-physique).

## Diagnostics utiles

| Symptôme | Vérification locale |
|---|---|
| Commande `xtask` inconnue | Revenir à la racine, contrôler `.cargo/config.toml`, `cargo --version` et `rustup show active-toolchain`. |
| Échec de liaison native | Vérifier le compilateur de l’hôte, la cible Rust, le chemin du NDK et le pilote sélectionné. Ne pas confondre un binaire hôte et un exécutable Android de test. |
| Registre ou plan périmé | Lire le diff des sources de vérité. Actualiser uniquement le fichier généré concerné selon le [guide](DEVELOPMENT.md). |
| Diagnostic affichant le chemin d’un outil ou des informations d’environnement | Conserver la sortie brute localement. Transmettre uniquement les versions et le motif anonymisé. |
| Aucun adaptateur Vulkan compatible | Les tests de données restent disponibles. Marquer le banc GPU comme non exécuté sur cet hôte. |

---

## TLDR

- Sur le poste préparé, `cargo xtask validate --android` vérifie le dépôt et produit le paquet ARM64 sans accéder à la console.
- `cargo xtask run` exécute une simulation de contrôle. Le menu du jeu reste à intégrer.
