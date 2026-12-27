# EXP-0066 · Animation réellement affichée en donjon

27 décembre 2026. Profil C2SP. Le [lecteur](../../crates/sky-nds/src/world/dungeon/motion.rs) annote exclusivement les groupes corps, ombre et éventuelle bande latérale déjà admis par [EXP-0052](EXP-0052-dungeon-actors.md). Il n’ouvre aucune nouvelle case, ne crée aucune commande graphique et ne conserve ni pixels ni pointeurs. Une réponse absente impose de conserver le dessin du jeu.

## Identifier le sujet et le pas

Le [contrôle d’animation](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L8-L79) et l’[entité](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L718-L739) décrivent des états qui peuvent être en avance sur la vidéo. Les vérifications suivantes proviennent de mesures locales sur les relevés graphiques filtrés.

- [Identité](../../crates/sky-nds/src/world/dungeon/motion/subject.rs). La génération doit désigner une seule entité visible, vivante et liée à sa case. L’espèce courante et apparente doivent concorder. Le fichier habituel et celui de l’animation active doivent tous deux correspondre à la même entrée de la table des espèces. Dans les 1 509 contrôles exploratoires, 62 attaques sélectionnent un second fichier. Les 1 447 autres contrôles gardent le fichier habituel. Le lecteur impose cette correspondance et borne chaque indice de pose à la table de son propre fichier. Le numéro du fichier ne désigne ni l’espèce ni l’action. `kind` reste l’identifiant brut. La résolution des formes est distincte, voir [EXP-0059](EXP-0059-portraits.md).
- `member` vaut le rang de 0 à 3 pour un membre vérifié par son statut et deux indices concordants. `leader` exige aussi son drapeau explicite. Aucun rang n’est déduit de l’ordre des commandes matérielles.
- [Séquence](../../crates/sky-nds/src/world/dungeon/motion/sequence.rs). Le groupe et la direction du corps doivent concorder entre le contrôle et l’entité. La table active doit mener au début exact de la séquence. Ses instructions [WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L46-L64) ont 12 octets et des décalages indépendants pour le corps et l’ombre. Le lecteur limite une séquence à 32 pas suivis d’une fin et exige huit directions.
- Si `C` désigne le contrôle, la somme des durées jusqu’au pas logique inclus, diminuée du temps restant à `C+0x06`, doit égaler `u16(C+0x0C) + u16(C+0x0A) − u16(C+0x08)`. Cette égalité tient sur les 1 509 contrôles exploratoires. Elle ne prouve pas à elle seule que la pose a déjà été chargée.
- Un changement en attente dans le contrôle peut laisser l’ancienne image affichée. Le lecteur demande alors un seul pas précédent compatible dans les trois derniers temps, identifié par `C+0x3C`, les commandes, les décalages et tous les octets du corps en mémoire vidéo. La bande de 8 × 32 éventuelle doit elle aussi correspondre, y compris en miroir. La phase publiée reste dans l’intervalle du pas visible. Une fin maintenue exige le drapeau de fin et le dernier pas.

