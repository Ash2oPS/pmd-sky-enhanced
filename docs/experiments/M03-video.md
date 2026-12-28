# GFX-004 · Les deux panneaux du menu européen

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les trois points de contrôle concordent intégralement avec les captures privées et le calcul scalaire indépendant. Le [premier fondu](M02-scanout.md) et le menu utilisent les sorties natives de la simulation. Aucun remplacement artistique ni changement du moteur de rendu.

## Comparaisons

Le [banc](../../crates/sky-nds/src/machine/tests/menu_video.rs) ouvre une image EU vérifiée et une séquence de commandes privées en lecture seule. La trame 1 est le premier pas invité. Les trois captures de référence proviennent du lecteur local en ligne de commande. Elles ont été obtenues avant ce test, sur ce moteur. Elles servent à détecter une régression. L'indépendance du contrôle de composition vient du second calcul décrit ci-dessous.

1. Rejouer depuis une origine neuve sans sauvegarde et demander le rendu aux trois échéances. Lire les BMP privés de 256 × 384, 32 bits par point, haut puis bas. Contrôler leur taille, leur orientation et leur format. Une inversion des panneaux doit diverger à chaque échéance.
2. Avant le pas à contrôler, lire directement les banques physiques, les registres et la liste de géométrie projetée. La [référence géométrique](../../crates/sky-nds/src/video/menu_layers.rs) couvre quatre triangles de couleur interpolée et seize quadrilatères texturés par trame. Elle calcule des poids barycentriques entiers au centre des pixels et sépare chaque quadrilatère suivant l'autre diagonale. Les textures à 4 bits, leurs indices transparents et les palettes viennent des banques D et F. Aucun échantillon de la sortie native n'alimente la prédiction.
3. Le [compositeur scalaire](../../crates/sky-nds/src/machine/tests/menu_video/scalar.rs) réutilise le [décodage indépendant des fonds texte](../../crates/sky-nds/src/machine/tests/scanout_checks.rs). Il parcourt les attributs des objets du menu, lit les pixels du curseur puis sa palette étendue. À chaque point, le rang le plus faible l'emporte parmi les éléments opaques. À priorité égale, l'objet précède les fonds, départagés par numéro.
4. Après le pas, comparer séparément les couleurs et la transparence de la couche géométrique, le propriétaire du pixel du moteur A, les deux images complètes et les deux moitiés des captures. Les erreurs indiquent le premier indice divergent sans divulguer le contenu.

## Mesures

Les panneaux sont affichés dans l'ordre B en haut et A en bas. La colonne « transparents » compte les échantillons des quatre fonds, géométrie comprise sur A. Un recouvrement est un point comportant plusieurs candidats opaques avant départage.

| Trame | État | Transparents A / B | Recouvrements A / B | Points du curseur | Prédiction CPU | Pas natif |
|---|---|---:|---:|---:|---:|---:|
| 1 180 | Menu initial | 131 000 / 102 370 | 15 072 / 41 248 | 35 | 7,33 ms | 5,74 ms |
| 1 268 | Deuxième choix | 130 292 / 102 370 | 15 072 / 41 248 | 0 | 6,21 ms | 6,14 ms |
| 1 302 | Sous-menu | 127 508 / 102 370 | 17 696 / 41 248 | 35 | 5,99 ms | 6,45 ms |

Sur le passage release mesuré, aucune différence sur les 294 912 pixels finaux, les 147 456 points géométriques ou les 147 456 propriétaires de pixels. La sortie native occupe 384 Kio pour deux tampons CPU. Le pas natif inclut la simulation, le rendu des deux images et le relevé de provenance. La prédiction est un coût de test distinct. Les deux chronométrages excluent la lecture des captures. Aucun GPU hôte ni surface de présentation dans ce parcours CPU. La copie Vulkan synthétique est qualifiée séparément dans [GFX-003](M01-graphics.md).

## Rejouer

L'essai synthétique vérifie le fond transparent et les refus explicites de banque, d'objet et d'effet non couverts. L'essai privé demande les variables locales ci-dessous. Le dossier des captures contient les BMP nommés d'après le numéro de trame. La séquence suit les intervalles inclusifs et les touches de [sky-run](../../crates/sky-nds/src/bin/sky-run.rs). Aucun fichier n'est créé.

```powershell
cargo test --locked --offline -p sky-nds --lib busproof_menu
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_INPUTS = $commands
$env:SKY_MENU_FRAMES = $frames
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --release --offline --locked --lib -p sky-nds menu_video -- --include-ignored --test-threads=1 --nocapture
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Menu check failed' }
```

**Limites.** La mémoire et les sommets projetés sont des entrées communes. Les transformations en amont et le comportement d'une DS physique ne sont pas établis. Le banc refuse les modes hors du profil observé. Il ne valide pas les transformations de sprites, les autres formats 3D, le rendu amélioré ou les performances soutenues. Contrôle privé non exécuté sur Android ou Thor.

---

## TLDR

- Les trois paires d'images du menu correspondent aux captures privées et à la prédiction indépendante.
- Les transparences, les priorités, le curseur et l'ordre physique des écrans sont contrôlés.
