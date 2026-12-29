# SLOT-005 · Reconnaître la partie avant de la lancer

**Vérifié sur Windows x64, édition européenne C2SP révision 0.** Le [lecteur de fiche](../../crates/sky-nds/src/summary.rs) consulte les octets d’une génération après les contrôles du [catalogue](../../crates/sky-nds/src/storage/catalog/read.rs). Il ne lance aucune trame et n’ouvre aucun fichier. Les portraits et les libellés français proviennent de la cartouche déjà vérifiée. Le jeu reste seul responsable de la reprise et de ses effets.

## Comparaison avec le menu du jeu

Le [banc de reprise](../../crates/sky-nds/src/summary/tests/lab.rs) utilise cinq images de laboratoire. Trois sont des sauvegardes normales, dont deux prises à des moments différents du prologue et une après une deuxième mission. Les deux autres précèdent et suivent la consommation d’une même interruption. Chaque essai vérifie le contexte, la génération, le format, la déclaration complète et l’empreinte du contenu avant de lancer une machine indépendante en mémoire.

À la trame 711, les cinq images sont encore intactes. Le masque des caractères du temps de jeu, à la seconde près, et celui du nom du héros concordent avec les pixels du jeu. Les trois noms d’équipe déjà révélés et les quatre libellés de lieu exploitables concordent aussi. Les deux fiches permanentes, leurs niveaux, les noms et les identifiants sont comparés à la RAM. La cartouche fournit les deux portraits dans chaque cas. Pour l’interruption active, poursuivre la séquence de commandes donne exactement les 131 072 octets de la génération consommée.

| Information | Lecture et limite |
|---|---|
| Temps | Le mot à `0x9960` décalé de six bits vers la droite fournit la durée en secondes sur ces cinq témoins. Ce contrôle complète [l’essai des deux délais](M04-resume.md). Il n’emploie aucune cadence de l’écran. |
| Équipe | Le champ de dix octets commence à `0x994e`. Avant que le jeu révèle le nom, le sélecteur l’omet. Les glyphes absents ou les chaînes de contrôle ne se substituent pas aux noms. |
| Membres | Les deux premières fiches de 362 bits à partir de `0x464` sont rapprochées des variables de scénario à partir de `0x38`. Une évolution doit être vérifiée séparément. Toute autre divergence masque le champ concerné. |
| Lieu | Les variables de carte et de lieu sont contrôlées séparément. La carte précédente peut être celle de l’entrée du donjon. Seul l’identifiant du donjon confirmé par la page de reprise sert alors à chercher son nom. |
| Chapitre | Le couple de progression change parfois de chapitre sans changer sa première valeur. Les phases non documentées restent sans numéro. La mention de fin d’histoire est réservée aux étapes 1 à 33 et 35 à 98 de la séquence 29, sous réserve d’un indicateur de progression concordant et d’une partie principale identifiable. |

