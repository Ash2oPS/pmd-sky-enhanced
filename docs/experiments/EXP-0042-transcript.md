# EXP-0042 · Associer le texte aux fenêtres des deux écrans

**VERIFIED · Windows x86-64, C2SP européen révision 0, français, 27 décembre 2026.** Sur 390 relevés, les fenêtres reconnues donnent 507 lectures exactes, 90 éléments graphiques et quatre refus de texte. Les 50 946 glyphes fournis, répétitions comprises, correspondent à une lecture indépendante par la carte des tuiles. Dix relevés supplémentaires vérifient les deux variantes du menu de démarrage. Aucun dessin, déploiement ou changement de l’interface dans cet essai.

## Contrat

Le [module Transcript](../../crates/sky-nds/src/video/presentation/transcript.rs) réunit les [fenêtres, leur ordre et la sélection](EXP-0038-windows.md) avec le [lecteur de glyphes](EXP-0040-letters.md). Le [point d’intégration](../../crates/sky-nds/src/video/presentation.rs) prend une observation au début de la trame visible quand elle est activée. La lecture est indépendante de l’agrandissement du décor. Elle est désactivée par défaut.

- `complete(engine)` décrit la cohérence structurelle des fenêtres du moteur A ou B. Un moteur cohérent sans fenêtre se distingue d’un moteur en transition ou rejeté. Une erreur sur A ne supprime pas les fenêtres qualifiées de B.
- `windows()` suit l’ordre du fond vers l’avant par moteur. Chaque enregistrement associe le type, l’écran physique, le plan, les rectangles de contenu et de cadre, le lien parent, la sélection et son ancre si connues. Les coordonnées sont absolues dans le repère DS de 256 × 192 pixels. L’inversion des écrans ne change pas le propriétaire d’une fenêtre.
- `glyphs(window)` n’accepte qu’un enregistrement emprunté à cette même observation. En cas de succès, il fournit les caractères Unicode visibles, leurs positions et avances, le groupe horizontal, l’indice de couleur et la couleur de palette lorsqu’elle est vérifiable. Aucun pointeur de la machine invitée, adresse ou numéro de tuile n’est transmis.
- Les caractères peuvent contenir des noms personnels. Ne pas les journaliser, les sérialiser ou les conserver après la trame. Les anciennes sorties sont effacées avant la prochaine observation ou lors de la désactivation. Les tests emploient des formes mathématiques.

| État du texte | Portée |
|---|---|
| `Exact` | Décomposition unique des indices de texte et d’ombre sur le plan observé. Les compteurs de lignes, d’encre et de décoration sont valides. |
| `NonText` | Portrait ou encart graphique reconnu. Aucun caractère n’est proposé. |
| `Rejected` | Police inconnue, indices ambigus, coupure, masquage, résolution de palette incompatible avec le type ou capacité dépassée. Aucune séquence partielle. |

## Plans, palettes et recouvrements

