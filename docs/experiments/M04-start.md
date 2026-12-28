# GAME-002 · Deux débuts de partie en français

**VERIFIED, Windows x64, 28 décembre 2026.** Les deux branches atteignent le premier étage à la trame 27 251, avec le même héros, des partenaires différents et des positions initiales distinctes. Les deux membres sont voisins, au niveau 5, avec tous leurs PV. Le tutoriel conserve la position et les premiers tours réduisent les PV du héros. La révision de la sauvegarde reste à zéro.

Le [banc de création](../../crates/sky-nds/src/machine/tests/french_start.rs) part de l’image européenne C2SP révision 0 vérifiée, d’une mémoire de sauvegarde effacée et de l’horloge initiale du lecteur. Les commandes privées pilotent le jeu par ses entrées normales. Aucune injection d’espèce, de nom, de scène ou de progression. Les deux parcours partagent leurs premières réponses et divergent au choix du partenaire. Ils conservent le même héros, avec le même nom saisi au stylet.

## Points de contrôle

| Séquence | Trames vérifiées | Contrôle indépendant du seul état final |
|---|---|---|
| Menu et questionnaire | 1 180, 4 418, 4 948, 5 234, 8 393 | Images de référence, progression du scénario et accord des deux origines avant la bifurcation |
| Choix du partenaire | 8 699, 9 373, 9 445, 9 551 | Écran de saisie et confirmation propres à chaque parcours |
| Prologue | 10 147, 12 169, 13 593, 22 371 | Identités et noms initiaux, paramètres de dialogue, drapeaux et chapitre |
| Saisie du nom | 23 181, 23 589, 24 083, 24 120, 24 215, 24 787, 25 463, 26 500 | Nom effectivement enregistré confronté aux glyphes saisis, partenaire conservé |
| Entrée et premiers tours | 27 096, 27 251, 27 401, 27 574, 27 857 | Ouverture du donjon, propriétés de l’équipe, emplacement, commandes et perte de PV |

Les [lectures du menu](../../crates/sky-nds/src/machine/tests/menu_video.rs) comparent les deux panneaux natifs aux captures du pilote de référence. Le [calcul de glyphes](M03-language.md) reconstruit les masques de noms à partir de la police locale. Il les compare au clavier du partenaire et à celui du héros une fois les noms inscrits dans les variables du scénario. Aucun de ces textes ne sort du processus.

Les [descripteurs de variables](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L46-L157) et les [champs des acteurs](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L330-L358) fournissent des hypothèses de lecture. Le banc contrôle sur cette édition les quatre liens vers la zone de variables et les décalages et dimensions de quinze descripteurs. Il suit les drapeaux du scénario principal, des conversations et des listes de donjons, les espèces initiales et la destination. Une liste d’ouverture et les listes d’entrée et d’arrivée sont observées séparément. Ouvrir un donjon n’implique pas que les deux autres indicateurs soient déjà activés.

Dans le donjon, les deux pointeurs de scène doivent concorder et le bon module doit être actif. Chaque fiche est recoupée avec sa place dans l’équipe, le type d’entité, son pointeur de coordonnées, l’occupation de la case et la position en pixels. Le banc compare les rôles, les niveaux, les PV, les statistiques offensives et défensives. La source du numéro d’étage est la scène. Les chiffres du HUD peuvent être temporairement absents pendant la transition. Le niveau et les PV maximaux du héros sont recoupés si sa ligne numérique est disponible.

## Reproduction

Windows x64, PowerShell dédié, Rust 1.100.1 MSVC. Les deux fichiers utilisent le [format privé des intervalles](EXP-0032-play.md). Les répertoires contiennent les BMP natifs des points de contrôle. Employer uniquement une image autorisée et des captures de la même édition, sans slot.

```powershell
$env:SKY_START_IMAGE = $image
$env:SKY_START_SHA = $sha256
$env:SKY_START_A = $inputsA
$env:SKY_START_B = $inputsB
$env:SKY_START_FRAMES_A = $framesA
$env:SKY_START_FRAMES_B = $framesB
cargo test --locked --offline -p sky-nds --lib busproof_new_game
cargo test --locked --offline --release -p sky-nds --lib french_start -- --include-ignored --nocapture
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --tests -- -D warnings
```

Le contrôle synthétique distingue une mutation de drapeau, une variation de PV, une modification de position et une autre divergence de mémoire. Le parcours privé est volontairement exclu des tests ordinaires. Il compare chaque trame par empreinte des registres, statuts, compteurs, interruptions, appels de service et dettes, puis la mémoire et les valeurs de scène aux points de contrôle. Le calcul du scénario et ses images de référence partagent le lecteur Rust. Ce contrôle ne constitue pas un témoin matériel indépendant.

## Résultats

Le test synthétique passe dans les deux profils. Le test privé passe en release. Les 27 857 trames de chaque branche concordent entre l’interpréteur et les blocs, sans écart aux 26 contrôles de mémoire et de progression. Chaque chemin correspond aux 52 paires de captures locales. L’empreinte de la source est inchangée. Durée totale du processus de test optimisé de 126,66 s.

| Parcours | Moteur | Premier étage, s | Fin du contrôle, s |
|---|---|---:|---:|
| A | Blocs | 109,179 | 111,705 |
| A | Interpréteur | 123,301 | 125,876 |
| B | Blocs | 108,962 | 111,443 |
| B | Interpréteur | 123,583 | 126,080 |

## Limites

Le point de reprise testé est une origine rejouable par commandes jusqu’au premier étage. L’écriture et la restauration d’un slot sont hors de ce parcours. Les panneaux ne sont recalculés qu’aux contrôles choisis et quand le moteur l’exige pour la simulation. Les durées excluent l’ouverture de l’image, la lecture des captures et les comparaisons. Elles incluent la concurrence entre les quatre machines. Aucun essai Android ou Thor sur ces deux branches.

---

## TLDR

- Les deux choix de partenaire se retrouvent en jeu et le nom du héros correspond à la saisie.
- Les deux chemins d’exécution concordent jusqu’aux premiers tours du donjon.
