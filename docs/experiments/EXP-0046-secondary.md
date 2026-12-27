# EXP-0046 · Reconnaître la carte du monde sur le moteur B

**VERIFIED sur le corpus Windows, C2SP européen révision 0, 27 décembre 2026.** La [garde de données](../../crates/sky-nds/src/world/secondary.rs) reconnaît 41 vues nettes de la carte et s’abstient sur 444 autres instants. Les 41 vues viennent du même lieu. La couverture des autres étapes de progression reste à mesurer.

## Ce que signifie le résultat

Le lecteur appelle `world_map` uniquement si [Transcript](EXP-0042-transcript.md) garantit une liste complète pour B, sans aucune fenêtre de ce moteur. Une fenêtre sur A peut rester ouverte. Toutes les données doivent appartenir au même instant, avant le début des lignes visibles. Le rappel lit un mot de 16 bits en petit-boutiste à un décalage pair en octets dans les arrière-plans de B. La table des objets graphiques, dite OAM, contient les deux moteurs dans l’ordre A puis B.

Le seul résultat est un booléen. Un refus conserve la sortie d’origine, y compris au premier instant d’un changement. Un succès indique une carte avec ses marqueurs actifs. Il ne rend pas les marqueurs dispensables et ne signale jamais qu’un écran est vide. Aucune présentation, aucune chaîne ni position de destination n’est produite.

## Sources et contre-exemples

