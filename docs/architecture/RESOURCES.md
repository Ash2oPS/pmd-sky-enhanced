# Inventaire, rôles et décodage des ressources

La [vérification du menu européen](../experiments/M03-language.md) relie les cinq langues aux tables effectivement lues et aux glyphes. Le changement de langue est réservé au test et conserve les autres réglages.

[ROM-003](../experiments/M01-mutations.md) borne le nombre de lignes avant lecture des tables et interdit qu’une liste de noms empiète sur la suivante. L’inventaire distingue un script de langue incohérent d’une erreur de structure de cartouche.

**Architecture proposée.** La ressource est identifiée par l’usage que le programme en fait. Le nom, le dossier et la signature du conteneur ne suffisent pas à autoriser une substitution. Le service de ressources relie le matériel fourni localement au [VFS](VIRTUAL_FILESYSTEM.md), puis aux consommateurs typés du moteur.

**M01.** Sur la source EU contrôlée, [deux lectures du catalogue](../experiments/M01-memory.md) distinguent les plages stockées, les données initialisées et la BSS. Quatre des 36 entrées ARM9 sont vides. Le manifeste privé ne donne aucun droit d’exécution.

## État vérifié

[sky-inspect](../../tools/sky-inspect/src/lib.rs) lit un flux `Read + Seek` sans extraire son contenu. Il contrôle l’en-tête, les plages de la table d’allocation FAT, le parcours de la table des noms FNT, les programmes et leurs tables de modules. Il compte les extensions et rend un rapport agrégé, avec empreinte locale. Le détail du matériel européen et les plafonds du lecteur figurent dans [EXP-0001](../experiments/EXP-0001-cartridge.md).

Le [lecteur des tables européennes](../../tools/sky-inspect/src/scripts.rs) contrôle aussi le marqueur ARM9 et la structure des tables de chaînes SSB. Les 3 760 scripts de la source étudiée satisfont ces contrôles. Aucun texte n’est décodé.

**Lecture de la base.** Le [lecteur de ressources](../experiments/M02-resource-reader.md) résout les chemins natifs et les identifiants de fichiers nommés sur une image immuable dont l’empreinte est vérifiée. Le VFS applique les surcharges séparément. Ni le rapport ni le lecteur ne déterminent le rôle sémantique ou la validité intégrale des contenus. Une entrée FAT anonyme ne constitue pas un emplacement libre. Un module réservé peut recevoir du code dans un autre profil.

## Chaîne proposée

```mermaid
flowchart TD
    Local[Source locale en lecture seule] --> Index[Inventaire physique borné]
    Index --> Variant[Variante et modules reconnus]
    Variant --> Roles[Registre des rôles et formats]
    Roles --> Base[Ressources de base autorisées]
    Roles --> Code[Exécution et modules isolés]
    Packs[Candidats déclaratifs] --> Check[Validation des remplacements]
    Roles --> Check
    Base --> Mount[Vue VFS candidate]
    Check --> Mount
    Mount --> Decode[Décodage borné et liens]
    Decode --> Validation[Validation du groupe complet]
    Validation --> Logic[Tables et événements de simulation]
    Validation --> View[Ressources de présentation]
    View --> Gpu[Objets propres au périphérique]
```

1. **Inventorier.** Une source appartient à l’adaptateur d’entrée. Conserver un descripteur stable en lecture seule ou une importation locale privée stable. Vérifier bornes de chaque lecture, chevauchements interdits, références de répertoire et coût cumulé. En cas de changement de source, invalider l’opération entière. Exclure les données, caches et catalogues détaillés de Git, des builds et des rapports publics.
2. **Identifier.** Lier l’identité de l’édition et de la révision aux empreintes du contenu et des modules. Conserver processeur, identifiant de module, numéro FAT, plage physique et taille en mémoire séparément. Traiter un module chargé à une adresse déjà occupée comme une nouvelle génération d’exécution.
3. **Classer.** Établir le consommateur à partir de la variante exacte, de ses références et d’un registre versionné développé dans le projet. Un élément inconnu reste opaque et non substituable. Si un même flux contient des champs graphiques et des champs de simulation, vérifier les deux ou n’autoriser que le remplacement d’une vue graphique décodée.
4. **Résoudre.** Associer aux fichiers éligibles une clé logique stable et un rôle. Valider les candidats déclaratifs contre ces références avant de construire la vue. Les fichiers d’instructions externalisés restent réservés au moteur d’exécution, même s’ils portent une extension de données. Voir les [contre-exemples SkyTemple](../research/MOD_COMPATIBILITY.md).
5. **Décoder et relier.** Vérifier les tailles annoncées, les références internes, les bornes de sortie et les dépendances avant publication. Contrôler aussi le groupe résolu, par exemple une animation et la palette issue d’une autre couche. Une ressource requise absente bloque la candidate. Seule une substitution purement visuelle facultative peut revenir au rendu de base, avec diagnostic explicite.

### Identités distinctes

| Objet proposé | Informations nécessaires | Propriétaire et durée |
|---|---|---|
| `SourceId` | Empreinte de la source, variante et révision | Service d’import, tant que la source validée est accessible |
| `ResourceId` | Source, identifiant natif ou clé logique, éventuel membre de conteneur, rôle et schéma | Catalogue immuable du profil, jamais une adresse mémoire hôte |
| `ResourceView` | Référence au propriétaire des octets, plage bornée et génération de montage | Tâche de lecture ou de décodage, sans pointeur brut persistant |
| `DecodedResource` | Identité, format, version du décodeur, dépendances validées et données typées | Cache CPU partagé en lecture, durée de la scène ou maintien explicitement budgété |
| `RenderResource` | Identité décodée, paramètres de présentation et génération du périphérique | Backend graphique jusqu’à fin des commandes qui la référencent |

