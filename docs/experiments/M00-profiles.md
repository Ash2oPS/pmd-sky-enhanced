# AUDIO-006 et UI-004 · Profils et retour de pause

**VERIFIED · Windows x64, 28 décembre 2026, Rust 1.100.1, JDK 17.** Les tests de [sélection](../../tools/android/tests/PlayerAudioProfileCheck.java), de [file](../../tools/android/tests/PlayerAudioCheck.java) et de [commandes](../../tools/android/tests/PlayerOptionsCheck.java) réussissent. Les sources Java du lecteur compilent avec l’API 36. La bibliothèque du lecteur est un ELF64 AArch64 construit avec le NDK r27c pour Android API 26. Aucun APK produit.

## AUDIO-006

Les 19 tests du [mélangeur](../../crates/sky-nds/src/sound/tests.rs) et les 16 tests du pont Rust passent dans les deux profils de compilation. Le contrôle supplémentaire suit le cumul et la taille de chaque bloc de deux mélanges actifs pendant exactement 33 513 982 cycles. Chaque trame complète fournit 802 ou 803 paires, le dernier bloc partiel termine les 48 000 paires attendues sans phase résiduelle en Enhanced et Enhanced+. Le test historique vérifie 32 768 paires en Original. Les neuf bascules entre profils préservent les voix. La file Java absorbe les 1 643 paires en retard sans perte et signale les 143 paires excédentaires dans le cas saturé d’[EXP-0044](EXP-0044-audio-queue.md).

Sur 60 trames optimisées avec seize canaux décalés, le temps par trame vaut 0,367 ms en Original, 0,412 ms en Enhanced et 0,403 ms en Enhanced+. Un seul passage, machine partagée. Les 32 863 et 48 139 paires produites sur ces 60 trames ne correspondent pas à une seconde exacte. Ces mesures ne couvrent ni l’écoute ni la latence. Les hypothèses de filtrage restent celles d’[EXP-0076](EXP-0076-audio.md).

## UI-004

Le test Java couvre les combinaisons dans les deux ordres, les clics isolés, les bornes tactiles, les flèches et les actions de validation et d’annulation. Le rendu comparé à la maquette et la vérification d’installation d’[EXP-0081](EXP-0081-options.md) concernent la version 0.3.0. Depuis, le libellé et l’aide du relief ont changé. Le présent contrôle ne remplace pas une nouvelle comparaison visuelle de la 0.3.4 ni les essais en session sur la Thor. Aucune modification de l’interface.

## Reproduction

```powershell
cargo test --locked --offline --release -p sky-nds --lib sound::tests -- --nocapture --test-threads=1
cargo test --locked --offline --release -p sky-player --lib
. ./tools/android/common.ps1
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER = Join-Path $llvm 'clang.exe'
$env:CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS += ' -C link-arg=--target=aarch64-linux-android26'
cargo build --offline --locked --release --target aarch64-linux-android -p sky-player
& "$llvm/llvm-readelf.exe" -h "$releaseDir/libsky_player.so"
$src = @(Get-ChildItem apps/android-player/src/*.java | ForEach-Object FullName)
$dest = 'target/m01-review'
$tests = 'PlayerAudioProfileCheck','PlayerAudioCheck','PlayerOptionsCheck'
Invoke-SkyCommand "$jdk/javac.exe" (@('-Xlint:all','-Werror','-encoding','UTF-8','-source','8','-target','8','-bootclasspath',"$androidJar;$buildTools/core-lambda-stubs.jar",'-d',$dest) + $src)
Invoke-SkyCommand "$jdk/javac.exe" (@('--release','8','-encoding','UTF-8','-Xlint:all','-Werror','-cp',"$dest;$androidJar",'-d',$dest) + ($tests | ForEach-Object {"tools/android/tests/$_.java"}))
foreach ($test in $tests) {Invoke-SkyCommand "$jdk/java.exe" @('-cp',"$dest;$androidJar","org.skyfoundation.player.$test")}
```

Répéter les deux premières commandes sans `--release` pour les tests de développement. Thor non connectée à cette reprise. Les essais synthétiques n’utilisent aucune donnée privée ni le haut-parleur.
