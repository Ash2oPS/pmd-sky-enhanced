# EXP-0065 · Sélectionner des portraits locaux par expression

**VERIFIED, Windows x86-64, JDK 17, 27 décembre 2026.** Sur 32 PNG locaux fournis dans deux dossiers, [PackFaces](../../tools/art/PackFaces.java) retient 17 portraits. Seize proviennent de la série Alternate. Le dessin classique complète uniquement `Special0` (indice 14). Un second lecteur décompresse les PNG, inverse leurs filtres et compare les couleurs au binaire. Les 27 200 pixels correspondent et les deux blocs de crédits restent identiques octet par octet. Ce contrôle porte sur l’import. Pour les expressions demandées en jeu, voir [EXP-0061](EXP-0061-dialogue.md).

## Exécution locale

Un JDK 17 suffit. Depuis la racine du dépôt, ces commandes PowerShell compilent l’outil et lancent le [banc synthétique](../../tools/art/PackFacesCheck.java).

```powershell
$classes = 'target/evidence/pack-audit/classes'
New-Item -ItemType Directory -Force $classes | Out-Null
javac -encoding UTF-8 --release 17 -Xlint:all -Werror -d $classes tools/art/PackFaces.java tools/art/PackFacesCheck.java
java "-Djava.awt.headless=true" -Xmx32m -cp $classes PackFacesCheck --limit
```

Pour importer, renseigner `$source` avec le dossier parent de `portrait`, `$catalogue` avec le TSV et `$sortie` avec le chemin neuf d’un fichier dans un dossier privé existant. Ajouter `--modified` pour des images extraites ou modifiées par l’utilisateur. Le dossier et le catalogue doivent rester immuables pendant la lecture. Aucun téléchargement, aucune installation et aucun accès à la partie.

```powershell
java "-Djava.awt.headless=true" -cp $classes PackFaces $source $catalogue $sortie --modified
```

La commande retourne 0 après publication, 1 si l’import échoue, 2 pour une syntaxe incorrecte. Les diagnostics donnent le numéro de ligne ou l’expression quand ils sont connus. Les chemins privés et les textes des crédits restent hors de la console.

## Catalogue par forme

