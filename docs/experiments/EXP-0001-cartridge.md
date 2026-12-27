# EXP-0001 · Reconnaître la cartouche sans l’extraire

**VERIFIED · 27 décembre 2026 · Windows 11 x64.** Un seul fichier de jeu était présent au départ. Aucun dépôt, projet, patch ou fichier de sauvegarde existant. L’entrée reste hors de Git. Les noms internes, octets et chemins privés ne font pas partie des résultats versionnés.

**Question.** Peut-on confirmer l’édition et borner les lectures sans émuler la DS ni charger l’image entière en mémoire ?

## Protocole reproductible

1. Choisir explicitement le chemin local. Mesurer sa taille et son SHA-256 avec un outil indépendant, par exemple `Get-FileHash -Algorithm SHA256 -LiteralPath $image`. Conserver la valeur en privé. Comparer aussi le SHA-1 au [manifeste européen pret, 0952645](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/pmdsky.eu/rom.sha1). C’est un identifiant de comparaison.
2. Exécuter `cargo test --locked -p sky-inspect` sans image. Puis `cargo run --locked --release -p sky-inspect -- "$image" "$sha256"`. Le deuxième argument est facultatif. Un désaccord doit rendre un code non nul.
3. Relire le SHA-256 de façon indépendante. Ne jamais déposer une sortie brute ou le fichier source dans le dépôt. Répéter en local après toute évolution du lecteur.

## Observations

Le lecteur vérifie le type avant ouverture pour écarter notamment un [tube nommé bloquant](https://man7.org/linux/man-pages/man7/fifo.7.html), puis vérifie aussi le descripteur. Le test négatif vise un répertoire. Cette précaution suppose un emplacement de confiance dont les noms ne changent pas sous l’effet d’un processus hostile.

| Vérification | Résultat observé |
|---|---|
| Région | C2SP, révision 0, SHA-1 égal au manifeste EU. Le code à lui seul ne prouve pas l’absence de mod. |
| Fichier | 134 217 728 octets, dont 129 720 243 déclarés utilisés. CRC de l’en-tête valide. SHA-256 identique avant et après. Une empreinte volontairement erronée provoque un échec. |
| ARM9 | 752 952 octets à 0x4000, RAM 0x02000000, entrée 0x02000800. 36 modules superposables, aucun marqué compressé, seulement six bases distinctes. |
| ARM7 | 159 872 octets à 0x28DC00, RAM et entrée 0x02380000, zéro module dans sa table. |
| NitroFS | 8 764 entrées d’allocation, 346 répertoires, 8 728 noms. Les 36 premiers identifiants sont pris par les modules. 3 760 SSB, 1 275 SSA, 533 WAN, 465 BMA et 5 STR entre autres. Comptage par extension, sans déduction de validité sémantique. |
| Coût initial | Rust 1.100.1, release MSVC, Ryzen 7 7745HX. Sept processus consécutifs chronométrés avec Measure-Command, lecture, SHA-256 et JSON compris. Médiane 222 ms, plage 212–236 ms, cache du système déjà sollicité. Exécutable 220 672 octets lors de ce relevé. |

**Recoupement local.** Une lecture indépendante d’un entier de 16 bits en petit-boutiste à ARM9 + 14 donne 0x64AF, conforme au profil EoS_EU de SkyTemple Files. Les seules entrées de 32 octets de la table ARM9, identifiants 12, 32, 33 et 35, pointent bien sur 32 zéros chacune dans la table d’allocation. Cela explique que des outils puissent n’analyser que 32 modules. Garder les 36 identifiants, y compris si un mod remplit un emplacement libre.

**Décision.** Une adresse seule est ambiguë. Les modules 11, 29 et 34 partagent 0x022DCB80, dix-sept autres partagent 0x0238AC80. Identifier processeur, jeu d’instructions, module chargé, génération de chargement et adresse. Ne pas importer de tables américaines par décalage global.

**Limites.** Profil NTR strict pour le matériel fourni, tables bornées à 8 Mio chacune, image de 512 Mio au plus. Aucun déchiffrement, aucune extraction, aucun lancement. Le lecteur ne garantit ni l’absence de chevauchements arbitraires ni l’intégrité du contenu de chaque ressource. L’entrée ne doit pas changer pendant l’inspection. Le test de mutation parcourt les 1 024 positions d’une image synthétique et toutes ses troncatures. Le corpus de ROM modifiées reste à établir.

**Sources de format.** [GBATEK, DS Cartridge Header et NitroROM](https://problemkaputt.de/gbatek.htm#dscartridgenitroromandnitroarcfilesystems), [structure de libnds](https://github.com/devkitPro/libnds/blob/master/include/nds/memory.h), [ndspy 4.2, identifiants non nommés](https://ndspy.readthedocs.io/en/latest/api/fnt.html), consultés le 27 décembre 2026. Implémentation locale en Rust sûr, sans dépendance d’exécution à ces projets.

## Extension de l’essai aux textes européens

**VERIFIED.** Après l’inventaire initial, une première lecture locale a confronté les champs des en-têtes SSB aux tailles fournies par la table d’allocation. L’outil Rust contrôle aussi la position des tables, la progression des pointeurs, le zéro terminal de chaque chaîne et les alignements. Référence de format consultée, [SkyTemple Files, en-tête européen](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/script/ssb/header.py#L131-L158).

Les 3 760 scripts concordent avec ce profil, dont 2 706 contiennent des entrées textuelles. Les cinq langues ont chacune 92 436 positions dans leurs tables. Le bloc français représente 5 458 540 octets cumulés, tables et alignements inclus. Cela ne mesure ni les phrases uniques, ni leur langue effective, ni leur affichage. Aucun texte n’est décodé ou écrit. Le marqueur ARM9 attendu est reconnu.

La nouvelle mesure complète sur PC donne 266 ms en médiane sur sept passages, plage 251–287 ms. L’analyse supplémentaire reste réservée à l’outil d’inventaire. Une structure non reconnue incrémente le compteur d’incohérences sans supprimer un fichier ni attribuer une région à un mod. Le contrôle limite chaque script à 1 Mio et la lecture cumulée aux octets déclarés utilisés.

## Contre-exemples et contrôle renforcé

**VERIFIED.** Deux tests négatifs échouaient avec le lecteur initial. Un flux modifié à taille constante au deuxième retour au début mélangeait inventaire et empreinte. Un script de 22 octets annonçant une routine sans emplacement était accepté. Comparer les lectures SHA-256 avant et après inventaire, puis borner les entrées de six octets avant la table des constantes, corrige ces deux cas. Voir le [format de routine](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/script/ssb/writer.py#L111-L116) et [son compteur](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/script/ssb/writer.py#L250-L252).

La commande limite le [partage du fichier Windows](https://doc.rust-lang.org/stable/std/os/windows/fs/trait.OpenOptionsExt.html#tymethod.share_mode) à la lecture. Sous Unix le verrou partagé est coopératif. Ne jamais travailler pendant une modification. La comparaison ne remplace pas un instantané contre une modification transitoire. Les tests couvrent un profil générique valide et deux variantes C2SP avec et sans marqueur.

La ROM fournie donne toujours 3 760 scripts cohérents, aucune anomalie de structure, même empreinte. Avec la deuxième lecture complète, sept passages consécutifs sur le poste alors chargé donnent 793 ms en médiane, plage 707–962 ms. Le surcoût observé inclut la variation de charge du poste. Ce contrôle reste hors du démarrage normal et de la simulation.
