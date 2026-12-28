# Compatibilité des modifications SkyTemple

**Audit du 27 décembre 2026.** Les cinq niveaux décrivent la nature des changements. Un même profil peut en cumuler plusieurs. Le statut de compatibilité doit porter sur une base précise, des versions de patchs, leurs paramètres, la langue, le moteur et un parcours testé. Un résultat graphique ne suffit jamais à valider un changement de code.

**M01.** Les [essais de génération de page](../experiments/M01-memory.md) couvrent les écritures par miroir dans une session. La réutilisation de code entre deux profils reste hors du périmètre validé.

Les [révisions et licences](SKYTEMPLE.md) sont celles de l’audit de SkyTemple. Les exemples ci-dessous renvoient à leurs sources. Les fichiers de jeu modifiés des projets cités n’ont été ni récupérés ni exécutés.

## Portée de la preuve

- **VERIFIED.** [EXP-0001](../experiments/EXP-0001-cartridge.md) confirme une base européenne, 36 modules ARM9 et 8 728 noms de fichiers sur l’entrée locale. Le lecteur ne déduit aucun contrat métier d’un nom.
- **VERIFIED.** [EXP-0006](../experiments/EXP-0006-vfs.md) montre sur Windows et Thor qu’une vue en mémoire peut remplacer des octets de niveaux 1 et 2 sans modifier la base. Les rôles viennent de l’appelant. Scripts, extensions de structure, nouveaux chemins et instructions restent interdits dans les couches de ce prototype.
- **VERIFIED.** [EXP-0003](../experiments/EXP-0003-saves.md) refuse un contexte de sauvegarde étranger dans les essais synthétiques. Aucun mécanisme du prototype ne détermine seul le bon contexte d’une sauvegarde importée.
- **UNKNOWN.** Aucune famille complète de mods n’est validée en jeu. La lecture d’un détecteur de patch ne démontre ni sa précision, ni le comportement de la variante européenne après application.

## Matrice de faisabilité

**INFERRED.** Les possibilités de chargement ci-dessous sont conditionnelles. « Dynamique » signifie une substitution au chargement du profil ou de la scène, sans reconstruire le programme. Une modification en cours de partie exige une transition sûre et une preuve supplémentaire.

| Niveau et exemples | Chargement envisagé et contraintes | Régénération et motif de refus |
|---|---|---|
| 1 · Graphismes. Sprites, portraits, textures, palettes, décors, animations | Remplacement dynamique plausible à références, dimensions logiques, ancrages, durées et événements constants. Un agrandissement visuel pur passe par une ressource de présentation distincte. | Refaire décodage, atlas et textures concernés. Une table agrandie passe aussi au niveau 4. Un décompresseur ajouté au jeu implique de vérifier le niveau 5. |
| 2 · Données. Statistiques, objets, capacités, équilibrage, tables, donjons, textes et traductions | Dynamiques si le lecteur reconnaît la disposition, les indices et les bornes. Recharger la partie pour un changement de règles. Vérifier les références croisées, les commandes intégrées au texte et les valeurs réservées. | Régénérer catalogues, index inverses, polices ou mise en page. Des constantes intégrées au programme, tables déplacées ou limites étendues imposent une analyse structurelle et éventuellement du code. |
| 3 · Scripts. Dialogues, événements, missions, scénarios, cartes, cinématiques et scripts personnalisés | Possible à l’entrée de scène avec un interpréteur compatible, toutes les opérations requises reconnues, les scènes associées et les états persistants cohérents. Geler les scripts de la scène active. | Refaire graphe, validations, liens et caches des scripts. Si un script a été spécialisé à la compilation, sa traduction est périmée. Une nouvelle instruction native relève du niveau 5. |
| 4 · Structure. Ajouts, identifiants, formats de tables, limites, organisation | Possible au démarrage avec un schéma explicite et des lecteurs prévus pour cette variante. Tester largeur des indices, sentinelles, tailles calculées, renumérotation et limites de mémoire. | Reconstruire l’inventaire et ses correspondances. Réviser sérialisation, constantes incorporées et références depuis les modules. Bloquer les dépendances incomplètes ou un ancien lecteur à taille fixe. |
| 5 · Exécutables. ARM, assembleur, overlays, nouvelles fonctions et dépendances | Aucune substitution par le résolveur de données. Exiger une voie d’exécution validée pour le programme final et les modules effectivement chargés. | Toute traduction statique des instructions remplacées devient invalide. Réanalyser appels directs et indirects, adresses, relocations, hooks et sites spécialisés. Régénérer hors session si possible. Sinon déclarer le profil non pris en charge. |

**HYPOTHESIS.** La matrice suivante fixe les observations nécessaires à une décision. Les lignes sont cumulatives. Une anomalie sur une dimension invalide le parcours complet.

