# BAL-005 à BAL-007 · Les cinq familles dans le jeu

**30 décembre 2026 · C2SP européen révision 0 · français.** [Lancement, équipes et guide des étages](../features/FAMILLES.md). Les trois fiches décrivent un seul profil facultatif. Leurs essais couvrent la progression, les combats et le choix du duo. Les [dessins de chaque forme](GFX-020-equipe.md) suivent une validation distincte.

## BAL-005 · Progression et Forêt Trompeuse

**VERIFIED sur PC.** Le [montage](../../crates/sky-nds/src/families.rs) consomme le tampon déjà vérifié en lecture seule. Il contrôle l’exécutable, les tables et les emplacements libres, puis reconstruit uniquement les ressources concernées en mémoire. Un conflit d’identifiant, une référence incohérente ou un second montage annule l’ouverture. Aucun fichier de jeu transformé n’est écrit. L’empreinte de contexte dépend du profil, de la source et du résultat complet.

- Sous Windows, `--families` sélectionne `private/desktop-families`. Sans option, le lecteur garde `private/desktop`. Les dessins supplémentaires du profil sont installés avec lui.
- Sous Android, le lecteur contrôle d’abord la cartouche. La présence du répertoire `files/use-families` sélectionne `files/families`. Le script peut poser ou retirer ce témoin sans déplacer les parties. Les emplacements d’essai du mode d’origine restent réservés à ce mode.
- Dans les [fiches](../../crates/sky-nds/src/families/species.rs), les deux séries de quinze entrées libres sont 537 à 551 et 1137 à 1151. Chaque genre garde les bons prédécesseurs. Les trois Lougaroc comptent pour une seule espèce dans le journal. Le banc compte 14 espèces avec une entrée ancienne et les 13 nouveaux numéros dans les deux séries. L’index français et son inverse préservent l’ordre relatif précédent. La limite de dix caractères donne Lougaroc D, Lougaroc N et Lougaroc C.
- Les [courbes](../../crates/sky-nds/src/families/growth.rs) donnent les bons résultats pour 3 000 combinaisons de forme, genre et niveau. Les 556 autres blocs sont intacts. Les [deux tables de capacités](../../crates/sky-nds/src/families/learnsets.rs) comprennent les coups hérités, les signatures et une CT compatible par lignée.
- Les essais de la [Source](../../crates/sky-nds/src/families/species/tests/native.rs) couvrent les seuils et 48 configurations avec des objets en réserve ou dans le sac. Les niveaux 24 et 25 distinguent en particulier la Pierre Nuit. Seul l’objet retenu est débité. Chaque évolution effectuée ajoute 10 PV et 5 aux quatre autres statistiques. Le [rappel](../../crates/sky-nds/src/families/learnsets/tests/reminder.rs) inclut les évolutions tardives au niveau 100, les deux genres, les trois branches et la conservation des quatre attaques. Contrôle de la compatibilité des CT en équipe et en réserve. Le banc appelle les routines du jeu avec des membres préparés. Le parcours des boutiques et la consommation d’une CT restent à jouer.

### Rencontres

Les [listes d’étage](../../crates/sky-nds/src/families/encounters.rs) ajoutent 28 lignes dans 20 listes partagées, soit 38 étages ordinaires sur six donjons. Sur les 981 listes, les autres restent identiques. Les ajouts partagent les intervalles les plus larges. Le jeu filtre les espèces selon l’histoire puis choisit au plus 14 candidats ordinaires. Un tirage peut donc ne présenter aucune nouvelle espèce. Le besoin maximal calculé en sprites atteint 343 040 octets sur 360 448.

Dans la Forêt Trompeuse, les 15 formes se répartissent sur les étages 1 à 13. Le groupe de l’étage 14, les combats fixes, la Guilde et la Source ne reçoivent aucun ajout. Les seuils de scénario 3 pour les bases et 5 pour leurs évolutions restent soumis aux autres règles de l’aventure.

**VERIFIED sur des étages préparés.** Les [essais du générateur](../../crates/sky-nds/src/families/encounters/tests/native.rs) commencent par une partie neuve. Pour ce banc seulement, le premier escalier reçoit le donjon, l’étage et l’avancement à contrôler. Les scripts du jeu produisent le terrain et choisissent les occupants. Le contrôle négatif au Mont Hérissé bloque Rocabot avant le seuil. Contrôle des cinq habitats puis des étages 2 et 11 de la forêt. Dans la forêt, la routine d’autorisation de recrutement écarte les quinze formes dans les deux genres pendant l’examen, puis les accepte au retour.