Fournir au [convertisseur](../../tools/art/catalog.ps1) une copie locale du [fichier de métadonnées](https://github.com/PMDCollab/SpriteCollab/blob/master/tracker.json). Le programme ne contacte aucun serveur. Le rang vient du nom de la variante dans le catalogue. Le numéro de dossier ne suffit pas. Le sous-dossier 0001 représente Altcolor pour le numéro national 1 et Alternate pour le numéro 39.

```powershell
./tools/art/catalog.ps1 -Tracker $tracker -OutputPath $catalogue
```

Le contrôle local du 27 décembre 2026 croise les [identifiants de forme](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h) avec les fiches primaires de [la cartouche](EXP-0059-portraits.md) et les libellés du catalogue. Les 882 associations correspondent au numéro lu sur les 537 fiches retenues. Elles couvrent 492 numéros nationaux et se répartissent en 537 classiques, 244 Altcolor et 101 Alternate. Ce décompte concerne les chemins possibles, même quand les dessins sont absents. Les 21 fiches spéciales de scénario de 555 à 575 conservent leurs dessins natifs. Les formes Est et Ouest, les changements de météo et les capes exigent un rang explicite. Une variante chromatique générique ne devient jamais une Altcolor.

## Contrat et arbitrage

Le [catalogue de PMDCollab](https://github.com/PMDCollab/SpriteCollab#readme) distingue les variantes Alternate et AltColor. La priorité est une règle de ce projet. Le TSV UTF-8 sans en-tête, avec éventuelle marque initiale, associe quatre champs séparés par des tabulations. Exemple minimal pour deux dossiers de la même forme.

```text
39	0	1	0039
39	0	3	0039/0001
```

- Le numéro national va de 1 à 492. La fiche de forme `primary` va de 0 à 599, avec 0 pour une espèce simple. Les entiers sont décimaux sans remplissage. Le dernier champ comprend un à huit groupes de quatre chiffres. Le premier doit retrouver le numéro national. Le producteur du catalogue établit la correspondance des formes et des rangs.
- Chaque clé `(national, primary, expression)` retient le premier dessin disponible par rang décroissant, 3 Alternate, 2 AltColor, 1 classique. À rang égal, la première ligne déclarée gagne. Le rapport identifie les deux lignes et le compteur `ties_first_row` compte ces conflits. Aucun transfert entre formes.
- Dans `portrait/<chemin>/`, une expression ou un dossier absent laisse la priorité suivante s’appliquer. Un PNG présent mais corrompu, inattendu ou ambigu fait échouer toute la conversion, même à rang inférieur. Une sélection vide est refusée.
- L’[ordre des expressions](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L712-L738) va de 0 à 19. Il donne `Normal`, `Happy`, `Pain`, `Angry`, `Worried`, `Sad`, `Crying`, `Shouting`, `Teary-Eyed`, `Determined`, `Joyous`, `Inspired`, `Surprised`, `Dizzy`, `Special0`, `Special1`, `Sigh`, `Stunned`, `Special2`, `Special3`. La variante explicitement orientée vers la droite prend 20 de plus et un accent circonflexe avant `.png`, par exemple `Happy^.png`. Les 40 noms sont présents dans les métadonnées locales. Aucun miroir automatique à l’import.
- Chaque dossier retenu fournit son `credits.txt` UTF-8 brut, non vide. Le fichier adjacent `faces.sky.credits.txt` indique les sources par dessin, les changements et la [licence déclarée par le catalogue](https://github.com/PMDCollab/SpriteCollab/blob/master/LICENSE.md), [CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/). Le convertisseur ne vérifie ni la titularité des droits ni l’exactitude des attributions.

## Binaire et limites

Tous les entiers sont en petit-boutiste. Les huit octets ASCII `SKYFACE1` précèdent un nombre `u32` de 1 à 20 000 entrées, en ordre strict de clé. Chaque entrée occupe 6 408 octets. L’en-tête contient `national:u16`, `primary:u16`, `expression:u8`, `rang:u8`, `réservé:u16=0`. Suivent 1 600 couleurs `u32` en `0xAARRGGBB`, ligne par ligne depuis le coin supérieur gauche. Le fichier mesuré fait 108 948 octets.

Le [profil PNG](https://www.w3.org/TR/png-3/) local exige 40 × 40 pixels, au plus 64 Kio et 256 blocs. La vérification précède le décodage ImageIO du JDK. Elle couvre structure, CRC, palette, ordre des blocs, longueur exacte du flux décompressé et octets de filtre, y compris les sept passes Adam7. Les métadonnées accessoires sont écartées. Les couleurs RGB, RGBA et gris avec alpha prennent 8 bits par composante. Le gris et les indices acceptent aussi 1, 2 ou 4 bits. Les niveaux de gris gardent leur intensité d’origine. Un pixel transparent devient zéro. Un portrait entièrement vide, animé ou à alpha intermédiaire est refusé.

Le catalogue est limité à 2 Mio et 20 000 lignes, chaque dossier à 2 048 entrées, le total à 80 000 images candidates. Les crédits sont limités à 256 Kio par source et 16 Mio pour l’ensemble. La vérification de chaque composant exclut remontées, chemins UNC, liens symboliques, jonctions et fichiers spéciaux. Elle suppose un volume local et des répertoires privés à l’abri des substitutions concurrentes.

La paire est écrite et synchronisée dans le dossier cible avant de publier les crédits puis le binaire avec [deux liens physiques](https://docs.oracle.com/en/java/javase/17/docs/api/java.base/java/nio/file/Files.html#createLink(java.nio.file.Path,java.nio.file.Path)). Le volume doit les prendre en charge. Chaque nom existant reste intact. En cas d’échec du second lien, l’outil retire ses propres crédits si leur identité est vérifiée. Une coupure brutale peut laisser les crédits seuls ou des temporaires. Cette méthode ne garantit pas la durabilité atomique des deux noms après panne.

## Essais et limites de preuve

Le mode `--limit` réussit avec 32 Mio de tas Java. Il vérifie 46 enregistrements fonctionnels, les deux orientations, les formes, les rangs, les égalités, la reproductibilité, les crédits et 38 refus. Il accepte exactement 20 000 entrées synthétiques, soit 128 160 012 octets, puis refuse la suivante sans sortie. Deux importations concurrentes donnent un seul gagnant. Le banc couvre aussi les PNG indexés, entrelacés, tronqués, à CRC faux et à flux décompressé excessif.

La création de liens symboliques était indisponible sur cet hôte, donc les tests conditionnels signalent `symlink_checks=0`. Un essai Windows distinct réussit sur le dossier réel puis refuse quatre accès via jonction, à la racine, dans le catalogue, dans les images et à la destination. Les essais ne couvrent ni panne matérielle ni déploiement Android.

---

## TLDR

- L’outil retient la meilleure source pour chaque expression de chaque forme.
- Les 17 dessins importés correspondent aux pixels des sources locales.
- Conserver le fichier de crédits avec le binaire et les deux dans un dossier privé.