- **DOCUMENTED.** Dans la [structure des réglages](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/common.h#L1313-L1320), l’option 3 concerne la carte et l’équipe. Le [mode de la carte](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay11.yml#L1875-L1896) peut changer sans qu’une carte soit présente. Les [commandes de script de SkyTemple](https://wiki.skytemple.org/Opcodes#0x17e_-_worldmap_SetMode) signalent aussi des modes de voyage et de mise en scène.
- **VERIFIED.** La même configuration d’affichage de B et les mêmes quatre contrôles de plans se retrouvent aux 485 instants. L’option vaut 3 pendant les 95 instants du second profil, dont onze fenêtres de commandes au lancement. Le groupe de scène 13, l’option 3, le mode 0 et l’absence de fenêtre coexistent à 73 instants. Parmi eux, 32 montrent encore un changement d’écran ou une atténuation. Une décision fondée sur ces seuls champs aurait anticipé la carte.
- **VERIFIED.** Les [fenêtres](EXP-0038-windows.md) de commandes du début et du sol emploient le type `Controls`. En donjon, 124 fenêtres génériques `Text` correspondent au type 2 de la [structure d’affichage](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L1792-L1813), donc aux [commandes](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L1434-L1451). Le [pointeur européen](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L13177-L13187) permet de lire ce type en +0x10. Le lecteur écarte tout le groupe donjon, y compris une éventuelle carte de niveau.

## Critères cumulatifs

1. Exiger le groupe du sol, l’option 3 et le mode de carte 0. Contrôler que B est actif en haut, sans blanc forcé, permutation, luminosité de transition ni mélange inhabituel. Contrôler les affectations des banques C, H et I et l’absence d’un second fournisseur d’objets en D. Les [registres DS](https://mgba-emu.github.io/gbatek/#ds-video) et la [mémoire du moteur](../../crates/sky-nds/src/video/memory.rs) donnent la signification des contrôles. Leur combinaison précise est une observation locale.
2. Exiger un marqueur animé de 32 × 32 en première position et au moins quatre points distincts de 8 × 8. Refuser un objet supplémentaire d’un autre type, une modification d’attribut, une découpe ou un doublon. Les objets désactivés ne votent pas. Une destination absente de l’OAM ne peut pas être ajoutée.
3. Lire uniquement les entrées directes de la carte principale dans les [310 placements de huit octets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17084-L17100). La [structure documentée](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L1550-L1562) sépare carte, renvoi et coordonnées. Pour le groupe observé, les centres directs sont sur une grille de quatre pixels. Regrouper les destinations coïncidentes. Exiger **une seule translation** de l’ensemble des points actifs vers cette grille, compatible avec les trois bits faibles du défilement de chaque axe. Aucun emplacement géographique du jeu n’est codé en dur.
4. Vérifier l’absence de texte résiduel, y compris aux bords des 768 cellules visibles de chacun des deux premiers plans et dans leur tuile zéro. Exiger que BG2 et BG3 défilent ensemble. Parcourir toutes leurs cellules visibles, y compris les tuiles partiellement coupées. Vérifier les indices et les banques de palettes, puis chercher un témoin de données graphiques sur le plan proche et sur chaque rangée du fond. Aucun test de couleur de sortie n’est utilisé.

## Essai privé et contrôles négatifs

Les relevés restent locaux. Pour le second profil, la RAM filtrée masque la table des placements. Un contrôle direct sur neuf instants entre les pas 571 et 1 751 donne une égalité mot à mot avec la même plage d’un relevé de référence. Le banc complète seulement ces 2 480 octets en mémoire de travail. Avec la table entièrement masquée, les 95 cas sont refusés.

| Série | Instants | B complet sans fenêtre | Carte reconnue |
|---|---:|---:|---:|
| Déplacements, transitions, cinématiques et donjon | 314 | 107 | 0 |
| Navigation et lancement | 53 | 22 | 0 |
| Sac et options | 23 | 0 | 0 |
| Second profil, démarrage puis carte et menu | 95 | 75 | 41 |
| Total | 485 | 204 | 41 |

Le pas 840 présente déjà les deux fonds et les six objets, avec une atténuation encore active. Il est refusé. Sur les 41 relevés des pas 850 à 1 759, les plans restent identiques. Les trois phases graphiques du marqueur donnent respectivement 0, 94 et 190 pixels modifiés par rapport à une phase de référence. Aucun pixel ne change hors de son carré de 32 × 32. Ouvrir le menu de A laisse cette carte sur B.

Les cinq points actifs admettent une seule translation. En retirant un point à tour de rôle, quatre sous-ensembles de quatre points restent uniques et un admet deux translations. Le lecteur rejette ce dernier et tout cas à moins de quatre points. Forcer uniquement le réglage à 3 sur les autres relevés ne crée aucune reconnaissance supplémentaire. Ces contrôles ne qualifient ni les cartes spéciales, ni toute progression, ni un fondu réalisé exclusivement par modification de palette.

## Coût et reproduction

La relecture intégrée utilise le [lecteur](../../crates/sky-nds/src/video/presentation.rs) et le [compteur](../../crates/sky-nds/src/bin/sky-run/presentation.rs) avec `SKY_READ_UI=1` sur 1 800 pas. Le moteur reconnaît 955 cartes. La sélection du profil et sa confirmation restent exclues. Les 30 contrôles de référence conservent les mêmes images natives, états, données audio et sauvegarde. Sur ce trajet le compteur ne dépend pas de la présence du menu au sol.

Sur Ryzen 7 7745HX, Windows x86-64 et Rust 1.100.1 optimisé, la médiane de 15 lots de 1 000 appels positifs sur un même relevé chaud vaut 2,73 µs sur un tampon décodé et 4,52 µs avec les lectures de `Memory::half`. Les deux chemins donnent les mêmes décisions sur les 485 instants après vérification de la liste de B. Les 3 209 lectures de demi-mot d’un succès restent sous la borne de 4 900. Le contrôle utilise une grille locale de 2 048 octets et 127 emplacements de points, sans allocation par image. Les mesures excluent l’acquisition des données, la lecture des fenêtres, l’affichage et Android.

Les [sept tests synthétiques](../../crates/sky-nds/src/world/secondary/tests.rs) couvrent les deux rebouclages de plans, les troncatures, les banques, le fondu, les objets étrangers, la géométrie ambiguë, les cellules de bord et les données de tuile manquantes. Ils passent en compilation directe avec et sans optimisation et avec les avertissements Clippy traités en erreurs. Après branchement du module, les reproduire sans matériel privé avec `cargo test --locked --package sky-nds --lib world::secondary::tests`.

---

## TLDR

- La carte est reconnue aux 41 instants nets du lieu testé, même pendant le menu de l’autre écran.
- Une commande, un fondu détecté ou des marqueurs ambigus conservent l’écran d’origine.
- Il reste à qualifier d’autres étapes de progression et à mesurer le coût sur la Thor.
