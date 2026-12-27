# EXP-0054 · Carte découverte et équipe sur le moteur B

**VERIFIED sur 153 instants locaux de C2SP européen révision 0, Windows, 27 décembre 2026.** Les 153 sorties montrent la carte du niveau et les statistiques de quatre membres. Le [lecteur](../../crates/sky-nds/src/world/secondary/party.rs) a retrouvé les 612 correspondances entre les lignes visibles et les membres actifs. Cette série ne comporte qu’une composition d’équipe et deux séries de valeurs de niveau et de PV.

## Contrat de lecture

Le lecteur reçoit les registres, la RAM, les deux tables d’objets dans l’ordre A puis B, un rappel de lecture des arrière-plans de B, l’[équipe validée](EXP-0039-party.md) et le signal `Dungeon::pending_scroll()`. Ce dernier indique que le défilement affiché sur A suit encore la position précédente. Tout doit provenir du même instant, avant les lignes visibles. Le rappel lit un mot de 16 bits en petit-boutiste à un décalage pair en octets. Il ne faut pas réutiliser une réponse après l’avancée du jeu.

Une réponse absente conserve tout B. Une réponse présente donne des rectangles de **pixels déjà composés de B** et les indices de l’équipe pour cette seule image. Dans la réponse, une carte absente désigne une matrice vérifiée entièrement transparente, sans marqueur actif. Ce dernier cas a été testé sur données synthétiques. La [carte du monde](EXP-0046-secondary.md) et les modes de commandes, de journal, d’équipe seule ou de mission restent hors de ce profil.

| Partie | Rectangle natif en x, y, largeur, hauteur | Usage |
| --- | --- | --- |
| Carte et repères | 16, 0, 224, 128 | Inclure la marge supérieure et la phase courante du marqueur. |
| Nom sur la ligne i | 32, 136 + 12i, 68, 12 | Conserver les pixels. Aucune transcription du nom. |
| Niveau | 100, 136 + 12i, 48, 12 | Comprend l’indication de niveau. |
| PV | 148, 136 + 12i, 76, 12 | Valeur actuelle, séparateur et maximum. |

Les lignes sont numérotées de 0 à 3 en partant du haut. Le numéro de ligne ne prouve pas l’identité du membre. Une ligne vide n’autorise pas à afficher une fiche supplémentaire.

## Sources et hypothèses