Sur le retour en forêt après l’examen, un Brindibou de niveau 11 apparaît à l’étage 2. Le [test de recrutement](../../crates/sky-nds/src/families/encounters/tests/native/recruit.rs) prépare la distance, le niveau du meneur, un adversaire à 1 PV et le tirage pour rendre l’offre reproductible. Accepter ajoute le troisième équipier avec ses statistiques, ses quatre coups et son enregistrement dans le rassemblement. Après l’interruption volontaire en forêt et une reprise dans une machine neuve, Brindibou conserve son niveau, ses statistiques, son talent et ses quatre coups. Refuser laisse les deux membres initiaux. Cette expérience vérifie le déroulement de l’offre. Elle ne mesure pas sa fréquence dans une partie normale.

## BAL-006 · Capacités et talents

Le [combat](../../crates/sky-nds/src/families/signatures/battle.rs) conserve le ciblage, les jets de réussite, les résistances et la dépense de PP du programme. Les entrées libres 413 à 417 restent des capacités distinctes dans les deux tables, l’aide française, la sauvegarde et le rappel. Les animations de combat réemploient des effets du support fourni.

| Contrôle en donjon | Résultat observé |
|---|---|
| Tisse Ombre | Ligne limitée à quatre cases. La restriction porte sur le déplacement et s’arrête après un tour. Aucune prolongation sur la cible déjà liée. |
| Feu Ensorcelé | Baisse d’un cran d’Attaque Spéciale à deux cases maximum. |
| Sheauriken | Deux jets possibles pour le même adversaire. Un K.O. au premier impact laisse intact le suivant dans la ligne. |
| Vif Roc | Une frappe à une ou deux cases, sans action supplémentaire. |
| Explonuit | Deux ennemis adjacents visés, allié voisin épargné. Le programme teste séparément les 30 % de baisse de précision. |
| Illusion | Un seul leurre par porteur allié et par étage. L’attaque du porteur le rompt. Les zones, boss, ennemis sauvages et la suppression du talent sont contrôlés séparément. |
| Griffe Dure | Sur trois morsures admissibles, dégâts de 23 à 26, 18 à 21 et 8 à 9. Arrondi après les modificateurs natifs. Un seul bonus par occasion d’agir. |

**VERIFIED** pour 23 commandes préparées, y compris les quatre cas hors portée. Un seul PP débité par commande. Les [essais synthétiques](../../crates/sky-nds/src/families/signatures/battle/tests/synthetic.rs) isolent aussi le cumul, les boss et les mauvais contextes. Les alertes du temps réel gardent la portée maximale de quatre cases des deux nouveaux tirs.

## BAL-007 · Héros et partenaires

Le [questionnaire](../../crates/sky-nds/src/families/quiz.rs) conserve la réponse sur la précédente aventure, les huit questions tirées, le choix du genre, l’aura et le clavier. Les [dix situations françaises](../../crates/sky-nds/src/families/quiz/questions.rs) ont trois réponses chacune. Deux apparaissent dans chaque partie, d’après le tempérament dominant après les huit questions. Une égalité suit l’ordre des traits tirés. Pour le trait naïf, le second trait précise la manière dont le joueur accorde sa confiance.

Chaque réponse supplémentaire ajoute un point à l’un des seize tempéraments et de zéro à deux points à la famille pressentie. Le résultat inédit demande quatre points, ou trois si un trait avait déjà atteint huit et que le résultat final du jeu confirme la famille. Dans les autres cas, le jeu statue avec l’ensemble des points du tempérament. Il n’y a aucun tirage supplémentaire.

| Résultat inédit | Garçon | Fille | Total |
|---|---:|---:|---:|
| Brindibou | 2 693 | 2 673 | 5 366 |
| Feunnec | 2 242 | 2 315 | 4 557 |
| Grenousse | 2 409 | 2 329 | 4 738 |
| Rocabot | 2 481 | 2 550 | 5 031 |
| Zorua | 2 627 | 2 776 | 5 403 |

**Simulation.** Sur 100 000 questionnaires à réponses équiprobables, 25 095 donnent un nouveau héros. Les 32 résultats d’origine restent accessibles. Les 882 ordres de présentation vérifiés couvrent 42 résultats et 21 rotations. Au plus 25 partenaires sont proposés, avec au moins un nouveau choix sur la première page et sans type commun. Ces nombres évaluent la couverture du calcul. Les préférences des joueurs restent inconnues.

