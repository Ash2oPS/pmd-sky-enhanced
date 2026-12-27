# Système de fichiers virtuel par couches

**Contrat du résolveur · [ADR-0006](../decisions/ADR-0006-mods.md).** Le VFS associe une clé logique à une vue immuable des octets retenus dans un profil. Sa fonction s’arrête à la résolution de ressources déjà classées. [L’inventaire et les décodeurs](RESOURCES.md) établissent le rôle et la validité. [Le gestionnaire de mods](MODS.md) décide si le profil peut être activé.

## Comportement vérifié

[sky_core::vfs](../../crates/sky-core/src/vfs.rs) est indépendant du système de fichiers de l’appareil. `Profile::mount(layers, max_bytes)` construit localement une `BTreeMap` et ne rend le profil qu’après succès de toute la séquence. La couche de base et chaque remplacement empruntent leurs octets à l’appelant. Celui-ci doit les maintenir en vie pour toute lecture. Deux vues peuvent coexister sans copie du contenu ni mutation de la base.

| Contrôle actuel | Règle et erreur |
|---|---|
| Couches | Première couche obligatoire `base`, 128 couches au plus, identifiants uniques de 1 à 64 caractères parmi `a-z`, `0-9` et `-`. Maximum de 128 dépendances et 65 536 ressources par couche. Sinon `BadLayer`. |
| Ordre | Chaque dépendance doit viser exactement la version `u32` d’une couche précédente, une seule fois. `WrongDependency` sur référence en avant, manque, doublon ou version différente. Aucun tri automatique. |
| Clés | Chemin logique de 1 à 240 octets, segments de 1 à 100 séparés par `/`. Lettres ASCII, chiffres, point, tiret et soulignement. Pas de point terminal par segment. Normalisation en minuscules ASCII. Sinon `BadPath`. |
| Volumes | Chaque contenu fait de 1 octet à 16 Mio. Le budget total `max_bytes` compte **tous** les contenus, même ceux masqués ensuite. `MountBudget` borne aussi les noms et le nombre total de déclarations avant indexation. [Mesures avant et après correction](../experiments/EXP-0014-vfs-scale.md). Soustraction contrôlée. Sinon `TooLarge`. |
| Recouvrement | Un même chemin normalisé deux fois dans une couche donne `Collision`. Remplacer le contenu d’un autre mod exige une dépendance directe sur le propriétaire courant. Une dépendance transitive seule ne suffit pas. L’exception porte sur le propriétaire `base`. |
| Nature | Une couche additionnelle ne peut que remplacer un chemin existant de type `Graphics` ou `Data` par le même type. Création, changement de rôle, script, structure ou exécutable donnent `UntrustedChange`. |

`get(path)` distingue erreur de syntaxe, absence et présence avec `Result<Option<&[u8]>, MountError>`. Il n’ouvre aucun fichier. Un nom valide pour le VFS n’est jamais une autorisation de créer un fichier hôte. Aucun interpréteur d’URL, décodage de pourcentage ou résolution de chemin physique ne doit être ajouté à cette étape.

### Exemple synthétique

| Couche | Dépendances | Contenu logique | Résultat envisagé |
|---|---|---|---|
| `base@1` | Aucune | `g/tile`, graphique A | Vue de référence A |
| `winter@2` | Aucune | `G/tile`, graphique B | B, la base reste lisible séparément |
| `contrast@1` | Aucune | `g/TILE`, graphique C | Refus pour collision avec `winter` |
| `contrast@1` corrigé | `winter@2` | `g/TILE`, graphique C | C, si les trois contenus entrent dans le budget |

Les deux dernières lignes représentent deux tentatives distinctes. Si la déclaration correcte est suivie d’un fichier interdit, l’ensemble de la nouvelle tentative échoue. [EXP-0006](../experiments/EXP-0006-vfs.md) décrit les cas automatisés exécutés sur Windows et Thor.

### Clé de montage

**VERIFIED.** `cache_key()` restitue le SHA-256 calculé pendant le montage. Le domaine actuel est `sky-vfs-v1`. Les longueurs des chaînes et contenus utilisent 64 bits en petit-boutiste. Les versions et nombres de dépendances et de ressources utilisent 32 bits en petit-boutiste. L’ordre est celui des déclarations.

Pour chaque couche, la clé couvre son identifiant, sa version, le nombre de dépendances et leurs couples identifiant-version, puis le nombre de ressources et leurs triplets chemin normalisé, rôle sur un octet et contenu. Les remplacements masqués restent inclus. Le budget et le chemin hôte ne participent pas à la clé. Un changement du protocole impose un nouveau domaine et des vecteurs de test entre plateformes.

Cette empreinte décrit le montage effectué. Elle ne contient ni le contexte de partie, ni la version des décodeurs, ni le pilote graphique. Les [autres identités](MODS.md) ont des fonctions distinctes.

## Limites du prototype et prochain essai

**INFERRED.** Les contrôles actuels protègent la construction d’une vue. Ils supposent des couches déjà en mémoire et une couche de base fiable. Le VFS accepte des octets arbitraires si le rôle fourni est admissible. Lui passer les rôles déclarés par le mod annulerait la protection.

1. **Entrée.** Faire vérifier les nouvelles sources avant le montage. Limiter volumes encodés et décodés, nombre total d’entrées, charge des index, profondeur d’imbrication et travail cumulé. Refuser toute redirection d’un membre d’archive, référence hors du paquet ou ambiguïté après normalisation. Un budget sur les seuls octets utiles sous-estime le coût de nombreux petits fichiers.
2. **Correspondance.** Étudier la représentation des noms NitroFS et des fichiers sans nom avant toute projection. Un nom non représentable ou une collision de casse doit empêcher la substitution concernée. Conserver les identifiants natifs sans réécriture de la source. Une adresse d’overlay n’est pas un chemin.
3. **Provenance.** Ajouter un diagnostic donnant au moins la couche propriétaire, la couche candidate, la raison du rejet et la dépendance manquante. Prévoir une intention de remplacement par ressource. Aujourd’hui une dépendance directe autorise tous les recouvrements admissibles de ce propriétaire.
4. **Chemin critique.** `get` emprunte un chemin déjà en minuscules, alloue pour une conversion de casse et effectue une recherche ordonnée. Préparer des identifiants de ressource typés au chargement, puis mesurer leurs lectures face à cette référence. Conserver les chaînes pour le diagnostic.
5. **Changement de vue.** Préparer une vue candidate indépendante. Vérifier les références croisées et les budgets en comptant la coexistence des deux vues. Publier à la transition autorisée, annuler les travaux périmés et libérer l’ancienne vue après sa dernière lecture. Le prototype n’inclut aucun échange concurrent de vues.

**Critères de l’essai.** Mesurer temps de montage froid et chaud, mémoire d’index, nombre d’allocations, coût de normalisation et latence des lectures à la taille de l’inventaire européen. Tester une collision tardive, l’ordre inversé, une dépendance transitive, les bornes exactes de taille et les archives excessivement expansives une fois leur lecteur disponible. Exiger une vue de base identique après chaque refus et une clé identique entre PC et ARM64 pour le même vecteur ordonné.