Les identifiants ci-dessus définissent le contrat envisagé. Aucun de ces types n’est encore produit par l’inspecteur. Un éventuel partage de lecture entre l’outil et le moteur devra passer par une bibliothèque indépendante du frontal de ligne de commande. Les décodeurs Rust sûrs n’ont besoin ni de JNI, ni d’un périphérique graphique, ni d’un éditeur externe.

## Premières familles à caractériser

**VERIFIED sur sources externes.** Ces modèles sont des indices de structure, sans validation locale de leur fidélité. Les [révisions et licences](../research/SKYTEMPLE.md) sont celles de l’audit. Les contrôles proposés dans la dernière colonne restent à développer.

| Famille | Observation sur les lecteurs externes | Validation indépendante proposée |
|---|---|---|
| BinPack et SIR0 | [BinPack](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/container/bin_pack/model.py#L30-L58) référence les membres par position et longueur. [SIR0](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/container/sir0/_model.py#L46-L70) distingue données et liste de positions de pointeurs. | Vérifier produits, sommes et limites de chaque membre avant allocation. Interdire les références hors plage et les cycles non prévus. Ne jamais convertir un pointeur invité en pointeur hôte. |
| Portraits KAO | Le [modèle KAO](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/kao/_model.py#L69-L83) lit la palette puis un conteneur d’image compressée. Certaines limites et compressions dépendent des patchs. | Tester un membre absent, une palette tronquée, une sortie trop grande et un codec interdit par le profil. Comparer les couleurs et la transparence sur données synthétiques. |
| Sprites WAN | Le [modèle Rust](https://github.com/SkyTemple/skytemple-rust/blob/2a15203805fa24e4df12197b78e3a9ed2410bcb7/src/pmd_wan.rs#L31-L50) distingue fragments, images, animations, palette et mode de couleur. | Vérifier références entre fragments et images, ancrages, indices de palette, bornes spatiales et durées. Distinguer cadence visuelle et événements métier. |
| Décors | [BgList](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/bg_list_dat/_model.py#L44-L59) associe BPL, BPC, BMA et jusqu’à huit emplacements BPA. Le [lecteur BMA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/bma/_model.py#L59-L108) distingue dimensions de caméra, assemblage en blocs et lignes de largeur impaire. | Valider le groupe avant publication, y compris les ressources animées optionnelles. Tester le dernier bloc, les largeurs impaires, les dimensions divergentes et les données de collision. |
| Textes, scènes et SSB | La [variante européenne](../research/SKYTEMPLE.md#europe-scripts-et-textes) a plusieurs tables linguistiques dans ses scripts. Les fichiers associés à une scène apportent d’autres références. | Vérifier nombres de chaînes, encodages, commandes, indices de scène, branchements et textes français longs. Aucun changement de locale ne doit altérer les indices métiers. |
| Tables de règles et donjons | Les [extensions de tables](../research/MOD_COMPATIBILITY.md) déplacent parfois les données ou modifient leur adressage. | Lier chaque référence aux identifiants du même profil. Vérifier limites, valeurs réservées, accès au dernier élément et compatibilité des champs persistants. |

## Coûts, synchronisation et invalidation

**INFERRED.** Les décodeurs doivent annoncer un coût maximal de sortie avant allocation. Compter séparément entrée compressée, sortie, mémoire temporaire, index, octets graphiques en attente de transfert et mémoire du périphérique. Pour une image de `w × h` pixels RGBA8, vérifier `w × h × 4` avec arithmétique contrôlée. Ajouter alignement, copies et niveaux de détail effectivement utilisés. Le plafond de contenu du VFS ne borne pas ces coûts.

- Réserver le budget de la scène courante avant de précharger la suivante. Différer les tâches facultatives en cas de pression. Laisser de la place à la coexistence des deux générations lors d’une transition.
- Dédupliquer les requêtes simultanées d’une même clé. Renvoyer les résultats au propriétaire de la scène. Ignorer une fin de tâche d’un profil périmé. Aucun accès disque ni décodage lourd depuis la boucle de rendu.
- Inclure la version des décodeurs, le contenu de chaque dépendance et le profil dans les caches CPU. Un changement de palette doit invalider les images qui en dépendent même si les indices des pixels n’ont pas changé.
- Conserver les objets GPU dans le backend. À la perte du périphérique, recréer ces objets à partir des ressources validées. Attendre la fin effective des commandes avant libération. Une surface détachée ne doit pas annuler les données encore référencées par l’autre.
- Conserver l’origine des erreurs, la famille, l’étape, la limite dépassée et un identifiant local. N’inclure ni octets d’entrée ni noms privés dans les journaux exportés.

**Prochaine preuve.** Sur un groupe graphique synthétique avec palette, animation et membre compressé, mesurer lectures à froid, décodage, premier affichage, allocations, pic CPU et GPU, reprise après perte de surface et retour au profil de base. Ajouter troncatures, chevauchements, références manquantes et sortie annoncée excessive. Exiger zéro publication partielle, zéro allocation non bornée par l’entrée et la restitution de la scène de base après retrait du remplacement.