| Niveau | Partie, sauvegarde et succès | Interface et rendu | Essai discriminant |
|---|---|---|---|
| 1 | Partager le format natif si la simulation reste identique. Noter les aides visuelles susceptibles de modifier l’interprétation d’un défi. | Transparence, recadrage, priorité, cycles de palette, cadence, taille de texture et mémoire. | Même entrée simulée avec puis sans remplacement. Comparer événements et sauvegarde native, puis les captures attendues. Recharger la base. |
| 2 | Les identifiants stockés doivent conserver leur sens. Séparer récompenses, statistiques, seuils et dénominateurs selon le contexte. Une traduction sans effet métier peut rester cosmétique après preuve. | Largeur des noms et compteurs, glyphes, retours à la ligne, descriptions, valeurs extrêmes et effets affichés. | Modifier une ligne puis une référence absente. Contrôler résultat, tirages aléatoires, reprise à froid et rejet de la variante invalide. |
| 3 | Comparer drapeaux, choix, inventaire, objectifs, ordre des événements et succès avant puis après reprise. Une progression déjà persistée peut empêcher le retour à l’ancien script. | Caméra, ancrages, dialogues, pauses, audio et synchronisation des deux écrans. | Vérifier les branches et la scène suivante dans chaque langue revendiquée, à vitesse normale puis accélérée. Refuser un saut si son équivalence reste inconnue. |
| 4 | Nouvelle identité de schéma tant que la compatibilité n’est pas prouvée. Recalculer les populations accessibles. Prévoir migration sur nouveau slot ou nouvelle partie. | Listes longues, pagination, portraits additionnels, matrice des noms, bornes des index graphiques. | Premier et dernier identifiants, valeur absente, valeur juste au-delà, sauvegarde et relecture. Essayer aussi le retrait d’une dépendance. |
| 5 | Isoler la partie. Revalider sérialisation, intégrité, événements observables et mécanismes de succès. Une taille de fichier inchangée n’établit rien. | Les routines de dessin, l’entrée et la logique de tour peuvent changer ensemble. Désactiver les adaptations non prouvées. | Comparer les traces de la variante exacte, à chaque changement de module et de mode ARM ou Thumb. Tester le chemin d’origine sans les adaptations. |

## Cas qui changent le verdict

### Une image peut exiger un nouveau lecteur

