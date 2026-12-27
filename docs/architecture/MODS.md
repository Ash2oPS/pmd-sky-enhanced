# Résolution et activation des profils de mods

**Architecture proposée · [ADR-0006](../decisions/ADR-0006-mods.md).** Un profil résolu donne une base vérifiée, une liste ordonnée de changements, les paramètres effectifs et les conditions d’exécution d’une partie. Une configuration en cours d’édition demeure séparée du profil actif. Le retour au jeu d’origine doit rester possible sans charger de mod.

Le [gestionnaire côté joueur](../features/MODDING.md) décrit les parcours et les règles. La [matrice de compatibilité](../research/MOD_COMPATIBILITY.md) établit les preuves à produire par niveau. Cette page définit les décisions de résolution et leur ordre.

## Entrées distinctes

| Source | Traitement envisagé | Frontière de confiance |
|---|---|---|
| Jeu de base ou image modifiée fournie | Inspection locale en lecture seule, nouvelle identité de source, comparaison des modules et ressources logiques, classification des différences | Aucun statut de compatibilité hérité d’un nom de fichier ou d’une région déclarée |
| Différence binaire fournie, par exemple xdelta ou BPS | Exiger la base exacte. Vérifier format, limites, intégrité de l’entrée et de la sortie. Traiter le résultat isolé comme une autre source | Aucun correctif en place. Aucun lecteur de ces différences n’est intégré actuellement |
| Paquet déclaratif du projet | Lire un manifeste versionné, contrôler le contenu et tester chaque remplacement avant montage | Le paquet peut annoncer un rôle, jamais décider seul du rôle effectif |
| SkyPatch, script ou installateur externe | Signaler le format non accepté. Une sortie déjà préparée par le joueur peut suivre le parcours d’inspection | Aucun chargement de Python, bibliothèque native, commande, programme hôte ou assembleur fourni par le mod |

Les [formats de SkyTemple](../research/SKYTEMPLE.md) justifient cette distinction. Une image complète modifiée peut changer l’identité de l’exécutable et de l’inventaire. Elle ne se réduit pas forcément à une couche de fichiers.

## Manifeste envisagé

Le format d’échange reste à éprouver. Commencer par un schéma déclaratif strict. Limiter la taille du manifeste, la profondeur des structures, les longueurs et les nombres d’entrées avant désérialisation complète. Refuser les champs obligatoires inconnus, les clés dupliquées et les versions hors du contrat. Un texte traduit ou un nom affiché ne participe jamais à l’identité technique.

| Groupe de champs | Responsabilité |
|---|---|
| `schema`, `id`, `version`, `name`, `author`, `license` | Identifier le paquet et sa provenance. Distinguer version affichée et révision de contenu exacte. |
| `targets`, `requires`, `conflicts`, `order_after` | Déclarer variantes, capacités moteur, dépendances exactes, incompatibilités et contraintes d’ordre. |
| `resources`, `overrides` | Chemin logique, contenu attendu de la base, remplacement déclaré, taille, empreinte et propriétaire ciblé. Refuser les doublons après normalisation. |
| `parameters`, `rules`, `generator` | Spécifier types, bornes, valeurs par défaut, version des règles et paramètres de génération reproductibles. |
| `save_schema`, `effects` | Décrire les effets annoncés sur partie, succès, commandes, rendu et chargement. Les confronter aux changements constatés et aux capacités validées. |

Le résolveur produit une description verrouillée des versions, contenus et paramètres effectifs. Un paquet mis à jour avec le même nom et la même version mais d’autres octets doit être considéré comme une nouvelle révision. Conserver l’ancienne référence pour restaurer les parties qui l’exigent. Ne pas télécharger automatiquement les références absentes.

## Résolution avant activation

```mermaid
flowchart TD
    Draft[Configuration candidate] --> Source[Valider les sources et les schémas]
    Source --> Order[Résoudre dépendances et ordre]
    Order --> Role[Comparer les rôles et les effets]
    Role --> Prepare[Préparer la vue et les ressources]
    Prepare --> Exec[Valider les hypothèses du moteur]
    Exec --> Context[Comparer le contexte de partie]
    Context -->|Compatible| Switch[Publier à une transition sûre]
    Context -->|Migration ou nouvelle partie| Separate[Préparer un slot distinct]
    Separate --> Switch
    Context -->|Non établi| Stop[Conserver le profil actif]
    Switch --> Ready[Session sur la version résolue]
```

Tout échec en amont conserve également le profil actif. Une incompatibilité d’exécution bloque la candidate avant toute création de slot.

