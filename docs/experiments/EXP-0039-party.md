# EXP-0039 · Carte native et équipe du donjon

**VERIFIED sur le corpus C2SP, Windows x64, 27 décembre 2026.** Sur les 123 vues de donjon identifiées dans [EXP-0034](EXP-0034-dungeon.md), le lecteur retrouve 108 affichages de l’équipe, 105 cartes et 50 apparitions du marqueur du chef. Ce sont trois autorisations de lecture distinctes. Cette expérience ne crée aucun écran.

## Équipe

Le [lecteur](../../crates/sky-nds/src/world/dungeon/party.rs) recoupe les [quatre premiers emplacements](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L737-L755), la liste active, la case occupée, la [fiche du monstre](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L348-L364) et les [compteurs du chef](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L923-L947). Les offsets se rapportent aux structures européennes de pmdsky-debug `bc253325`, consultées le 27 décembre 2026. La qualification des valeurs vient des comparaisons locales.

- Le pointeur de fiche doit correspondre à l’emplacement. Le marqueur de non-appartenance à l’équipe doit être nul. Le rang de chaque membre doit concorder avec son emplacement. La présence d’un seul chef est obligatoire.
- Niveau, PV et espèce apparente viennent de la fiche active. Le maximum est la somme du maximum de base et du bonus signé. Les membres inactifs et les données de nom restent exclus. Aucune identité cachée, aucun pointeur et aucune position ne sont fournis par `Party`.
- Étage, niveau, PV et maximum du chef doivent coïncider avec les compteurs d’écran. Un champ masqué, incohérent ou hors plage invalide le panneau entier.

Les 246 observations de membres, dont 17 avec des PV entamés, satisfont les contrôles de fiche. Les 108 vues avec chiffres lisibles donnent 108 correspondances du chef et 216 membres retenus. Les 15 autres montrent des valeurs négatives dans les compteurs et sont refusées. La fiche du second membre n’a pas de témoin numérique indépendant dans ce mode d’écran. Les bonus de PV non nuls sont testés sur synthétique uniquement.

## Carte

La [matrice proposée dans les en-têtes](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L949-L999) commence à `dungeon + 0x1a264`. Le [lecteur](../../crates/sky-nds/src/world/dungeon/minimap.rs) vérifie que le jeu présente effectivement la première matrice sur BG1 du moteur A. L’[indicateur européen](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L9637-L9680) à `matrice + 0xe447` accompagne les 105 cartes visibles. Sa signification exacte n’est pas spécifiée. Il ne suffit donc jamais seul.

| Vérification | Mesure |
|---|---|
| Première matrice | 28 × 16 motifs de 8 × 8 pixels, un indice par octet. Origine physique (8, 8), taille 224 × 128. |
| Comparaison RAM et BG1 | 3 010 560 indices identiques sur 105 cartes, zéros compris. La seconde matrice reste vide. |
| Découverte | Les 31 817 pixels non transparents appartiennent tous à des cases découvertes. Dans le rectangle local, la case vaut `(x / 4, y / 4 + 2)` en division entière. |
| Suppression | 12 matrices vides et 6 non vides qui ne sont plus présentées. Trois vues gardent les compteurs de l’équipe alors que la carte est masquée. |
| Couleur | Moteur A, mode texte à 8 bits, palette étendue de BG1 en emplacement 1, banque 1. L’indice zéro est transparent. |

Le lecteur compare chaque motif, y compris les motifs vides, avant d’exposer ses indices. Un seul écart, une palette incompatible ou une case non découverte suffit à refuser la carte. Il ne déduit aucun marqueur de la table des ennemis, de l’inventaire ou de la géométrie hors champ.

**Légende observée.** Les couleurs sont relevées sur le panneau natif composé, en écartant les rectangles des objets matériels. Le tracé est bleu, parfois blanc en salle fixe. Le jaune correspond au partenaire dans les 105 cartes. Le rouge coïncide avec 50 occurrences d’ennemis déjà tracés. Le cyan regroupe 67 objets, 54 dalles ou pièges et 3 escaliers. Les identifications résultent de contrôles croisés hors du lecteur. Elles ne justifient aucune recoloration ni distinction supplémentaire. La composition doit utiliser la palette du jeu à chaque trame.

**Chef.** Le [clignotement](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L9647-L9655) est indépendant de la matrice. Si la caméra vise la case `(cx, cy)`, le centre local attendu est `(4 × cx + 2, 4 × cy − 6)`. Il est rendu disponible seulement si le premier objet matériel du moteur A est un carré de 8 × 8 pixels en 8 bits, de priorité et de banque nulles, au coin attendu, sans doublon. Le lecteur ne dessine rien et ne lit pas les pixels du personnage.

La vérification privée retrouve ce marqueur dans 50 cartes. Les 600 pixels opaques observés sont tous dans le premier carré de 4 × 4 de l’objet et concordent avec les deux couleurs natives du marqueur. Les 55 autres cartes ne reçoivent aucun centre de substitution. Une collision future de forme et de position avec un autre objet reste possible.

## Options, limites et reproduction

Les [options du jeu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L4268-L4286) distinguent une carte absente, claire ou ombrée en bas, ainsi qu’un mode carte et équipe en haut. Le [contrôle prévu par le jeu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L9527-L9536) tient compte des deux. Le [mode d’écran actif](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L1446-L1451) peut avoir une autre numérotation que l’option sauvegardée. Le corpus contient uniquement le mode supérieur « commandes ». Les autres dispositions et les équipes de trois ou quatre membres restent à qualifier. Aucune recherche dans les sauvegardes.

Les [tests synthétiques](../../crates/sky-nds/src/world/dungeon/tests.rs) passent en développement et en mode optimisé avec Rust 1.100.1, soit 25 tests au total dont sept nouveaux pour ce lot. Formatage et Clippy strict vérifiés sur le module. Depuis la racine du dépôt sous Windows, un test autonome suffit.

```powershell
$file = 'crates/sky-nds/src/world/dungeon.rs'
$bin = Join-Path $env:TEMP 'sky-dungeon-party-tests.exe'
rustc +1.100.1 --edition 2024 --test --crate-name dungeon -D warnings -O $file -o $bin
if ($LASTEXITCODE -eq 0) { & $bin }
```

La comparaison réelle exige des témoins locaux au même instant de la simulation. Les diagnostics issus de la mémoire, les images, les scripts privés et les identifiants de partie restent hors du dépôt. Le corpus ne prouve aucune cadence en jeu sur Thor.

---

## TLDR

- La carte conserve les formes et indices réellement présentés par le jeu. Une matrice périmée ou cachée est refusée.
- Les données d’équipe restent indisponibles lorsque le jeu masque ses compteurs.
- Le chef conserve ses phases de clignotement. Aucune position ennemie supplémentaire n’est révélée.
