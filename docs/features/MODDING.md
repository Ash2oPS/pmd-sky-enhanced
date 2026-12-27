# Mods, défis et parties aléatoires

**Cible fonctionnelle.** Le joueur doit pouvoir essayer une modification, comprendre ce qu’elle change puis retrouver sa partie d’origine. Ce document fixe les comportements attendus. La fondation couvre des [essais techniques isolés](../experiments/EXP-0006-vfs.md). Le gestionnaire, ses écrans, le randomizer et les règles de défi restent à implémenter.

## Parcours du joueur

Le gestionnaire s’ouvre depuis la gestion des profils avant le lancement. Depuis la sélection d’une partie, il s’ouvre sur le profil exact du slot choisi. En jeu, la consultation reste possible. Une modification nécessitant un rechargement attend le retour à un point sûr. La sortie permet d’appliquer la candidate vérifiée ou d’abandonner l’édition et de retrouver le profil précédent.

- **Vanilla.** Aucun mod ni amélioration facultative. L’original doit pouvoir démarrer si le catalogue de mods est absent ou endommagé. Les protections des sauvegardes restent actives.
- **Enhanced.** Améliorations de rendu, d’interface, de confort et de suivi sans mod imposé ni changement d’équilibrage. Préserver les choix individuels compatibles.
- **Custom.** Mods, difficulté, randomizer et règles personnalisées explicites. Une sélection ne modifie pas les paramètres d’une autre partie. Proposer une variante distincte du profil quand une adaptation change la progression.

| Situation | Information utile | Action et résultat attendus |
|---|---|---|
| Aucune installation | Origine du jeu, profil courant, procédure d’ajout local | Sélectionner une ressource fournie ou continuer sans mod. Une annulation ne change rien. |
| Catalogue rempli | Nom, auteur, version, catégorie, provenance, dépendances, coût connu, état actif et profils concernés | Filtrer, trier et parcourir une liste longue. Conserver sélection, position et focus au retour du détail. |
| Activation ou réorganisation | Ordre demandé et effectif, dépendances manquantes, conflits et éléments remplacés | Prévisualiser les effets. Permettre une correction ou l’abandon. Une dépendance n’est jamais installée à l’insu du joueur. |
| Mise à jour | Versions avant et après, paramètres modifiés, parties touchées, besoin de migration ou de redémarrage | Préparer séparément puis vérifier. Conserver la version requise par une ancienne partie. Signaler une modification de contenu sous le même numéro. |
| Désactivation et retrait | Dépendants, profils et parties qui n’auront plus tous leurs composants | Désactiver dans le profil choisi sans supprimer les fichiers. Le retrait local est une autre commande avec confirmation. Ne jamais effacer les parties concernées. |
| Profil incomplet à la reprise | Référence exacte absente, cause, dernière configuration valide et conséquences d’un remplacement | Retrouver la version requise, revenir à la configuration précédente ou démarrer une partie distincte. Aucune reprise automatique avec des règles différentes. |
| Erreur après préparation | Élément en cause, contrôle échoué et opération encore possible | Conserver le profil actif et sa sauvegarde. Permettre un démarrage sans mods pour diagnostiquer, sur une partie compatible. |

Les échanges de configuration portent sur les références, les versions et les paramètres. Exclure les ressources elles-mêmes, les fichiers de jeu, les chemins locaux et la progression. Indiquer clairement les éléments à fournir localement. Le fonctionnement normal et la vérification des dépendances restent hors ligne.

## Catégories et moments d’application

**Proposition.** Chaque option possède un identifiant stable, une valeur par défaut, des valeurs admises, des dépendances, des incompatibilités, un coût et un effet déclaré sur la partie et les résultats. Les options de règles sont désactivées par défaut. La [résolution technique](../architecture/MODS.md) vérifie leurs effets avant publication.