Les indications de [Project Pokémon sur les fiches](https://projectpokemon.org/home/docs/mystery-dungeon-nds/explorers-of-sky-save-structure-r62/) et les [hypothèses sur la durée et les noms](https://projectpokemon.org/home/forums/topic/14355-pokemon-mystery-dungeon-explorers-of-sky-save-research-revival/) ont servi à chercher les champs, puis à confronter les résultats aux [observations du scénario](M04-start.md) et aux affichages natifs. Les [variables de scénario](https://wiki.skytemple.org/index.php/List_of_Script_Variables) et la [correspondance des chapitres](https://wiki.skytemple.org/Scenario_Main_Values) documentent les autres phases. Le choix éventuel d’un épisode spécial reste au menu du jeu.

## Choisir le décor de nuit

Le [choix du lieu de repos](../../crates/sky-nds/src/summary/rest.rs) conserve le véritable lieu de reprise dans la fiche. Il croise le couple `SCENARIO_MAIN`, l’indicateur `SCENARIO_BALANCE_FLAG`, la carte et, en cas d’interruption, le donjon confirmé. Une ancienne carte d’entrée ne remplace jamais l’étage actif. Si le lieu de repos reste incertain, la [fiche](SLOT-005-selection.md) garde deux paillasses sur un fond neutre. Seuls les membres identifiés sont représentés.

| Repère du scénario principal | Décision |
|---|---|
| 2, puis 3 | Plage avant l’adhésion. Au premier enregistrement, la carte du dortoir confirme que l’équipe dort à la guilde. |
| 9 à 12 | L’annonce à la guilde précède le départ effectif. La côte, la montagne puis le camp de base suivent les étapes de l’expédition. Le dortoir redevient possible dès le retour. |
| 18 à 20 | Plusieurs haltes du futur se succèdent. Un souvenir qui montre la ville actuelle ne fait pas rentrer l’équipe à la guilde. |
| 21 à 24 | Le retour commence sur la plage. La [Falaise Sharpedo](https://bulbapedia.bulbagarden.net/wiki/Sharpedo%27s_Bluff) sert ensuite de refuge à trois couchages. Après les retrouvailles à la guilde, une visite pour lire la lettre ne constitue pas un déménagement. |
| 25 et 26 | Les Terres Illusoires et la Tour du Temps ont des haltes distinctes. Le retour effectif en ville rétablit la base locale. |
| 29, étapes 1 à 5 | Le diplôme et le déménagement sont distincts. L’indicateur passe de 5 à 6 dans la scène d’installation à la falaise. |
| 29 après l’installation | Deux lits permanents à la falaise. Un troisième lit est présent pendant la période stable des étapes 44 à 51. Une halte au [Pic Céleste](https://bulbapedia.bulbagarden.net/wiki/Sky_Peak), dans la Faille Spatiale ou au Cratère requiert également le lieu correspondant. |

Le [contrôle sur la cartouche](../../crates/sky-nds/src/summary/tests/lab/shelters.rs) vérifie 17 descripteurs de variables, 28 correspondances carte–lieu, 26 marqueurs du scénario principal et les sept changements de l’indicateur de progression. Il recherche les [marqueurs](https://wiki.skytemple.org/List_of_Opcodes) dans les corps des scripts attendus, hors tables de chaînes. Il compte aussi les lits dans sept [fichiers de placement](https://projectpokemon.org/docs/mystery-dungeon-nds/pmd2-ssa-r48/). La vérification établit la présence des données. Les [tests de transition](../../crates/sky-nds/src/summary/tests/places.rs) exercent les choix sur des fiches synthétiques. Les parcours réels couverts ici s’arrêtent aux deux premiers chapitres.

Le déblocage ou la fin d’un épisode ne fait pas disparaître le dortoir. Le contrôle distingue les cinq indicateurs d’accès, les valeurs de `SCENARIO_SIDE`, les commandes de fin du carnet et le rôle du duo. Une progression secondaire reconnue peut coexister avec l’histoire principale si les acteurs ordinaires ou le retour au domicile sont confirmés. Un sélecteur alternatif, un acteur d’épisode ou un lieu propre à l’épisode écartent le décor de nuit du duo. Les essais n’établissent pas que le jeu conserve cette progression dans toutes les variantes de sauvegarde.

## Après une évolution

Les variables de départ peuvent conserver l’espèce initiale. À l’étape 98 de la séquence 29, après le passage à l’indicateur 7, le lecteur peut afficher l’espèce du registre si une ou deux relations de [préévolution](https://projectpokemon.org/home/docs/mystery-dungeon-nds/monstermd-file-format-r56/) de la cartouche remontent à l’identifiant initial. Les deux familles d’identifiants de genre restent distinctes. Le contrôle tient compte des conditions de niveau, y compris au stade intermédiaire. Il ne débloque aucune [évolution](https://bulbapedia.bulbagarden.net/wiki/Evolution_%28Mystery_Dungeon%29) et ne remplace aucune donnée de jeu.

Le banc confronte 46 filiations aux deux variantes de genre sur les deux places du duo. Les filiations sans rapport, les changements de genre et les niveaux insuffisants sont refusés. Les exemples sont des données de présentation synthétiques. Ils ne sont jamais chargés dans la machine et ne prouvent pas que chaque forme est jouable ou que toutes les situations de fin de jeu ont été observées.

## Une interruption ne peut servir qu’une fois

Le [manuel Nintendo, pages 10 et 11](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_FR.pdf#page=6) décrit la reprise unique. Le bloc de donjon peut toutefois rester entièrement lisible après consommation, comme le montrait déjà [EXP-0033](EXP-0033-saves.md). La [distinction des marqueurs de reprise](https://projectpokemon.org/home/forums/topic/25859-sky-editor-the-first-save-editor-for-pokemon-mystery-dungeon-explorers-of-sky/page/2/) est recoupée avec les observations locales, les deux enregistrements normaux et la fin de la page de contrôle.

| État identifié | Mot à `0x2c` et octet à `0x1ea28` | Copie autorisée après validation |
|---|---|---|
| Normale, bloc vierge et marqueurs absents | 1 et 6 | Oui |
| Interruption en attente, lieu cohérent et fin de page attendue | 2 et 7 | Non |
| Interruption consommée | 2 et 8 | Non |
| Nouvelle sauvegarde normale après reprise, anciennes coordonnées et bloc résiduel, marqueurs de reprise effacés | 1 et 6 | Oui |
| État inconnu ou incohérent | Autre combinaison | Non |

Le [parcours complémentaire](../../crates/sky-nds/src/summary/tests/lab/route.rs) déclenche une interruption pendant la deuxième mission, la reprend, abandonne la mission puis sauvegarde au lit avec les commandes du jeu. La zone rapide entière et les coordonnées de l’étage sont restées identiques à celles de l’interruption. Le statut de reprise a changé. Une nouvelle machine affiche le lieu de la sauvegarde normale et ne consomme aucune interruption. Un refus fondé sur la seule présence du bloc aurait empêché de copier la nouvelle partie normale.

## Rejouer

Utiliser exclusivement les sorties brutes des [parcours du prologue](M04-resume.md), de la [seconde mission](M04-normal.md) et des [deux générations de l’interruption](M04-isolated-replay.md). Le dossier de chaque génération doit contenir sa déclaration d’origine. Les commandes de reprise et de mission doivent être les mêmes que dans ces essais.

```powershell
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_NATIVE_INPUTS = $initialCommands
$env:SKY_SUMMARY_MISSION = $secondCommands
$env:SKY_SUMMARY_FIRST = $first
$env:SKY_SUMMARY_LATE = $late
$env:SKY_SUMMARY_SECOND = $second
$env:SKY_SUMMARY_QUICK = $quick
$env:SKY_SUMMARY_USED = $consumed
$files = @($image, $initialCommands, $secondCommands, $first, $late, $second, $quick, $consumed)
$before = (Get-FileHash -LiteralPath $files).Hash
if ($before[0] -ne $sha256) { throw 'Unexpected source' }
cargo test --locked --offline --release --lib -p sky-nds summary:: -- --include-ignored --test-threads=1
$result = $LASTEXITCODE
$after = (Get-FileHash -LiteralPath $files).Hash
if ($result -or ($after -join ',') -ne ($before -join ',')) { throw 'Summary check failed' }
```

Les quatorze contrôles synthétiques et les quatre essais privés couvrent les fiches, les parcours natifs, les tables et les placements. Les huit entrées ont conservé leurs empreintes. Aucun fichier de joueur n’a été ouvert. Les autres régions, les contenus modifiés, les épisodes spéciaux en cours de jeu, les sauvegardes de fin de jeu, le matériel Android et les coupures physiques ne sont pas qualifiés par ces résultats.
