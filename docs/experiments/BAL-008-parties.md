# BAL-008 · Jouer avec les nouvelles espèces dans une partie existante

**30 décembre 2026 · édition européenne C2SP révision 0.** [Guide des rencontres et du questionnaire](../features/FAMILLES.md). [Essais de conception et de combat](BAL-005-familles.md).

## Démarrage

Les lecteurs [Windows](../../apps/desktop-player/src/session.rs) et [Android](../../apps/android-player/src/lib.rs) contrôlent la cartouche puis préparent systématiquement [les quinze formes](../../crates/sky-nds/src/families.rs) avant la sélection de partie. Le laboratoire peut encore lire les tables brutes pour les comparaisons. Aucun bouton, raccourci, fichier témoin ni paramètre ne conditionne les nouvelles espèces.

La sauvegarde garde son format et ses identifiants. Le lecteur garde la même empreinte de cartouche, les mêmes verrous et les mêmes dossiers. La première version expérimentale créait un autre contexte, ce qui masquait les anciennes parties. Ce détour a été supprimé. Aucune sauvegarde n’est déplacée, réinitialisée ou réécrite à l’ouverture. Une source étrangère reste refusée. Le questionnaire se présente au commencement d’une aventure. Une partie déjà engagée conserve ses personnages et peut recruter les nouvelles espèces aux étages éligibles.

## Étages en cours

Une ancienne sauvegarde automatique du Mont Hérissé 9 a révélé un décalage. Le jeu enregistre les numéros des lignes choisies. Insérer une espèce dans l’ordre des poids pouvait remplacer un occupant antérieur par Rocabot lors du chargement. Les [numéros enregistrés](../../crates/sky-nds/src/families/encounters/indices.rs) restent désormais ceux du jeu d’origine. Les nouvelles lignes reçoivent les numéros libres suivants. Le lecteur ne traduit ces numéros que pendant la reconstruction de la liste de rencontres. Il ne modifie aucun fichier de progression pour ce faire.

Les [tests de compatibilité](../../crates/sky-nds/src/machine/tests/families/legacy.rs) utilisent uniquement des emplacements temporaires et des références de laboratoire. L’essai du Mont Hérissé sélectionne l’étage et l’avancement à un escalier. Les sauvegardes sont générées et consommées par le programme, sans instantané de machine.

## Contrôles sur le poste

- Les quatre générations du laboratoire, dont une interruption avant et après reprise, se chargent avec le contexte habituel. Le test du dortoir effectue 70 050 trames sur les anciennes tables, garde la sauvegarde manuelle du chapitre 2 puis rejoue 6 400 trames d’une mission. Le lecteur actuel reprend le point automatique à la Guilde puis la manuelle et publie le point suivant. L’équipe, le scénario, la carte, le sac et les fonds concordent.
- Au Mont Hérissé 9, l’ancienne partie retrouve ses neuf lignes de rencontres. Une partie créée avec la mise à jour retrouve ses dix lignes, dont une nouvelle. Le comparateur vérifie aussi les 1 792 cases du terrain, les acteurs, les PV, les PP et l’inventaire. La reprise ne modifie pas les deux sauvegardes automatiques. Dans la Forêt Trompeuse, le recrutement de Brindibou suivi d’une interruption conserve la recrue.
- Le lecteur Windows retrouve l’art de l’équipe dans le répertoire habituel des visuels et les parties dans `private/desktop`. Le [convertisseur](../../tools/art/pack.ps1) produit sur les quatre marqueurs le même pack que le prototype, sans option. Dans le quiz, le repère du héros est présent sur 89 images sur 89. Le sélecteur le conserve sur les deux dispositions.
- Dans le banc Android sous Windows, les deux ouvertures JNI retrouvent l’image d’origine et identifient les quinze formes dans les deux banques. Le parcours de Grenousse et Rocabot concorde avec les 328 paires d’écrans de la référence PC jusqu’à la trame 30 000.
- Le contrôle du paquet confirme les signatures v2 et v3, la continuité avec la clé de la Preview de code 16, la cible ARM64 API 26 minimum et l’alignement à 16 Kio. Les suites `cargo xtask validate --android` et `cargo xtask test --release` ont donné chacune 1 129 succès, aucun échec et 128 essais sur demande après autorisation des liens physiques du laboratoire sur Windows.

