# GFX-027 · Artistes des portraits et des sprites

Dans **Options Enhanced**, ouvrir **Visuels Pokémon → Crédits des artistes**. Sur un pack installé, les noms publics figurent dans les rubriques Portraits et Sprites, même lorsque le dessin d’origine est sélectionné. Une personne peut être créditée dans les deux rubriques. Les flèches ou **A** changent de page. **B** revient aux visuels sans toucher aux réglages.

## Du dossier au nom affiché

Fournir les dossiers locaux et le [fichier de correspondance des noms](https://github.com/PMDCollab/SpriteCollab/blob/master/credit_names.txt) à leur emplacement habituel. Le fichier `credit_names.txt` est à la racine, au même niveau que `portrait` et `sprite`. Chaque dossier retenu comporte son propre `credits.txt`. Le format des [contributions](https://github.com/PMDCollab/SpriteCollab/blob/master/portrait/0039/credits.txt) et la [gestion des auteurs](https://github.com/PMDCollab/SpriteBot/blob/master/TrackerUtils.py#L657-L678) ont été contrôlés séparément.

- [PackFaces](../../tools/art/PackFaces.java) et [PackMotions](../../tools/art/PackMotions.java) distinguent les expressions, les orientations et les animations conservées. Pour une animation qui en réutilise une autre, le crédit de la planche source reste pris en compte.
- Les contributions actives sont recoupées avec les fichiers retenus. Les variantes écartées et les anciennes entrées restent dans les sources, hors de la liste des contributeurs actifs. Les noms fournis directement et les identifiants résolus sont dédoublonnés dans chaque catégorie. Les identifiants sans nom disponible sont comptés sans exposer de référence de compte. Les convertisseurs fonctionnent hors ligne.
- Le texte original, sa longueur et la provenance des dessins sont conservés à l’octet près. Un bloc terminal `Artist index v1` complète chaque rapport. La paire reste soumise au contrôle de taille et à la publication sans écrasement. Les deux binaires de dessin restent identiques. Les anciens dossiers sans annuaire restent acceptés.
- Le [lecteur](../../crates/sky-art/src/store.rs) exploite le bloc terminal ou les anciens blocs de crédit. Le [panneau Windows](../../apps/desktop-player/src/painter/footer/credits.rs) emploie la police du système pour les noms hors de l’alphabet du jeu. L’[affichage Android](../../apps/android-player/src/PlayerOptionsPaint.java) dispose de son propre repli. La présence d’un glyphe pour chaque écriture reste tributaire des polices installées.

## Contrôles sur le poste du 30 décembre 2026

Les noms et dessins sont synthétiques. Le [banc des convertisseurs](../../tools/art/PackCreditsCheck.java) vérifie cinq noms de portraits, six noms de sprites, deux contributions sans nom par catégorie, les entrées exclues, les alias, les caractères non latins, les sources historiques et les refus. Les archives témoins contiennent des marqueurs dans les crédits bruts afin de vérifier qu’ils ne remplacent pas l’index. Les contrôles de limites des deux convertisseurs ont aussi réussi.

Les deux rapports réellement produits sont ensuite lus par le [test Windows](../../apps/desktop-player/tests/artist_credits.rs) et par le [test Android sur hôte](../../tools/android/tests/OptionsPaintCheck.java) avec le moteur JNI et le dessin Canvas API 35. Les 17 lignes occupent quatre pages. Le texte comporte les noms attendus, dont un caractère japonais. Les variantes remplacées et les coordonnées de contact n’apparaissent pas. La première capture Windows montrait un point d’interrogation pour ce caractère. Le nouveau dessin et le rendu Android ont été inspectés à nouveau. Les quatre écrans de référence des options restent identiques à leur maquette.

## Reproduction hors ligne

Préparer les entrées du [banc des visuels](GFX-026-visuels.md), avec `SKY_MENU_IMAGE` et `SKY_MENU_SHA` issus de la source privée vérifiée. Les chemins des traces, des crédits et des sorties ne sont pas publiés. Utiliser un répertoire de classes neuf sous `target` et un JDK 17.

```powershell
$classes = New-Item -ItemType Directory -Path ("target/credits-" + [guid]::NewGuid().ToString("N"))
$files = Get-ChildItem tools/art/Pack*.java -File | Select-Object -ExpandProperty FullName
javac -encoding UTF-8 --release 17 -Xlint:all -Werror -proc:none -d $classes.FullName @files
java -Djava.awt.headless=true -cp $classes.FullName PackCreditsCheck --fixture
$env:SKY_CREDIT_FIXTURE = $fixture
cargo test --locked --offline -p sky-desktop --test artist_credits -- --ignored --nocapture
./tools/android/tests/options-paint.ps1 -Image $env:SKY_MENU_IMAGE -ExpectedSha256 $env:SKY_MENU_SHA -InputPath $resumeInputs -ReferencePath $env:SKY_MENU_FRAMES -CompareApproved
```

Utiliser le chemin absolu du dossier de test créé par `--fixture` pour `$fixture`. Une nouvelle génération de pack est nécessaire pour enrichir les anciens rapports avec les noms du catalogue. Ce contrôle n’établit ni l’exhaustivité des sources remises par les artistes, ni les droits de redistribution, ni le rendu physique de la Thor.
