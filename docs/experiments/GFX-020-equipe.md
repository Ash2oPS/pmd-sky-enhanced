# GFX-020 · Essayer les formes supplémentaires dans le premier donjon

**Crédits des packs.** Pour [résoudre les pseudonymes publics](GFX-027-credits.md), garder `credit_names.txt` à la racine de la source, à côté de `portrait` et `sprite`. Les fichiers de crédits individuels restent nécessaires.

**Résultat du 29 décembre 2026.** Le lecteur Android compilé sur Windows affiche des portraits et des animations de test sur les deux membres du groupe. Les [quinze formes](../features/FAMILLES.md) ont une clé visuelle distincte. L'essai porte sur des motifs synthétiques. Aucun dessin de ces personnages n'est fourni avec le projet. La cartouche, les statistiques, les noms et la progression restent ceux de la partie initiale.

## Préparer une équipe

Le [registre de provenance](../research/LICENSES.md#pmd-sprite-repository) consigne les autorisations déclarées pour les ressources de PMD Sprite Repository.

Le [générateur local](../../tools/art/recruits.ps1) lit le dossier fourni par le joueur, sans connexion réseau. Les noms complets, les variantes et les clés sont dans [families.json](../../tools/balance/families.json). Les quatre places suivent l'ordre de l'équipe de donjon, y compris si le meneur change. Donner de un à quatre noms. Le même nom peut occuper plusieurs places.

| Entrée locale | Contrôle |
|---|---|
| `portrait/NNNN/` | Normal.png de 40 × 40 pixels, expressions facultatives et credits.txt. Voir [les portraits](EXP-0065-local-faces.md). |
| `sprite/NNNN/` | AnimData.xml, planches Anim, Offsets et Shadow, plus credits.txt. Voir [les animations](EXP-0069-local-motion.md). |
| `tracker.json` | Nécessaire pour une variante non principale. Les deux arborescences utilisent le même sous-dossier de quatre chiffres sélectionné par le nom exact de la variante. Une variante absente ou ambiguë est refusée. |

Le script suit l'organisation de [PMD Sprite Repository](https://github.com/PMDCollab/SpriteCollab) et le [format de planche](https://wiki.pmdo.pmdcollab.org/PMD_Sprite_Format). Il conserve les crédits des deux packs. Il ne consulte pas le catalogue distant. Pour les formes principales, le répertoire racine du numéro national suffit. Pour les trois branches du numéro 745, utiliser le dossier principal, puis les variantes nommées Midnight et Dusk. La correspondance avec le lot réel reste à vérifier.

Dans PowerShell 7.3 ou ultérieur avec le JDK 17, définir `$source` sur la racine locale contenant les deux dossiers. Choisir un nom de sortie neuf.

```powershell
./tools/art/recruits.ps1 -Source $source -Team 'Grenousse','Lougaroc Nocturne' -SetName duo
```

Le lot complet apparaît dans `private/recruits-duo/art` après validation. Les fichiers faces.sky et motions.sky gardent leurs propres crédits. Le fichier team.tsv associe chaque place de 1 à 4 à un numéro national puis à une fiche primaire, séparés par des tabulations. Un lot normal sans sélection garde les identités de la cartouche. Chaque essai de laboratoire utilise sa propre racine. Il suffit de relancer le banc sans cette sélection pour retrouver la présentation ordinaire.

## Règles de rendu

- La [plage documentée par SkyTemple](https://wiki.skytemple.org/index.php/Pok%C3%A9mon_Data) de 537 à 551 sert ici de clé visuelle pour les quinze formes. Aucune entrée n'est écrite dans le jeu. Une cartouche qui déclare déjà une identité supplémentaire doit confirmer le même numéro dans ses deux fiches, avant toute sélection automatique par le [lecteur](../../crates/sky-nds/src/world/portrait.rs).
- Le [catalogue](../../tools/art/PackFaces.java) et le [lecteur](../../crates/sky-art/src/render/library.rs) exigent une clé exacte pour les numéros 493 à 1025. Un numéro sans fiche, deux numéros pour la même fiche ou un conflit avec une identité reconnue sont refusés. Une pose n'est jamais empruntée à une branche voisine.
- L'option `--team` du [convertisseur](../../tools/art/PackMotions.java) exige les [groupes](https://wiki.skytemple.org/index.php/Animation_ID) marche, attaque, dégâts et repos, indices 0, 1, 6 et 7, dans huit directions. Le groupe 4 reste facultatif. Le [lecteur](../../apps/android-player/src/lib.rs) exige aussi le portrait normal et vérifie l'ensemble avant d'activer une seule place.
- Les [mouvements](../../crates/sky-nds/src/video/presentation/sprites/lighting.rs) et les [portraits de l'équipe](../../crates/sky-art/src/render/portraits.rs) partagent cette sélection. Si l'expression manque, le portrait neutre de la même forme est prioritaire. Les poses non confirmées restent natives. Seul un membre dont la place est établie peut changer d'apparence. Un adversaire de même espèce, une fenêtre sans place d'équipe et les scènes de ville conservent leurs identités habituelles.
- Les fichiers sont chargés à l'ouverture. La recherche d'une place ne nécessite aucune allocation ni lecture disque par image. Le coût sur console n'a pas été mesuré.

## Rejouer avec des points de test

Le [banc Java](../../tools/art/PackMotionsCheck.java) produit quatre dossiers de géométrie synthétique. Le [test privé](../../apps/android-player/src/recruits.rs) demande au moins deux places équipées. Il lit la cartouche et son empreinte dans la racine choisie, puis les entrées du [parcours français](M04-start.md). Deux machines démarrent sans sauvegarde et sans fenêtre. Aucun gestionnaire de sauvegarde n'est ouvert.

```powershell
$classes = 'target/team-fixture-classes'
javac -encoding UTF-8 --release 17 -Xlint:all -Werror -d $classes tools/art/PackFaces.java tools/art/PackFacesCheck.java tools/art/PackMotions.java tools/art/PackMotionsCheck.java
java '-Djava.awt.headless=true' -Xmx32m -cp $classes PackFacesCheck --limit
java '-Djava.awt.headless=true' -Xmx128m -cp $classes PackMotionsCheck --limit
java '-Djava.awt.headless=true' -cp $classes PackMotionsCheck --team-fixture "$PWD/target/team-fixture"
./tools/art/recruits.ps1 -Source target/team-fixture -Team 'Grenousse','Lougaroc Nocturne','Lougaroc Crépusculaire','Lougaroc Diurne' -SetName probe
$env:SKY_TEAM_INPUT = (Resolve-Path target/menu-pilot/normal.txt).Path
$env:SKY_TEAM_SOURCE = (Resolve-Path private).Path
$env:SKY_TEAM_ROOT = (Resolve-Path private/recruits-probe).Path
cargo test --locked --offline --release -p sky-player --lib recruits::first_dungeon -- --exact --ignored --nocapture
```

**VERIFIED, Windows x64, C2SP révision 0, Rust 1.100.1, JDK 17.** Les tests Java couvrent quatre portraits d'équipe à l'import combiné, 20 animations, 320 poses et les refus des groupes incomplets ou mal orientés. Un deuxième import dans un lot neuf produit les cinq mêmes fichiers octet par octet. La réécriture du premier lot échoue. Les tests de liens symboliques du banc Java n'ont pas tourné sur cet hôte.

| Comparaison entre les trames 27 200 et 28 900 incluses | Observation |
|---|---|
| Écrans natifs et échantillons audio | Identiques sur les 1 701 trames. La mémoire de sauvegarde finale est identique. |
| Portraits transférés vers l'affichage secondaire | 1 473 par membre. Les 1 600 pixels de chacun concordent avec la forme choisie. |
| Remplacements de poses | 2 786 au total, dont 1 314 trames avec les deux membres remplacés. Aucune substitution côté témoin. |
| Texture de présentation | Différente du témoin sur 1 472 trames portant au moins une substitution. Le test ne compare pas des captures de personnages. |

**Android.** Vérification Rust pour `aarch64-linux-android` et contrôle local de la préparation des cinq fichiers. Le [script de transfert](../../tools/android/player.ps1) accepte le dossier art via `-TeamArt`, publie la sélection en dernier et refuse un remplacement. Aucun transfert, APK ou essai physique. La version installée ne connaît pas la sélection. Le lecteur Windows autonome ne consomme pas ces packs.

**Suite.** Contrôler les sources locales réelles, les pieds dans les huit directions, les impacts, les expressions et les replis. Le recrutement permanent exige encore les données de rencontre, de combat, d'apprentissage et de sauvegarde. Une sélection par place ne valide aucune de ces règles.