| Catégorie | Application la plus tôt envisageable | Contrôle déterminant |
|---|---|---|
| Textures, portraits, palettes et ressources graphiques | Prochaine scène après validation du groupe | Conserver indices, transparence, ancrages, durées et événements. Comparer les captures et la progression d’origine. |
| Thèmes d’interface, police, couleur et lisibilité | Prévisualisation réversible hors des actions en cours | Valider texte long, focus clavier et manette, zones tactiles et placement sur chaque écran. Conserver un thème de secours. |
| Shaders et effets | Après préparation réussie des pipelines et à une limite de présentation | Privilégier des effets intégrés paramétrables. Refuser un coût hors budget ou une variante inconnue. Revenir au rendu disponible si le périphérique change. |
| Équilibrage, difficulté, multiplicateurs d’expérience | Au chargement d’une partie compatible ou à sa création | Figer les bornes, l’ordre des opérations et l’arrondi. Tester minimum, maximum, dépassement, gain nul et cumul d’effets. Séparer les records concernés. |
| Randomizer | Génération d’une nouvelle partie | Verrouiller graine, catégories, réglages, versions, résultat et validation de progression. |
| Défis d’observation | À partir d’un événement identifié | Afficher la portée de l’observation. Ne pas s’attribuer l’historique inconnu d’un import. N’altérer aucune règle. |
| Nuzlocke et autres règles qui changent la partie | À la création ou après migration prouvée vers un autre slot | Présenter les conséquences avant validation. Maintenir une branche intacte. Tester les événements forcés et les conflits de progression. |
| Scripts, nouvelles tables et programmes modifiés | Seulement après preuve propre à la variante, souvent au redémarrage | Suivre la [matrice SkyTemple](../research/MOD_COMPATIBILITY.md). Un niveau reconnu ne rend pas les autres disponibles. |

## Randomizer reproductible

