# GFX-024 · Distinguer les silhouettes qui se touchent

**29 décembre 2026 · Catalogue européen, contrôles sur PC.** Sur les [lieux peints](EXP-0098-places.md), le premier plan peut contenir deux arbres qui se touchent par une feuille, ou une ligne de sol raccordée à un tronc. La composante entière prenait auparavant le pied le plus bas. Sur le fond 228, la bordure de la piste portait alors l’ombre d’un mur en travers du chemin.

## Découpe et projection

Les [surfaces](../../crates/sky-relief/src/ground/surface.rs) isolent les noyaux de quatre cellules voisines d’au moins huit pixels couverts sur seize. Elles les rattachent par les côtés puis reprennent les contours sur au plus quatre rangs. Les petites pièces, chemins ouverts et grandes nappes indéterminées restent près de leur appui. Les quatre sommets d’une zone réservée dans le fond restent à la hauteur du fond. Le raccord limite la pente à un pixel de hauteur par pixel de carte. L’ombre d’un objet détaché est projetée selon la couverture de sa silhouette, sur le seul décor qui la reçoit.

La [connexité des composantes](https://docs.opencv.org/4.13.0/d3/dc0/group__imgproc__shape.html) et la [séparation de formes jointives à partir de marqueurs](https://scikit-image.org/docs/0.25.x/auto_examples/segmentation/plot_watershed.html) donnent deux repères. Une composante simple relie les contacts fins. Un champ complet de distances demanderait une étape de plus. La grille de couverture et la file bornée du lecteur suffisent aux contacts observés. Aucune bibliothèque ajoutée.

## Mesures

Le banc privé reconstruit les plans et les collisions disponibles, avec une cellule par carré de 4 × 4 pixels. Il vérifie les hauteurs et les ombres dans les bandes émises. Les cinq fonds du Pinacle et les 51 modèles dédiés ont un chemin distinct. Parmi les 409 fonds restants, 254 présentent de l’encre au premier plan. La géométrie ou les ombres changent sur 216 fonds. Sur les 155 sans encre au premier plan, les bandes restent identiques.

- Les 976 cellules réservées désalignées et les 44 632 cellules de couverture 1 ayant au moins une arête de pente supérieure à 1 passent à zéro. Cette couverture inclut les emplacements réservés à l’animation.
- Sur 1 394 cadrages des 254 fonds, le total reste de 3 787 871 instances, au plus 4 320 par vue. L’ombre au milieu de la piste 228 passe de 255 à 0. Le tronc en (132, 208) retrouve le sol. Les tourbillons du fond 33 conservent une faible épaisseur.
- Sur PC, cinq paires alternées et sept reconstructions par fond à partir des cellules préparées donnent une médiane de 364,5 puis 403,5 µs à l’entrée du lieu. Le P95 entre fonds passe de 938,0 à 1 184,4 µs. L’émission par cadrage passe de 56,8 à 54,2 µs en médiane. Le surcoût de séparation est payé au changement de décor.
- Le contrôle du canal alpha sur Quadro P620, OpenGL ES via ANGLE, donne zéro trou à 1 280 × 720 sur 1 202 cadrages à trois phases et 155 centres, soit 3 761 rendus. Il ne valide ni l’accessibilité des lieux dans le scénario ni la cadence de la Thor.

Rejouer les [cas synthétiques](../../crates/sky-relief/src/ground/tests.rs) avec `cargo test --locked --offline --release -p sky-relief ground::tests`. Les bancs `quality.rs`, `alpha.py` et leurs relevés restent sous `target/evidence/places-quality/silhouettes`. Les essais sur appareil sont à faire.

---

## TLDR

- Une bordure qui touche une branche ne soulève plus le chemin.
- Le coût de reconstruction augmente légèrement une fois par lieu. Le nombre d’instances par vue est conservé.