**VERIFIED en français.** Les lignes les plus larges mesurent 178 pixels sur 222 pour les questions, 130 sur 194 pour les réponses et 200 sur 222 pour les descriptions. Les [cinq parcours par commandes](../../crates/sky-nds/src/machine/tests/families/story.rs) arrivent au premier donjon avec Brindibou et Feunnec, Feunnec et Grenousse, Grenousse et Rocabot, Rocabot et Zorua, puis Zorua et Brindibou. Les dix questions ont été contrôlées dans le rendu du jeu. Les résultats, le nom, les deux identités, les PV, les niveaux, les talents, les coups et les PP sont contrôlés à la création ou après reprise à froid. Une partie du profil est refusée par le jeu d’origine.

Le duo Grenousse et Rocabot passe aussi les quatre étages du premier donjon et le combat de la plage. La sauvegarde ordinaire du dortoir reprend au chapitre 2 dans une machine neuve. Ces parcours utilisent les commandes du jeu, sans modifier l’état du scénario.

## Reprise et contrôles d’affichage

L’interruption native enregistre le niveau de précision et les membres, sans préciser si une baisse vient d’Explonuit ou si le leurre d’Illusion est encore disponible. Le lecteur conserve ces deux informations dans l’annexe liée à la génération exacte, avec 21 octets supplémentaires en donjon. Les autres profils conservent leur annexe d’origine. La lecture rejette les valeurs impossibles et les annexes tronquées. Les témoins utilisent un répertoire temporaire, sans ouvrir de partie personnelle.

**VERIFIED.** La première version perdait le leurre inutilisé lors d’une reprise. Un parcours avec Zorua vérifie successivement l’auto du premier étage, l’interruption volontaire, le démarrage à froid et le premier tour repris. La charge reste disponible. Les cas synthétiques distinguent les acteurs, les leurres consommés et les baisses de précision extérieures. Lors du seul chargement d’une interruption brute hors lecteur, ou si l’annexe d’une interruption manuelle manque, la règle prudente considère les leurres des membres présents comme consommés et les précisions déjà réduites comme affectées jusqu’à récupération.

Le [pack témoin](../../crates/sky-art/src/tests/families.rs) contient quatre points distincts avec des données d’animation, pour Grenousse et les trois Lougaroc, sans affectation par place dans l’équipe. Le premier essai du [rendu Windows](../../apps/desktop-player/src/session/tests/families.rs) a révélé une demande de sourire sans repli autorisé. Le pack ne contenait que le neutre de la forme demandée. Le lecteur privilégie maintenant son portrait neutre sur celui d’une autre espèce. Le témoin est présent sur les 89 images correspondantes du résultat, avec des poses du pack sur 2 366 images de donjon. Les portraits natifs des anciens personnages gardent leur priorité en mode Compléter.

Sur la première sauvegarde automatique du même parcours, le repère du héros est visible sur 16 pixels du sélecteur avec un puis deux écrans. Ce contrôle ouvre le lecteur de parties avant toute trame du jeu. Les essais de sommeil vérifient les deux orientations du duo, les quinze formes et les deux genres. Deux poses complètes peuvent remplacer les images de la cartouche. Si une phase manque, les deux phases et leur rythme restent ceux de la cartouche.

## Reproduire sur le poste préparé

Le [guide de construction](../BUILD.md) indique la chaîne Rust et les prérequis. Les essais privés utilisent seulement la paire locale vérifiée, des commandes d’entrée et le pack de marqueurs. Pour les replays, renseigner des chemins absolus vers les fichiers ignorés issus de la campagne locale. Les cinq routes du quiz s’appellent `537.txt`, `540.txt`, `543.txt`, `546.txt` et `550.txt`. Le parcours plus long utilise `guild.txt` et les numéros de trame de la première capacité dans `guild.moves`. Le banc de combats conserve le prologue à durée fixe en désactivant les deux questions supplémentaires uniquement dans sa configuration de test.

