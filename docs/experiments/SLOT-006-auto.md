# SLOT-006 · Sauvegardes automatiques par partie

**30 décembre 2026, édition C2SP révision 0, Windows x64.** Chaque partie garde une manuelle et un point automatique visible. Une première entrée en donjon suffit à rendre la partie visible. La dernière manuelle s’ouvre directement. Une auto plus récente offre le choix avec la manuelle et garde le curseur sur l’auto. Une auto seule s’ouvre directement. Le joueur peut la reprendre plusieurs fois.

## Moment de la capture

Le [suivi des entrées](../../crates/sky-nds/src/machine/autosave.rs) attend le premier contrôle du meneur dans un [étage reconnu](../../crates/sky-nds/src/machine/autosave/dungeon.rs). Une entrée d’arène compte. Un menu, le remplacement du meneur ou la réouverture de la même auto ne créent pas un nouvel étage. Les deux rythmes partagent le même point de contrôle.

Sur une [carte hors donjon](../../crates/sky-nds/src/machine/autosave/ground.rs), la carte de destination et le décor actif doivent concorder. L’acteur est présent et le scénario principal et la routine de l’acteur ont tous deux rendu la main. Le trajet du matin illustre le risque. Le champ du dernier décor mentionne encore la salle précédente lorsque le joueur retrouve le contrôle. Le nouveau point conserve l’entrée logique et son lieu. Les [variables de scénario](https://wiki.skytemple.org/index.php/List_of_Script_Variables) et les [structures de scène](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L358-L398) ont guidé les lectures, confrontées aux parcours locaux.

## Production et reprise

Le fichier natif ne change pas spontanément aux escaliers. Les quatre premiers étages du [parcours de référence](M05-progress.md) précèdent la première écriture. Un duplicata du dernier fichier ne suffit donc pas. Le [sérialiseur](../../crates/sky-nds/src/machine/autosave/serializer.rs) confie les routines de la cartouche vérifiée à un processeur neuf sur un bus privé. Les [symboles publics](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L9202-L9224) orientent les observations. Les adresses, ordres des appels et enregistrements sont contrôlés localement. Aucune instruction de jeu n’est distribuée.

- **Simulation.** À l’entrée, prendre les plages nécessaires au programme, aux tables, à la progression et éventuellement à l’étage. Préparer les métadonnées des quatre membres actifs. Exclure les registres et les périphériques de la partie. Le travail de simulation ne dépend plus de la durée du stockage.
- **Rédacteur.** Utiliser les fonctions natives de mise en forme et de somme. Intercepter la destination des écritures complètes sur une mémoire de cartouche privée. Refuser les pages absentes, les tailles non prévues et les appels trop longs. Un point n’est annoncé qu’après validation des deux copies et des contrôles, puis publication confirmée par le [stockage](../architecture/SAVE_SLOTS.md).
- **Sélection.** La [reprise](../../crates/sky-nds/src/machine/resume.rs) s’appuie sur la première option et le curseur du menu français puis la question native de confirmation et les choix Oui et Non. Une entrée du joueur interrompt cette aide. Une question différente, notamment un choix d’épisode, reste au jeu. Les outils de rejeu direct et les profils d’essai ne demandent pas de reprise automatique.
- **Indépendance.** En donjon, la modification de la seule page de contrôle lors du chargement d’une auto reste dans la session. Le [manuel Nintendo, page 11](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_FR.pdf#page=6) décrit la consommation de l’interruption volontaire. Elle est conservée pour cette commande. Dans ce dernier cas, l’équipe doit être lue avant la disparition de la scène et conservée pendant les deux séries d’écritures. L’intervalle observé de 13 trames dépasse la limite de regroupement de huit trames.

## Contrôles sur le poste

| Essai | Résultat observé |
|---|---|
| [Première partie](../../crates/sky-nds/src/machine/autosave/dungeon/tests/catalog.rs) | Avant la première manuelle, contrôle de l’auto publiée puis deux ouvertures par le sélecteur. En simple et double écran, contrôle du meneur à 886 trames sans autre commande. Même fichier et même séquence, génération manuelle 0. |
| [Parcours en donjon](../../crates/sky-nds/src/machine/autosave/dungeon/tests.rs) | Quatre étages, l’arène de la plage, trois étages de la seconde mission et ses six étages en [temps réel](../../crates/sky-nds/src/machine/tests/realtime/pilot.rs). Les 14 points ont repris à froid. Comparaison des 1 792 cases, des acteurs, positions, PV, PP, objets portés et au sol, sac, argent, mission et progression. |
| [Guilde](../../crates/sky-nds/src/machine/tests/automatic.rs) | La séquence du matin donne la première auto après les dialogues. Deux ouvertures puis montée de l’escalier. La salle suivante produit une autre auto, elle aussi réouverte deux fois. Même lieu, composition, progression, sac, argent et client sur chaque reprise. La manuelle d’origine reste identique. |
| [Sélecteur et pannes](../../crates/sky-nds/src/storage/catalog/tests/automatic.rs) | Deux parties indépendantes, nouvelle manuelle prioritaire, archive, récupération, saturation de la file et erreur de publication. Les [deux coupures de processus](../../crates/sky-saves/src/store/automatic/tests.rs) encadrent le remplacement d’un fichier. |
| Windows | Le parcours masqué du prologue et ses deux reprises retrouve les 72 paires d’images et la manuelle de 131 072 octets. L’alternance des deux parties et la consommation de la seule interruption volontaire passent aussi. |
| Visuel | Les 25 panneaux de l’interface et de la maquette approuvée concordent au pixel près à 1 920 × 1 080 et 1 240 × 1 080. Les exemples incluent les écrans de choix, les noms longs, le défilement, l’auto seule, un à quatre membres et le repli mono-écran. Les deux états de publication concordent sur le cadrage de 960 × 540. |
| Android sur hôte | 15 contrôles d’activité et de limites, 11 paires d’images au passage JNI et quatre contrôles Canvas sur API 35. Sur un deuxième emplacement, le lecteur transmet les états d’écriture puis de succès. Deux redémarrages de la même auto aboutissent à la même paire d’images et la manuelle choisie ensuite à un autre lieu. Les deux fichiers sont inchangés. Seuls trois mots supplémentaires sont transmis par trame sur demande du lecteur. |

Dans le quiz, retarder la validation de deux partenaires laisse le portrait neutre pendant 33 trames avant l’expression heureuse. À la cadence simulée cela représente 551,6 ms. Les [portraits du sélecteur](../../crates/sky-nds/src/selection/portraits.rs) changent après 552 ms de sélection stable. Un mouvement change la cible du délai. En l’absence du sourire, conserver le portrait neutre de la même forme. Les deux paillasses restent liées aux protagonistes.

**Coût indicatif.** La dernière campagne de 14 entrées mesure entre 0,169 et 0,409 ms de préparation sur le fil de jeu et environ 98 à 168 ms préparation comprise pour produire les octets sur le poste, hors publication. Sur vingt images synthétiques déjà formées, la médiane de mise en file est de 5 µs et le P95 de 9 µs. La confirmation prend respectivement 15,1 et 18,0 ms sur ce test séparé. Les charges concurrentes et l’absence de stockage physique Android interdisent d’extrapoler ces durées.

## Reproduction

Utiliser une source locale contrôlée, les commandes et les générations de test de [SLOT-005](SLOT-005-selection.md) et du [banc de rythme](QOL-005-temps-reel.md). Affecter `SKY_QOL_IMAGE` et `SKY_QOL_SHA` aux mêmes entrées que `SKY_MENU_IMAGE` et `SKY_MENU_SHA`, et `SKY_QOL_INPUT` aux commandes du prologue. Pour les contrôles de rendu, indiquer un nouveau dossier privé sous `target` dans `SKY_SLOT_OUTPUT`.

```powershell
cargo test --locked --offline --release -p sky-saves
cargo test --locked --offline --release -p sky-nds --lib -- machine::autosave:: machine::tests::automatic:: machine::tests::realtime::pilot::private_realtime_floor_autosaves --include-ignored --nocapture --test-threads=2
cargo test --locked --offline --release -p sky-nds --lib selection::view::tests::autosave::private_autosave_panels -- --exact --ignored
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop -- session::tests::desktop::private_desktop_full_route session::tests::desktop::slots:: --ignored --test-threads=2
./tools/android/tests/selection-host.ps1 -Image $image -ExpectedSha256 $sha256 -Reference $reference -FirstInputs $menuCommands -ResumeInputs $resumeCommands -Capture -NoticeFrame $scene -AutoInputs $env:SKY_SECOND_INPUTS
```

**Limites.** La Thor, la perte électrique, les chapitres tardifs, les épisodes spéciaux et toutes les formes de cartes ou de missions ne sont pas qualifiés. Les comparaisons mesurent des parcours joués sur hôte et des fiches de présentation contrôlées. Les registres, sauvegardes et captures restent privés.
