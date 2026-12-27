# EXP-0067 · Conserver le rôle des écrans sans décor étendu

**VERIFIED pour la détection sur Windows x64, C2SP européen révision 0, 27 décembre 2026.** Sur 861 relevés complets, le [lecteur](../../crates/sky-nds/src/world/role.rs) reconnaît 322 scènes au sol et 492 en donjon. Les 47 autres conservent l’ordre natif. Deux cas de donjon gardent ainsi leur orientation malgré le refus du décor étendu. Ces résultats portent sur le rôle logique. Ils ne mesurent pas la synchronisation physique des deux écrans.

## Usage et limites

`detect(ram, io, oam, bg)` reçoit les données d’une même image, dont les 2 048 octets de la table d’objets des deux moteurs. Le rappel lit un demi-mot à un décalage pair en octets dans le plan du moteur demandé. Une réponse `Some(Ground)` ou `Some(Dungeon)` permet de présenter le contenu A courant en haut et le contenu B courant en bas. Une réponse `None` laisse les deux écrans dans leur ordre d’origine.

La détection s’emploie comme repli lorsque la présentation étendue échoue. Elle n’autorise aucune donnée supplémentaire. Ne conserver ni atlas, ni fenêtre, ni carte, ni statut, ni zone tactile de l’image précédente. La [carte du monde](EXP-0046-secondary.md), le [panneau d’équipe](EXP-0054-party.md) et les [fenêtres](EXP-0042-transcript.md) gardent leurs propres contrôles. Le rôle ne crée aucune commande graphique. Un échec au milieu d’un changement de scène ne doit jamais reprendre un ancien rôle par temporisation.

## Signaux contrôlés

Les [groupes chargés](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17231-L17242) et le [mode de jeu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17730-L17741) donnent une première indication. Les [valeurs documentées](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L20-L95) distinguent notamment les menus de l’aventure normale. Un passage au titre du jeu conserve cependant le groupe 13 et le mode 2. Ces seuls champs auraient orienté les écrans à tort.