- **DOCUMENTED.** Dans pmdsky-debug, révision `bc253325`, le [réglage 3](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L4268-L4274) demande la carte et l’équipe. Le [pointeur européen](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L13177-L13187) permet de lire le [profil en cours et ses fonctions](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L1792-L1813). Le [type 3 et l’état de fondu 5](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/enums.h#L1434-L1451) décrivent cet écran hors transition. Le type 1, équipe seule, a ses [propres fonctions et objets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L1682-L1719).
- **DOCUMENTED.** Les [deux matrices](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L949-L999) et les [indicateurs de mise à jour](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L9637-L9688) donnent des emplacements à vérifier. Les [registres DS](https://mgba-emu.github.io/gbatek/#ds-video) précisent les plans, les banques et les attributs des objets. Les dimensions exploitables, les emplacements de caractères, les fonctions du profil et les coordonnées retenues ci-dessous proviennent des vérifications locales.

## Contrôles sur le corpus

**VERIFIED.** La série filtrée couvre 153 instants entre les pas 2 994 et 6 822. Elle inclut l’ouverture de X, les trois premières pages de capacités et un sous-menu sur A, la marche, le sprint et le combat. Chaque lecture a été refaite avec le [mappage réel des banques](../../crates/sky-nds/src/video/memory.rs). Les deux chemins donnent les mêmes rectangles et les mêmes indices.

1. Le groupe du donjon, les deux pointeurs d’état du niveau, l’option, le profil, le fondu, les trois fonctions actives et les registres de B doivent concorder. Le lecteur refuse une permutation physique, un déplacement des plans, une luminosité de transition ou un recouvrement inhabituel. Il vérifie les quatre plans sur les 768 cases visibles de chacun. Une fenêtre sur A peut rester ouverte.
2. La **seconde** matrice à `dungeon + 0x21264` est comparée aux 448 caractères de 8 × 8 pixels du plan BG0 de B en palette étendue 1. Sur 4 386 816 octets, 325 diffèrent pendant le sprint. Les 17 motifs distincts affichés contiennent en tout, répétitions comprises, 94 960 pixels non transparents. Chacun correspond à une case normalement découverte, avec les deux indicateurs présents. Les repères inscrits dans ce plan sont conservés sans chercher d’autres entités.
3. Les caractères de la carte commencent en (16, 8). Les huit dernières lignes se superposent au cadre des statistiques et doivent être transparentes. Le recadrage commence huit pixels au-dessus et s’arrête juste avant le cadre. Le seul objet actif permis sur B est le marqueur de 8 × 8 à l’emplacement 0, à la position du chef. Il est présent sur 70 instants et absent sur 83. Aucun ajout ne comble ses phases invisibles.
4. Le [lecteur général des fenêtres](EXP-0038-windows.md) écarte le style −1 de cette fenêtre de texte. La garde dédiée exige une seule fenêtre B active, son gestionnaire, ses dimensions, le cadre complet et le bon emplacement en mémoire vidéo. Les **1 410 048 octets** des tampons des fenêtres concordent avec les tuiles de BG0.
5. Le [lecteur de glyphes](EXP-0040-letters.md) vérifie uniquement les colonnes du niveau et des PV. Chaque ligne doit présenter un seul triplet de nombres correspondant à un seul membre. Les doublons, les nombres décalés ou périmés, une décoration dans les chiffres, une ligne sans nom ou un membre sans ligne invalident le panneau entier. Le nom reste une zone de pixels. Aucun accès à une chaîne de nom en mémoire et aucune déduction à partir de l’espèce.
6. Sur les six vues des pages de capacités, la caméra et les compteurs suivent successivement les membres d’indices 0, 1 et 2. Le marqueur de la carte B suit toujours le chef. La garde vérifie sa position sur la fiche du chef déjà qualifié par le lecteur d’équipe lorsque le membre suivi diffère.

## Décalage de carte au sprint

L’égalité complète suffit sur 146 instants. Elle aurait fait sauter le panneau aux pas 5 320, 5 522, 5 524, 5 890, 5 892, 5 894 et 5 896. Pour chacun, BG0 est identique au relevé précédent et la matrice en RAM à BG0 au relevé suivant. Six séquences sont contiguës. Pour 5 320, les témoins voisins disponibles sont 5 305 et 5 322. Les trois marqueurs actifs pendant ces sept écarts suivent encore la position antérieure.

Le [lecteur du donjon](../../crates/sky-nds/src/world/dungeon.rs) doit d’abord avoir vérifié l’ancien défilement avec les registres et les tuiles de A. Dans ce cas seulement, une différence peut concerner au plus quatre cases à trois cases ou moins de la position antérieure sur chaque axe. Le nombre de repères de douze pixels qui entrent et sortent doit s’équilibrer. Un repère doit arriver sur la case précédemment suivie. Le contrôle accepte uniquement les échanges entre l’indice 6 et les deux teintes 7 et 14, les variations de ces teintes autour du repère et la découverte de cases entières de seize pixels. Toute autre modification entraîne un refus. Le lecteur ne dessine jamais les pixels à venir. Ces seuils prudents restent à vérifier dans d’autres étages.

## Passage continu dans le lecteur

Le parcours continu des instants 2 935 à 6 822 ajoute 3 888 contrôles hors fondu. Le premier branchement dans le [lecteur](../../crates/sky-nds/src/video/presentation/readout.rs) acceptait 3 877 images. Sur les onze autres, les écrans autour des instants litigieux ont été comparés à leurs matrices, au masque de découverte, aux marqueurs, aux statistiques, aux registres et à la fenêtre réellement présentée.

- Sept instants correspondent à la fin du transfert de carte, avec les deux indicateurs à 0 puis 1 et une matrice strictement égale.
- Sur trois autres, l’écran B expose encore un repère ennemi complet de douze pixels. Le tampon suivant le remplace par les teintes de sol. Exiger une mise à jour en attente, une seule cellule, son emplacement déjà connu, sa proximité et la forme précise des douze pixels. La vue employée demeure B.
- Le pas 5 700 remplace un objet central de quatre pixels par un allié au sein de l’échange équilibré. Le masque exact des quatre pixels est nécessaire.

Les onze tests de la bibliothèque couvrent aussi ces cas et leurs contre-exemples. Après correction, les 3 888 images ont simultanément un donjon étendu, des indicateurs de combat et quatre lignes sur B. La lecture B reste indépendante des changements de cible dans Capacités. Ces mesures n’impliquent aucune autre option de carte ou de langue.

## Vérification complémentaire des compteurs de A

Les [compteurs du membre suivi](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L922-L941) ont été rapprochés des propriétaires de pixels du [compositeur](../../crates/sky-nds/src/video/compositor.rs). Sur les 153 sorties, le plan 3D de A occupe entre 782 et 1 005 pixels des huit premières lignes, à partir de (8, 0). La largeur varie entre 173 et 195 pixels. Aucun de ces pixels ne se prolonge sur les lignes 8 et 9. Cette enveloppe mesurée peut changer avec les valeurs.

Deux calculs indépendants du dessous, priorités 2 et 3 seules puis tous les plans sauf BG0, donnent les mêmes couleurs et provenances sur **313 344 pixels**. Les 160 953 pixels hors compteurs coïncident tous avec la sortie d’origine. Sous les 152 391 pixels de compteurs apparaissent 151 582 pixels de décor et 809 de personnages. Huit couples ont la même couleur dessus et dessous. Un test de différence de couleur ou un simple rectangle opaque perdrait donc de l’information. Ce contrôle en lecture seule n’établit pas le résultat d’un déplacement physique.

## Mesure et reproduction

Le banc privé a effectué 100 appels consécutifs par instant et par chemin, avec `rustc 1.100.1 -O` pour x86-64 Windows. La médiane des 153 moyennes est de **33,6 µs** sur les octets contigus et de **45,3 µs** avec `Memory::half`. Les moyennes de ce second chemin vont de 44,9 à 83,4 µs. Chaque succès effectue 22 096 lectures de 16 bits sur B. La mesure exclut les entrées-sorties, la constitution de l’équipe, le rendu et la présentation. Le coût sur la Thor reste à mesurer.

Les [onze tests synthétiques](../../crates/sky-nds/src/world/secondary/party/tests.rs) couvrent les permutations, une équipe clairsemée, des valeurs d’un à trois chiffres, les égalités, les incohérences, les décorations, le clignotement, les recouvrements, les transitions, le changement de membre suivi, les échanges de repères au sprint et les pointeurs hors limites. La commande de contrôle après branchement est `cargo test --locked --offline -p sky-nds --lib world::secondary::party::tests`. Pour répéter les comparaisons réelles, utiliser des relevés locaux filtrés du même instant et ne conserver que des nombres agrégés. Aucun relevé, nom, motif ni identifiant personnel n’accompagne ce rapport.

**À vérifier.** Les changements de statistiques, les autres tailles d’équipe en situation réelle, les effets de révélation spéciale, les autres étages et les variantes linguistiques demandent de nouveaux témoins. Une interruption de la carte, une fenêtre supplémentaire ou un autre profil conserve la sortie d’origine. Ce rapport ne qualifie ni l’apparence de l’interface hôte ni la cadence physique.

---

## TLDR

- Les 153 vues conservent la carte découverte et le clignotement réel du marqueur, y compris au sprint.
- Les 612 lignes observées correspondent chacune à un seul membre actif.
- Les noms restent des pixels. En cas de doute, l’écran B d’origine reste disponible.
