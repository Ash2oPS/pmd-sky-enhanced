# Sky Player sur la Thor

## ANDROID-005 · Une seule application

**30 décembre 2026.** Les [deux constructions](../../tools/android/build.ps1) utilisent le même nom **Sky Player**, le même certificat et le même identifiant Android `org.skyfoundation.player.preview`. Le suffixe et l’alias de signature `preview` sont conservés pour permettre la mise à jour en place. Le programme Android et son installateur utilisent la [même configuration](../../tools/android/release.ps1). Le laboratoire sans icône reste indépendant.

**VERIFIED.** Les manifestes compilés des versions locales et de publication portent le même nom et la même identité. La publication désactive le débogage. Les essais de paquet et de publication simulée passent. Le service de maintenance cible le même dossier privé et reste exclu de l’APK.

Sur la Thor, mise à jour en place du code 17 sans ouverture du jeu. Avant de retirer le paquet historique `org.skyfoundation.player`, contrôle du binaire installé, des signatures, des images de sauvegarde et de leurs métadonnées. Une archive locale privée conserve aussi les anciens essais, le pack de portraits et ses crédits. Après la désinstallation demandée, Android ne liste qu’un seul Sky Player. La résolution du lanceur pointe vers l’activité d’entrée prévue. Toutes les générations de la partie principale concordent avec les copies vérifiées. L’essai des commandes physiques en jeu reste à faire.

## Historique de la variante isolée

## Preview 0.4.1-local · Code 16

Le 30 décembre 2026, le [gestionnaire de visuels](GFX-026-visuels.md) ajoute une action de téléchargement à la pause. La seule permission du lecteur est `android.permission.INTERNET`. L’import de cartouche reste local, le démarrage et le jeu restent possibles hors ligne. La construction [vérifie](../../tools/android/build.ps1) les permissions compilées, l’interdiction du trafic en clair et la présence du point d’entrée JNI des visuels. Le diagnostic Android reste sans permission réseau.

**VERIFIED, poste Windows x64, API 36, minimum 26.** Les sept entrées de l’APK ARM64 excluent cartouche, pack et sauvegarde. Les signatures v2 et v3, le certificat précédent, les alignements à 16 Kio et le contrôle de version passent. Les six comparaisons de l’import et les quatre vues des options ont tourné sur hôte. Aucun déploiement sur Thor. Contrôler le sélecteur de fichiers, la reprise et la mémoire physique séparément.

## Preview 0.4.0-local · Code 15

Le 30 décembre 2026, le paquet ARM64 du lecteur réunit le [temps réel](QOL-005-temps-reel.md), la [sélection des sauvegardes](SLOT-005-selection.md), les [capacités rapides](QOL-004-losange.md) et les changements précédents. L’identité reste `org.skyfoundation.player.preview`. Le script de vérification accepte les anciens couples nom et numéro déjà connus, ainsi que le code 15 avec le nom 0.4.0-local. Le contrôle automatique rejette un nom contradictoire et le code 16.

Clippy ARM64 strict, Java 8 avec JDK 17, DEX API 26 minimum, cible 36. Les sept entrées du paquet ne contiennent ni jeu ni progression. Aucune permission déclarée. Signatures v2 et v3, alignement ELF et ZIP à 16 Kio vérifiés. Le certificat correspond à l’APK 0.3.9 local, conservé séparément. Les deux contrôles hors écran des trois états d’import passent avec le numéro de version actualisé. Aucune installation ni manipulation de la Thor pendant cet essai.

## Preview 0.3.9-local · Code 14

Le 29 décembre 2026, la construction ARM64 du [lecteur](../../apps/android-player/AndroidManifest.xml) intègre les [contours de lumière](EXP-0104-contours.md), les [bassins animés](EXP-0105-bassins.md) et la prise en charge des [portraits et animations d’équipe](GFX-020-equipe.md). Les dessins des formes supplémentaires restent externes.

Le paquet `org.skyfoundation.player.preview` cible l’API 36 avec un minimum de 26. Les sept entrées de l’APK signé excluent toute cartouche et toute sauvegarde. Aucune permission demandée. Les signatures v2 et v3, l’alignement ELF et ZIP à 16 Kio et Clippy ARM64 passent. Le [contrôle de déploiement](../../tools/android/tests/player-package.ps1) accepte les versions 0.3.5 à 0.3.9 avec leurs codes respectifs et refuse les incohérences ainsi que le code 15.

