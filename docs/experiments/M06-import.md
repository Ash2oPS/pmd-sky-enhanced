# ANDROID-002 · Admission locale de la cartouche

**VERIFIED sur Windows x64, compilé pour Android ARM64, 28 décembre 2026.** Le [service Java](../../apps/android-player/src/CartridgeImport.java) reçoit un flux explicitement choisi et publie ensemble l’image et son empreinte. Le [contrôle natif](../../apps/android-player/src/cartridge.rs) est commun à l’import et à l’ouverture du lecteur. Aucun slot ouvert par le contrôle préalable. L’interface de sélection et les essais sur appareil sont séparés de cette preuve.

## Protocole

1. Au démarrage, appeler `recover` sur un fil de travail. Cette opération retire uniquement une tentative incomplète du répertoire réservé `.cartridge-pending`. Si elle y rencontre un lien ou une entrée étrangère, elle refuse de poursuivre. Elle ne modifie aucun fichier actif.
2. `installed` contrôle la présence et les tailles. `valid` vérifie le contenu sur un fil de travail. Les anciens fichiers à la racine restent prioritaires. Si un seul existe, le lecteur refuse le démarrage. Il ne consulte `cartridge/` que lorsque les deux anciens noms sont absents. Seul l’emplacement de lecture de la cartouche varie. Le [lecteur](../../apps/android-player/src/lib.rs) conserve la racine initiale pour les dessins et les sauvegardes.
3. Le [sélecteur de documents Android](https://developer.android.com/training/data-storage/shared/documents-files) fournit le flux au demandeur. `install` en prend la responsabilité, y compris en cas de refus. Utiliser un jeton `Cancellation` par tentative. Ne pas conserver d’URI ni de nom utilisateur. L’annulation de l’ouverture du document avant remise du flux relève du demandeur.
4. Le service exclut les écritures concurrentes par garde locale et [verrou de fichier](https://developer.android.com/reference/java/nio/channels/FileChannel#tryLock()). Il refuse toute destination déjà présente. Il copie exactement 134 217 728 octets, avec un tampon de 64 Kio et une lecture supplémentaire pour exclure les données excédentaires. Le SHA-256 est calculé pendant la copie. Le suivi progresse par Mio sur le fil de travail. La fin de la copie ne vaut pas succès.
5. Après synchronisation des deux fichiers et fermeture du flux, `validateNative(String, boolean)` relit les fichiers temporaires. La JVM prête ses références uniquement au fil courant. Le chemin est copié sur 1 024 unités UTF-16 au maximum, sans NUL. L’appel est protégé par `catch_unwind`. `Cartridge::open` vérifie à nouveau la taille, l’empreinte et le profil européen. Le contrôle utilise une image temporaire en mémoire native. Le SHA-256 lie les octets copiés et relus. Il ne certifie pas l’origine d’une image.
6. Après une ultime vérification de disponibilité, le jeton sérialise annulation et engagement de publication. L’unique [déplacement atomique](https://developer.android.com/reference/java/nio/file/Files#move(java.nio.file.Path,%20java.nio.file.Path,%20java.nio.file.CopyOption...)) porte sur le répertoire entier, au même niveau et sous verrou. Aucun repli par remplacement ou déplacement séparé. Le stockage privé suppose des producteurs coopératifs. Une coupure électrique pendant la mise à jour des métadonnées du répertoire parent reste à qualifier.

Le jeton n’attend jamais le fournisseur. Les lectures sont déléguées à deux travailleurs au maximum avec une seule requête en attente. L’attente des lectures et de la fermeture vérifie l’annulation par périodes de 50 ms. Un fournisseur qui ignore la fermeture peut conserver sa propre opération en attente. Le travail de lecture ne dispose d’aucun droit de publication. Le contrôle natif et la synchronisation du système de fichiers peuvent finir avant que le fil de travail rende la main. Aucun délai absolu n’est garanti pour ces opérations.

## Reproduction

Rust 1.100.1 MSVC, JDK 17.0.21, SDK 36, NDK r27c. Depuis la racine dans un processus PowerShell 7 dédié.

```powershell
. ./tools/android/common.ps1
$service = 'apps/android-player/src/CartridgeImport.java'
$tests = 'tools/android/tests/CartridgeImportCheck.java'
$out = "$target/import-tests"
cargo build --locked --offline --release -p sky-player
cargo test --locked --offline -p sky-player --lib
cargo test --locked --offline --release -p sky-player --lib
cargo clippy --locked --offline -p sky-player --lib --tests -- -D warnings
& "$jdk/javac.exe" --release 8 -Xlint:all -Werror -encoding UTF-8 -d "$out/host" $service $tests
& "$jdk/java.exe" -Xcheck:jni -Xmx32m "-Djava.library.path=$target/release" -cp "$out/host" org.skyfoundation.player.CartridgeImportCheck private/game.nds
& "$jdk/javac.exe" -source 8 -target 8 -Xlint:all -Werror -encoding UTF-8 -bootclasspath "$androidJar;$buildTools/core-lambda-stubs.jar" -d "$out/android" $service
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = "$llvm/clang.exe"
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS += ' -C link-arg=--target=aarch64-linux-android26'
cargo build --locked --offline --release -p sky-player --target aarch64-linux-android
```

Le dernier argument de la sonde Java est facultatif. En sa présence, le [test privé](../../tools/android/tests/CartridgeImportCheck.java) vérifie la paire originale, ouvre la source en lecture seule et importe une copie temporaire sous `target`. Il vérifie la nouvelle paire, le refus de remplacement, l’absence de repli sur une paire ancienne incomplète et le refus d’une empreinte modifiée sur la copie. Le répertoire isolé est supprimé à la fin. L’empreinte de l’original est restée identique avant et après essai.

Les contrôles synthétiques couvrent fichier vide, troncature d’un octet, excédent d’un octet, image de bonne longueur au contenu invalide, lectures partielles, erreur de lecture ou fermeture, fournisseur bloqué, annulation avant et pendant la copie ou lors de la validation, deuxième tentative concurrente et trois états interrompus avant publication. Le contrôle Java a réussi avec un tas de 32 Mio et les vérifications JNI actives. Les 16 tests Rust passent dans les deux profils. Les symboles de validation et d’ouverture sont présents dans la bibliothèque ARM64. La compilation croisée utilise Clang directement en l’absence de `cargo-ndk`. Aucun APK produit, aucun déploiement, aucune mesure de mémoire physique, de durée d’import sur Thor ou de reprise du sélecteur après interruption.
