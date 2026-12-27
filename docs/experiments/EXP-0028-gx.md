# EXP-0028 · Décoder les commandes 3D et projeter les polygones

**VERIFIED · Windows x64, 27 décembre 2026.** Les 13 tests du moteur géométrique passent sans optimisation et avec `-O`, puis avec Cargo dans `sky-nds` en debug et release. Clippy strict et le formatage passent. Les deux chemins de commande donnent exactement les mêmes 256 rectangles projetés. Le test vérifie les coordonnées de chaque rectangle avant de mesurer les durées. Il n’utilise que des commandes synthétiques.

## Question de départ

L’[enquête sur les indications de donjon](EXP-0027-geometry.md) rapporte une couche BG0 de priorité 1 avec `DISP3DCNT = 0x301D`. Le relevé du bus sur 31 409 images mentionne des écritures dans les registres de géométrie, dont un échange de tampons par image et une fenêtre `0xBFFF0000`. Cette valeur décrit une vue de 256 × 192 pixels. Le banc reproduit ces **familles de commandes** sur des formes inventées. Il ne rejoue aucune donnée de jeu et ne dépend d’aucun numéro d’écran ou de donjon.

| Décalages ARM9 par rapport à `0x04000000` | Rôle du [décodeur](../../crates/sky-nds/src/video/gx/decode.rs) |
|---|---|
| `400`, `404` et `408` | Les écritures dans la fenêtre `400..43F` alimentent la même file. Un mot contient jusqu’à quatre codes, octet faible en premier. Les mots suivants fournissent les paramètres dans l’ordre des codes. |
| `440`, `444`, `448`, `454` et `46C` | Choix de matrice, empilement, dépilement, identité et changement d’échelle. Les [matrices](../../crates/sky-nds/src/video/gx/matrix.rs) restent dans le moteur après les échanges d’images. |
| `480`, `488` et `48C` | Couleur, coordonnées de texture et sommet en deux mots. Un seul mot de sommet ne modifie pas la liste. |
| `4A4`, `4A8` et `4AC` | Les attributs du polygone prennent effet au prochain début de liste. Le format, les paramètres de texture et l’indice brut de palette sont transmis au rendu. |
| `500`, `504`, `540` et `580` | Début de primitive, marqueur de fin, échange de listes et fenêtre de projection. |

