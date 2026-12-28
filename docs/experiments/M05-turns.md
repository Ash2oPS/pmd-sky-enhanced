# GAME-006 · Contrôle partiel des tours du premier donjon

**Banc Windows x64, 28 décembre 2026.** Le [test de déplacement et de combat](../../crates/sky-nds/src/machine/tests/dungeon_turns.rs) prolonge le contrôle du [premier étage](M05-floor.md). Quatre machines neuves démarrent sur la source C2SP révision 0, sans fichier de sauvegarde. Les deux parcours sont rejoués par l’interpréteur puis comparés au moteur de blocs. La machine reçoit seulement les commandes normales de jeu. Aucun changement de monstre, de graine, de PV, de capacité ou de niveau.

**VERIFIED.** Aucun désaccord dans les deux parcours contrôlés. Le cinquième PP du chef pendant la rencontre finale est retiré après l’affichage du dernier K.O., au même instant dans les deux moteurs, sans tour supplémentaire.

## Deux parcours

- **J04.** Le premier parcours suit les commandes validées du prologue et du premier combat jusqu’à la trame 28 276. Il ouvre la carte détaillée avec Select, la ferme, présente une diagonale bloquée, tente un raccourci sans capacité assignée, attaque puis maintient B et A. Voir le [manuel Nintendo, carte et commandes](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_EN.pdf#page=7).
- **Combat à plusieurs acteurs.** Le second suit sans modification le [journal initial](M04-story.md) jusqu’à la trame 42 682. Les prises de vue de référence couvrent la marche, les quatre étages, les interactions de menu, la rencontre qui suit et le retour en scène. Les commandes de raccourci passent par les règles du programme invité.

Le pilote de carte a été lancé depuis une origine neuve. Ses commandes ponctuelles sont données dans le test. Aucune capture ou coordonnée privée n’est placée dans Git. Le banc compare les deux panneaux natifs à chaque point prévu et distingue le plan détaillé sur fond noir de la présentation ordinaire. Le fond noir est une vérification complémentaire à l’égalité de tous les pixels.

## Observations sur le premier étage

De 27 251 à 30 197 inclus, les deux exécutions donnent les mêmes 200 tours sur 2 947 trames. Le chef change de case huit fois et le partenaire six fois. Les PP du partenaire baissent de 12 unités et ceux des adversaires de sept. Six acteurs sont présents simultanément au maximum. Le journal relève 9 536 écritures dans les zones de hasard. Une écriture n’équivaut pas nécessairement à un tirage.

La carte apparaît à 28 325 et 28 370 puis se referme à 28 400. La tentative de déplacement bloqué et le raccourci sans capacité ne dépensent ni tour ni PP. Les observations du chef et du compteur restent identiques de 28 300 à 28 540 inclus. La commande d’attaque normale suivante coûte exactement un tour à 28 620. Onze couples de captures, dont les neuf spécifiques au parcours, sont contrôlés par moteur.

## Rencontre à plusieurs acteurs

Sur le parcours initial, 100 baisses unitaires du compteur sont observées à étage constant. Le chef change de case 85 fois, le partenaire 71 fois. Les emplacements adverses présentent 161 changements de case. On observe deux changements dans les champs d’état suivis et quatre variations du pointeur de cible. Les coûts cumulés sont de 5 PP pour le chef, 11 pour le partenaire et 9 pour les adversaires. La comparaison porte aussi sur 24 290 écritures dans les zones de hasard et quinze paires de captures par moteur.

Quatre acteurs sont présents à la trame 38 369. Depuis ce repère et jusqu’au contrôle à 40 791, les deux modes donnent quatre baisses unitaires du compteur, une baisse des PV du chef et quatre baisses des PV adverses. Les PP consommés à ce point sont respectivement de 4, 4 et 2 pour le chef, le partenaire et les adversaires. Le dernier débit du chef intervient à 40 818, soit 27 trames après le contrôle du K.O. Les totaux passent à 5, 4 et 2. Le compteur ne baisse pas une cinquième fois. Deux sorties d’acteurs sont relevées avant le retour en scène vérifié à 42 682.

## Mesures et portée

Les quatre machines s’exécutent en concurrence. Le temps moteur inclut la collecte du bus sur les trames observées. Le temps depuis le départ inclut aussi le prologue, les comparaisons d’images et la construction des observations, hors lecture initiale du fichier. Le plafond de deux millions d’événements par trame n’est pas atteint.

| Parcours | Trames observées | Pic d’événements par trame | Temps moteur en blocs / interprété | Temps depuis le départ en blocs / interprété |
|---|---:|---:|---:|---:|
| J04 | 2 947 | 281 024 | 29,584 / 19,680 s | 198,761 / 225,666 s |
| Rencontre et retour | 15 432 | 300 396 | 103,262 / 98,017 s | 278,116 / 274,985 s |

Une paire par scénario, charge variable et instrumentation active. Ces temps ne permettent ni de classer les modes ni de prédire une cadence sur appareil. Les traces s’arrêtent aux périodes où le chef et la structure de donjon sont présents. Les absences de cette structure sont aussi comparées. Les contrôles ne permettent pas de conclure sur l’ensemble des tactiques, les dix séquences multiples de J05, les autres échecs possibles, les combats prolongés ou une défaite du joueur. Les deux chemins partagent les mêmes périphériques et certains replis. Les références du pilote proviennent de ce lecteur. Aucun essai Android ou Thor.

## Ce qui fait foi

Le [lecteur](../../crates/sky-nds/src/machine/tests/dungeon_turns/watch.rs) n’admet que le module du donjon et deux pointeurs identiques, alignés et dans la zone attendue. La [description du compteur de limite et des phases](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon.h) sert à distinguer un tour du jeu d’une trame vidéo. La baisse d’une unité du compteur n’est comptée que sur deux trames du même étage. Le bilan J04 recoupe le nombre de baisses et la différence totale de début à fin.

- Les [fiches des acteurs](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h) sont observées après chaque trame où le donjon est actif. Les PV, les quatre couples capacité et PP, les positions, plusieurs états et le pointeur de cible sont comparés séparément. Le compteur de coût ne compare que deux capacités de même identité dans la même case, pour une même apparition. Les écritures dans les champs de décision sont classées par [identifiant d’action](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h).
- L’empreinte des fiches complètes, des entités actives, de l’acteur courant et des phases couvre aussi les paramètres d’action, les déplacements précédents et les décisions de ciblage. Une seconde empreinte couvre les 1 792 cases, dont la visibilité, les obstacles et les occupants. Aux points contrôlés, chaque acteur doit avoir une case unique reliée à son entité et à sa fiche.
- Les deux états de hasard et les écritures vers la zone du donjon et des générateurs sont comparés dans l’ordre. Le relevé inclut l’horloge, l’auteur, la largeur, l’origine DMA, la destination physique et la valeur. Un écart transitoire peut ainsi être détecté même quand l’état final de la trame concorde. Le diagnostic désigne la première trame et le domaine divergent.
- La [mesure d’action](EXP-0100-balance.md) et le [débit après une proposition de recrutement](EXP-0103-combat.md) montrent qu’impact et coût peuvent se produire sur des trames différentes. Le contrôle ne les force jamais à coïncider. Les écritures d’un identifiant d’action, les baisses de PV et les dépenses de PP restent trois observations distinctes.

## Reproduction

Rust 1.100.1 MSVC. Les deux dossiers de captures contiennent respectivement les écrans du parcours normal et ceux du pilote de carte. Le dossier de carte est une sortie locale de la commande de jeu, avec les mêmes intervalles et points de contrôle que le test. Employer uniquement l’image autorisée et son empreinte connue.

```powershell
$env:SKY_TURNS_IMAGE = $image
$env:SKY_TURNS_SHA = $sha256
$env:SKY_TURNS_INPUT = $normalInputs
$env:SKY_TURNS_FRAMES = $normalFrames
$env:SKY_TURNS_MAP = $mapFrames
cargo test --locked --offline -p sky-nds --lib 'tests::dungeon_turns::'
cargo test --locked --offline --release -p sky-nds --lib 'tests::dungeon_turns::' -- --include-ignored --nocapture
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --tests -- -D warnings
```

Le test privé exige les deux références. Les tests synthétiques injectent une différence de scène, de tour, de position, de PV, de PP, de cible, d’état, de carte, de hasard et d’ordre. Ils vérifient la détection avant reconvergence et refusent de compter une baisse de PP sur un remplacement de capacité ou d’acteur.

Les deux tests synthétiques passent en développement. En release, les trois tests passent en 279,82 s. Un second passage de 238,76 s vérifie aussi la date exacte du dernier débit, les deux sorties d’acteurs et les quatre baisses du compteur sans tour supplémentaire. Le SHA-256 de la source est inchangé, la révision de la sauvegarde reste nulle et Clippy strict passe.

---

## TLDR

- Les 200 tours de J04, le refus sans coût et les effets observés du combat concordent sur PC.
- Le contrôle se poursuit après le dernier K.O. pour inclure la dépense de PP différée.
