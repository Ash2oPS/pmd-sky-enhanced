# EXP-0060 · Altérations des membres actifs

**VERIFIED partiel sur Windows, 27 décembre 2026, C2SP européen révision 0.** Le [lecteur](../../crates/sky-nds/src/world/dungeon/conditions.rs) distingue 32 effets défavorables. Les relevés réels valident l’association avec l’équipe et une baisse de précision. Les autres résultats positifs reposent sur les structures publiées et des essais synthétiques. Aucune image ni donnée nominative n’est nécessaire.

## Périmètre

`Dungeon::conditions(&party)` contrôle de nouveau [les membres et les valeurs du HUD](EXP-0039-party.md). La réponse conserve les quatre positions, même si certaines sont vides. Pour le [panneau B](EXP-0054-party.md), utiliser l’indice du membre relié à la ligne. Le lecteur ne trie personne. Une équipe non reconnue ou différente donne quatre absences. Un état invalide dans une fiche reconnue écarte cette fiche seule. Une réponse ne vaut que pour la même image.

- `active` réunit les effets pris en charge. Plusieurs familles peuvent agir ensemble. Les variantes d’une famille s’excluent, par exemple brûlure, poison, poison sévère et paralysie. Zéro ne garantit pas la pleine santé.
- `icons` est le sous-ensemble des mêmes bits confirmé par les indicateurs natifs. Le jeu peut alterner plusieurs icônes ou n’en affecter aucune. Le lecteur ne promet pas qu’une icône particulière soit actuellement dessinée.
- Une icône résiduelle, un compteur voisin ou des PV faibles ne créent aucun état. La paralysie, par exemple, n’a pas d’indicateur dédié dans la table observée. Le sommeil, le cauchemar et la sieste partagent le même indicateur. Le gel utilise le second mot. Un même indicateur de blocage peut aussi correspondre à deux effets ignorés.
- Seuls les deux masques sont renvoyés. Aucun détail d’ennemi, nom, durée restante, position ou valeur de multiplicateur ne sort du lecteur. Aucun effet ne modifie les règles invitées.

## Fondement de la lecture

La documentation [pmdsky-debug, révision bc25332](https://github.com/UsernameFodder/pmdsky-debug/tree/bc253325e1803e543df1049ff6c0f08d24cc901e) donne les [modificateurs et les groupes d’états](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L63-L219), les [valeurs de chaque groupe](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L279-L450), la [rotation des icônes](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L261-L310), leurs [identifiants](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L1507-L1543) et la [mise à jour des indicateurs](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L984-L996). Le code utilise des contrôles propres, sans incorporer les tables du jeu.

La fiche vérifiée mesure `0x240` octets. Les modificateurs commencent à `+0x24`, les groupes à `+0xa9` et les deux mots d’icônes à `+0x218`. Six étapes dans l’intervalle 0 à 20 sont comparées à 10. Les quatre multiplicateurs signés à huit bits de fraction sont comparés à 256. Une valeur non positive est ambiguë et entraîne un refus prudent. Pour les groupes, le sélecteur prime sur les compteurs. Le compte à rebours du chant constitue un cas particulier sans sélecteur séparé. Le lecteur refuse `0xff` et ne déduit aucune durée d’une autre famille. La sentinelle de sommeil permanent est exclue.

## Essai local

Le banc privé lit les champs nécessaires de deux séries déjà filtrées. Un premier passage indépendant vérifie l’overlay, les deux adresses de scène, le lien entité–fiche, l’indice et l’appartenance à l’équipe. Les tables des neuf groupes à indicateurs contrôlées dans l’overlay européen sont identiques aux 498 instants structurellement admissibles. Sur leurs 1 716 observations de membres, les 56 baisses de précision d’un cran coïncident toutes avec l’indicateur 28. Les 1 660 autres n’ont ni réduction ni cet indicateur. Ces observations répétées ne correspondent pas à 56 événements distincts.

Le second passage appelle le vrai `Dungeon::probe` avec le plan A, puis `party` et `conditions`. Le premier essai isolé a été répété après raccordement, avec 18 vues supplémentaires du parcours à quatre.

| Série | Instants lus | Donjon vérifié | Équipe vérifiée | Membres | Baisses confirmées |
| --- | ---: | ---: | ---: | ---: | ---: |
| Parcours à deux | 324 | 133 | 118 | 236 | 56 |
| Parcours à quatre | 374 | 361 | 357 | 1 428 | 0 |
| Total | 698 | 494 | 475 | 1 664 | 56 |

Aucune des 1 664 fiches admises n’a été rejetée. Les 236 positions vacantes sont restées absentes. Une variation synthétique d’un niveau dans l’équipe fournie au lecteur a entraîné 475 refus sur 475, sans écriture dans les relevés. Deux équipes de même composition et de mêmes valeurs peuvent toutefois être identiques pour ce contrôle. Il faut relire les données à chaque instant.

## Vérification indépendante de l’icône

Le parcours à deux offre un témoin supplémentaire. Le [contrôleur européen](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L13119-L13138) contient [22 entrées de 80 octets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L2653-L2708). Pour les 56 observations de précision abaissée, une seule entrée active correspond à la fois à l’identifiant d’apparition et à l’espèce apparente du membre. Sa position concorde avec celle du corps. Le drapeau 28 est à chaque fois sélectionné pour la tête et l’affichage est permis. Aucune de ces entrées ne demande de duplication sur B.

La position du membre plus son décalage d’icône, moins la caméra et un décalage de 8 pixels vers la gauche et 24 vers le haut, donne exactement un objet A de 16 × 16 pixels en huit bits à la [palette attendue](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L12539-L12548) dans chacun des 56 cas. Aucun candidat de ce type aux positions calculées sur les 212 fiches structurelles sans altération du même parcours. Les attributs hors position du dernier gabarit d’envoi concordent dans 55 cas. L’indice graphique diffère dans le dernier cas. Un objet soumis ne prouve pas sa visibilité après recouvrement par les autres plans. Cette expérience reste séparée du lecteur public.

## Reproduction et limites

La commande `cargo test --locked --offline -p sky-nds --lib world::dungeon::conditions::tests` réussit les [huit tests](../../crates/sky-nds/src/world/dungeon/conditions/tests.rs). Ils vérifient les sélecteurs, les combinaisons admises, les indicateurs manquants, décalés ou partagés, les modificateurs, les trous dans l’équipe, les états inconnus et les fiches tronquées.

Pour confirmer une autre altération en jeu, répéter sur le même membre avant son apparition, pendant son effet et après sa disparition. Comparer le sélecteur à l’icône attendue quand elle existe et à un signe natif indépendant. Refaire une observation pendant un changement de page. Ce test ne couvre ni l’affichage Android, ni les gestes, ni le coût ARM64. Les effets favorables et plusieurs autres familles, dont les variations de vitesse, restent hors du masque.

---

## TLDR

- Le lecteur a contrôlé 1 664 fiches sur deux parcours. Les 56 baisses de précision sont confirmées par le jeu.
- Les autres effets sont testés sur des données synthétiques. Une icône manquante ne suffit pas à exclure un effet.
- Une équipe incohérente ne fournit aucun état. Une position vide ne déplace jamais les autres membres.
