# Développer et reprendre une tâche

## Première lecture

Lire les [consignes](../AGENTS.md), l’[état](PROJECT_STATUS.md) et les [limites](KNOWN_LIMITATIONS.md). Les [prérequis](BUILD.md) détaillent la chaîne testée. Partir d’un processus PowerShell 7 dans le dépôt existant.

```powershell
git status --short --branch
git log -5 --oneline
cargo xtask doctor
cargo xtask next
cargo xtask next EXEC-004
```

Choisir d’abord une tâche en cours ou en revue. Sinon, prendre une tâche prête. L’ordre de priorité est P0, P1, P2, P3. À priorité identique, la vue classe par jalon puis par ordre du registre. Vérifier les dépendances, les preuves, le code et les changements locaux. Sur une tâche interrompue, reconstituer le dernier résultat sûr avant de reprendre une commande.

## Modifier le plan

[backlog.json](planning/backlog.json) est la seule source des fiches. Garder les identifiants stables, les sections concernées, les fichiers connus et les critères reproductibles. Ne pas annoncer un fichier futur comme existant. Les tailles S à XL décrivent l’étendue relative du changement. L’incertitude décrit la solidité de l’hypothèse.

| Statut | Transition permise par la situation |
|---|---|
| BACKLOG | Travail identifié. Raffiner avant prise en charge. |
| READY | Toutes les dépendances sont terminées et la procédure est exploitable. |
| IN_PROGRESS | Une personne ou un agent en a la responsabilité. Bornes de modification connues. |
| BLOCKED | Décrire dans `blocker` la cause externe et la condition de reprise. Continuer les branches indépendantes. |
| REVIEW | Résultat disponible, à contrôler avant clôture. |
| DONE | Critères vérifiés et preuves accessibles dans `proofs`. Une preuve partielle ne clôt pas une obligation plus large. |

Mettre à jour `docs/planning/backlog.json` puis exécuter `cargo xtask plan --write` et `cargo xtask plan`. La commande vérifie identifiants, références, cycles, ordre, statuts, sections et options. Elle ne juge pas la pertinence d’une dépendance. Pour un réglage, modifier le [registre Rust](../crates/sky-core/src/config/registry.rs), ses tests et la fiche correspondante. Relancer `cargo xtask flags --write` puis `cargo xtask flags`. Ne jamais corriger directement une vue générée.

## Règles d’implémentation

- Code, tests et commentaires en anglais. Documentation en français. Choisir les conventions rustfmt et Clippy, types en PascalCase, fonctions en snake_case, constantes en SCREAMING_SNAKE_CASE. Nommer les unités et séparer les adresses invitées des références hôtes.
- Restreindre les mutations à un propriétaire. Emprunter les vues en lecture seule. Définir les bornes avant allocation, vérifier les opérations arithmétiques sur données externes et réserver le retour circulaire aux opérations qui le spécifient. Garder les réutilisations de buffers mesurables.
- Préférer des erreurs typées aux chaînes et un résultat explicite à une panique. Ne jamais inclure dans les messages publics de chemin privé, URI, contenu du joueur ou identifiant matériel. Conserver un code ou une catégorie exploitable.
- Une exception à l’interdiction d’unsafe doit rester dans un adaptateur justifié et audité. Préciser durée de vie, alias, alignement, tailles, fil propriétaire et condition de libération. Tester le chemin d’échec et la cible native. Voir [FFI](architecture/FFI.md) et [concurrence](architecture/THREADING.md).
- Une dépendance doit résoudre un besoin vérifié. Contrôler sources, fonctionnalités activées, licence, coût des builds, Android et verrou. Pour les mises à jour, répéter [l’audit local](research/LICENSES.md) et comparer les profils. Aucun moteur de jeu spécifique importé.

## Clôture reproductible

1. Rejouer le test qui aurait détecté le défaut, le chemin valide, le refus et le retour à l’état précédent. Suivre la [matrice de tests](TESTING.md). Mesurer sur les mêmes entrées et préciser ce qui reste inconnu.
2. Actualiser le guide du domaine et les preuves. Une expérience décrit hypothèse, matériel, méthode, attente, observation, limites et décision. Une décision structurante suit les [ADR existants](TECHNICAL_DECISIONS.md#registre-des-décisions). Ne pas réécrire un relevé ancien comme s’il correspondait au nouveau binaire.
3. Mettre à jour le statut et les tâches. Vérifier `cargo xtask validate`, `cargo xtask test --release` et l’APK si concerné. Mesurer via `cargo xtask benchmark` et comparer selon les [règles](performance/REGRESSIONS.md).
4. Examiner `git diff` et chaque fichier indexé. Relancer `cargo xtask docs` sur l’index. Vérifier auteur et validateur Git. Faire un commit local par résultat cohérent. Conserver les changements hors périmètre et terminer par un contrôle du statut.

---

## TLDR

- Trouver une tâche avec `cargo xtask next`, vérifier son contrat et ne modifier que le périmètre annoncé.
- Avant clôture, fournir une preuve reproductible et préciser la plateforme réellement testée.