Sur Windows, `cargo xtask validate` et `cargo xtask test --release` donnent chacun 878 réussites et 35 tests ignorés. Les deux tests de [rendu de l’import](M06-paint.md) passent avec la bibliothèque Kotlin 2.2.10 du cache local, la 2.2.20 étant absente. La substitution est limitée à cette exécution sur PC. Par rapport à la 0.3.8, les trois états diffèrent uniquement sur le dernier chiffre en bas à droite, sur 200 pixels en 1 920 × 1 080 et 66 en 960 × 540.

Le certificat de l’APK correspond à celui de la Preview 0.3.8 lue sur la Thor. Le [script de déploiement](../../tools/android/player.ps1) exige l’accueil éveillé. En veille, les vérifications sont restées en lecture seule. La mise à jour et les essais en jeu restent à faire.

## Preview 0.3.8-local · Code 13

Nouvelle construction ARM64 du 28 décembre 2026 pour la Thor. Les fonctions de jeu et le certificat de la 0.3.7 sont conservés. Le numéro affiché provient du manifeste. Le contrôle de déploiement accepte les couples de version des codes 10 à 13 et refuse un nom contradictoire ou une rétrogradation. Le paquet conserve sa propre identité `org.skyfoundation.player.preview`, indépendante de `org.skyfoundation.player`.

Le contrôle ZIP, les signatures v2 et v3, l’alignement à 16 Kio et la liste des sept entrées du paquet passent. La construction ne contient ni cartouche ni sauvegarde et ne demande aucune permission. Les six contrôles visuels de l’import ne diffèrent de la 0.3.7 que sur le dernier chiffre du numéro de version. Les résultats d'installation sur appareil sont consignés dans [l'état du projet](../PROJECT_STATUS.md).

### Installation vérifiée sur AYN Thor

Le 28 décembre 2026, la console autorisée était à l’accueil, écran allumé. Android API 33, ABI principale ARM64, pages de 4 096 octets, utilisateur principal. Le lecteur existant était présent et Preview absente. La commande de [déploiement](../../tools/android/player.ps1) a installé le paquet Preview avec interdiction de remplacement, vérifié l’APK sur l’appareil, puis envoyé la cartouche séparément dans le répertoire privé vide. L’empreinte de l’APK installé concorde avec le fichier signé. La ROM de 128 Mio et son fichier d’identité correspondent à l’entrée locale contrôlée.

L’APK du lecteur principal et les 31 fichiers de ses profils conservent leurs empreintes. La nouvelle application ne partage pas les sauvegardes de l’ancienne. Aucun profil n’a été importé, sélectionné ou remplacé. L’installation ne lance pas le jeu. Le sélecteur système, les sorties sonores et les deux écrans en situation de jeu restent à tester.

## Preview 0.3.7-local · Code 12

Cette mise à jour intègre la [gestion des déconnexions de manettes](M06-controller.md) et la [reprise après perte de sortie audio](M06-focus.md). Le [menu de pause](M00-options-paint.md) concorde avec les quatre vues approuvées. Le paquet isolé ARM64 est signé avec le même certificat que la version 0.3.6. Les signatures v2 et v3 et l’alignement ZIP à 16 Kio sont vérifiés. La cible reste l’API 36 avec un minimum de 26. Aucun fichier de jeu, aucune partie, aucune permission déclarée.

Le contrôle simulé du déploiement reconnaît les couples valides des codes 10, 11 et 12, refuse un nom de version contradictoire et interdit toute rétrogradation. Le déploiement d’une première installation reste distinct d’une mise à jour avec conservation des données.

Les 56 tests JVM API 35 passent sur PC, dont les tests d’import, les gestes sur les deux panneaux, les commandes, les options, le son et les comparaisons visuelles. Les contrôles autonomes Java et PowerShell passent également. La Thor est absente. Aucun déploiement n’a été réalisé.

## Preview 0.3.6-local · Code 11

Cette [mise à jour](../../apps/android-player/AndroidManifest.xml) corrige les [gestes périmés des deux panneaux](M06-displays-host.md) et les [commandes du menu après perte de focus](M00-options-host.md). Sur Windows, la construction ARM64 et les vérifications du paquet passent. La signature est identique à celle de la Preview 0.3.5. Les schémas v2 et v3 passent avec un seul signataire, le ZIP est aligné à 16 Kio. Le paquet conserve sa propre identité, sans permission ni donnée de partie. Le déploiement refuse un code supérieur à 11 et les couples incohérents de nom et de code pour 10 et 11.