**VERIFIED.** [L’initialisation de l’éditeur](https://github.com/SkyTemple/skytemple/blob/9d226b8f5e413a21b15f1c053614520bbaa541ec/skytemple/core/rom_project.py#L678-L704) modifie la limite des portraits KAO de 800 à 808 en présence d’`ExpandPortraitStructs`. Elle autorise ATUPX selon `ProvideATUPXSupport`. [Le premier gestionnaire](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/expand_portrait.py#L44-L69) inspecte ARM9. [Le second](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/support_atupx.py#L46-L76) demande `ActorAndLevelLoader`.

**INFERRED.** Remplacer un portrait à index constant dans un format déjà lisible peut rester au niveau 1. Activer un nouveau décompresseur dans le jeu ou dépasser une limite connue impose de classer aussi la structure et le programme. Le fichier image seul ne fournit pas ce diagnostic.

### L’extension d’une liste touche plusieurs tables

**VERIFIED.** [ExpandPokeList](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/expand_poke_list.py#L100-L168) déclare quatre dépendances, `ChangeEvoSystem`, `ExternalizeWazaFile`, `ExternalizeMappaFile` et `SpriteSizeInMonsterData`. La [page du wiki](https://wiki.skytemple.org/ExpandPokeList) n’en énumère que trois dans sa liste. [Les capacités](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/externalize_waza.py#L46-L76) nécessitent elles-mêmes [ActorAndLevelLoader](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/actor_and_level_loader.py#L69-L115), qui déplace des tables du programme vers des fichiers. [Les données des donjons](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/externalize_mappa.py#L47-L80) ont leur propre contrôle régional. [L’éditeur](https://github.com/SkyTemple/skytemple/blob/9d226b8f5e413a21b15f1c053614520bbaa541ec/skytemple/core/rom_project.py#L693-L704) passe de propriétés `num_entities = 600` et `max_possible = 554` à 2 048 pour chacune et change les tables de noms et catégories.

**INFERRED.** Partir de la fermeture des dépendances de la révision réelle. Valider chaque nouvel identifiant à travers le nom, les capacités, les évolutions, la taille du sprite, les donjons et les champs sauvegardés. La valeur de configuration de l’éditeur ne donne pas à elle seule le nombre de personnages accessibles.

### Un fichier de données peut contenir des instructions

**VERIFIED.** [ExtractMoveCode](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/extract_move_code.py#L69-L70) produit deux fichiers `.bin` dans le même répertoire. [La construction](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/extract_move_code.py#L134-L188) sépare des fonctions de l’overlay 29 dans `waza_cd.bin` et des données de l’overlay 10 dans `metrono.bin`.

**INFERRED.** Une modification de `waza_cd.bin` peut invalider l’exécution sans différence supplémentaire dans ARM9. Le rôle doit provenir du consommateur identifié. Un profil de confiance doit couvrir les sources d’instructions externalisées avant d’accepter une substitution de données voisine.

### Un module supplémentaire ne prouve pas sa version

**VERIFIED.** [ExtraSpace 0.3.0](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/extra_space.py#L45-L87) reconnaît l’overlay 36. Dans le cas prévu, il insère un fichier et décale les premiers identifiants des répertoires concernés. [FixNo$GbaSaves](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/fix_nocash_saves.py#L66-L84) détecte une ancienne variante dans laquelle le module existe sans le point de chargement au démarrage et refuse cette dépendance.

**INFERRED.** Vérifier les modules et leurs points d’activation avant de comparer des ressources par identifiant numérique. Tester un module manquant, un ancien module présent et la version attendue. Une nouvelle allocation physique ne démontre pas à elle seule la modification d’une ressource logique.

### Deux gestionnaires de commandes peuvent déclencher deux actions

**VERIFIED.** [MoveShortcuts 0.2.2](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/move_shortcuts.py#L41-L75) dépend d’`ExtraSpace` et examine l’overlay 29 à des positions régionales. [Le fichier assembleur associé](https://github.com/Frostbyte0x70/EoS-asm-patches/blob/1e5ebe4a216a5d3e4c7c8dd480b33c850d3d083f/src/MoveShortcuts.asm#L18-L25) annonce des raccourcis avec L et le déplacement de la commande du journal.

**HYPOTHESIS.** Désigner un seul gestionnaire de raccourcis par profil. Pour chaque combinaison, vérifier action unique, maintien, relâchement, échec sans points de pouvoir, tour consommé et accès au journal. Répéter à haute vitesse simulée. Ne jamais activer l’adaptation moderne sur la seule foi d’une combinaison de boutons libre dans la version de base.

### Un patch des points de vie change les sauvegardes

**VERIFIED.** [UncapHp](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/patch/handler/uncap_hp.py#L57-L105) déclare une dépendance à `ExtraSpace` et une version 0.1.0. Son texte décrit le passage de 10 à 16 bits pour les points de vie sauvegardés, y compris lors de la sauvegarde rapide, et impose une nouvelle partie. [La configuration](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/_resources/ppmdu_config/pmd2data.xml#L1390-L1415) cible ARM9 et les modules 10, 11, 16, 29, 31 et 36. Elle autorise un plafond de 999 à 32 767, avec 9 999 par défaut.

**DOCUMENTED.** La [demande d’intégration 597](https://github.com/SkyTemple/skytemple-files/pull/597) emploie la désignation v2.1.0 et rapporte un contrôle d’assemblage sur la variante nord-américaine avec `ExtraSpace`. Elle ne constitue pas un test de reprise en Europe. Le texte du gestionnaire mentionne un affichage sur quatre chiffres alors que la plage inclut des valeurs à cinq chiffres.

**HYPOTHESIS.** Essayer 999, 1 000, 1 023, 1 024, 9 999, 10 000 et 32 767 dans les plages autorisées du profil. Contrôler soins, jauge, résumé, menus et relecture après arrêt. Tester le refus croisé des parties avec et sans patch. Conserver les deux contextes même si les deux fichiers mesurent 128 Kio.

## Limites de l’import et de la recompilation

**INFERRED.** Étudier la sortie complète fournie localement. Un correctif différentiel exige une base attestée et des limites de taille. Le résultat doit subir les mêmes contrôles qu’une image modifiée. Une archive SkyPatch peut exécuter Python sur l’hôte. L’application n’exécute aucun installateur du mod. Les [formats de distribution](SKYTEMPLE.md) expliquent cette séparation.

Dans une voie statique, vérifier d’abord les hypothèses de génération. Une modification de palette peut réutiliser le code compilé si la palette reste lue comme donnée. Une modification du même fichier exige une régénération si son contenu a été incorporé au binaire. Les adresses de module peuvent se recouvrir. Inclure l’identité des octets exécutés et les dépendances de traduction dans la décision de réutilisation. La [sonde d’exécution](../experiments/EXP-0002-execution.md) ne certifie aucun hack.

**Décision à réévaluer.** Monter uniquement les changements reconnus et validés, conserver le dernier profil utilisable et isoler toute partie dont le schéma pourrait changer. Pour chaque nouvel essai, noter révision, ordre, dépendances, paramètres, variante, empreintes privées, moteur, plateforme, scénario, premier écart et résultat de la reprise à froid. Voir [l’architecture des mods](../architecture/MODS.md) et [le protocole de sauvegarde](SAVE_FORMATS.md).
