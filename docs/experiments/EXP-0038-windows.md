# EXP-0038 · Retrouver les fenêtres et la sélection sans toucher au jeu

**VERIFIED · Windows x86-64, C2SP européen révision 0, 27 décembre 2026.** Sur 390 observations initiales, le [lecteur Rust](../../crates/sky-nds/src/world/windows.rs) accepte 381 états du moteur graphique A et 390 du moteur B. Il restitue 601 fenêtres, dont 51 listes. Dans les neuf états incomplets, il ne restitue aucune fenêtre du moteur concerné. Une [seconde série de 39 observations](#variante-du-menu-et-du-questionnaire) vérifie une autre implantation en mémoire et une vignette du questionnaire. Ces résultats portent sur la lecture de métadonnées. La présentation, le déplacement de fenêtres, la traduction des entrées et le décodage du texte restent séparés.

## Sources et hypothèses

- **DOCUMENTED.** Les [symboles de RAM](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/ram.yml#L460-L471) et la [description des fenêtres](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L1105-L1165) donnent la table européenne, ses 20 emplacements, les dimensions en tuiles et les références aux contenus. Les [descripteurs de dessin](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L263-L290) distinguent le fond du bord.
- **DOCUMENTED.** Les [routines de mise à jour](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L7251-L8500) identifient la famille de fenêtre. Le [module 10](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay10.yml#L98-L107) identifie le sac. Le [module 11](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay11.yml#L1500-L1508) identifie la fiche d’équipe où apparaît le grade. Le [contexte de sélection](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L269-L281) suit le premier mot du contenu. Le [contexte du sac](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L1004-L1025) est documenté plus partiellement.
- **DOCUMENTED.** [GBATEK, registres vidéo DS](https://mgba-emu.github.io/gbatek/#ds-video) décrit les deux moteurs, le retournement des tuiles et la permutation des écrans par le bit 15 de `POWCNT1`. Le [compositeur local](../../crates/sky-nds/src/video.rs) utilise la même permutation.
- **VERIFIED.** La révision documentaire de pmdsky-debug est `bc253325`. Le lecteur a été écrit indépendamment. Les valeurs des marqueurs de sélection, les conditions d’abstention, les recouvrements et les tests viennent des observations locales. Aucun appel de fonction invitée, transfert de texte ou accès au fichier du jeu.

## Contrat et critères de refus

`Windows::read(ram, io, a, b)` reçoit les données d’un seul instant. Les fonctions `a` et `b` lisent un mot de 16 bits en petit-boutiste à un décalage pair **en octets** dans la mémoire des arrière-plans du moteur indiqué. Le résultat ne retient aucune référence, adresse invitée ou ressource graphique. `iter()` rend les entrées de A puis de B, de l’arrière vers l’avant dans chaque moteur. `complete(engine)` permet de distinguer une liste vide d’un état indéterminé. Un moteur refusé laisse l’autre disponible. Un numéro de moteur impossible interdit les deux.

| Contrôle | Critère retenu |
| --- | --- |
| Table | `0x022A921C` en adresse invitée, 20 fiches de `0xE0` octets. L’octet `+0xB6` nul signifie que les anciens champs sont à ignorer. Seul l’état 2 est admis. |
| Identité | Routine en `+0` reconnue, moteur en `+8` et style en `+9` compatibles. Pour le sac et le grade, groupe 13 et géométrie mesurée obligatoires. |
| Contenu | `+4…+7` donnent x, y, largeur et hauteur en tuiles de 8 pixels. La marge de 8 pixels doit tenir dans le champ de 256 × 192. Les pointeurs `+0x0C` et `+0x14` sont alignés et bornés aux plages de travail admises. |
| Caractères | Le numéro de première tuile en `+0x12` doit prédire l’adresse vidéo en `+0x18`. Le mot en `+0x30` reprend ce numéro avec les bits de palette attendus, nuls sauf pour le style `-9`. La taille en `+0x1C` vaut 64 octets par tuile. Les plages doivent rester disjointes et précéder la carte. |
| État graphique | Les plans doivent être actifs, sans écran forcé au blanc ni défilement des plans de texte. Les types des deux descripteurs, leur profondeur et la carte des tuiles doivent concorder. Une case manquante, un retournement partiel ou une profondeur ambiguë suffit à refuser le moteur. |
| Ancre | Pour une liste, `+0xBC` vaut 1 pour la sélection active, 2 pour celle conservée sous une autre liste. Les coordonnées en `+0xC4` et `+0xC8` doivent appartenir au contenu. Deux sélections actives ou un parent sans liste active devant lui sont refusés. |

Les rectangles sont exprimés en pixels invités sous la forme `[x, y, largeur, hauteur]`. Sur A, la carte de contenu est celle de BG1 à `0xD800`. Les quatre entiers signés de 16 bits en `+0x74` décrivent un cadre débordant de 8 pixels de chaque côté. Le fond en `+0x34` s’étend d’un pixel à gauche et à droite, de deux en haut et de quatre en bas, sauf pour un portrait où il suit le contenu. Les profondeurs de cadre décroissent vers l’avant. Les styles sans bord indépendant `-6` et `-8` rendent le contenu comme emprise utile. Ces dimensions ne forment pas un masque d’opacité.

Sur B, les deux rectangles de dessin sont nuls. Le lecteur vérifie chaque case de la carte BG0 à `0xD000` et celle du cadre BG1 à `0xD800`. Les coins, côtés et centre ont des indices distincts. La palette peut varier uniformément. Un style transparent exige une carte de cadre vide. Pour la fenêtre des commandes, les 560 tuiles de contenu et les 660 cases du cadre donnent respectivement `[16,16,224,160]` et `[8,8,240,176]`.

Deux exceptions ont un témoin positif et un témoin négatif dans les [tests](../../crates/sky-nds/src/world/windows/tests.rs).

- Sur 69 portraits restitués, 16 inversent l’ordre des colonnes et retournent horizontalement chacune des 25 tuiles. `flipped` n’est valide qu’après contrôle de la totalité.
- Sur 21 fiches d’équipe, un texte de 32 × 32 en `[24,144]` remplace exactement 16 des 140 cases de la fiche. Le parent fournit les 124 autres. Le texte doit être deux niveaux plus près et sa carte doit être complète. `parent` désigne ce lien géométrique. Il est distinct de `Focus::Parent`, qui décrit une sélection mise en attente.

## Listes, curseur et navigation

La sélection est indexée à partir de zéro sur la page courante. Dans le contenu pointé par `+0x0C`, le mot initial doit confirmer la routine de la fenêtre. `+0xB8` donne la première ligne relative et `+0xBC` le pas en 256ᵉ de pixel. L’ancre attendue vaut `y + première + ((sélection × pas) >> 8)`. Les champs `+0xC0, +0xC4, +0xC8, +0xCC, +0xD4` donnent sélection, lignes visibles, capacité, page et total. Le champ `+0xD0` n’est pas exploitable de manière uniforme. Les bornes de page, de capacité et l’ancre calculée doivent concorder. Si le mot initial et tous les champs de sélection sont nuls, la géométrie et l’ancre restent vérifiables, avec `menu = None`. Une contradiction explicite invalide le moteur.

| Scène observée | Contenu en pixels | Sélection ou mesure |
| --- | --- | --- |
| Questionnaire | `[16,16,64,32]` puis `[192,144,32,32]` | Première ligne à +2. Les deux ancres sont à y = 18 et 146. |
| Menu principal | `[16,16,56,72]` | Cinq lignes. Après les trois pressions vers le bas du protocole, y passe de 17 à 31, 45 puis 59. |
| Zone et fiche d’équipe | `[104,32,136,16]` et `[16,136,224,40]` | 34 cases de zone et 140 de fiche, dont 16 recouvertes. Aucune sélection de liste. |
| Sac | `[16,16,144,136]` | Deux entrées sur ce trajet. Le pas vaut 13, avec y = 32 puis 45. La fenêtre de détail en `[16,160,144,16]` change sans changer de géométrie. |
| Action du sac | `[176,16,64,56]` | Quatre lignes. L’action active commence à y = 16. Le sac garde l’ancre à y = 45 et retrouve le marqueur actif à la fermeture. |
| Équipe et autres réglages | `[16,16,128,64]` et `[16,16,56,80]` | Les premières lignes sont respectivement à y = 34 et 35. |
| Options | `[16,16,200,160]` | Neuf lignes, y = 33, 47, 61 sur les trois premières. Une autre scène utilise une liste de la même famille de 128 × 48. |

Le type `ParentMenu` nomme une routine et ne prédit pas le focus. Les scalaires natifs de `SimpleMenu` montrent aussi des variantes à trois entrées, première ligne à +3, et à deux entrées, première ligne à +2. Pour cette dernière, l’index passe de 1 à 0. À l’observation 77 091, y = 88 + 2 + 14 = 104 concorde avec l’ancre et le sprite. Un portrait est encore en transition. Le lecteur s’abstient donc sur A. Les variantes avancée et de sélection d’équipe ont une identité documentaire et des tests synthétiques. Leur fonctionnement réel reste à confirmer.

Sur 49 vues totalisant 51 listes acceptées, les 390 300 octets accessibles des tuiles de ces listes sont identiques en RAM et en mémoire vidéo. Dans chaque liste, chaque indice non nul observé correspond à une couleur constante à l’écran pour les 70 873 pixels concernés. Ce contrôle interne ne garantit ni un glyphe donné ni la restitution des transparences. Le motif de sprite de curseur observé correspond exactement à 28 ancres, sans occurrence ailleurs dans ces vues. Les 23 autres ancres ne montrent aucun sprite de ce motif. Le lecteur ne déduit donc jamais la visibilité du curseur de la seule sélection.

Les 390 observations utilisent A en bas et B en haut. La permutation est vérifiée en synthétique. Le champ brut `KEYINPUT` des sondes reste nul. Il ne permet pas de reconstituer les pressions. Le rapprochement avec les pressions fournies établit l’ordre des changements observés, sans mesure de latence ni preuve de routage tactile. Changer les touches seules dans les tests laisse la sélection inchangée.

## Protocole, couverture et coût

Une lecture par observation, avec mémoire principale masquée hors de la plage autorisée, registres ARM9 et cartes vidéo correspondantes. Le contrôle distinct des pixels et sprites utilise les sorties locales de la même scène. Les trois parcours se recoupent et ne représentent donc pas 390 cas indépendants. Les scalaires complémentaires sont recoupés uniquement si l’emplacement, le pointeur et la routine concordent exactement. Le banc privé les insère en mémoire vive de test, sans sauvegarder de données reconstituées.

| Série | Observations | Deux moteurs cohérents sans fenêtre | Fenêtres restituées | Contextes de liste directement lus | Contextes supplémentaires recoupés |
| --- | ---: | ---: | ---: | ---: | ---: |
| Traversée de référence | 314 | 32 | 413 | 2 | 0 |
| Menus et questionnaire | 53 | 15 | 110 | 4 | 0 |
| Sac, équipe et options | 23 | 0 | 78 | 5 | 18 |
| Total | 390 | 47 | 601 | 11 | 18 |

Les huit refus de la traversée correspondent à un portrait ou dialogue en état 1 ou 3. Le neuvième refus intervient pendant l’ouverture du menu principal. À l’observation 10 159 les fiches existent déjà, mais la carte de la liste contient encore 0 des 63 cases attendues. À 10 165 elle en contient 63. Le lecteur ne réutilise jamais l’état précédent.

**Coût mesuré.** Rust 1.100.1, `x86_64-pc-windows-msvc`, `rustc -O`. Données déjà en mémoire, fonctions de lecture directe sur tranches, résultat passé à `black_box`. Sept lots de 30 000 lectures identiques, durées par lecture en nanosecondes. La colonne de dispersion porte sur les moyennes des sept lots. Le matériel Android, les accès par le bus réel, le rendu et les transferts vers l’hôte ne sont pas inclus.

| État | Fenêtres | Lectures A / B de 16 bits | Médiane en ns | Minimum à maximum en ns |
| --- | ---: | ---: | ---: | ---: |
| Aucun menu ni fenêtre | 0 | 0 / 0 | 94 | 94 à 98 |
| Questionnaire | 4 | 488 / 1 221 | 1 237 | 1 223 à 1 257 |
| Menu principal | 5 | 237 / 1 221 | 1 262 | 1 236 à 1 290 |
| Sac avec sous-menu | 4 | 398 / 1 221 | 1 459 | 1 329 à 1 729 |
| Options | 2 | 500 / 1 221 | 1 703 | 1 598 à 2 085 |

Le résultat occupe 1 856 octets sur cet hôte, dont 20 emplacements de 92 octets. Aucune allocation dynamique dans le lecteur. Le nombre de comparaisons entre emplacements reste borné à 190 paires par passage. Les fonctions de lecture n’ont pas à fournir de mémoire graphique si les 20 fiches sont inactives.

## Variante du menu et du questionnaire

**VERIFIED.** La seconde série contient 39 instantanés limités aux champs structurels, aux cartes de tuiles et aux registres utiles. Aucun texte, glyphe ou pixel de référence. Le banc compte les fiches par moteur, compare les sélections et vérifie que chaque enfant désigne un parent admis. Le tableau distingue le nombre d’états cohérents du nombre de fenêtres livrées.

| Version | États A cohérents | États B cohérents | Fenêtres A | Fenêtres B | Listes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Avant extension | 10 / 39 | 39 / 39 | 2 | 10 | 1 |
| Après extension | 34 / 39 | 39 / 39 | 98 | 10 | 25 |

- Dans le menu principal, les adresses de début de bloc de cette série vont de `0x02369748` à `0x0236DD60`. L’ancienne limite basse de la zone haute était `0x02370000`. Le lecteur admet maintenant les blocs entièrement contenus dans les sept pages de 4 Kio précédentes, uniquement dans le groupe 13. L’alignement et la vérification des cartes restent obligatoires. Les 20 vues établies à partir de la trame 1 206 retrouvent les cinq entrées, la zone, la fiche et son encart. Les indices 0 à 4 apparaissent respectivement 9, 4, 3, 1 et 3 fois.
- Dans le questionnaire du groupe 4, une vignette de style `-9`, en `[24,112,16,16]`, couvre quatre cases du panneau de texte de style `-2` en `[16,16,224,112]`. Elle se trouve six niveaux devant lui. Le descripteur et les quatre cases de BG1 portent le bit `0x1000` de la palette étendue 1. Le lecteur impose ce motif exact et l’activation des palettes étendues. Il conserve l’indice de tuile sans bit de palette, emploie le contenu comme emprise utile et rattache la vignette au panneau. Ces contrôles ne permettent pas d’interpréter son contenu comme du texte. À la trame 607, l’index de la liste à deux entrées est 0 et son ancre vaut `(192,146)`. Les trames 604, 612 et 619 concordent.
- Cinq états A restent volontairement indéterminés. Aux trames 584 et 628, une sélection est mémorisée sans liste active devant elle. Aux trames 595, 1 204 et 1 205, les cellules vidéo attendues et l’ancre active manquent encore. Sept des 39 vues n’ont aucune fenêtre sur les deux moteurs.

Le retour sur les 390 observations initiales redonne exactement les mêmes nombres de fenêtres, sélections et refus. Les trois nouveaux tests isolent les limites d’adresse, le recouvrement et les erreurs de palette. Le bit d’une seule case altéré suffit à refuser le moteur A tout en conservant le moteur B.

## Reproduction publique

Les 19 tests synthétiques passent en mode normal et optimisé. Clippy strict et le contrôle de format passent sur le module isolé. Depuis la racine du dépôt, après création de `target` si nécessaire, les commandes suivantes vérifient les invariants sans aucune donnée de jeu.

```powershell
$src = 'crates/sky-nds/src/world/windows.rs'
rustc +1.100.1 --edition 2024 --test -Dwarnings $src -o target/windows-tests.exe
& ./target/windows-tests.exe --test-threads=1
rustc +1.100.1 --edition 2024 --test -Dwarnings -O $src -o target/windows-opt.exe
& ./target/windows-opt.exe --test-threads=1
rustup run 1.100.1 clippy-driver --edition 2024 --test -Dwarnings $src -o target/windows-clippy.exe
rustfmt +1.100.1 --edition 2024 --check $src
```

**Limites.** La géométrie validée ne garantit pas la disponibilité du décor masqué, des bords translucides ou des sprites associés. Redéplacer des pixels déjà composés emporterait le fond d’origine. Toute expérience ultérieure de présentation doit comparer une recomposition à position inchangée à l’image native, contrôler les occlusions et la phase du curseur, puis garder le rendu d’origine au moindre doute. Aucun déplacement de fenêtre ou changement de navigation n’est activé par ce module.
