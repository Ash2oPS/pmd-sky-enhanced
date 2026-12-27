# EXP-0035 · Prolonger les décors hors donjon à partir des plans actifs

**VERIFIED · Windows x86-64, C2SP européen révision 0, 27 décembre 2026.** Les tables de blocs résolues en RAM prédisent sans écart les 2 938 entrées graphiques contrôlées hors champ sur trois décors. Sur 110 observations initiales, le [module Rust](../../crates/sky-nds/src/world/ground.rs) en accepte 109. Il refuse une transition où l’ancienne image et la nouvelle carte coexistent. La [seconde série](#ombres-et-sortie-du-champ) élargit ces essais au trajet inverse. Aucune prise de contrôle du jeu, modification de la mémoire, fenêtre ou production d’image par cette sonde.

## Question et sources

Peut-on retrouver exactement les tuiles qui apparaîtront à droite, à gauche ou en dessous du champ de 256 × 192, sans connaître à l’avance la prochaine vue ? Une carte matérielle DS n’est mise à jour que sur une partie de sa surface. La prolonger au-delà de la zone alimentée risque de répéter des tuiles anciennes.

- **DOCUMENTED.** Les [symboles du programme principal](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17231-L17250), ceux du [module de scène](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay11.yml#L2257-L2279) et les [structures proposées](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L845-L971) par pmdsky-debug `bc253325` donnent des repères européens. La plupart des pointeurs de tables en fin de structure restent sans nom. Les [symboles](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/LICENSE.txt) et [en-têtes](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/LICENSE.txt) proposent la licence MIT.
- **DOCUMENTED.** SkyTemple Files `6b5a243c` décrit les [plans BMA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/bma/README.rst#L20-L78), les [blocs graphiques BPC et animations BPA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/bpc/README.rst#L89-L148) et [l’ordre des couches à l’import](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/bma/_model.py#L246-L268). Le fichier BMA place le plan inférieur en premier. La structure BPC à deux plans commence par le supérieur. Ces indications sur disque ne fixent ni le pas des lignes en RAM ni le défilement matériel.
- **DOCUMENTED.** SkyTemple SSB Debugger `70ee3441` localise [carte, acteurs et objets](https://github.com/SkyTemple/skytemple-ssb-debugger/blob/70ee34414c4cafb397a3b4347ddd024f5ce90e0c/skytemple_ssb_debugger/model/ground_engine_state.py#L73-L112) et inspecte la [caméra](https://github.com/SkyTemple/skytemple-ssb-debugger/blob/70ee34414c4cafb397a3b4347ddd024f5ce90e0c/skytemple_ssb_debugger/model/ground_state/map.py#L28-L45). Le commentaire la décrit comme un centre. Le [calcul de position](https://github.com/SkyTemple/skytemple-ssb-debugger/blob/70ee34414c4cafb397a3b4347ddd024f5ce90e0c/skytemple_ssb_debugger/model/ground_state/__init__.py#L29-L43) soustrait directement ces composantes. Les mesures ci-dessous tranchent pour les scènes testées. Les modules SkyTemple consultés sont sous [GPL v3 ou ultérieure](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/bma/_model.py#L1-L16), [débogueur compris](https://github.com/SkyTemple/skytemple-ssb-debugger/blob/70ee34414c4cafb397a3b4347ddd024f5ce90e0c/skytemple_ssb_debugger/model/ground_state/map.py#L1-L16).

Les références servent à formuler des hypothèses. Le banc et le module ont été écrits indépendamment. Aucun code, fichier de carte ou graphique externe n’est incorporé.

## Disposition vérifiée

Le module emprunte la RAM physique ARM9 le temps d’une trame. Les pointeurs sont alignés et les plages bornées. Il lit également les registres graphiques et quelques demi-mots du plan A via une fonction qui reçoit un décalage **en octets**. Les adresses suivantes décrivent ce profil régional uniquement.

| Repère | Lecture et vérification |
|---|---|
| `0x020AFAD4` | Le groupe chargé doit valoir 13, correspondant au module 11. Le groupe du donjon est refusé. |
| `0x02325800` | Pointeur vers la scène S. `S + 0x1BE` distingue des variantes de même taille. Cette interprétation est empirique. |
| `S + 0x1C8` | Douze octets par plan. Nombre de caractères ordinaires, quatre contingents de caractères animés, nombre de blocs, bloc nul compris. |
| `S + 0x1E0` | Largeur et hauteur en tuiles, puis en blocs, puis nombre de plans à `+0x1E4`. N’accepter que la grille vérifiée de trois tuiles par bloc et par axe, jusqu’à 62 blocs par axe. |
| `S + 0x200` et `S + 0x244` | Deux lectures du coin supérieur gauche en pixels monde. Un désaccord provoque le repli. La paire à `+0x208` ne suit pas le second plan A durant les déplacements observés. |
| `S + 0x210` | Vérifier le nombre de plans, l’absence de bouclage, les dimensions en blocs et les limites de défilement. Les valeurs à `+0x220` sont la taille du monde en pixels moins 256 et 192. La fonction de dessin à `+0x228` est seulement identifiée, jamais appelée. |
| `S + 0x2DC + 4k` | Pointeur vers le dictionnaire graphique du plan k. Chaque bloc contient neuf entrées DS de 16 bits déjà prêtes à utiliser. Le pointeur actif à `+0x22C + 4k` doit être le même. |
| `S + 0x2E4 + 4k` | Pointeur vers les indices de blocs, rangées de **64 demi-mots**, même pour les petites cartes. Vérifier la copie à `+0x234 + 4k`. |
| `S + 0x25C` | Décalages matériels en pixels. Les deux plans A observés partagent la même caméra. Les trois bits faibles de chaque coordonnée doivent concorder avec la position monde. |

Pour `n` plans et `k` de 0 à `n − 1`, le plan matériel est `4 − n + k`. Un plan donne BG3. Deux donnent BG2 puis BG3. Pour un point monde en pixels, poser `tx = x div 8` et `ty = y div 8` après vérification des limites. L’indice du bloc se lit à la case `64 × (ty div 3) + tx div 3`. L’entrée graphique se lit à la case `9 × bloc + 3 × (ty mod 3) + tx mod 3` du dictionnaire.

Les dix bits faibles désignent un caractère, les deux suivants ses retournements, les quatre derniers la palette. Le [rendu 2D](EXP-0023-video.md) possède déjà les caractères et les couleurs actifs. Les caractères animés restent à lire dans la VRAM courante. Une entrée nulle valide reste distincte d’une absence de résultat. L’indexation hors limites, un bloc invalide ou un caractère inconnu donnent `None`.

## Contrôle des décors

**Données locales.** Le banc privé utilise la partie nécessaire de la RAM de diagnostic, les registres, la mémoire graphique du moteur A, sa palette et les attributs des objets. Le programme principal et les données de démarrage sont masqués dans les relevés. Le banc n’ouvre ni cartouche ni sauvegarde et ne conserve aucune image de référence dans le dépôt. Ces essais portent sur le même instant logique du relevé. Une capture physique prise plus tard introduirait une ambiguïté d’une trame.

**Vérification légère à chaque proposition de scène.** Le mode testé est un plan texte 4 bits, 512 × 256, un ou deux plans avec bases connues. Comparer les neuf intersections de `x = 0, 127, 255` et `y = 0, 95, 191` à la table matérielle de chaque plan. Au moins un témoin du fond doit indiquer un caractère non nul. Cela représente 9 ou 18 lectures, sans allocation. Un témoin faux, un mode inconnu ou une caméra incohérente refusent toute l’extension. Aucune lecture de fond n’a été nécessaire pour rejeter la transition détectée par les deux positions de caméra.

**Vérification approfondie hors ligne.** Les 109 observations acceptées se répartissent en quatre à un plan et 105 à deux plans, neuf identités et 214 plans. Les 933 552 entrées du monde parcourues ont des indices valides. Sur les 175 146 entrées concernant la vue native, y compris les tuiles partiellement visibles, toutes correspondent à la VRAM. Sur deux séquences au pas d’une trame et une au pas de deux, 86 observations, 65 changements de caméra et une seule identité. Deux calculs par position comparent adresse de tuile, indice de couleur et couleur après palette avant composition. L’un utilise les coordonnées monde, l’autre les registres de défilement et l’adressage matériel. Les **8 454 144 texels** concordent, transparence comprise. Les deux calculs lisent les mêmes caractères en VRAM.

**Prédiction hors champ.** Pour chaque couple, exclure toute tuile même partiellement visible au premier instant. Prédire les entrées restantes de la seconde vue depuis la première RAM. Le contrôle final croise neuf couples chronologiques sur trois décors de même identité au sein de chaque couple. Ce sont 2 938 observations, dont 1 591 à caractère non nul, sur 2 086 positions distinctes en comptant le plan et le décor. Certains couples se recouvrent. Le second contrôle ne conserve que les découvertes entre observations successives des trois séquences rapprochées.

| Méthode évaluée à l’ancien instant | Écarts sur 2 938 | Écarts sur 546 rapprochées |
|---|---:|---:|
| Prolonger la table matérielle par ses décalages circulaires | 1 076 | 28 |
| Indexer le tableau de blocs à la largeur de la carte | 1 709 | 323 |
| Arrondir cette largeur au nombre pair suivant | 1 677 | 280 |
| Utiliser les 64 demi-mots par rangée et le dictionnaire résolu | **0** | **0** |

Parmi les 2 938 entrées, 76 désignent un caractère animé. Les octets de caractères changent dans 26 cas, tous animés, alors que le descripteur reste correct. Réutiliser les anciens pixels figerait ces animations. Les 546 découvertes rapprochées ne comportent aucun caractère animé. Elles ne couvrent pas davantage de décors.

## Relier un acteur à ses fragments

**DOCUMENTED.** Les [acteurs et leurs collisions](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L371-L458), les [listes d’entités](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L537-L569), les [contrôles d’animation](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L11-L82) et les [fragments WAN](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L103-L134) fournissent les repères. Le script peut modifier la visibilité, les ombres, le clignotement et la transparence via [SetOutputAttribute](https://wiki.skytemple.org/index.php/List_of_Opcodes#0x107_-_SetOutputAttribute). La [liste matérielle OAM](https://mgba-emu.github.io/gbatek/#lcdobjoamattributes) reste la référence des objets proposés au rendu. Le [regroupement avant copie](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L1181-L1218) peut modifier leurs indices.

**VERIFIED.** À partir de `[0x0232583C]`, 24 emplacements de 592 octets. L’octet actif à `+4` ne suffit pas. Sur les 109 observations, 1 216 emplacements le portent, dont 606 sans routine valide. Exiger aussi le [type de routine acteur](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay11.yml#L2093-L2102), l’autoréférence et deux numéros d’emplacement cohérents. Les bornes à `+0x15C` et `+0x164` sont en 256es de pixel. Leur centre entier moins la caméra coïncide avec la position d’animation pour les 372 centres dans le rectangle natif. En dehors de ce rectangle, la position d’animation peut rester ancienne. Les [objets](https://github.com/SkyTemple/skytemple-ssb-debugger/blob/70ee34414c4cafb397a3b4347ddd024f5ce90e0c/skytemple_ssb_debugger/model/ground_state/object.py#L46-L89) et [autres entités de script](https://github.com/SkyTemple/skytemple-ssb-debugger/blob/70ee34414c4cafb397a3b4347ddd024f5ce90e0c/skytemple_ssb_debugger/model/ground_state/performer.py#L44-L83) ont d’autres dispositions et restent exclus.

Le [calcul de signature](../../crates/sky-nds/src/world/ground/fragments.rs) examine le contrôle C à `acteur + 0x198`. Le tableau à `C + 0x54` donne la liste désignée par l’indice courant à `C + 0x3A`. Vérifier la position écran à `C + 0x1C` puis ajouter le décalage de pose et celui de chaque fragment de dix octets. Dans les cas qualifiés, la base à `C + 0x32` et la palette à `C + 0x41` permettent de former le troisième attribut OAM. Le décalage de fragment est ajouté à la base. Les masques de priorité observés sont vérifiés avant de calculer les trois mots.

- Seuls les contrôles opaques 4 bits observés, de sortie `0x0300` ou `0x0302` et à un ou deux fragments correctement terminés sont retenus. Les variantes masquées ou inconnues sont exclues. Une présence en mémoire ne vaut jamais consigne de dessin.
- Sur 610 observations d’acteurs valides, le module propose 417 fragments, dont 12 de poses doubles. Chacun possède une correspondance exacte et unique dans les trois mots OAM réels. Aucune entrée n’est revendiquée deux fois. Les candidats n’incluent ni ombres, ni effets, ni l’intégralité des objets matériels.
- Une entrée apparaît exactement au passage du bord gauche du fragment de −65 à −64 pixels. Un fragment extérieur au rectangle peut donc déjà être dans la liste. Les attributs invisibles ou clignotants ont été refusés sur des cas synthétiques.
- L’identité combine emplacement, type d’acteur, ressource chargée, table de poses, allocation graphique, palette, nombre et rang des fragments. Elle reste indépendante du numéro OAM. Parmi 218 associations entre trames successives, six changent de numéro OAM. Un passage entre une et deux pièces rompt volontairement le lien.

Le consommateur doit exiger les trois attributs exacts, une correspondance unique dans les deux sens et la même identité de scène. Il doit renoncer à interpoler lors d’une coupure, d’un changement de forme incompatible, d’un saut de position ou si l’une des deux images ne contient plus l’objet. La sonde ne prolonge jamais une présence disparue. Une entrée OAM ne garantit pas la visibilité finale après fenêtres, priorités et masques.

## Ombres et sortie du champ

**VERIFIED.** La série élargie réutilise les premiers relevés. Ses résultats ne s’ajoutent donc pas aux précédents. Sur 168 observations du premier parcours, le contrôle du décor en retient 166. Sur les 60 du retour, il en retient 60. Les 226 relevés acceptés comportent 1 258 observations d’acteurs valides et 1 271 fragments de corps, dont 882 présents en OAM.

### Reconnaître une ombre

Les [pointeurs de contrôle des objets et des animations](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17500-L17523), la [liste regroupée](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/graphics.h#L453-L530), le [pointeur des espèces](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L17818-L17823) et les [champs de sa table](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/common.h#L1198-L1279) sont documentés. Les relations suivantes ont été mesurées sur ce profil régional.

1. Lire l’espèce à `acteur + 0x0A`. Dans la table pointée par `0x020B12D0`, vérifier l’en-tête, les 1 155 entrées de 68 octets et le numéro de ressource à `+0x10`. Ce numéro doit correspondre à la ressource active de l’animation. Vérifier également l’adresse de sa table de poses.
2. À `+0x2E`, les deux valeurs qualifiées sont 0 pour 8 × 8 et 1 pour 16 × 8. Les objets associés utilisent respectivement les indices 960 et 961, en 8 bits par pixel. Ajouter les décalages signés à `C + 0x24` et `C + 0x26` au centre écran, puis retrancher les demi-dimensions. Seuls les acteurs au sol sans effet spécial, de priorité 2 ou 3, sont admis.
3. Pour `G = [0x020B0508]`, lire la liste à `[G + 0x3C]` et le nombre actif à `G + 0x40`. Sur les 112 emplacements par relevé, les trois attributs regroupés coïncident avec ceux de l’OAM dans 25 312 cas sur 25 312. Une taille connue et le bit de demande d’ombre ne suffisent pas. On observe 94 corps envoyés sans ombre et 10 ombres envoyées sans corps.
4. [Ground::shadows](../../crates/sky-nds/src/world/ground/shadows.rs) exige exactement une entrée regroupée parmi celles actives. Il fournit sa position signée et une clé distincte de celle du corps, indépendante du tri et du numéro de pose. Le consommateur doit toujours vérifier l’unicité dans les deux sens sur l’OAM matérielle de la trame.

Les 785 ombres proposées correspondent chacune à une unique entrée matérielle, sans conflit avec les corps, dont 110 avec un coin supérieur gauche hors du champ. Trois sont de petite taille et onze en priorité 3. Les 326 associations entre trames adjacentes comprennent six changements de rang OAM. Ces résultats portent uniquement sur les deux formes et les conditions testées.

### Pourquoi conserver la coupure du corps

Un contrôle privé indépendant parcourt les [ressources WAN chargées](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/common.h#L1041-L1078) et vérifie que les tables et les segments lus restent dans leur allocation. Il compare chaque octet des [segments de texture](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L136-L144), plages nulles comprises, à la mémoire vidéo OBJ à partir de `128 × indice`. Il compare aussi les 15 couleurs opaques de la [palette](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/files/wan.h#L36-L49) après réduction à cinq bits par canal. Ce contrôle de contenu reste hors du chemin de rendu.

- Les 389 fragments absents de l’OAM conservent **tous** une texture et une palette exactes. Seuls 76 ont encore une position d’animation cohérente avec l’acteur et la caméra. Les 313 autres présentent une position ancienne.
- Au retour, le bord gauche du fragment passe de −64 à −65 pixels. La texture et la palette restent d’abord identiques. Une nouvelle pose remplace ensuite les octets de texture pendant l’absence du corps. Après 12 trames contiguës sans corps, le centre passe à son tour de −64 à −65 et la position d’animation cesse de suivre. Ce seuil est vérifié sur cette seule sortie.
- Les [attributs de sortie](https://wiki.skytemple.org/Opcodes#0x107_-_SetOutputAttribute) distinguent notamment clignotement, transparence, invisibilité et coordonnées d’écran. Aucune série réelle ne montre à la fois un acteur masqué par script et sa pose encore valable lors du franchissement. Les autres bords et cette condition négative restent à éprouver. **Aucun corps absent n’est ajouté.**

Sur les 1 808 entrées OBJ actives du moteur A, 141 échappent au couple corps et ombres. Le contrôle séparé des [objets et figurants](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/ground_mode/ground_mode.h#L460-L516) rapproche 18 fragments d’objets, dont 13 en coordonnées du monde et cinq en coordonnées d’écran. Les 123 entrées restantes sont sans attribution sûre. Deux groupes de trois fragments alternent près d’un même acteur immobile sur 19 relevés. Cette proximité ne prouve aucun lien de déplacement. Ces éléments restent exclus du suivi.

## Coût et reproduction

Windows 11 x64, Ryzen 7 7745HX, Rust 1.100.1, `rustc -O`. Cinq processus, quatre séries par observation retenue, soit 436 moyennes par opération et par processus. Les percentiles sont les médianes des cinq percentiles de séries. Le maximum est le maximum global des moyennes. Aucun chargement de fichier pendant la mesure. Chaque série conserve les résultats via `black_box`.

| Mesure à chaud | Par série | P50 | P95 | Max |
|---|---|---:|---:|---:|
| Sonde, contrôles et lecture directe de BG A | 100 chauffes par observation puis 2 500 sondes par série | 143,24 ns | 166,40 ns | 390,00 ns |
| Accès à une entrée du monde | 16 parcours complets de tous les plans, ramenés à une entrée | 2,337 ns | 2,668 ns | 5,302 ns |
| Énumération des fragments candidats | 1 000 parcours des 24 emplacements | 105,70 ns | 150,20 ns | 306,50 ns |

Les coûts excluent la recherche des correspondances OAM, le bus du moteur, les autres plans, les effets, l’interpolation, la mise à l’échelle et la présentation. Ils ne valident aucune cadence sur Android ni en 4K. Lire une entrée par tuile source, puis réutiliser ses informations pour les pixels concernés.

La série élargie mesure à part l’énumération des ombres avec contrôle de la liste regroupée. Cinq processus, quatre séries de 2 000 parcours par relevé accepté, mêmes conditions et agrégation. Pour le premier trajet, P50 de 87,75 ns et P95 de 126,60 ns. Pour le retour, P50 de 86,75 ns et P95 de 107,55 ns. La seconde vérification dans l’OAM matérielle reste exclue de ce coût.

Les [neuf tests de carte et d’acteurs](../../crates/sky-nds/src/world/ground/tests.rs) et les [trois tests d’ombres](../../crates/sky-nds/src/world/ground/shadows.rs) utilisent des entrées mathématiques, sans conserver de données de jeu. Ils vérifient les deux configurations sur toute la carte, les bords, les variantes, les témoins altérés, les pointeurs erronés, les modes non qualifiés, l’identité et les ombres absentes ou ambiguës. Depuis la racine du dépôt sous PowerShell, avec le répertoire `target` existant.

```powershell
rustc --edition 2024 --test -D warnings crates/sky-nds/src/world/ground.rs -o target/ground-tests.exe
& ./target/ground-tests.exe
```

Pour répéter le contrôle privé, relever au même instant les structures indiquées, les registres et les mémoires graphiques sur des scènes autorisées. Comparer le rectangle entier, puis les tuiles nouvellement visibles en distinguant les variantes de décor. Les contrôles privés dépendent de ces données locales et ne font pas partie des tests distribuables.

## Limites

**UNKNOWN.** La parallaxe avec deux origines différentes, le moteur B, les cartes bouclées, les poses à plus de deux fragments, les modes atypiques et les autres versions régionales restent hors qualification. Ne jamais étendre la carte en présence d’une origine inconnue. Les neuf témoins par plan peuvent manquer une modification localisée. La cohérence des données ne prouve pas qu’une cinématique autorise à montrer les coulisses. Le [contrat des améliorations visuelles](../features/VISUAL_ENHANCEMENTS.md) réserve la décision au compositeur et impose le retour au champ natif en cas d’incertitude.

---

## TLDR

- Pour les décors testés, les blocs graphiques en mémoire prédisent toutes les tuiles vérifiées au-delà de l’écran. Les animations doivent suivre la mémoire vidéo courante.
- Sur la série élargie, 882 fragments de corps et 785 ombres correspondent à des entrées matérielles réelles. Toute association absente ou ambiguë interdit le suivi de l’objet.
- Le banc valide la lecture des données. La présentation sur les écrans et le coût complet en très haute définition restent à mesurer séparément.