**HYPOTHESIS.** Une graine seule ne suffit pas à reproduire une partie si l’ordre des transformations ou les candidats changent. [L’audit du randomizer existant](../research/SKYTEMPLE.md#génération-des-donjons-et-randomisation) relève des corrections de progression et des dépendances à des patchs. Construire un générateur indépendant avec un contrat de reproduction explicite.

1. Définir les catégories sélectionnables, par exemple équipe initiale, rencontres, objets, capacités et récompenses. Chaque catégorie déclare les éléments protégés, les prérequis, les règles incompatibles et le processus de validation.
2. Enregistrer avec la partie la graine canonique partageable, la version de l’algorithme et de son générateur pseudo-aléatoire, les paramètres effectifs, l’ordre des transformations, les catalogues compatibles et l’empreinte du résultat. Exclure noms personnels et ressources du code partagé.
3. Trier les candidats sur des identifiants stables. Définir le tirage borné, le traitement des égalités et les tentatives rejetées. Versionner les flux indépendants par catégorie si leur indépendance est une propriété promise. Ne pas consommer le hasard de la session pendant la préparation.
4. Vérifier les chemins de progression connus. Protéger les acteurs de scène requis, les objets obligatoires, les capacités nécessaires, les tailles d’équipe admissibles, les salles imposées et les conditions de sortie. Prévoir un contrôle de disponibilité avant chaque point de blocage. Inclure les règles personnalisées dans cette vérification.
5. Borner les tentatives de génération. En cas d’échec, rendre la catégorie, la contrainte et la graine concernées. Ne pas changer la graine en silence. Si une contrainte critique est inconnue, bloquer la combinaison concernée. L’absence de blocage dans un échantillon ne prouve pas la possibilité de finir toutes les graines.
6. Reproduire sur PC puis ARM64 avec la même description. Comparer le résultat canonique et les jalons, y compris après sauvegarde et reprise à froid. Une version différente doit être signalée avant création de la partie.

**Essai minimal.** Construire une petite campagne synthétique où une clé doit précéder une porte, où un allié est imposé et où la place dans l’équipe est limitée. Prévoir une graine valide, une seconde qui nécessite une nouvelle tentative et un jeu de contraintes impossible. Comparer les sorties et le nombre de tirages à chaque exécution. Prouver que la combinaison impossible ne crée aucun slot.

### Pourquoi verrouiller plus que la graine

**VERIFIED · inspection du 27 décembre 2026.** [SkyTemple Randomizer 2.2.0](https://github.com/SkyTemple/skytemple-randomizer/blob/081b8e11da56e56f8e824c94d0c615dde6b80789/CLI_API.md#L14-L19), révision 081b8e11, documente la compatibilité des configurations au sein d’une version mineure. [La normalisation](https://github.com/SkyTemple/skytemple-randomizer/blob/081b8e11da56e56f8e824c94d0c615dde6b80789/skytemple_randomizer/config.py#L208-L228) retire les espaces aux extrémités, prend l’heure arrondie si le champ est vide et essaie une conversion entière. Ainsi `007` et `7` convergent. [La commande](https://github.com/SkyTemple/skytemple-randomizer/blob/081b8e11da56e56f8e824c94d0c615dde6b80789/skytemple_randomizer/frontend/cli/randomize.py#L63-L74) crée une instance de `random.Random`, puis [les transformations](https://github.com/SkyTemple/skytemple-randomizer/blob/081b8e11da56e56f8e824c94d0c615dde6b80789/skytemple_randomizer/randomizer_thread.py#L128-L164) reçoivent la même instance. [Le message du générateur](https://github.com/SkyTemple/skytemple-randomizer/blob/081b8e11da56e56f8e824c94d0c615dde6b80789/skytemple_randomizer/randomizer/seed_info.py#L102-L119) exige la même configuration et la même version. Le [contrat de Python](https://docs.python.org/3/library/random.html#notes-on-reproducibility) ne garantit pas la stabilité de toutes les opérations de sélection entre versions. Lire une ancienne configuration ne démontre donc pas une sortie identique.

Deux bibliothèques Rust généralistes méritent une distinction. Aucune n’est ajoutée par cet essai.

| Référence | Portée et conséquence |
|---|---|
| [rand 0.10.5](https://github.com/rust-random/rand/blob/173fb5e2d7fa265bd85ea63a4c49126328c4f640/Cargo.toml#L1-L16), révision 173fb5e2 du 22 décembre 2026, MIT ou Apache-2.0 | [StdRng](https://github.com/rust-random/rand/blob/173fb5e2d7fa265bd85ea63a4c49126328c4f640/src/rngs/std.rs#L15-L25) ne promet pas la portabilité des résultats entre versions ou plateformes. Le [test de stabilité](https://github.com/rust-random/rand/blob/173fb5e2d7fa265bd85ea63a4c49126328c4f640/src/rngs/std.rs#L116-L119) le rappelle. Éviter de définir le format d’une partie partagée par un simple appel à ce générateur par défaut. |
| [rand_pcg 0.10.3](https://github.com/rust-random/rngs/blob/aeaa3f312f915fdf72f0d43af6a84197b079bf81/rand_pcg/Cargo.toml#L1-L24), [publication du 18 novembre 2026](https://docs.rs/crate/rand_pcg/0.10.3), [révision aeaa3f31](https://docs.rs/crate/rand_pcg/0.10.3/source/.cargo_vcs_info.json), MIT ou Apache-2.0 | [Pcg32](https://github.com/rust-random/rngs/blob/aeaa3f312f915fdf72f0d43af6a84197b079bf81/rand_pcg/src/lib.rs#L19-L30) est une piste pour générer un profil aléatoire. Le projet fournit des [vecteurs de référence et des tests de reprise](https://github.com/rust-random/rngs/blob/aeaa3f312f915fdf72f0d43af6a84197b079bf81/rand_pcg/tests/lcg64xsh32.rs#L36-L68). Sa [CI](https://github.com/rust-random/rngs/blob/aeaa3f312f915fdf72f0d43af6a84197b079bf81/.github/workflows/test.yml#L35-L90) ne constitue pas un test de nos sélections sur Thor. Tester aussi le passage d’un entier aléatoire à un candidat admissible. |

**INFERRED.** Versionner ensemble représentation de la graine, générateur nommé, tirage borné, tri des entrées, filtres et règles de rejet. Les tirages de la simulation originale exigent leur propre validation. Aucune compatibilité des graines avec SkyTemple Randomizer n’est présumée.

### Expérience de progression et de biais

**VERIFIED · Windows, Node.js 24.22.3, 27 décembre 2026.** Une petite campagne originale contient deux zones accessibles au départ et une salle fermée. Les trois chiffres d’une disposition indiquent le contenu de chaque zone. `0` représente la clé de la troisième zone, `1` un allié imposé avant la sortie et `2` un objet nécessaire pour terminer. La clé ne peut pas se trouver derrière sa propre porte. La charge finale de l’équipe, allié compris, ne doit pas dépasser six unités dans ce modèle.

Le premier sélecteur part d’un index dérivé de la graine et avance circulairement jusqu’à la première disposition autorisée. Le second choisit directement dans la liste des dispositions admissibles. Les six permutations et les 65 536 graines de 0 à 65 535 sont couvertes. Le programme suivant s’exécute en mémoire dans PowerShell avec Node disponible. Il n’utilise aucun fichier de jeu.

```powershell
@'
const assert = require("node:assert/strict");
const layouts = ["012", "021", "102", "120", "201", "210"];
const legal = (layout, load) => layout[2] !== "0" && load <= 6;
function firstAllowed(seed, load, input) {
    const ordered = [...input].sort();
    for (let n = 0; n < ordered.length; ++n) {
        const layout = ordered[(seed % ordered.length + n) % ordered.length];
        if (legal(layout, load)) return [layout, n + 1];
    }
    return [null, ordered.length];
}
const attempts = [0, 0, 0];
const accepted = layouts.filter(x => legal(x, 6));
const sequential = [0, 0, 0, 0], direct = [0, 0, 0, 0];
for (let seed = 0; seed < 65536; ++seed) {
    const [layout, n] = firstAllowed(seed, 6, layouts);
    assert.deepEqual(firstAllowed(seed, 6, [...layouts].reverse()), [layout, n]);
    assert.deepEqual(firstAllowed(seed, 7, layouts), [null, 6]);
    ++attempts[n];
    ++sequential[accepted.indexOf(layout)];
    ++direct[seed % accepted.length];
}
assert.deepEqual(attempts, [0, 43691, 21845]);
assert.deepEqual(sequential, [21845, 10923, 10923, 21845]);
assert.deepEqual(direct, [16384, 16384, 16384, 16384]);
console.log({ accepted, attempts, sequential, direct });
'@ | node -
```

| Observation | Résultat |
|---|---|
| Charge 6, premier sélecteur | 43 691 succès directs, 21 845 au second essai. Inverser le catalogue avant son tri ne change aucune réponse. |
| Charge 7, premier sélecteur | 65 536 refus après les six possibilités. Aucun résultat partiel. |
| Fréquences de `012`, `021`, `102` et `201` avec progression circulaire | 21 845, 10 923, 10 923, 21 845 |
| Fréquences avec sélection directe parmi quatre solutions | 16 384 pour chacune |

**Décision à éprouver.** Le premier sélecteur est reproductible et favorise pourtant deux solutions presque deux fois plus que les autres. Préfiltrer les possibilités quand leur nombre le permet. Pour les grands espaces, tester une stratégie de tirage et de rejet bornée avec mesure de la distribution. Le second résultat uniforme dépend ici du fait que quatre divise 65 536. Le simple reste d’une division ne garantit pas l’uniformité en général.

**Limites.** Ce test isole la sélection et les contraintes. Il n’utilise aucun générateur Rust ou Python, ne crée aucun slot et ne démontre aucune progression réelle. Répéter avec le futur contrat Rust, des flux indépendants, des tailles de catalogue non divisibles et les deux architectures matérielles.

## Défis et règles personnalisées

Une règle d’observation reçoit les événements horodatés du slot et calcule une progression. Une règle de jeu peut autoriser, modifier ou refuser une action à une limite définie de simulation. Elle doit être déterministe et sans accès à des fichiers, au réseau ou à l’horloge de l’appareil.

Pour un défi Nuzlocke, définir explicitement les conditions de recrutement, la portée par zone, le traitement d’une défaite, les exceptions de scénario et la condition de fin. Ne pas présumer une variante universelle. Distinguer une tentative, une défaite confirmée et une interruption avant enregistrement. Refuser une règle qui rend indisponible un participant obligatoire sans exception de progression validée.

Avant activation, présenter les effets irréversibles, la possibilité de revenir à une autre partie et l’impact sur les statistiques. Demander une confirmation explicite pour toute conséquence durable. Un défi ne doit jamais provoquer l’effacement d’une sauvegarde. La [restauration et la duplication](../architecture/SAVE_SLOTS.md) conservent leur filiation. Les résultats restent attachés à leur contexte réel, sans mélange de compteurs provenant de deux branches.

## Validation avant disponibilité

Pour chaque catégorie, préparer un exemple minimal autorisé, un exemple invalide et une combinaison avec une autre catégorie. Vérifier ajout, activation, reprise, mise à jour, désactivation, retrait et retour au jeu d’origine. Tester ensuite dépendance absente, cycle, collision tardive, budget insuffisant, mauvaise édition, annulation et fermeture pendant la préparation.

Exiger une base inchangée, un diagnostic compréhensible, un profil précédent récupérable et une décision explicite pour chaque slot. Comparer au minimum les événements, les règles, les sauvegardes natives, les succès observables et les durées de chargement sur les plateformes revendiquées. Les catégories visuelles nécessitent aussi des captures de référence et une mesure du coût graphique. Ces parcours sont des critères d’acceptation futurs.