La [description matérielle des banques VRAM](https://mgba-emu.github.io/gbatek/#ds-memory-control---vram) et des [palettes étendues](https://mgba-emu.github.io/gbatek/#dsvideoextendedpalettes) donne les affectations possibles. Le lecteur utilise les mêmes [pages de mémoire vidéo](../../crates/sky-nds/src/video/memory.rs), [règles de palette](../../crates/sky-nds/src/video/background.rs) et [conversion RGB555](../../crates/sky-nds/src/video/compositor.rs) que le moteur. Seules les configurations de fenêtres reconnues en amont sont admises.

| Moteur | Texte | Adressage de la carte | Palette étendue du texte |
|---|---|---|---|
| A | BG1 | `0xD800` | Emplacement 1, décalage `0x2000` |
| B | BG0 | `0xD000` | Emplacement 0, décalage `0x0000` |

Les offsets sont relatifs à la mémoire de chaque moteur. Sur B, BG1 porte le cadre. Les cartes des deux moteurs ont 32 colonnes. Après vérification des cellules, le lecteur parcourt les caractères de 8 × 8 pixels à huit bits par pixel, une rangée de tuile à la fois. Il saute les cellules d’un encart pour éviter de divulguer des caractères cachés dans son parent.

Pour les cellules de texte qualifiées, le numéro de palette vaut zéro dans l’entrée graphique. Quand les palettes étendues sont activées, un mot nul peut signaler du noir ou une banque non affectée. La lecture le considère comme du noir seulement si un autre mot de la même page atteste une banque présente. En l’absence de témoin, `argb` reste absent. En mode standard, le lecteur utilise directement la palette BG du moteur concerné. Dans les deux cas, la couleur est celle de la source avant mélange et luminosité.

Le lecteur refuse les masques de fenêtre matériels actifs, les modes d’occultation complète observables dans les registres et les rectangles retournés pour le texte. Il n’atteste pas les pixels LCD finaux. Des objets, des effets ou un changement de registre pendant les lignes peuvent encore recouvrir la fenêtre.

## Résultats

**VERIFIED.** Trois séries locales de 23, 53 et 314 relevés, avec répétitions. Pour chaque instant, la zone de mémoire vidéo nécessaire a été alimentée par les accès du moteur. Le contrôle parallèle relit directement chaque entrée de carte de tuile et l’indice de pixel associé, sans passer par le calcul d’adresse accéléré du lecteur. Il compare le résultat du même décodeur de texte sur cette autre voie. Le [contrôle indépendant des formes et des chaînes](EXP-0040-letters.md#preuves-croisées) est distinct de cet essai d’intégration.

- Les deux structures sont cohérentes dans 381 cas. Dans neuf cas, seul B est qualifié. Les 601 fenêtres comprennent 340 fenêtres sur A et 261 sur B. Les 51 sélections ont une ancre, dont 11 avec contexte de menu entièrement disponible dans les relevés filtrés.
- Les 507 fenêtres `Exact` totalisent 3 445 lignes et 50 946 glyphes, dont 10 613 sur A et 40 333 sur B. Les indices, caractères, positions, avances et groupes coïncident. On compte 1 253 309 pixels d’encre et d’ombre et 359 760 de décoration. Ces nombres incluent les trames répétées. Ils ne s’ajoutent pas aux contenus dédoublonnés d’EXP-0040.
- Les 69 portraits sont exclus. Les 21 encarts de grade de style −8, 32 × 32 pixels, ont chacun 520 pixels opaques dans les indices 49 à 63. Leur classement graphique impose le bon parent, le bon rectangle et exclusivement cette plage hors transparence. Toute autre composition reste rejetée. Les 21 parents se lisent sans consulter les seize tuiles cachées de chacun.
- Les quatre refus textuels concernent deux journaux coupés et deux panneaux B entièrement assombris. La structure de la fenêtre reste identifiable. Le maximum par observation est de cinq fenêtres et 308 glyphes.

**Menu de démarrage.** Deux séries supplémentaires de cinq observations au même instant relatif sont examinées séparément. Les deux moteurs restent cohérents. Les dix listes et les dix aides sont exactes. Les listes courtes ont deux lignes de 15 glyphes au total. Les listes longues ont huit lignes de 93 glyphes au total, 2 452 pixels de texte et d’ombre, 95 pixels de décoration. Le [contrôle de l’icône finale](EXP-0040-letters.md#menu-de-démarrage-à-huit-choix) conserve les quatre voisins graphiques obligatoires. Sur les dix panneaux B, six sont exacts et quatre ont la luminosité réglée à `0x8010`. Ces quatre panneaux sont refusés.

**Limites de la preuve.** Les relevés du banc ne contiennent pas les palettes étendues. Aucun ARGB de substitution n’est donc publié pour ces trames. Les palettes physiques, les couleurs volontairement distinctes des emplacements voisins et la conversion des canaux sont vérifiées sur des données synthétiques. Le cas du questionnaire avec une vignette 16 × 16 de style −9 est également vérifié par un cas synthétique complet. Le test place des indices de lettres dans la vignette de palette 1 et sous celle-ci, puis vérifie que les deux séquences restent exclues. Les [observations structurelles de la variante](EXP-0038-windows.md#variante-du-menu-et-du-questionnaire) ne contiennent ni caractères ni palette. La transition réelle vers cette variante relève de la validation d’intégration séparée.

## Coût du prélèvement

Windows 11 x64, Ryzen 7 7745HX, Rust 1.100.1, `rustc -O`. Trois processus, trois séries par relevé initial. Chaque série comporte 45 observations complètes avec réutilisation des tampons, ou 1 000 observations en l’absence de fenêtre restituée. Les médianes des P50 et P95 de chaque processus portent sur les moyennes des séries. Le maximum correspond au plus grand coût moyen observé. Les valeurs sont en microsecondes.

| Cas de trame | Relevés | P50 | P95 | Max |
|---|---:|---:|---:|---:|
| Aucune fenêtre restituée | 54 | 0,080 | 0,089 | 0,135 |
| Sac | 8 | 179,333 | 200,602 | 245,211 |
| Options | 5 | 236,556 | 277,098 | 291,489 |
| Grade | 21 | 179,358 | 187,393 | 283,860 |
| Dialogue | 92 | 29,522 | 163,424 | 226,429 |
| Autres ensembles de fenêtres | 210 | 128,144 | 169,702 | 1 500,569 |

Le maximum isolé du dernier groupe reste visible. Il n’est pas attribué à une cause sans profilage. La copie des relevés vers les banques, le contrôle comparatif, le dessin, le transport vers un autre processus et la présentation ne sont pas chronométrés. Aucune extrapolation à la Thor.

Le constructeur réserve les tableaux une fois. Sur Windows x64, 20 fenêtres, 2 048 glyphes publics et 512 glyphes de travail par fenêtre représentent 59 904 octets de capacité utile, hors allocateur et pile. Aucun agrandissement pendant le prélèvement. Une fenêtre dépassant les bornes reste rejetée.

## Reproduction

Les [neuf tests](../../crates/sky-nds/src/video/presentation/transcript/tests.rs) passent par les vraies banques du moteur. Ils vérifient les deux écrans, les bords de tuiles, les palettes, les propriétaires, les deux styles d’encart, les cadres invalides, les rejets, la réutilisation et les capacités maximales.

```powershell
cargo test --locked --package sky-nds --lib video::presentation::transcript::tests
cargo test --locked --release --package sky-nds --lib video::presentation::transcript::tests
```

Pour comparer les relevés privés, conserver la cohérence temporelle entre registres, police, structures et plans graphiques. Distinguer les cellules directement attribuées, les cellules recouvertes par un enfant et les enregistrements refusés. Ne conserver dans les résultats que des comptes agrégés.

## Parcours intégré avec une copie native

Avec [sky-run](../../crates/sky-nds/src/bin/sky-run/presentation.rs), activer `SKY_READ_UI=1` et `SKY_SURFACE=1920x1080`, une copie de test et les mêmes entrées. Le lecteur est désactivable indépendamment de la caméra. Il fonctionne aussi sur les écrans sans carte. Il ne publie dans le journal que des mesures, descriptions de fenêtres, sélections et positions.

Sur Windows, 1 800 pas consécutifs de reprise et navigation produisent au départ seulement 14 listes reconnues, toutes sans transcription. Les domaines d’allocation de cette variante, une vignette en palette 1 et deux pixels d’icône dans la dernière ligne ont nécessité les vérifications d’[EXP-0038](EXP-0038-windows.md) et d’[EXP-0040](EXP-0040-letters.md). Après correction, les 641 occurrences de listes identifiées ont un texte exact. Ce sont des occurrences au fil des images, pas autant de menus différents. Les cinq choix, le lieu et le grade sont reconnus, ainsi que la liste initiale à huit lignes et le panneau de reprise avec son choix binaire. Les 627 encarts ou portraits restent graphiques. Neuf fenêtres sans choix ne fournissent aucun texte. Les 30 contrôles périodiques de la vidéo de référence et des processeurs, le son complet et la sauvegarde restent identiques. Une autre partie de laboratoire a servi au contrôle de 525 occurrences de listes, notamment le sac, son menu contextuel et les options. Les 525 sont exactes sur les étapes rendues. Aucun texte personnel n’est inclus dans les preuves.

---

## TLDR

- Les dix menus de démarrage examinés sont lus avec leurs choix et leurs couleurs indexées.
- Les portraits, les encarts graphiques, les fenêtres coupées et les panneaux noirs restent sans texte ajouté.
- Sur 1 800 pas de reprise, le pont Android ARM64 a retrouvé les 641 listes et les 55 803 couleurs de glyphes avant effets, avec zéro couleur manquante. Les 30 contrôles vidéo et le son complet concordent avec Windows. Cette mesure hors écran ne valide pas la composition finale des fenêtres.