Le [manuel technique GBATEK](https://mgba-emu.github.io/gbatek/#ds-3d-geometry-commands) fournit les codes et le nombre de mots. La [documentation publique de libnds](https://blocksds.skylyrac.net/libnds/videoGL_8h.html) confirme l’ordre des commandes groupées. [NDSdoc](https://ndsdoc.gbadev.net/3d_geometry_engine.html) précise l’ordre de lecture des matrices. Aucune bibliothèque externe n’exécute les commandes.

## Contrat interne

Le [moteur GX](../../crates/sky-nds/src/video/gx.rs) reçoit une écriture alignée déjà fusionnée par le bus. Le trajet par port dédié et le trajet par file aboutissent au même opérateur. Un changement de port qui interrompt un opérateur à plusieurs paramètres abandonne les mots incomplets. Les commandes sans paramètre prennent effet dès leur décodage. Le tampon temporaire contient au plus 32 mots, y compris pour les données de brillance.

1. Les matrices sont des tableaux 4 × 4 d’entiers signés avec 12 bits de fraction. Le calcul utilise un vecteur ligne et applique d’abord la position, puis la projection. Une commande de multiplication place l’opérande à gauche de la matrice courante. L’échelle simultanée conserve le vecteur de direction. Les piles de position et de direction partagent leur niveau. Voir [types de matrices](https://mgba-emu.github.io/gbatek/#ds-3d-matrix-types), [opérations](https://ndsdoc.gbadev.net/3d_matrix_commands.html) et [piles](https://mgba-emu.github.io/gbatek/#ds-3d-matrix-stack).
2. Les sommets complets, condensés, partiels et relatifs alimentent des triangles ou quadrilatères, isolés ou en bande. Une bande alterne l’ordre des triangles ou remet en ordre les paires de sommets des quadrilatères. La [définition des primitives](https://mgba-emu.github.io/gbatek/#ds-3d-polygon-definitions-by-vertices) fixe l’ordre normal des faces. Le test d’orientation tient compte de l’axe vertical descendant de l’écran.
3. Le [découpage](../../crates/sky-nds/src/video/gx/clip.rs) travaille avant division par la coordonnée homogène W. Il traite les six plans et exclut les dénominateurs nuls. Hors du plan lointain, le bit 12 des [attributs](https://mgba-emu.github.io/gbatek/#ds-3d-polygon-attributes) conditionne la conservation du polygone. Les couleurs et coordonnées de texture sont interpolées aux intersections. Au-delà de quatre sommets, le moteur produit un éventail de triangles entièrement ou refuse l’ensemble si la capacité manque.
4. Le contrat du [rendu](../../crates/sky-nds/src/video/geometry.rs) fixe quatre bits de fraction pour X, Y, S et T. X et Y sont mesurés en pixels, S et T en éléments de texture. W conserve 12 bits de fraction. La profondeur Z est bornée à 24 bits. La couleur RGB555 place le rouge dans les bits faibles. Les [quatre modes de coordonnées de texture](https://mgba-emu.github.io/gbatek/#ds-3d-texture-coordinates) couvrent les coordonnées directes ou transformées, les normales et les positions.
5. Le [bus](../../crates/sky-nds/src/hardware/ports.rs) conserve le choix des interruptions. `read(0x600)` indique une file vide, son état sous la demi-capacité, les niveaux de pile, leur erreur et le résultat du test de boîte. `read(0x604)` compte les polygones et sommets en construction. Les lectures alignées de `620..6A0` exposent positions de test, directions et matrices. Voir [état GX](https://mgba-emu.github.io/gbatek/#ds-3d-status) et [tests géométriques](https://mgba-emu.github.io/gbatek/#ds-3d-tests).
6. `SWAP_BUFFERS` fige une liste et réutilise l’autre. À l’entrée du retour vertical, `swap()` transmet la nouvelle liste une seule fois. `None` conserve l’image précédente. `Some(&[])` demande explicitement de vider l’image. Le dessin et la capture sont couverts séparément dans [EXP-0027](EXP-0027-geometry.md).

## Vérifications expérimentales

Les [13 tests](../../crates/sky-nds/src/video/gx/tests.rs) couvrent les équivalences et les refus suivants.

- Un rectangle centré doit atteindre exactement les limites X = 64 et 192, Y = 48 et 144, avec W = 4 096 et Z = `0x800000`. Les deux voies concordent sur les quatre coins, leurs couleurs, les paramètres du polygone, la palette et les coordonnées de texture.
- Un changement d’échelle et une translation non commutatifs éprouvent l’ordre des produits. Les matrices complètes et compactes, les piles, les erreurs, le décalage négatif de dépilement et les registres de résultat sont contrôlés.
- Deux sommets de même X avec W différents vérifient la perspective. Le passage par W nul ne provoque aucune division invalide. Un losange débordant sur quatre côtés devient huit coins puis six triangles dans les limites de l’écran, avec contrôle des coordonnées interpolées.
- Les bandes réutilisent leurs sommets. Une face inversée, une boîte extérieure, un sommet interrompu, un code inconnu et des paramètres ressemblant à des commandes vérifient les cas négatifs. Les limites indépendantes de 2 048 polygones et 6 144 sommets sont atteintes. Les deux allocations gardent leur adresse sur trois échanges successifs.

### Coût du décodeur seul

Le banc fabrique une grille de 16 × 16 rectangles avant chronométrage. Chaque passage traite 1 024 sommets, sans découpage. Chaque série comprend 60 images. Cinq lancements distincts sur Ryzen 7 7745HX, Windows x64, Rust 1.100.1, binaire autonome `-O`. Le banc inclut les écritures, l’assemblage, la transformation, l’échange et la consultation de la liste. Il exclut le processeur invité, le transfert DMA, l’accès aux textures et la production des pixels.

| Voie | Mots par image | Moyennes successives en ns/image | Médiane |
|---|---:|---|---:|
| Ports individuels | 3 080 | 80 010 · 39 611 · 34 668 · 43 291 · 34 988 | 39,611 µs |
| File de commandes | 3 598 | 57 795 · 35 575 · 35 140 · 35 475 · 35 125 | 35,475 µs |

La file transporte aussi les codes dans ses mots. Le banc teste toujours les ports individuels en premier. Le premier lancement est plus lent sur les deux voies. L’ordre fixe et la dispersion interdisent de conclure à un avantage intrinsèque de débit.

**Mémoire mesurée.** Sur cette cible, `Gx` occupe 4 968 octets sur place. Les capacités des deux listes représentent ensemble 557 056 octets, soit 4 096 emplacements de 136 octets. Total de 562 024 octets hors métadonnées de l’allocateur, pile temporaire de découpage et liste du rendu. Le décodage courant n’agrandit aucune liste.

### Reproduction depuis la racine

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-gx'
New-Item -ItemType Directory -Force target/worker-gx | Out-Null
rustfmt +1.100.1 --edition 2024 --check crates/sky-nds/src/video/gx.rs
$test = '#[path = "crates/sky-nds/src/video/gx.rs"] mod gx;'
$test | rustc +1.100.1 - --edition=2024 -Dwarnings -Funsafe_code --test --crate-name check_gx -o target/worker-gx/test-gx.exe
& target/worker-gx/test-gx.exe
$test | rustup run 1.100.1 clippy-driver - --edition=2024 -Dwarnings -Funsafe_code --test --crate-name check_gx -o target/worker-gx/gx-lint.exe
$test | rustc +1.100.1 - --edition=2024 -Dwarnings -Funsafe_code --test -O --crate-name check_gx -o target/worker-gx/release-gx.exe
& target/worker-gx/release-gx.exe
1..5 | ForEach-Object {
    & target/worker-gx/release-gx.exe grid_of_256 --nocapture --test-threads=1
}
cargo +1.100.1 test -p sky-nds --lib --locked --offline video::gx::
cargo +1.100.1 test -p sky-nds --release --lib --locked --offline video::gx::
cargo +1.100.1 clippy -p sky-nds --lib --tests --offline --locked -- -D warnings
```

## Limites à vérifier

- Le décodeur exécute les commandes disponibles immédiatement. Il ne reproduit pas l’occupation de la file, les délais de la puce, l’arrêt jusqu’au retour vertical ou le blocage sur une liste incomplète. Les compteurs de construction sont remis à zéro dès la commande d’échange. Plusieurs échanges avant la consommation ne conservent que la dernière liste.
- Le test de boîte est conservateur. Il peut accepter une boîte qui englobe le volume entier. La profondeur est calculée selon Z. Le tri automatique des surfaces translucides et le mode de profondeur W des commandes suivantes restent ouverts. Le passage de W au rendu permet déjà la correction de perspective.
- Les normales peuvent alimenter la texture. Les commandes d’éclairage et de brillance sont consommées avec leur taille exacte. Le matériau peut imposer directement la couleur diffuse. La simulation complète des sources lumineuses, les segments dégénérés, les règles de profondeur des polygones ponctuels et les arrondis exacts du matériel restent à comparer. La présence d’un affichage en donjon ne valide pas toute la 3D.

---

## TLDR

- Les deux chemins de commande produisent les mêmes polygones sur les vecteurs testés.
- Le calcul de 256 rectangles prend environ 0,04 ms par image sur le PC de test, avant le dessin des pixels.
- Les résultats matériels, les délais de la file et l’éclairage complet restent à qualifier.
