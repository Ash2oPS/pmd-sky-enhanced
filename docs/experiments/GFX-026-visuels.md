# GFX-026 · Installer des visuels en pause

**Windows et lecteur Android, 30 décembre 2026.** Les deux lecteurs utilisent [le même gestionnaire](../../crates/sky-art/src/lib.rs). La cartouche reste en lecture seule. La partie ne contient ni adresse ni référence au pack. Le transfert continue après fermeture du panneau et les dessins installés restent disponibles sans connexion.

## Dans le jeu

Pour une archive locale, suivre le [parcours ZIP](GFX-028-zip.md). Les commandes suivantes concernent les packs préparés et les sources HTTPS.

1. Appuyer sur **L3 + R3**, ou sur **F1** sous Windows. Dans **Options Enhanced**, choisir **Visuels Pokémon → Autre pack** avec X, F4 ou le bouton tactile, puis **Télécharger et installer**.
2. Choisir dans le sélecteur système un fichier local `.skypack` ou un fichier `.skysource` fourni par le propriétaire du pack. Ce dernier contient une seule adresse HTTPS directe vers un fichier `.skypack`. Aucun catalogue distant ni dessin n’est livré avec le lecteur.
3. **B** revient à la page précédente. On peut suspendre, reprendre ou annuler un transfert. Après une coupure, **Reprendre** réutilise les octets déjà reçus. Le retour en jeu reste possible. Une première installation laisse les originaux sélectionnés.
4. Régler **Portraits** et **Sprites** séparément avec gauche et droite. Confirmer avec **A** ou **Entrée**. **B** ou **Échap** abandonne les changements de réglage. Revenir aux deux valeurs **Origine** laisse le pack installé.
5. Pour changer la source, sélectionner la ligne de mise à jour et appuyer sur **X**, sur **F4** sous Windows ou toucher l’aide. Pour une adresse déjà choisie, **Rechercher une mise à jour** contrôle l’en-tête et installe une révision différente après validation. Pour un fichier local, choisir le nouveau fichier. Les crédits se lisent par pages de cinq lignes.

| Réglage | Dessin utilisé |
|---|---|
| Portraits · Origine | Le portrait natif reste inchangé. |
| Portraits · Compléter | Conserver chaque expression existante. Chercher dans le pack seulement quand elle manque pour cette forme. |
| Portraits · Pack | Utiliser l’expression correspondante du pack. Si elle manque, conserver le dessin de la cartouche. La pose neutre est réservée aux demandes qui autorisent ce repli. |
| Sprites · Origine | Le personnage garde sa représentation native. |
| Sprites · Pack | Remplacer uniquement la pose identifiée de cette forme. Conserver direction, cadence, ancrage et masques du jeu. |

## Préparer ses fichiers