Les dix essais d’import, les treize essais d’activité du menu et les sept contrôles d’affichage ou de contact passent sur hôte API 35. Les six comparaisons de rendu du sélecteur ont été examinées aux deux tailles. La 0.3.6 n’a pas été installée sur la Thor lors de cette campagne.

## Preview 0.3.5-local · Code 10

**But initial.** Installer une version de test avec son propre stockage lorsque la paire de signature initiale était absente. Les deux identités ci-dessous décrivent cette ancienne configuration. Le laboratoire conserve sa commande et sa signature. Aucun accès à une sauvegarde de la version principale n’est nécessaire à la variante.

| Variante | Paquet Android | Fichier sous `target/android` | Alias local |
|---|---|---|---|
| Lecteur | `org.skyfoundation.player` | `sky-player.apk` | `player` |
| Sky Player Preview | `org.skyfoundation.player.preview` | `sky-player-preview.apk` | `preview` |

Les deux variantes du lecteur utilisent la version 0.3.5-local, code 10. Seuls l’identifiant du paquet et le libellé changent dans le manifeste temporaire. Le code Java et les symboles JNI gardent le préfixe d’origine. Le point d’entrée public est `org.skyfoundation.player.ImportActivity`. L’activité de jeu reste interne.

Les fichiers de signature de test sont `private/android/preview-debug.keystore` et `private/android/preview-local.password`. Les conserver ensemble hors Git. Une première construction de cette variante peut créer la paire. La paire principale manquante ou une paire partielle provoque un refus. Le script ne régénère aucune clé principale.

## Utilisation actuelle

Exécuter depuis la racine dans PowerShell 7 avec le [poste Android préparé](../BUILD.md). Les commandes de construction et d’essai nécessitent une demande explicite. Fournir dans `$serial` uniquement la Thor autorisée. Attendre l’accueil éveillé et la disponibilité des deux écrans. Ne réveiller ni fermer aucune application.

```powershell
pwsh -NoProfile -File tools/android/tests/player-package.ps1
$env:PATH = "$PWD\target\android-tools\bin;$env:PATH"
& ./tools/android/build.ps1 -BuildPlayer
& ./tools/android/player.ps1 -Serial $serial -Install
& ./tools/android/player.ps1 -Serial $serial -Run
```

Le [déploiement](../../tools/android/player.ps1) exige le modèle AYN Thor et l’utilisateur Android principal. Le premier envoi interdit le remplacement avec [`-R` du gestionnaire Android](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/services/core/java/com/android/server/pm/PackageManagerShellCommand.java). En cas de paquet déjà présent, le script vérifie la base installée, la version, les utilisateurs actifs et le certificat par [apksigner](https://developer.android.com/tools/apksigner). Un écart de signature, une rétrogradation, plusieurs bases ou une identité incertaine bloquent la mise à jour. Le script ne demande ni désinstallation ni effacement des données. Il compare le SHA-256 du paquet installé à celui du fichier local.

Un import interrompu, une paire incomplète, une identité divergente ou deux emplacements concurrents empêchent le provisionnement et la mise à jour. Une cartouche déjà importée sous `files/cartridge` ne provoque aucune écriture à la racine. Les sélecteurs d’essai et de partie principale acceptent les deux dispositions après contrôle. Toute commande vise uniquement le bac à sable du paquet sélectionné.

**Contrôle hors appareil.** Les [tests avec réponses simulées](../../tools/android/tests/player-package.ps1) vérifient le manifeste temporaire, les deux dispositions, les refus et les deux modes d’installation. Ils n’appellent ni ADB ni l’outil de signature.

**VERIFIED, Windows x64, 28 décembre 2026.** La variante Preview a été assemblée en release avec Rust 1.100.1, cargo-ndk 4.1.2, NDK r27c, JDK 17 et SDK 36. API minimale 26, cible 36. L’archive indique ARM64, version 0.3.5-local, code 10. Les signatures v2 et v3 passent avec un seul signataire. Les segments ELF et l’alignement ZIP passent le contrôle à 16 Kio. Le libellé littéral est contrôlé dans le manifeste compilé car le résumé de l’outil de paquetage le laisse vide. Aucun fichier de jeu, aucune sauvegarde et aucune permission déclarée.

L’[activité d’import](M06-flow.md) et le [rendu des trois états](M06-paint.md) ont été testés sur hôte. La Thor n’était pas connectée. Installation, sélecteur de documents sur console, reprise hors ligne, latence, mémoire et utilisation des deux panneaux restent à qualifier. Ne pas substituer un autre appareil. La version installée antérieurement et ses fichiers restent indépendants de Preview.