```powershell
$env:SKY_FAMILIES_SOURCE = (Resolve-Path private).Path
$env:SKY_FAMILIES_INPUT = (Resolve-Path target/menu-pilot/normal.txt).Path
$env:SKY_FAMILIES_RESUME = (Resolve-Path target/menu-pilot/initial.txt).Path
$env:SKY_FAMILIES_ROUTES = (Resolve-Path target/families-proof/verified-inputs).Path
$env:SKY_FAMILIES_ART_ROUTE = Join-Path $env:SKY_FAMILIES_ROUTES '543.txt'
$env:SKY_FAMILIES_MARKERS = (Resolve-Path private/visuals-families-check/families-check.skypack).Path
$env:SKY_FAMILIES_SCRATCH = Join-Path (Resolve-Path target).Path ([guid]::NewGuid().ToString('N'))
cargo test --locked --offline --release -p sky-nds --lib families:: -- --include-ignored --test-threads=4
cargo test --locked --offline -p sky-nds --lib private_families_use_complete_sleep_pairs_only -- --ignored
cargo test --locked --offline --release -p sky-art --lib tests::families:: -- --ignored
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop private_family_art_during -- --ignored
cargo test --locked --offline --release -p sky-player --lib roster:: -- --ignored
```

**Coût observé sur Windows x64, release.** Trois démarrages alternés, 360 trames chacun, coût de préparation médian de 64,6 ms en plus de la lecture vérifiée. Sur les 1 080 trames de chaque mode avant le questionnaire, cycles, écrans, échantillons et sauvegarde concordent. Les médianes de calcul sont de 1,85 ms en mode d’origine et 1,81 ms en mode Familles. Les 95ᵉ centiles sont de 7,94 et 7,90 ms. Ces mesures hors écran ne prouvent aucun gain, aucune cadence physique et aucun résultat thermique.

## Résultats de la campagne

- **Windows x64.** `cargo build --locked --offline --release -p sky-desktop` produit le lecteur. `cargo xtask validate` et `cargo xtask test --release` donnent chacun 1 127 tests réussis, aucun échec et 122 essais sur demande. Les 63 contrôles ciblés du filtre `families::` incluent les campagnes privées du cœur. Quatre essais complémentaires passent pour les poses de repos, les clés du pack, les images du lecteur Windows et le sélecteur de profil Android. Ne pas additionner ces résultats, certains tests sont communs.
- **Android ARM64.** `cargo ndk --target arm64-v8a --platform 26 build --locked --offline --release -p sky-player --lib` et Clippy strict sur la même cible passent. `llvm-readelf` identifie une bibliothèque AArch64 avec quatre segments de chargement alignés sur 16 Kio. Les simulations PowerShell couvrent le retour au profil initial, le refus d’une session occupée et six combinaisons d’installation de visuels. Aucun téléphone sollicité.
- **Intégrité.** L’empreinte locale de la cartouche reste identique après la campagne. Les commandes de test utilisent des parties temporaires. Aucun dessin, enregistrement de jeu ou résultat privé n’est versionné.

**Limites.** La traversée continue de la campagne jusqu’à l’examen, la navigation de la Source, les épisodes spéciaux, une session prolongée et la jouabilité physique sur Thor restent à éprouver. Aucun APK produit pour cette modification. Les essais de marqueurs ne valident pas l’apparence des quinze personnages.

## Sources de comparaison

**DOCUMENTED.** Le [manuel français](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_FR.pdf#page=4), les pages sur le [questionnaire](https://wiki.skytemple.org/Personality_Quiz), les [listes de départ](https://wiki.skytemple.org/Starter_List) et le [tutoriel de choix direct](https://wiki.skytemple.org/QuizMenuTool_Tutorial) décrivent des approches différentes. Le projet garde l’inférence par les réponses et le menu existant afin de préserver les anciens résultats. Les descriptions des [tables du prologue](https://github.com/UsernameFodder/pmdsky-debug/blob/master/symbols/overlay13.yml#L229-L325), de la [progression](https://projectpokemon.org/home/docs/mystery-dungeon-nds/m_levelbin-file-format-r55/), des [capacités](https://projectpokemon.org/home/docs/mystery-dungeon-nds/waza_pbinwaza_p2bin-file-format-r58/) et du [rappel](https://github.com/UsernameFodder/pmdsky-debug/blob/master/symbols/overlay18.yml) ont servi de repères. Les structures et les emplacements ont été contrôlés sur le support européen fourni. Aucune reprise de code externe.

Les [étapes du scénario](https://wiki.skytemple.org/index.php/List_of_Script_Variables#0x13_-_SCENARIO_BALANCE_FLAG) et la [Forêt Trompeuse](https://www.pokebip.com/page/jeux-video/pokemon-donjon-mystere-explorateurs-du-ciel/liste-donjons/24-foret-trompeuse) situent les rencontres et la restriction du premier passage. La répartition par étage, les taux et le barème des nouvelles réponses sont des choix du projet.