Les [directions](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L4-L19) de 0 à 7 suivent l’ordre sud, sud-est, est, nord-est, nord, nord-ouest, ouest et sud-ouest. L’ancre `x,y` est le centre de l’ombre soumise en pixels signés de l’écran, avant bouclage. Sur une planche locale au [format PMDCollab](https://wiki.pmdo.pmdcollab.org/PMD_Sprite_Format), elle correspond au point blanc de la couche des ombres. Les nombres sont les [indices d’animation](https://wiki.skytemple.org/index.php/Animation_ID) explicites. Le groupe 4 ne reçoit aucun nom par analogie.

## Appel et résultats

Appeler `Dungeon::motion` sur les fragments du même intervalle vidéo. En cas de `pending_scroll()`, appeler exclusivement `held_motion` avec le résultat de l’image invitée immédiatement précédente, de même scène et même identité. Le consommateur vérifie la continuité des images et de la scène. Le lecteur vérifie à nouveau l’identité, l’ancre, l’ancien groupe, sa direction, ses durées et ses octets dans les ressources actuellement actives. Une discontinuité annule le témoin.

`frame` est le rang visible à partir de zéro, `frames` le nombre de pas. L’image interne peut apparaître plusieurs fois dans la séquence. `elapsed` reste strictement inférieur à `duration` et permet une comparaison aux durées cumulées d’une planche. Toute incompatibilité d’espèce, de forme, de groupe ou de direction demande le repli.

Le banc privé lit 396 vues avec palette étendue, dont 383 donjons reconnus et 328 vues avec au moins un groupe admis. Le tableau compte des observations de groupes, pas des personnages distincts.

| Situation | Groupes admis par le rendu de base | Animations confirmées |
|---|---:|---:|
| Caméra déjà appliquée | 1 386 | 1 386 |
| Décalage de sprint avec témoin contigu | 33 | 33 |
| Décalage sans témoin exploitable | 5 | 0 |
| Total | 1 424 | 1 419 |

Les 23 corps en deux parties passent. Parmi les animations admises, on compte 170 marches (0), 23 attaques (1), 17 actions du groupe 4, 34 réactions aux coups (6) et 1 175 attentes (7). Les huit directions et neuf identifiants d’espèce sont représentés. 1 201 observations concernent un membre, dont 318 le chef. Hors décalage, 28 contrôles annoncent un changement et 23 maintiennent leur dernier pas.

Dans **25 des 33** cas de sprint vérifiés, le nouveau contrôle diffère déjà par son groupe, sa direction ou son rang. La vue f05522 conserve quatre poses prouvées. Une pose de f04144 n’a pas de groupe antérieur admissible. Les quatre poses de f05320 n’ont pas de vue précédente dans le corpus. Ces cinq cas conservent leur animation originale.

## Ombre et repère d’équipe sans phase

La [preuve de position](../../crates/sky-nds/src/world/dungeon/motion/footing.rs) fournit seulement l’identité du corps, son espèce, son appartenance à l’équipe et le centre du disque. Réutiliser `Motion::footing` quand l’animation est établie. Sinon, `Dungeon::footing` ne demande aucun temps de lecture. Il déduit de chaque pas possible la position de l’ombre depuis le corps. Il vérifie la portée du déplacement, les décalages et la texture en mémoire vidéo. Hors décalage, le groupe actif et sa direction font foi. En décalage, il examine marche et attente dans les huit directions. Toute autre position compatible avec ces mêmes pixels invalide l’association.

Les **1 424 paires sur 1 424** donnent une seule position, avec 1 206 observations de membres dont 319 du chef. Les 1 419 résultats communs avec la preuve d’animation sont identiques. Les 4 968 croisements avec l’ombre d’un autre acteur de la même vue échouent tous. Ils échouent aussi après attribution artificielle de l’identité attendue à l’ombre étrangère.

| Vues | Disques d’équipe confirmés par vue | Observations |
|---|---:|---|
| f03564 | 4 | Attente sans grille |
| f04144 | 4 | Une animation sans témoin contigu |
| f05320 | 4 | Quatre animations sans témoin contigu |
| f05522 | 4 | Fin de marche et départ en sprint |
| f05895, f05896, f05897 | 4 | Le même centre subsiste pendant le décalage |
| f31415 | 2 | Contrôle indépendant sur l’autre parcours, hors des totaux |

Dans f05896, trois pas possibles pour chacun des trois premiers membres et deux pour le dernier conduisent chacun au même disque. Un appariement géométrique autorise uniquement la personnalisation du repère déjà visible. Il ne débloque aucune animation.

## Menus avec grille

Le [lecteur de commandes natives](../../crates/sky-nds/src/world/dungeon/motion/menu.rs) reste séparé. La grille de ciblage utilise le fond BG2 de priorité 2. Le jeu remonte les corps en priorité 2 et laisse les ombres en priorité 3. La DS combine la priorité et l’ordre des commandes [OAM](https://mgba-emu.github.io/gbatek/#ds-obj-priority). Promouvoir l’ombre au niveau du corps modifierait les recouvrements.

`Dungeon::menu_pairs` exige une grille reconnue sans sprint, les listes groupée et matérielle identiques, un membre en attente à corps simple, les deux commandes uniques entièrement dans le rectangle natif, une case découverte et les mêmes contrôles d’identité, de texture et de géométrie. Le corps est déjà identifié par `fragments`. Le consommateur garde ses coordonnées et sa priorité et n’associe qu’un emplacement libre d’ombre native. Chaque pixel doit encore porter la marque de son propre objet dans la couche concernée. Les fenêtres restent devant. Une commande présente sous le menu n’autorise pas à repeindre ses pixels cachés.

Sur 45 vues avec grille, 39 donnent **148 paires**. Six vues sont écartées. Les huit paires apparemment plausibles de f06696 et f06761 ont notamment des listes discordantes. Changer une commande de corps ou d’ombre rejette chacun des 296 essais. Les marques de l’image finale donnent au moins un pixel à 26 corps et 19 disques. Sur f03638, quatre paires sont établies, un seul corps conserve 70 pixels et tous les disques sont masqués par BG0 et BG1. Sur f06585, les quatre disques sont partiellement visibles. Cela borne l’usage du liseré et de l’ombre.

## Vérification et limites

En Rust 1.100.1 optimisé sur PC, le banc parcourt tous les groupes d’une vue. Pour chacune des 328 vues non vides, il retient la médiane de 21 lots de 32 passages. Les médiane, P95 et P99 de ces médianes valent 2,12, 2,38 et 3,29 µs avec lecture, contre 0,031, 0,031 et 0,034 µs en parcourant seulement les fragments. Les tableaux sont déjà en mémoire. Aucun calcul de scène, transfert Android, dessin ou mesure sur Thor n’est inclus.

Un second passage mesure l’animation avec repli géométrique à 2,11, 2,39 et 3,85 µs. La recherche indépendante de position sur tous les groupes atteint 2,45, 2,84 et 8,87 µs. Le parcours des commandes des 39 vues avec grille demande 3,11, 3,30 et 3,33 µs. Ces mesures en boucle sur PC portent sur la qualification seule.

Les [tests d’animation](../../crates/sky-nds/src/world/dungeon/motion/tests.rs) et de [liaison à l’ombre](../../crates/sky-nds/src/world/dungeon/motion/tests/footing.rs) utilisent une créature fictive et deux motifs constants. Ils couvrent les divergences de génération, d’espèce, de fichier d’attaque, de direction, de temps, de position, de texture et de bande latérale, les deux tailles d’ombre, le miroir, le sprint, les ancrages contradictoires et les priorités de la grille. Après intégration, lancer `cargo test -p sky-nds --lib --release --locked --offline world::dungeon::actors::edges::motion`. Les preuves sur scènes restent locales. Elles ne valident ni la couverture de toutes les espèces ni le dessin d’une planche de remplacement.

---

## TLDR

- Le lecteur confirme 1 419 animations sur 1 424 groupes déjà autorisés. Les cinq cas sans preuve gardent l’animation d’origine.
- L’ombre est identifiable sur les 1 424 groupes, même quand son animation reste incertaine.
- Dans les menus, 148 paires supplémentaires ont été identifiées. Seuls leurs pixels réellement visibles peuvent être modifiés.
