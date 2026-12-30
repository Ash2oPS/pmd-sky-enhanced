# EXP-0069 · Importer des animations de donjon depuis un dossier local

**VERIFIED, Windows x86-64, JDK 17, 27 décembre 2026.** Le [convertisseur](../../tools/art/PackMotions.java) produit un fichier de 3 066 octets pour sept animations synthétiques et 106 poses. Une relecture indépendante retrouve toutes les clés, durées, origines et couleurs attendues. La validation porte sur le binaire et les refus d’import. Aucune planche graphique externe, capture de jeu ou donnée de partie n’a servi aux essais.

## Contrat avec le moteur

Le lecteur de poses [EXP-0066](EXP-0066-motion.md) fournit le groupe WAN, la direction et le pas réellement présenté. Le catalogue distingue le numéro national et la fiche de forme. L’importateur n’utilise que les [indices d’animation](https://wiki.skytemple.org/index.php/Animation_ID) explicites des cinq groupes observés, 0 pour la marche, 1 pour l’attaque, 4 pour une autre action propre à l’espèce, 6 pour les dégâts et 7 pour le repos. Il n’infère aucun indice du nom.

Pour chaque clé `(national, primary, Index)`, la première série complète dans l’ordre Alternate, AltColor, classique gagne. Les égalités suivent la première ligne déclarée et sont consignées. Ce choix porte sur une animation entière. Il interdit de mélanger les durées, les directions ou les formes de plusieurs sources. Un dossier absent ou un triplet entièrement absent laisse passer le rang suivant. Un triplet partiel, un PNG invalide ou un marqueur ambigu dans les animations examinées fait échouer la conversion, même à rang inférieur.

Le [format publié par PMDCollab](https://wiki.pmdo.pmdcollab.org/wiki/index.php?title=Tutorial:PMD_Sprite_Format&oldid=4626) prévoit un `Index` facultatif, des renvois directs `CopyOf`, une ou huit directions et trois images par animation. Les [métadonnées d’une série directe](https://github.com/PMDCollab/SpriteCollab/blob/master/sprite/0039/AnimData.xml) et [celles d’une série avec renvois](https://github.com/PMDCollab/SpriteCollab/blob/master/sprite/0201/AnimData.xml) confirment les deux structures. Un renvoi prend l’indice explicite de la déclaration et les dimensions, durées et images de sa cible. Une cible sans indice peut ainsi fournir les images. Les chaînes de renvois, cycles, cibles absentes et images concurrentes du renvoi sont refusés.

## Construire et vérifier

Utiliser un JDK 17 depuis la racine du dépôt. Le [banc](../../tools/art/PackMotionsCheck.java) dessine uniquement des points et rectangles de test. L’option `--fixture` laisse un exemple synthétique et ses fichiers dans un nouveau sous-dossier privé de `target/evidence/pack-audit`. Les autres exécutions nettoient leur répertoire temporaire.

```powershell
$classes = 'target/evidence/pack-audit/classes'
New-Item -ItemType Directory -Force $classes | Out-Null
javac -encoding UTF-8 --release 17 -Xlint:all -Werror -d $classes tools/art/PackFaces.java tools/art/PackMotions.java tools/art/PackMotionsCheck.java
java "-Djava.awt.headless=true" -Xmx128m -cp $classes PackMotionsCheck --limit
java "-Djava.awt.headless=true" -Xmx128m -cp $classes PackMotionsCheck --fixture
```

Pour un import privé, `$source` pointe sur le parent de `sprite`, `$catalogue` sur le TSV local et `$sortie` sur un nouveau fichier `motions.sky` dans un dossier existant. Le [producteur du TSV](../../tools/art/catalog.ps1) détermine les fiches et les rangs. Ajouter `--modified` si les fichiers ont été extraits ou retouchés par l’utilisateur.

```powershell
java "-Djava.awt.headless=true" -Xmx128m -cp $classes PackMotions $source $catalogue $sortie --modified
```

Les règles des [portraits locaux](EXP-0065-local-faces.md) s’appliquent aux chemins, au TSV, aux PNG, aux crédits et à la publication sans remplacement. Elles sont partagées dans [PackFaces](../../tools/art/PackFaces.java). Les dimensions et limites spécifiques aux animations figurent ci-dessous. Le fichier adjacent `motions.sky.credits.txt` conserve le chemin relatif, les indices, les noms de fichiers, les attributions brutes UTF-8 des dossiers retenus et la [licence déclarée du catalogue](https://github.com/PMDCollab/SpriteCollab/blob/master/LICENSE.md). L’outil précise les transformations apportées. Le dossier local doit rester privé et stable pendant l’import. Une interruption entre les deux liens physiques peut laisser les crédits seuls.

## Profil accepté

Chaque dossier `sprite/<chemin du catalogue>/` contient `AnimData.xml`, les triplets de planches et, s’il est retenu, `credits.txt`.

- XML UTF-8 limité à 256 Kio, 44 déclarations et huit niveaux de profondeur. Le [parseur JDK](https://docs.oracle.com/en/java/javase/17/security/java-api-xml-processing-jaxp-security-guide.html) refuse les DTD et l’accès aux ressources externes. Le profil exclut les attributs, éléments non prévus, noms répétés même à casse différente et indices répétés. Un nom commence par une lettre ASCII et contient au plus 32 lettres ou chiffres. Les champs d’action `RushFrame`, `HitFrame` et `ReturnFrame`, s’ils existent, doivent désigner un pas de la séquence. Ils ne pilotent aucun événement de combat.
- Une animation directe indique largeur et hauteur paires. Chaque durée est strictement positive. Les fins cumulées tiennent sur 16 bits. Le profil d’import retient de 1 à 64 pas de 2 à 128 pixels par axe. Les images des autres indices ne sont pas ouvertes, sauf cible directe d’un renvoi retenu.
- Les trois PNG statiques ont exactement les mêmes dimensions. Chacun est limité à 5 Mio, 4 096 pixels de large et 1 048 576 pixels au total. Les colonnes suivent les pas. Les huit lignes suivent les directions sud, sud-est, est, nord-est, nord, nord-ouest, ouest et sud-ouest. Cet [ordre de planche](https://github.com/Otaku17/pmdm/blob/main/docs/ASSETS.md) correspond au groupe de directions mesuré. Une ligne unique ne déclare que la direction 0 dans ce profil prudent.
- `Nom-Anim.png` contient les couleurs à alpha nul ou opaque. Chaque cellule doit être visible. Le convertisseur retire uniquement les lignes et colonnes transparentes aux extrémités. Les pixels transparents intérieurs deviennent zéro.
- `Nom-Offsets.png` doit fournir un centre du corps vert. Le rouge et le bleu repèrent les mains, le noir la tête. Les composantes peuvent coïncider par addition. Chaque marqueur est unique, les canaux opaques prennent 0 ou 255. Les mains et la tête sont facultatives. Ces repères valident la cellule sans modifier le placement des effets.
- `Nom-Shadow.png` doit fournir exactement un point blanc opaque par cellule. L’import conserve sa position relative au cadre recadré. Les autres pixels de cette couche ne sont pas dessinés. Le moteur conserve sa propre ombre.

## SKYMOTN1

Tous les entiers sont en petit-boutiste, sans alignement supplémentaire. Les huit octets ASCII `SKYMOTN1` précèdent un nombre `u32` de 1 à 20 000 animations. Le fichier ne dépasse pas 134 217 728 octets. L’import lit au plus 40 000 animations candidates.

| Bloc | Données dans l’ordre |
|---|---|
| Animation | `national:u16`, `primary:u16`, `Index:u8`, `rang:u8`, `directions:u8`, `pas:u8`. Ordre strict sur les trois premiers champs. |
| Temps | Une fin cumulative exclusive `u16` par pas. Valeurs strictement croissantes de 1 à 65 535. |
| Poses | Pour chaque direction, tous les pas dans l’ordre. |
| Une pose | `largeur:u8`, `hauteur:u8`, `ancreX:i8`, `ancreY:i8`, puis largeur × hauteur couleurs `u32` en `0xAARRGGBB`, ligne par ligne depuis le haut gauche. |

Le lecteur place le coin supérieur gauche à `(x − ancreX, y − ancreY)`, où `(x,y)` est le centre de l’ombre réellement soumis. Les dimensions recadrées valent 1 à 128. L’ancre peut sortir de ce cadre, entre −127 et 127. Lorsque le nombre de pas coïncide, utiliser le rang visible. Sinon, projeter la phase nominale par division entière `elapsed × finDernière / duration`, avec produit élargi et `0 ≤ elapsed < duration`. Retenir la première fin strictement supérieure au résultat. Le temps de jeu reste seul responsable des actions. Une identité, une phase ou une direction incertaine exige de conserver le dessin d’origine.

## Résultats et limites

Le banc vérifie les trois priorités, le départage de deux variantes, deux formes du même numéro, une cible déclarée après son renvoi, un dossier absent, un triplet absent, les deux nombres de directions et les PNG entrelacés. Une deuxième génération retrouve un binaire et un rapport identiques. Une tentative de réécriture préserve la paire.

Avec `--limit` et 128 Mio de tas Java, les 106 poses du témoin principal et 65 poses de bornes passent. Les cas extrêmes incluent une ancre à `(−127,127)`, une planche de 4 096 pixels de large, 64 pas et une durée cumulée de 65 535. Les 60 refus couvrent notamment les renvois cycliques, les entités XML, les feuilles tronquées, les faux marqueurs et la taille finale. Trente et une animations de surface maximale donnent 130 032 116 octets. La trente-deuxième porterait la taille à 134 226 700 octets. Le convertisseur signale précisément la limite de 128 Mio et ne publie aucun fichier final.

Ces mesures ne démontrent ni compatibilité universelle avec le catalogue, ni qualité du mouvement en situation réelle. Il reste à comparer des planches fournies par l’utilisateur aux ancres du jeu et à mesurer la mémoire du lecteur sur appareil. Aucun changement de rythme, d’IA, de collision ou de sauvegarde ne relève de cet outil.

## Relecture dans le joueur

**VERIFIED, Rust 1.100.1, PC.** Le [lecteur](../../crates/sky-art/src/render/motions.rs) ouvre une fois `art/motions.sky` via [read_art](../../crates/sky-art/src/render/library.rs). `Motions::open(root, forms)` vérifie le fichier entier. Un élément incohérent annule tout le lot. La table `Forms` doit confirmer chaque couple de numéro et de fiche. Une fiche zéro ne sert de repli que pour une espèce dont la seule fiche connue correspond à la demande. Une fiche exacte reste prioritaire.

Les contrôles portent sur l’ordre strict des clés, les indices et rangs, les durées, les axes, l’alpha, les marges, la fin exacte du fichier et la compatibilité des ancres avec les limites d’une même planche. Chaque bord du rectangle recadré doit encore toucher au moins un pixel opaque. La surface minimale d’origine se déduit des extrêmes du dessin et du point blanc. Le lecteur ne peut pas retrouver les marges initiales retirées.

`Motions::pose(form, request)` emprunte directement les octets de couleur. Après ouverture, aucun accès disque et aucune allocation dans cette fonction. Une recherche binaire trouve l’animation. Un décalage de quatre octets par bloc de huit poses et par direction limite le parcours à sept poses précédentes, sans dupliquer les couleurs. À la limite théorique de 20 000 animations de 64 pas sur huit directions, ces décalages occupent 5 120 000 octets utiles, hors capacité réservée, table des animations et fichier.

La [séquence du moteur](../../crates/sky-nds/src/world/dungeon/motion/sequence.rs) contient de 1 à 32 pas de 1 à 255 unités. Une requête est refusée si son temps est incompatible avec le nombre de pas avant et après le rang affiché. Une pose précédente encore visible et une fin tenue conservent le temps déjà borné par le moteur. Aucun calcul à partir de la fréquence de l’écran.

Les [six tests Rust](../../crates/sky-art/src/render/motions/tests.rs) et les trois tests de la bibliothèque passent en compilation de développement et optimisée, avec Clippy sans avertissement. Ils couvrent chaque troncature d’un fichier de deux animations, une fin corrompue, les formes ambiguës, les couleurs cachées, les horloges impossibles et les orientations absentes. Une référence linéaire par produits croisés vérifie 65 280 demandes, les 8 160 instants de huit directions, avec 32 pas d’origine et 64 pas locaux de durée cumulée 65 535. Après raccordement, lancer `cargo test -p sky-player --locked --offline motions::tests`.

Le banc privé isolé conserve les vrais modules de lecture et remplace uniquement la source des identités par quatre fiches synthétiques. Le fichier produit par `PackMotionsCheck --fixture` est placé sous `art/motions.sky`. Pour les 106 poses, les 636 pixels, les dimensions et les deux coordonnées de l’ancre correspondent exactement au motif Java.

Sur ce petit fichier en mémoire, une série de chauffe puis 31 lots de 131 072 appels optimisés alternent 128 requêtes précalculées de l’indice 1 sur huit directions. Le banc utilise `black_box` et lit la première composante du premier pixel. Les médianes et P95 des moyennes par lot sont respectivement de 17,73 et 18,43 ns avec trois pas de part et d’autre, puis de 22,24 et 22,57 ns avec projection de 32 pas vers trois. Ce coût à chaud ne comprend ni ouverture, ni dessin, ni transfert, et ne prédit pas celui d’une grande bibliothèque sur Android.

---

## TLDR

- Chaque animation garde une seule source complète pour sa forme et son indice.
- Les tests retrouvent les pixels, le cadrage et les durées attendus, même aux limites du format.
- Le lecteur Rust retrouve les 106 poses du fichier Java et vérifie 65 280 demandes temporelles.
- Le binaire et ses crédits restent privés. Une direction absente conserve le dessin du jeu.