Fournir au [préparateur hors ligne](../../tools/art/pack.ps1) un répertoire local au format [SpriteCollab](https://github.com/PMDCollab/SpriteCollab). Le lecteur n’aspire pas les ressources d’un dépôt. Le dossier contient les métadonnées `tracker.json`, les dossiers de formes de `portrait` et de `sprite` et leurs `credits.txt`. Utiliser des dessins dont on dispose et conserver leurs conditions d’utilisation. Ne jamais mettre une cartouche, une sauvegarde ou un mot de passe dans le pack.

Depuis le dépôt préparé avec JDK 17 et PowerShell 7.3, affecter à `$source` le chemin du répertoire fourni et choisir un nom neuf.

```powershell
./tools/art/pack.ps1 -Source $source -SetName equipe
```

Le catalogue comprend directement [les quinze formes](../features/FAMILLES.md), y compris les trois branches de Lougaroc. En l’absence du sourire demandé, un portrait neutre de la bonne forme est préféré à un dessin de remplacement. Les portraits des autres espèces suivent les règles précédentes.

Le fichier à ouvrir est `private/visuals-equipe/equipe.skypack`. Utiliser `-Content Portraits` ou `-Content Sprites` pour une seule catégorie. Ajouter `-Modified` pour signaler ses retouches. Si un pack personnel est déjà hébergé, `-UpdateUrl $url` prépare également le descripteur `.skysource`. La commande n’envoie rien. L’adresse doit rester stable, sans identifiant, paramètre, fragment ni redirection. Un simple texte UTF-8 sans marque initiale contenant cette adresse convient aussi.

Le [catalogue](../../tools/art/catalog.ps1) associe chaque variante par son nom et sa forme. Les [portraits](EXP-0065-local-faces.md) sont choisis expression par expression, les [sprites](EXP-0069-local-motion.md) animation par animation. L’ordre est **Alternate, AltColor, classique**, puis le rendu natif en l’absence de correspondance. Les images d’une animation ne sont jamais mélangées entre variantes. Les 21 fiches spéciales du scénario gardent leur apparence habituelle. Le [banc de sélection par place](GFX-020-equipe.md) reste distinct. Un fichier `team.tsv` de laboratoire n’est pas un pack portable.

## Stockage et reprise

Le [format SKYPACK1](../../crates/sky-art/src/package.rs) commence par huit octets de signature et quatre couples longueur `u32` petit-boutiste et empreinte SHA-256 de 32 octets. L’en-tête fait 152 octets. Les quatre flux contigus sont les portraits, leurs crédits, les animations et leurs crédits. Une paire absente a ses deux entrées à zéro. Il faut au moins une paire. Aucun nom de fichier ou code exécutable ne provient du contenu. Le lecteur limite les portraits à 20 000 entrées, les animations à 128 Mio et les crédits à 16 et 64 Mio respectivement.

- La [source distante](../../crates/sky-art/src/network.rs) est interrogée par GET HTTPS seulement à la demande. Le lecteur Android déclare la permission [INTERNET](https://developer.android.com/develop/connectivity/network-ops/connecting). Les fichiers locaux passent par le sélecteur système. Le laboratoire reste sans permission réseau.
- Le [transfert](../../crates/sky-art/src/transfer.rs) écrit dans `visuals/incoming.part` par blocs de 64 Kio. Pour les sources distantes, le lecteur peut reprendre sur demande après fermeture du processus. Il vérifie la plage retournée selon la [RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#section-14) ou, si le serveur renvoie tout le fichier, le même en-tête puis les empreintes des données assemblées.
- Le [stockage](../../crates/sky-art/src/store.rs) vérifie la taille, les empreintes, les crédits, les formes et le décodage avant de publier le pointeur `current` par renommage. L’empreinte détecte une altération. Elle n’authentifie pas l’auteur. Les anciennes générations restent sur disque. Un pack défectueux à l’ouverture laisse les originaux disponibles. Une réinstallation valide peut réparer une génération abîmée sans l’écraser.
- Les fichiers se trouvent dans `private/visuals` sous Windows et `files/visuals` sous Android. Le dossier historique `art` reste lisible. Les réglages de présentation sont mémorisés à part dans `visuals/options`. Les fichiers de crédits intégraux restent à côté des dessins. L’interface montre les noms disponibles.
- Un changement est lu à la frontière d’une image. Les trames inchangées n’ouvrent aucun fichier. Les installations de plus de 1 Mio sont vérifiées sur un fil distinct au démarrage. Les images natives restent affichées pendant ce temps. Le jeu et les sauvegardes ne sont jamais confiés au fil de transfert.

## Contrôles sur hôte

**VERIFIED, Windows x64, rustc 1.100.1, JDK 17, cartouche locale vérifiée.** Tous les dessins additionnels de ces essais sont des marqueurs synthétiques.

- Le [banc de conversion](../../tools/art/PackMotionsCheck.java) produit trois variantes de la même forme. La lecture indépendante retrouve les trois rangs attendus sur trois portraits et trois animations, les 48 poses et les trois contributeurs. Les contrôles Java de limites ont également passé 46 refus pour les portraits et 76 pour les animations. Les liens symboliques conditionnels n’ont pas été exercés par le banc Java.
- Le [serveur HTTPS de test](../../crates/sky-art/src/tests/https.rs) écoute uniquement en boucle locale. Il utilise un certificat temporaire sans modifier le système. Les essais couvrent coupure, reprise à l’octet 500, redémarrage, réponse complète ou partielle, refus d’une révision mélangée, pause, annulation et conservation du pack précédent. Le lecteur rejette aussi une copie dont l’en-tête est intact et les pixels altérés.
- Le [rejeu](../../apps/android-player/src/recruits.rs) confronte 537 formes à cinq expressions. **Compléter** préserve les 780 expressions présentes et comble les 1 905 demandes sans dessin exact. Le parcours natif vérifie 567 images de dialogue, 4 331 poses sur 2 696 images, dont 1 651 hors donjon, puis 1 000 images originales après désactivation. La composition adaptative et les données de relief incluent le repère sur 1 046 trames de ville chacune. Le premier donjon vérifie aussi 1 473 portraits par membre. Les écrans du moteur, l’audio et la sauvegarde native restent identiques.
- Les [tests du lecteur Windows](../../apps/desktop-player/src/session/options/visuals/tests.rs) passent par le panneau en fenêtre masquée. Après installation locale, un repère reste visible sur 128 trames de donjon sur 128. En dialogue, le portrait natif est préservé en mode **Compléter**. Le mode **Pack** change exactement le pixel attendu. Le retour à **Origine** restaure le témoin.
- Les quatre panneaux sont comparés côte à côte à 1 240 × 1 080. Le [dessin Android](../../tools/android/tests/OptionsPaintCheck.java) correspond pixel par pixel aux quatre références. Sur Windows, seuls les réglages fixes spécifiques au lecteur diffèrent dans la première vue. Les trois autres sont identiques. La barre à 64 % représente une progression imposée au banc de rendu. Le téléchargement lui-même est éprouvé séparément.
- Un pack synthétique de 67 126 587 octets bloquait la réouverture pendant 103 ms. Après déplacement de la vérification hors de la boucle, un essai rend la main en 3,8 ms, avec visuels disponibles après 150 ms. Mesure ponctuelle sur PC en activité. Elle ne prédit ni le débit réseau ni le temps sur console.

## Reproduire

Compiler les quatre fichiers Java des [bancs d’import](GFX-020-equipe.md#rejouer-avec-des-points-de-test) dans `$classes`. Choisir un dossier neuf sous `target` pour `$source`, puis des noms de sortie neufs. Le chemin du pack est explicite et ne doit pas désigner un vrai pack de joueur dans le test de rangs.

```powershell
java '-Djava.awt.headless=true' -cp $classes PackMotionsCheck --pack-fixture $source
./tools/art/pack.ps1 -Source $source -SetName controle
$env:SKY_PORTABLE_FIXTURE = (Resolve-Path private/visuals-controle/controle.skypack).Path
cargo test --locked --offline --release -p sky-art --lib -- --include-ignored --nocapture
```

Les variables des [essais Windows et Android](QOL-005-temps-reel.md#reproduire) restent applicables. Fixer aussi `SKY_DESKTOP_VISUALS` sur un dossier de sortie neuf. Les quatre références privées de la maquette approuvée se trouvent dans `private/visuels-options/approved`. Pour les deux rejeux moteur, reprendre les trois variables du [premier donjon](GFX-020-equipe.md#rejouer-avec-des-points-de-test) et ajouter `SKY_ART_MARKERS`, chemin absolu neuf sous `target`.

```powershell
cargo test --locked --offline --release -p sky-player --lib recruits:: -- --ignored --nocapture --test-threads=2
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop session::options:: -- --include-ignored --test-threads=1
./tools/android/tests/options-host.ps1
./tools/android/tests/options-paint.ps1 -Image $image -ExpectedSha256 $sha256 -InputPath $resumeInputs -ReferencePath $env:SKY_MENU_FRAMES -CompareApproved
```

## Limites

Les groupes reconnus en donjon sont 0, 1, 4, 6 et 7. En ville, seules les poses de marche et de repos suffisamment identifiées sont remplacées. Un masque, une animation inconnue ou une identité incertaine gardent les originaux. Les dessins des scènes du sélecteur de sauvegardes sont indépendants du rendu en partie. Les formes hors du catalogue nécessitent une identité valide dans les données du jeu.

Aucun dessin protégé n’a été récupéré à distance. Le poids, la couverture et le rendu d’un vrai pack restent à contrôler avec les fichiers fournis. Le sélecteur Windows natif, le transfert physique d’un descripteur Android, les gestes, la cadence et la mémoire sur Thor restent à vérifier. Les tests Android sur hôte utilisent API 35. L’APK vise API 36.

---

## TLDR

- Télécharger ou ouvrir un pack depuis la pause, puis choisir séparément portraits et sprites.
- Conserver tous les portraits existants avec **Compléter** ou désactiver les deux catégories avec **Origine**.
- Les tests sur PC utilisent des formes synthétiques. Le matériel reste à qualifier.