Le lecteur exige le mode 2, les deux moteurs actifs, A orienté vers l’écran tactile d’origine, les registres d’affichage et de BG3 des profils vérifiés, aucune capture en cours et aucune atténuation active de A. La [permutation matérielle](https://mgba-emu.github.io/gbatek/#4000304h---nds9---powcnt1---graphics-power-control-register-rw) et les [effets de luminosité](https://mgba-emu.github.io/gbatek/#4000050h---bldcnt---color-special-effects-selection-rw) sont contrôlés séparément. Les deux valeurs de rôle correspondent ensuite à des preuves différentes.

### Sol

Le groupe 13 doit réussir la [vérification de la carte au sol](EXP-0035-ground.md). Un fragment d’acteur actif doit avoir son origine dans l’image et ses trois attributs matériels doivent coïncider avec exactement un objet de A. Les coordonnées repliées, un personnage absent, un motif de titre ou une correspondance ambiguë ne suffisent pas. Cette voie conserve le contrôle des tuiles de fond. Si ce contrôle lui-même échoue, l’ordre natif reste prioritaire.

Le panneau B peut rester volontairement noir pendant toute une scène jouée. C’est le cas de 88 observations avec distribution active et sans fenêtre de B. Exiger systématiquement une luminosité neutre de B interromprait ces scènes.

### Donjon

Le groupe 14 exige une luminosité neutre sur B, deux pointeurs identiques et valides vers la scène et un [contrôleur de B](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L13177-L13187) stabilisé. Le lecteur contrôle le [type de panneau et la phase du fondu](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L1434-L1452) et confronte les quatre mots à partir de `+0x14` de la [structure](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L1792-L1813) aux deux profils locaux. Le mot à `+0x1c` est une signature observée dont la fonction reste inconnue.

| Profil admis | Option | Type du contrôleur | Phase stable |
| --- | ---: | ---: | ---: |
| Commandes | 0 | 2 | 5 |
| Carte et équipe | 3 | 3 | 5 |

Le point de vue doit viser une case réelle et un des quatre membres actifs. L’entité, son entrée dans la table, la case occupée, le pointeur de fiche, l’indice d’équipe et les PV doivent concorder. Le lecteur autorise le suivi d’un coéquipier. Il ne consulte ni les tuiles du donjon ni les nombres affichés dans le bandeau de combat. Un défilement en attente pendant un sprint n’invalide donc pas l’orientation.

Deux cas distinguent cette règle de celle du [décor](EXP-0034-dungeon.md). Dans un menu, la caméra quitte le chef sans passer par le profil de ciblage du décor. Plus tard, le plan A2 change de priorité et de mélange alors que les nombres du bandeau sont vidés. Les deux conservent une cible réelle et un contrôleur B stable. À l’inverse, trois images de début d’étage encore atténuées restent natives malgré un fond exploitable.

## Contrôles sur relevés

Un banc privé compare la détection Rust à un classement structurel indépendant des mêmes relevés filtrés. Ce classement examine l’état des scènes, les contrôleurs et les membres actifs. Pour le sol, il vérifie notamment les dimensions, le mode de rendu, la caméra et la présence d’un acteur en scène. Le test Rust exige en plus un fragment d’objet réel. L’accord ne constitue pas un jugement visuel des 861 compositions.

| Série | Instants | Sol | Donjon | Ordre natif |
| --- | ---: | ---: | ---: | ---: |
| Parcours général | 324 | 175 | 133 | 16 |
| Parcours à quatre | 374 | 10 | 359 | 5 |
| Sac et options | 23 | 23 | 0 | 0 |
| Lancement et navigation | 53 | 27 | 0 | 26 |
| Retour au sol | 87 | 87 | 0 | 0 |
| Total | 861 | 322 | 492 | 47 |

Les 861 réponses concordent. Les scènes classées comprennent 116 vues au sol et 332 en donjon avec au moins une fenêtre de A, ainsi que 19 instants de sprint dont neuf avec défilement en attente. Les 492 donjons restent reconnus quand le banc neutralise les tuiles et la table d’objets. Les 322 scènes au sol refusent une table d’objets vide et, séparément, des témoins graphiques nuls. Elles demandent au total 5 670 lectures de fond.

Le banc modifie ensuite un seul champ à la fois sur les 814 réponses positives. Neuf variantes portent sur la permutation, les alimentations, la capture, la configuration du fond, le blanc forcé, la luminosité ou le mode de jeu. Les 7 326 essais sont refusés. Les relevés d’origine sont inchangés. Enfin, 105 relevés filtrés plus sévèrement sont refusés sans lecture graphique. Ils ne servent pas à conclure sur leur contenu d’origine.

## Reproduction

Le [lecteur](../../apps/android-player/src/PlayerBlitter.java) distingue les commandes dessinables et le rôle du panneau. En sortie double, une détection valide sans extension envoie les pixels natifs A en haut avec leurs coordonnées tactiles, et B en bas. Le mode DS rend immédiatement les commandes à la disposition originale. Le [canevas de secours](../../apps/android-player/src/PlayerCanvas.java) reprend les mêmes rectangles et la même phase que le rendu GLES. Les préférences L3 et R3 sont privées à l’application, sans écriture de réglage système.

Le [test de routage](../../tools/android/tests/PlayerRouteCheck.java) vérifie séparément six formats, les deux rôles, le passage à un écran, la sortie R3 sur la même publication, les limites du tactile et la phase à mi-chemin. Il compte 40 soumissions et 38 chargements de texture, les deux phases supplémentaires ne rechargeant rien.

Les [huit tests synthétiques](../../crates/sky-nds/src/world/role/tests.rs) passent dans le banc Rust isolé, de même que Clippy sur ces sources. Après déclaration du module, lancer `cargo test --locked --offline -p sky-nds --lib world::role::tests`. Les cas construits couvrent le menu d’un coéquipier, le sprint, les pointeurs invalides, les vues tronquées, les deux mécanismes de fondu, les objets masqués ou dupliqués et un changement de mode après une lecture valide.

Les épisodes spéciaux, sauvetages, variantes de ROM et autres profils du panneau B ne sont pas qualifiés. Un échec du témoin de carte au sol ou l’absence de tout fragment ancré dans l’image peut encore provoquer un retour natif. La continuité du pointeur tactile, le redimensionnement de surface et la cadence Android restent à éprouver dans le lecteur.

---

## TLDR

- Le rôle des écrans est reconnu sur 814 des 861 instants contrôlés. Les 47 autres restent dans l’ordre natif.
- Deux défauts de décor et les 19 instants de sprint gardent le bon rôle logique en donjon.
- Le lecteur n’autorise que le placement des deux images courantes. Les autres informations restent soumises à leurs propres contrôles.
