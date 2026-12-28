# AUDIO-002 · Rappel silencieux natif

**VERIFIED sur PC et compilé pour Android · 28 décembre 2026.** Les vingt transitions synthétiques et les vingt rappels périmés passent sur Windows. Les trois exécutables Android sont prêts. **Mesure physique en attente** d’un appareil disponible à l’accueil éveillé. Aucun chiffre de latence ou de rupture du pilote n’est déduit des tests PC.

## Choix de la sonde

Le format de comparaison est une sortie partagée à 48 000 Hz, deux canaux flottants entrelacés, tampon demandé de deux rafales et rappel sans durée imposée. L’[étude des adaptateurs](../research/ANDROID.md#entrées-et-audio) détaille les versions et les contextes requis.

| Candidat | Réglage comparable et limite |
|---|---|
| CPAL 0.18.2 | Sortie stéréo flottante, option `realtime` pour la faible latence. La gestion Android requiert un contexte Java initialisé. Le processus autonome ne fournit pas cette JVM. L’usage jeu et la taille finale du tampon resteraient à vérifier. |
| [Oboe 1.11.2](https://github.com/google/oboe/blob/a36d098e379bf09ed1d36611da76706a1e6dc43c/src/common/AudioStreamBuilder.cpp) | Même format et usage jeu, politique de deux rafales en faible latence. Il faudrait lier une bibliothèque supplémentaire et contrôler le moteur réellement sélectionné. |
| [AAudio](https://developer.android.com/ndk/guides/audio/aaudio/aaudio) du NDK r27c | Témoin autonome, API 28 minimum pour l’usage jeu. Le [réglage à deux rafales](https://developer.android.com/games/sdk/oboe/low-latency-audio) est demandé après ouverture. Les attributs obtenus sont lus directement. |

Seul AAudio est construit ici. La comparaison CPAL et Oboe reste documentaire. Aucun choix de fournisseur pour le lecteur ne découle de cet essai. Aucun accès micro, changement de volume, demande de focus Android, installation d’application ou contenu sonore.

## Contrat et incidents

Le [programme autonome](../../experiments/audio-probe/native/silent.cpp) est distinct du cœur Rust. Le fil de contrôle possède seul le constructeur et le flux. Le pilote prête le tampon au rappel pendant l’appel. Le format est contrôlé avant démarrage. Le rappel remplit toujours de zéros les trames valides, y compris si la génération est fermée. Il ne conserve ni tampon ni pointeur de flux. Pas d’allocation, attente, verrou, E/S, appel Java ou fermeture dans les rappels. Fonctions `noexcept`, exceptions désactivées côté Android.

Les 21 contextes sont statiques, sans destructeur actif et jamais réutilisés. Un rappel tardif, y compris une erreur livrée après fermeture, ne peut atteindre que sa propre génération. Le pilote signale l’erreur par un compteur atomique et ferme l’admission des marqueurs. Le fil de contrôle demande seul l’arrêt et la fermeture. Une erreur réelle invalide la campagne et exige un nouvel essai. Les erreurs des anciennes générations sont relues avant le bilan.

Les marqueurs de silence identiques sont représentés par une profondeur atomique, plafonnée à 960 trames comme dans [EXP-0010](EXP-0010-audio.md). Le producteur complète la file toutes les millisecondes vers deux rafales. Une opération atomique terminale remplace la profondeur par une valeur réservée et compte le reliquat écarté. Une publication concurrente ne peut rouvrir cette file. En cas de conflit avec le remplissage, le rappel renonce sans boucle et compte le manque. La file ne transporte aucun échantillon de jeu.

## Reproduction locale

Windows x64, MSVC 14.52, Rust 1.100.1 et NDK 27.2.12479018. Le [script](../../tools/android/silent-audio.ps1) exécute le même corps de rappel sous Windows avec des tableaux de contrôle puis lie un exécutable Android. Il ne communique avec aucun appareil.

```powershell
cargo test --locked --release -p audio-probe
cargo run --locked --release -p audio-probe
pwsh -NoProfile -File tools/android/silent-audio.ps1
pwsh -NoProfile -File tools/android/silent-audio.ps1 -Abi armeabi-v7a
pwsh -NoProfile -File tools/android/silent-audio.ps1 -Abi x86_64
```

- Les six tests Rust passent. Le modèle régulé avec rejet des générations anciennes retrouve sur vingt retours un premier lot frais en 4 ms simulées au maximum, zéro marqueur ancien livré, zéro dette finale et 1 440 marqueurs manquants au total.
- Le contrôle natif vérifie les bornes du tampon, les rafales de 1, 96, 192, 240, 960 et 1 200 trames, les entrées invalides et le silence intégral. Le manque forcé vaut 240 trames sur la dernière demande. Chaque transition retire 768 marqueurs et refuse le rappel tardif de l’ancienne génération en laissant les 960 nouveaux disponibles. Trente répétitions du test concurrent de fermeture et de remplissage passent.
- `target/android/silent-audio` est un ELF AArch64. `target/android/silent-audio-v7a` est un ELF ARM. Le binaire `silent-audio-x86_64` est réservé aux essais sur appareil virtuel. Les dépendances dynamiques sont exclusivement `libaaudio.so`, `libm.so`, `libdl.so` et `libc.so`.

## Mesure sur appareil à compléter

Appliquer le [contrôle de disponibilité](../TESTING.md#thor-physique) juste avant l’essai. Utiliser uniquement une cible autorisée au repos, à l’accueil éveillé, sans lecture audio en cours. Vérifier API, ABI et taille de page. Garder l’écran dans son état naturel. Ne pas interrompre une session. La commande suivante suppose `$serial` explicitement choisi et une ABI ARM64. Pour ARM 32 bits, employer le fichier suffixé `-v7a`.

```powershell
. ./tools/android/common.ps1
$remote = '/data/local/tmp/sky-silence-' + [guid]::NewGuid().ToString('N')
try {
    Invoke-SkyCommand $adb @('-s',$serial,'push',"$target/android/silent-audio",$remote)
    Invoke-SkyCommand $adb @('-s',$serial,'shell','chmod','700',$remote)
    Invoke-SkyCommand $adb @('-s',$serial,'shell',$remote,'--silence-60s')
} finally {
    Invoke-SkyCommand $adb @('-s',$serial,'shell','rm','-f',$remote)
}
```

Le contrôle nominal dure 60 secondes à partir du premier lot frais. Vingt réouvertures de 250 ms suivent. Les motifs de fermeture injectés alternent perte de focus (1), déconnexion (2) et redémarrage (3). La fin vaut 4, une erreur réelle vaut 5. Les flux sont réellement fermés puis renégociés. Les notifications injectées ne valident ni le service de focus Java ni un débranchement physique. Une absence de progression de deux secondes ou un dernier rappel trop ancien empêche le succès.

Conserver les attributs, tailles, indicateurs de refus, codes d’erreur et compteurs de chaque génération. `xrun_before` et `xrun_after` proviennent du pilote. Une valeur négative indique une donnée indisponible. `short` compte les marqueurs manquants de la file synthétique. `first_ns` part de la demande de démarrage et `reopen_us` inclut la nouvelle ouverture. Ces délais comprennent davantage de travail que les 4 ms simulées d’EXP-0010. Le coût du corps de rappel est mesuré avant mise à jour de l’histogramme. Les percentiles sont des bornes supérieures par puissances de deux en microsecondes. La valeur 4 294 967 295 désigne une classe ouverte ou une première mesure absente. La fin `complete=1` confirme le protocole exécuté, indépendamment des éventuelles ruptures ou concessions signalées. La latence acoustique et la tenue prolongée restent inconnues.