La seconde mission de 49 397 trames joue depuis l’ancienne génération sur le lecteur actuel. La nouvelle sauvegarde diffère de la référence historique de deux unités du compteur de fractions de seconde. Les deux copies du compteur et leurs contrôles expliquent les quatre octets différents. Le test exige la même seconde affichée, les deux sommes valides et l’égalité de tous les autres octets. La relecture de cette génération et celle des deux générations antérieures conservent chacune les 131 072 octets exacts. Sur le prologue avec le questionnaire supplémentaire, la nouvelle sauvegarde obtenue par JNI concorde octet par octet avec le témoin PC actualisé.

### Reproduire les reprises

Les [entrées de laboratoire](BAL-005-familles.md) et les [générations historiques](SLOT-005-selection.md) restent privées. Affecter à `SKY_NORMAL_SAVE` et `SKY_SECOND_SAVE` les deux générations normales, à `SKY_CUT_SAVE` et `SKY_LEGACY_SPENT` l’interruption originale et sa version consommée. Utiliser la route de la seconde mission dans `SKY_SECOND_INPUTS`. Toutes les entrées sont des chemins absolus sur le poste de test.

```powershell
cargo test --locked --offline --release -p sky-nds --lib families::legacy:: -- --ignored
cargo test --locked --offline --release -p sky-nds --lib families::encounters:: -- --include-ignored
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop private_family_art_during -- --ignored
cargo test --locked --offline --release -p sky-player --lib normal_player_opens_the_existing_party -- --ignored
```

Le dernier contrôle nécessite une racine d’application de laboratoire sous `target` dans `SKY_ANDROID_TEST_ROOT`, avec une génération de départ et la cartouche importée. Aucun test de cette série n’ouvre le dossier d’une partie personnelle.

## Déploiement

La compilation Windows produit `target/release/sky-desktop.exe`. Le lecteur Android est construit avec `./tools/android/build.ps1 -BuildPlayer` sous l’identité existante `org.skyfoundation.player.preview`. Le code Android 17 et la version 0.1.0 viennent de `release.json`. Le fichier `target/android/sky-player.apk` contient le code du lecteur et ses métadonnées. Il n’embarque ni cartouche, ni sauvegarde, ni dessins tiers.

Le [script de mise à jour](../../tools/android/player.ps1) compare le paquet, le code et le [certificat de signature](https://developer.android.com/studio/publish/app-signing) avant de demander la [réinstallation avec conservation des données](https://developer.android.com/tools/adb). Il attend une console disponible. Le lecteur historique et Preview ont des identifiants d’application distincts. Ne jamais désinstaller l’un pour mettre à jour l’autre. Les dessins des nouvelles formes restent à fournir séparément.

**Contrôle sur la partie existante.** Les [deux applications](M06-preview.md) sont présentes sur la Thor. Les cartouches vérifiées concordent. La progression active appartient au lecteur historique. La clé disponible signe Preview. Le transfert vise uniquement un dossier vide, après comparaison des métadonnées et de chaque image. La reprise sur PC a été jouée dans un emplacement temporaire à partir d’une copie vérifiée de la dernière génération, sans altérer la source. Une fois importées, les parties locales de chaque appareil évoluent indépendamment.

**VERIFIED sur la Thor · installation et stockage.** Android API 33, ARM64. Les deux écrans étaient à l’accueil et les deux applications fermées. Le certificat du paquet Preview installé correspondait à celui de la mise à jour, celui du lecteur historique était différent. La mise à jour de Preview vers le code 17 a réussi. Le nom de version, le paquet et le SHA-256 du binaire installé concordent avec la compilation. Après vérification des deux cartouches, les générations de la partie principale ont été déposées dans un répertoire privé temporaire, avec leurs dates. La publication sans écrasement a précédé la relecture des empreintes de chaque image et de ses métadonnées dans les deux applications. L’ancienne installation était encore présente à ce stade. Le [retrait vérifié](M06-preview.md) a suivi sur demande explicite.

Sur cette console, ouvrir **Sky Player** pour poursuivre la partie avec les nouvelles espèces. Le lecteur Windows utilise une copie indépendante créée dans son dossier vide. Les sauvegardes ne sont pas synchronisées. Aucun démarrage d’activité, contrôle physique des commandes ou essai de cadence sur Thor pendant l’installation.