1. **Valider les entrées.** Limiter volumes encodés et décompressés, membres, références, coûts et paramètres. Aucune écriture dans les dossiers des autres profils. Une archive contenant des chemins ambigus ou des liens est refusée.
2. **Ordonner.** Partir de la base. Détecter dépendances absentes, versions contradictoires, couples incompatibles et cycles. Pour les choix libres, utiliser l’ordre explicite du joueur puis l’identifiant stable comme départage. Publier l’ordre exact dans le profil résolu. Signaler toute contrainte qui empêcherait le choix demandé.
3. **Vérifier l’intention.** Pour un même objet, exiger une relation explicite avec le propriétaire recouvert. Contrôler aussi les conflits entre chemins différents qui modifient une même règle, un raccourci ou une table partagée. Ne pas fusionner automatiquement des tables ou scripts.
4. **Assembler.** Appliquer les validations des [ressources](RESOURCES.md), puis construire une [vue VFS](VIRTUAL_FILESYSTEM.md) indépendante pour les remplacements admissibles. Revalider références croisées, paramètres et budgets de la vue finale. Aucune activation partielle.
5. **Valider l’exécution.** Vérifier l’empreinte des programmes, modules, sources d’instructions externalisées et données spécialisées dans le code généré. Écarter une traduction périmée. Une instruction inconnue ou une modification sans voie d’exécution validée bloque le lancement. Un fichier de données ne devient jamais une bibliothèque native de l’appareil.
6. **Comparer la partie.** Ouvrir le [slot](SAVE_SLOTS.md) avec le contexte attendu. Une preuve absente bloque la reprise. Une évolution incompatible exige une nouvelle partie ou une migration validée sur une autre destination. Vérifier que le profil précédent peut toujours rouvrir l’original.
7. **Publier.** Attendre le résultat de toute sauvegarde en cours. Remplacer ensemble les références à la nouvelle vue et à la configuration résolue à la transition autorisée. Garder la version confirmée précédente tant que le nouveau profil n’a pas passé son premier contrôle. Une interruption de préparation ne change jamais le profil par défaut.

## Identités et invalidation

**INFERRED.** Une seule empreinte globale empêcherait artificiellement la reprise après une retouche graphique. Une clé limitée aux fichiers visibles laisserait passer une modification du programme ou du hasard. Séparer les identités selon leur usage.

| Identité | Matériel couvert | Effet d’une différence |
|---|---|---|
| Provenance complète | Source intégrale, révisions et contenus des paquets, ordre, dépendances, valeurs effectives | Réexaminer la compatibilité. Garder la liste exacte pour les diagnostics. |
| Montage | Entrées reconnues par le [VFS](VIRTUAL_FILESYSTEM.md) | Refaire la vue. Invalider les ressources décodées et leurs dépendances selon leurs propres versions. |
| Exécution | Programme et modules chargés, mode d’instructions, hypothèses de traduction, dépendances incorporées, versions des outils et cible hôte | Écarter tout artefact généré incompatible. Renouveler la génération de chargement, même à adresse réutilisée. |
| Partie | Base de compatibilité vérifiée, édition et révision, disposition de sauvegarde, identifiants persistants, règles, mods métier ordonnés et versions, résultat du randomizer | Bloquer le partage du slot tant que l’équivalence ou la migration n’est pas démontrée. |
| Évaluation et rejeu | Contexte de partie, version de simulation, réglages affectant le parcours, aides pertinentes, règles de calcul, référence de départ et événements externes | Distinguer les résultats et les traces. Garder l’ancien contexte interprétable sans réattribuer rétroactivement les succès. |
| Présentation | Ressources visuelles, thème, paramètres de rendu, shaders, backend, appareil et pilote pour les pipelines | Invalider les objets concernés sans réencoder les données natives. |

**Proposition pour le contexte de partie.** Calculer localement un SHA-256 à domaine versionné sur une représentation canonique. Imposer tailles explicites, ordre des champs, entiers de largeur fixe, valeurs par défaut matérialisées et listes dans l’ordre résolu. Ne pas hacher la représentation mémoire d’une structure Rust ni un document JSON dont l’ordre des propriétés est libre. Les 32 octets obtenus alimenteront `Slot::open`. Une empreinte détecte une différence, sans accorder de confiance à l’auteur.

Une base intégrale différente peut partager une identité de partie **uniquement** après preuve que les changements exclus de cette identité sont purement visuels. Tant que cette preuve manque, isoler les profils. Une traduction est suspecte si elle modifie les commandes, les choix ou les indices persistants. Un changement de pilote n’a aucune raison de changer l’identité de partie.

## Portée actuelle et prochaine intégration

**VERIFIED.** [EXP-0006](../experiments/EXP-0006-vfs.md) vérifie l’ordre fourni et les collisions de ressources en mémoire. [EXP-0002](../experiments/EXP-0002-execution.md) vérifie l’invalidation d’un petit ensemble de blocs synthétiques. [EXP-0003](../experiments/EXP-0003-saves.md) refuse un contexte étranger fourni par l’appelant. Ces essais sont indépendants. Le résolveur complet, le calcul du contexte, le lecteur de paquet et l’activation atomique entre services sont à construire.

**HYPOTHESIS.** Le premier test d’intégration doit appliquer une modification visuelle seule, puis une modification des règles, puis une instruction externalisée présentée comme une image. Attendre successivement une vue différente à contexte de partie stable, un nouveau contexte exigeant un slot distinct et un rejet avant montage. Répéter avec versions, ordre et plateforme différents. Après chaque refus, relire la partie initiale et vérifier sa vue. Mesurer le temps de préparation, le pic de mémoire pendant la coexistence et les coûts d’invalidation.
