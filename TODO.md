# Travail disponible

<!-- Generated from docs/planning/backlog.json by cargo xtask plan --write. -->

Les tâches sont classées par priorité, jalon puis ordre technique du [registre](docs/planning/backlog.json). `cargo xtask next ID` affiche la fiche. Après toute modification du registre, lancer `cargo xtask plan --write` puis `cargo xtask plan`.

## À vérifier

- **P1 · M00** [AUDIO-006](docs/planning/BACKLOG.md#audio-006) — Proposer trois profils de rendu sonore. Original conserve les vecteurs initiaux. Les deux autres produisent 48 000 paires par seconde et respectent les registres et la taille des blocs.
- **P1 · M00** [UI-004](docs/planning/BACKLOG.md#ui-004) — Régler les options Enhanced en pause sur Thor. Les choix sont réversibles avant validation. Les raccourcis isolés restent disponibles. Le son change sans recharger la machine.

## Dix prochaines tâches disponibles

- **P0 · M01** [EXEC-006](docs/planning/BACKLOG.md#exec-006) — Établir le contexte de contrôle ARM9. Les préconditions de chaque effet simulé accepté sont établies et un état non documenté s’arrête sans effet. Toute incertitude sur le parcours EU bloque la promotion.
- **P0 · M01** [MEM-004](docs/planning/BACKLOG.md#mem-004) — Modéliser les premiers registres matériels. Les événements interviennent au bon instant invité et la boucle ne dépend d’aucun affichage.
- **P1 · M01** [AUDIO-002](docs/planning/BACKLOG.md#audio-002) — Éprouver une sortie silencieuse native. Déconnexion, perte de focus et redémarrage ne laissent pas de file ancienne. Les fonctionnalités refusées par le pilote sont signalées.
- **P1 · M01** [ROM-003](docs/planning/BACKLOG.md#rom-003) — Muter systématiquement les parseurs. Aucun plantage ni allocation proportionnelle à une taille non vérifiée. Chaque erreur reproductible a un test minimal.
- **P1 · M01** [EXEC-007](docs/planning/BACKLOG.md#exec-007) — Qualifier une représentation intermédiaire minimale. Les interruptions, changements de mode et écritures de page invalident les traductions concernées sans répéter d’effet.
- **P1 · M02** [REPLAY-001](docs/planning/BACKLOG.md#replay-001) — Versionner les événements nécessaires au rejeu. Une séquence synthétique reproduit ses effets et une signature étrangère est rejetée avant démarrage.

## Blocages explicites

- **P1 · M07** [SAVE-005](docs/planning/BACKLOG.md#save-005) — Caractériser une copie WatermelonDS de référence. Aucune sauvegarde WatermelonDS fournie. Attendre une copie autorisée ou un parcours natif de test capable de la produire.
- **P1 · M10** [UI-003](docs/planning/BACKLOG.md#ui-003) — Intégrer les vues approuvées et les polices lisibles. Validation explicite des maquettes requise après UI-002, avant toute nouvelle interface.

Voir les [jalons](docs/planning/MILESTONES.md), les [dépendances](docs/planning/DEPENDENCIES.md) et les [critères de fin](docs/planning/ACCEPTANCE_CRITERIA.md). Une tâche prête ne garantit ni un parcours de jeu validé, ni la disponibilité immédiate du matériel.
