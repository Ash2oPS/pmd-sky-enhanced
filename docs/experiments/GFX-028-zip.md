# GFX-028 · Installer un ZIP depuis la pause

**Windows et Android · 30 décembre 2026.** La maquette approuvée conserve les cadres du jeu, les deux réglages et les crédits. L’installation concerne les visuels de l’appareil, indépendamment de la partie choisie.

## Parcours

1. Dans le jeu, ouvrir **Options Enhanced → Visuels Pokémon** avec **L3 + R3**, ou **F1** sur Windows.
2. **Ouvrir PMD Collab** ouvre le [dépôt du projet](https://github.com/PMDCollab/SpriteCollab) dans le navigateur. Utiliser **Code → Download ZIP** sur [GitHub](https://docs.github.com/fr/repositories/working-with-files/using-files/downloading-source-code-archives). Avec une archive déjà présente sur l’appareil, passer directement à l’étape suivante.
3. Revenir au jeu et choisir **Installer le ZIP**. Sélectionner l’archive complète dans les téléchargements. Inutile de la décompresser, de la renommer ou de préparer un fichier sur PC. Le jeu ne choisit aucun fichier à la place du joueur.
4. **B** laisse le traitement continuer pendant la partie. **Voir l’installation** retrouve la progression. Pour arrêter, choisir **Annuler l’installation**. Le pack précédent reste disponible en cas d’annulation ou de refus.
5. Le jeu active les catégories présentes dès que l’installation est vérifiée. **Terminer** valide le retour. Les réglages **Portraits** et **Sprites** restent indépendants. Choisir **Origine** pour désactiver une catégorie sans effacer le pack. Les contributions retenues se trouvent dans **Crédits des artistes**.

**X**, **F4** sous Windows ou le bouton tactile **Autre pack** donnent accès à l’[ancien parcours](GFX-026-visuels.md) des fichiers `.skypack` et `.skysource`, avec les réglages et la recherche de mises à jour. Pour une nouvelle version d’une archive ZIP, choisir à nouveau le fichier voulu. L’import du ZIP ne nécessite aucune requête réseau.

## Préparation et protection des données

Les deux lecteurs utilisent le [même importateur Rust](../../crates/sky-art/src/archive.rs). Le navigateur reçoit une adresse constante, sans données de partie. Le [sélecteur Android](../../apps/android-player/src/PlayerPackSource.java) utilise le [sélecteur de documents](https://developer.android.com/training/data-storage/shared/documents), avec un accès en lecture au document choisi. Le moteur duplique son descripteur avant la fermeture du sélecteur. Le [sélecteur Windows](../../apps/desktop-player/src/win/visuals.rs) demande un fichier local et propose le dossier de téléchargement du système.

Le [lecteur ZIP et ZIP64](../../crates/sky-art/src/archive/reader.rs) parcourt le répertoire central par blocs. Les archives avec un dossier racine unique et celles où `tracker.json` est à la racine sont reconnues. Les chemins servent de clés de lecture. Aucun nom de fichier issu de l’archive n’est utilisé pour créer un fichier sur l’appareil. Les liens, chemins ambigus, sections chiffrées, entrées sélectionnées en double et erreurs d’intégrité provoquent un refus. Le lecteur accepte les membres stockés ou compressés avec Deflate. Il contrôle la taille décompressée et le CRC de chaque membre lu. Les fournisseurs non repositionnables passent par un fichier temporaire privé.

Les bornes suivent la [structure publiée du ZIP](https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT). La [lecture à la demande](https://docs.rs/flate2/latest/flate2/bufread/struct.DeflateDecoder.html) évite de décompresser des formes dont le jeu n’a pas besoin. Le lecteur limite l’archive et le cumul des lectures décompressées à 4 Gio chacun, le répertoire à 256 Mio et deux millions d’entrées, l’index retenu à 400 000 fichiers. Un flux sans accès direct peut demander une copie temporaire de la taille de l’archive. Prévoir aussi de la place pour les visuels convertis et les générations précédentes.

Le [catalogue](../../crates/sky-art/src/archive/catalog.rs) associe numéro national et forme. Les [convertisseurs](../../crates/sky-art/src/archive/convert.rs) reprennent la priorité Alternate, AltColor, classique. Ils traitent une forme à la fois, sans mélanger les directions d’une animation. Ils lisent les portraits 40 × 40, les planches PNG, les durées, les ancres et les renvois directs du [format SpriteCollab](https://wiki.pmdo.pmdcollab.org/Tutorial:PMD_Sprite_Format). Le lecteur utilise les groupes 0, 1, 4, 6 et 7. Sans indice explicite, quatre noms standard peuvent fournir une action libre. Le groupe 4 reste propre à chaque espèce.

Un format d’image non pris en charge dans une variante peut laisser la priorité à une autre variante créditée. Le panneau signale l’installation partielle. Une catégorie entièrement invalide ne remplace pas un pack fonctionnel. Les dessins manquants conservent les replis du jeu. Les [crédits](../../crates/sky-art/src/archive/credits.rs) gardent localement le texte des dossiers retenus et isolent les pseudonymes publics pour l’affichage. L’importateur n’envoie ni contacts ni identifiants.

Le [stockage](../../crates/sky-art/src/store.rs) vérifie les quatre flux produits avant de publier en une seule opération la génération et les options du ZIP. Le lecteur peut charger jusqu’à 552 × 40 expressions et 512 Mio de poses converties localement. Les limites des paquets téléchargeables restent distinctes. Les générations précédentes restent disponibles. La cartouche et le stockage des parties ne participent pas à la conversion.

## Vérifications

- **Maquette.** Quatre états comparés côte à côte à 1 240 × 1 080 sur chaque lecteur, ouverture du lien, choix du ZIP, installation à 64 % et succès. Zéro pixel différent sur 1 339 200 par écran pour Windows et le banc Android API 35. L’échec et l’installation partielle ont aussi été contrôlés.
- **Parcours.** Dans le [lecteur Windows](../../apps/desktop-player/src/session/options/visuals/tests/zip.rs), les tests remplacent seulement l’ouverture du navigateur et le sélecteur système. Le vrai gestionnaire installe les fichiers de contrôle, actualise le jeu et les retrouve après fermeture. Les 36 [contrôles Android](../../tools/android/tests/VisualOptionsCheck.java) sur hôte couvrent notamment les commandes, le retour du navigateur, les changements d’activité et l’annulation du choix. Le pont JNI a conservé le fichier sélectionné après la fermeture du sélecteur. Les tests simulent l’ouverture des applications externes.
- **Conversion.** Les quatre portraits, 20 animations et 320 poses de contrôle concordent octet par octet avec les deux convertisseurs Java. Les tests de variante, de MIME générique, de descripteur non repositionnable, de troncature, de chemin invalide, d’intégrité et d’annulation conservent les données précédentes.
- **Volume.** Sur PC, une archive ZIP64 synthétique de 1 095 017 034 octets et 350 005 entrées comporte une grande zone inutile. L’essai mesure l’indexation sélective. Un autre jeu de données synthétiques couvre 507 formes et 187 265 532 octets d’animations après conversion. La réouverture contrôle le retour des deux catégories actives. Ces contrôles ne prédisent ni la durée sur la Thor ni la compatibilité de chaque dessin de l’archive personnelle.

L’essai par flux a d’abord révélé qu’un tube Windows peut annoncer sa taille et accepter un repositionnement fictif. Le test vérifie maintenant que le curseur avance réellement. Les octets déjà lus sont conservés si le fournisseur n’autorise pas l’accès direct. Les 24 contrôles ciblés du filtre `archive::` passent en release. Les dépendances de conversion ont été résolues depuis le registre Cargo verrouillé et contrôlées par le [générateur d’avis](../../tools/release/notices.ps1).

**Compilation et contrôles.** Le lecteur Windows et l’APK ARM64 sont construits avec le verrou Cargo. Le certificat v2/v3 est identique à celui du lecteur existant. Les commandes `cargo xtask validate --android` et `cargo xtask test --release` donnent chacune 1 162 réussites, zéro échec et 138 essais sur demande. Les 24 contrôles ciblés du filtre `archive::` incluent les archives de laboratoire. L’APK contient les deux nouvelles commandes et le lien du dépôt.

**VERIFIED sur la Thor · mise à jour uniquement.** Le 30 décembre 2026, Sky Player 0.1.0, code 17, a été reconstruit depuis le commit `1be7921` puis installé sur le paquet existant, les deux écrans à l’accueil et le jeu fermé. Le certificat était identique. L’empreinte du binaire installé correspond à l’APK signé. La cartouche et tous les fichiers de progression ont conservé leurs empreintes. L’installation n’a ouvert ni le jeu, ni le navigateur, ni le sélecteur. Aucun visuel n’a été importé sur la console.

### Reproduire sur le poste préparé

La [préparation](../BUILD.md) fournit la chaîne Rust. Les contrôles privés utilisent seulement la cartouche de référence et des formes géométriques de laboratoire. Préparer `SKY_FAMILIES_SOURCE` et `SKY_ZIP_SOURCE` avec le dossier de la paire vérifiée, `SKY_ZIP_MARKERS` et `SKY_ZIP_FIXTURE` avec le ZIP de points de test à une racine, `SKY_ZIP_VISUALS` et `SKY_ZIP_SCRATCH` avec des chemins neufs dans `target`. Le contrôle JNI attend aussi une racine d’application de laboratoire sous `target` dans `SKY_ANDROID_TEST_ROOT`. Les maquettes locales restent dans le dossier privé. Le [générateur de marqueurs](GFX-020-equipe.md) produit `target/team-fixture`. La commande ci-dessous archive ce dossier de contrôle. Le nom de la racine est libre. Les essais ZIP64 simulent également le préfixe `SpriteCollab-master/`.

```powershell
$null = New-Item -ItemType Directory -Force target/zip-qa
if (!(Test-Path target/zip-qa/marker.zip)) {
    Compress-Archive -LiteralPath target/team-fixture -DestinationPath target/zip-qa/marker.zip
}
$env:SKY_ZIP_MARKERS = (Resolve-Path target/zip-qa/marker.zip).Path
$env:SKY_ZIP_FIXTURE = $env:SKY_ZIP_MARKERS
cargo test --locked --offline --release -p sky-art --lib archive:: -- --include-ignored
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop session::options::visuals::tests::zip:: -- --include-ignored --test-threads=1
cargo test --locked --offline -p sky-player --lib visuals:: -- --include-ignored --test-threads=1
./tools/android/tests/options-host.ps1 -CompareZip
```

Le joueur a réservé le premier import de son archive sur la console. Les essais automatiques n’ouvrent pas son fichier, ne téléchargent pas de dessins et n’installent aucun pack dans ses parties.
