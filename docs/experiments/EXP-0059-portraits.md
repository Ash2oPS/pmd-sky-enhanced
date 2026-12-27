# EXP-0059 · Portraits et identité de l’équipe

**VERIFIED sur la cartouche C2SP révision 0 fournie, Windows x64, 27 décembre 2026.** Les quatre portraits neutres et les 37 expressions disponibles pour l’équipe du relevé de contrôle concordent pixel par pixel avec un second décodeur local. Les 37 incluent les quatre portraits neutres. Le lecteur ne décide ni de l’expression à montrer ni de l’apparence de l’interface.

## Lecture sur la cartouche

Le [module Rust](../../crates/sky-nds/src/world/portrait.rs) reçoit une tranche immuable déjà contrôlée par le [chargeur](../../crates/sky-nds/src/boot.rs). Il consulte les [tables de noms et d’emplacements](../../crates/sky-nds/src/world/portrait/nitro.rs) pour trouver `FONT/kaomado.kao` et `BALANCE/monster.md`. Il vérifie la région, la révision, la taille utilisée, les répertoires et les limites des fichiers. Les deux parcours restent bornés à 1 024 entrées par répertoire. [GBATEK](https://problemkaputt.de/gbatek.htm) documente ces tables sous les noms FNT et FAT.

- `read(rom, kind, output)` écrit le portrait normal. `kind` est l’espèce apparente du [membre affiché](../../crates/sky-nds/src/world/dungeon/party.rs).
- `emotion(rom, kind, expression, output)` lit l’une des 20 expressions. Le [numéro de l’expression](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L712-L738) désigne la case paire de rang double dans la [table KAO](https://projectpokemon.org/home/docs/mystery-dungeon-nds/kaomadokao-file-format-r54/). Ainsi 0 est neutre, 1 souriant, 2 douloureux, 4 inquiet, 5 triste et 13 étourdi. Les cases impaires peuvent contenir un dessin alternatif.
- Le tampon doit contenir exactement 1 600 entiers ARGB, rangés par lignes de 40 pixels. Un échec renvoie `false` sans modifier le tampon. L’appelant peut alors redemander le portrait neutre. S’il manque aussi, il doit masquer le portrait pour éviter de conserver l’ancien membre.

Chaque ligne KAO contient 40 adresses signées. Une valeur négative indique une absence. Les adresses adjacentes, la longueur de l’archive et celle du paquet doivent concorder. Sur cette édition, 501 lignes secondaires sont entièrement vides. Dans ce cas seulement, la même expression de la ligne primaire peut servir, conformément au [principe de repli décrit par SkyTemple](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/kao/README.rst#L3-L10). Une ligne secondaire disposant de sa propre illustration conserve ses expressions. Dans huit cas, cette précaution laisse une expression absente même si la variante primaire la possède. Ce choix du lecteur n’établit pas le comportement du jeu dans ces huit cas.

Le [décodeur PX](../../crates/sky-nds/src/world/portrait/px.rs) vérifie le [paquet AT4PX](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/compression_container/at4px/README.rst#L14-L34), ses neuf symboles distincts et les [commandes de décompression](https://projectpokemon.org/home/docs/mystery-dungeon-nds/pmd2-px-compression-r45/). La sortie doit atteindre exactement 800 octets sans lecture d’un historique absent ni octet résiduel. Les 25 tuiles de 8 × 8 pixels utilisent le demi-octet bas en premier. La couleur zéro est transparente. Les autres couleurs conservent les huit bits de chaque composante RGB du fichier. Le module n’alloue rien sur le tas, ne stocke aucune image et ne dépend d’aucune bibliothèque supplémentaire. Sources consultées le 27 décembre 2026, sans reprise de code ni de ressources.

## Identité et formes

`identity(rom, kind)` renvoie `Identity { national, primary, kind }` ou `None`. Le [format monster.md](https://projectpokemon.org/home/docs/mystery-dungeon-nds/monstermd-file-format-r56/) donne le numéro national à l’octet 4 de la fiche de 68 octets. Sur les 554 paires primaire et secondaire, ce numéro concorde. Le champ `primary` conserve le rang de la fiche primaire, soit `kind − 600` pour les fiches 601 à 1 154. Le champ `kind` conserve la variante exacte.

Les 1 095 identités exploitables couvrent les numéros 1 à 492. Les 34 fiches primaires dont l’identifiant interne vaut 493 portent un numéro national nul. **Aucune fiche ne prouve la présence du numéro national 493** dans cette édition. Les indices réservés 0 et 600, les numéros nuls ou hors plage et les paires discordantes sont refusés.

Parmi les fiches primaires, 32 numéros regroupent plusieurs formes ou personnages. Le champ à l’octet `0x32` pointe vers un autre numéro national dans 261 fiches primaires. Il ne permet donc pas de déduire une forme générale. Les [règles spécifiques du jeu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L12214-L12255) distinguent plusieurs familles. Le lecteur préserve les indices et ne fabrique aucun nom de forme. Chacun des quatre membres contrôlés a un seul rang primaire pour son numéro national.

## Contrôle et reproduction

L’image personnelle a été ouverte en lecture seule et son SHA-256 comparé avant et après. Un prototype indépendant a parcouru les 46 160 cases après la ligne nulle. Il a décompressé 2 050 images, dont 1 939 en position paire et 111 en position impaire. Pour les expressions courantes, les deux lecteurs ont comparé en mémoire les 1 154 indices de 1 à 1 154 et les 20 expressions de chacun.

| Contrôle | Résultat |
|---|---:|
| Demandes | 23 080 |
| Images directes ou par ligne primaire | 3 325 |
| Absences concordantes, tampon intact | 19 755 |
| Pixels ARGB comparés | 5 320 000 |
| Écarts | 0 |

Ce différentiel atteste l’accord entre lecteurs. Il ne mesure pas la réduction de couleur d’un écran DS, un éventuel retournement, la composition Android ou la sélection automatique d’une émotion. La mesure locale optimisée avec Rust 1.100.1 utilise 101 lots de 32 lectures de l’équipe complète, premier lot écarté. Pour les quatre portraits normaux, la médiane des moyennes de lot atteint 5,00 µs, le P95 6,26 µs et le P99 9,42 µs, hors ouverture, contrôle d’empreinte et affichage.

Les [six tests synthétiques](../../crates/sky-nds/src/world/portrait/tests.rs) couvrent les neuf motifs, le chevauchement des copies, les tailles, les chemins, les adresses erronées, le choix des expressions et les variantes. Ils sont reproductibles sans cartouche. Le contrôle exhaustif requiert la source privée. Aucun portrait, empreinte personnelle, relevé ou fichier de cartouche n’est versionné.

```powershell
rustc +1.100.1 --edition 2024 --test --crate-name portrait -D warnings crates/sky-nds/src/world/portrait.rs -o target/portrait-test.exe
& ./target/portrait-test.exe
```

---

## TLDR

- Le lecteur restitue les quatre portraits et les expressions réellement disponibles. Une absence laisse le tampon intact.
- L’identité conserve la variante exacte. Le numéro national seul ne suffit pas pour choisir une forme.
- Les contrôles portent sur les données et le décodage. L’intégration visuelle et la mesure sur Thor restent distinctes.
