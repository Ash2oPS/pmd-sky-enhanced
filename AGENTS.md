# Consignes du dépôt

## But et limites

Porter indépendamment l’édition européenne fournie vers Android ARM64, principalement la Thor Base, avec le même cœur Rust sur Windows. Préserver la progression, les règles, le français et les sauvegardes. La fondation est un laboratoire. Vérifier [l’état](docs/PROJECT_STATUS.md) avant toute affirmation de jouabilité.

- Travailler dans ce dossier. Aucun clone, worktree, copie du projet ou Computer Use. Inspecter le code et les consignes avant modification. Pour un choix technique, consulter les sources primaires, confronter le code et tester les hypothèses pertinentes.
- Utiliser uniquement le matériel fourni. Aucun téléchargement de ROM, aucun envoi de données personnelles. Lecture explicite, source immuable, contrôles d’empreinte locaux. Garder données, traces, clés et sorties dérivées dans les emplacements ignorés. Ne pas forcer leur indexation.
- Aucun emprunt de code spécifique, fork, réimplémentation par traduction, sous-module de jeu ou runtime tiers spécialisé. Vérifier licences et provenance des bibliothèques générales. Aucun savestate. Préserver les générations valides.
- Aucun lancement sur une session occupée. Mire uniquement à l’accueil éveillé. Stockage de laboratoire sans fenêtre également autorisé en veille. Ne jamais forcer le réveil ou la fermeture d’une application. Avant toute interface visuelle, faire approuver une maquette en contexte.

## Reprise

1. Lire [PROJECT_STATUS](docs/PROJECT_STATUS.md), [TODO](TODO.md) et les [limites](docs/KNOWN_LIMITATIONS.md). Vérifier `git status --short --branch` et `git log -5 --oneline`. Préserver les modifications et l’index existants.
2. Lancer `cargo xtask next` puis `cargo xtask next ID`. Reprendre le travail interrompu ou en revue avant une nouvelle fiche prête. Vérifier dépendances, précédents, [décisions](docs/TECHNICAL_DECISIONS.md), preuves et fichiers réels. Reproduire le dernier résultat. Répartir les travaux indépendants entre agents sans recouvrement d’écritures.
3. Le [registre JSON](docs/planning/backlog.json) pilote les tâches. Passer la fiche à IN_PROGRESS. En cas de blocage réel, indiquer BLOCKED et la condition de reprise. Poursuivre le reste. Après modification, `cargo xtask plan --write` puis `cargo xtask plan`. Ne pas éditer directement les vues.
4. Si le démarrage reste au point de fondation, lire [EXP-0015](docs/experiments/EXP-0015-entry.md) et [EXP-0017](docs/experiments/EXP-0017-control.md). Ne jamais supposer la valeur initiale de CP15 ou confondre les 60 Hz d’une sortie avec le temps invité.

## Code et validation

- Lire [BUILD](docs/BUILD.md), [DEVELOPMENT](docs/DEVELOPMENT.md) et le [contrat du domaine](docs/ARCHITECTURE.md). Rust stable épinglé, édition 2024, code et commentaires en anglais, documents en français. Rester simple et portable.
- `crates` contient le cœur et les sauvegardes. `experiments` contient les bancs isolés. `apps/android-lab` est un diagnostic. `tools` contient inspection, contrôle et déploiement. Garder le cœur indépendant de l’hôte et des sondes.
- Interdire unsafe dans le domaine. Tout bloc nécessaire à une frontière native explicite ses invariants de validité, propriété, fil et durée de vie. Aucune panique au travers de l’ABI. Voir [FFI](docs/architecture/FFI.md).
- Cibler 16,67 ms à 60 Hz et 8,33 ms à 120 Hz si qualifié. Suivre les [budgets](docs/performance/BUDGETS.md). Pas d’E/S bloquante ni d’allocation évitable dans les boucles critiques. Comparer les effets avant les durées, mesurer options activées et désactivées.
- `cargo xtask setup` puis `cargo xtask doctor`. Utiliser `cargo xtask build-desktop`, `cargo xtask run`, `cargo xtask validate` et `cargo xtask test --release`. Android avec `cargo xtask setup --android` puis `cargo xtask validate --android`. La compilation n’installe rien.
- `cargo xtask benchmark --gpu` pour CPU et Vulkan, sans paramètre pour CPU seul. `cargo xtask compare OLD NEW` compare les JSON. `cargo xtask profile` compare les variantes. Pour l’appareil, suivre [TESTING](docs/TESTING.md#thor-physique).

## Fin de session

La version du lecteur vient de `release.json`. Seule une demande explicite « push X.Y.Z » autorise la montée de version et la publication correspondante avec [la procédure de livraison](docs/RELEASES.md). Un commit, un push ordinaire ou un tag seul ne publient rien. Le dépôt est public. Ne jamais transmettre de ROM, sauvegarde, capture, donnée privée ou secret.

Actualiser preuves, statut, prochaines tâches et décisions. Après changement du registre Rust, `cargo xtask flags --write`. Les vues générées et `cargo xtask docs` doivent passer. Ne déclarer DONE qu’avec les [critères applicables](docs/planning/ACCEPTANCE_CRITERIA.md) remplis. Signaler les essais omis ou partiels. Relever les limites par plateforme.

Avant chaque commit local cohérent, vérifier `git var GIT_AUTHOR_IDENT` et `git var GIT_COMMITTER_IDENT`, puis examiner `git diff --cached` et `git diff --cached --check`. Titre anglais à l’impératif. Ne jamais pousser sans demande explicite.
