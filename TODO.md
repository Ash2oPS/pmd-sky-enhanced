# Travail disponible

<!-- Generated from docs/planning/backlog.json by cargo xtask plan --write. -->

Les tâches sont classées par priorité, jalon puis ordre technique du [registre](docs/planning/backlog.json). `cargo xtask next ID` affiche la fiche. Après toute modification du registre, lancer `cargo xtask plan --write` puis `cargo xtask plan`.

## À vérifier

- **P1 · M00** [GFX-022](docs/planning/BACKLOG.md#gfx-022) — Stabiliser la présentation adaptative pendant les scènes et les combats. Supprimer les ruptures reproduites des scènes qualifiées et vérifier les limites des contours, du relief et des menus sans altérer la simulation.
- **P1 · M05** [PERF-009](docs/planning/BACKLOG.md#perf-009) — Réduire le coût du cœur commun sur le premier donjon. Réduire le temps du parcours mesuré sur PC avec les mêmes observations à chaque étape.
- **P1 · M13** [REL-005](docs/planning/BACKLOG.md#rel-005) — Proposer les versions publiées depuis le choix de partie. Seule une version stable strictement supérieure permet le téléchargement. L’installation reste volontaire.

## Blocages explicites

- **P0 · M06** [ANDROID-002](docs/planning/BACKLOG.md#android-002) — Créer l’hôte joueur hors ligne. Installer Preview 0.4.1 sur la Thor dès que les deux écrans sont à l’accueil éveillé. Tester sur une installation vierge le sélecteur, le refus, l’annulation et la reprise hors ligne, sans effacer les données du joueur.
- **P1 · M00** [UI-004](docs/planning/BACKLOG.md#ui-004) — Régler les options Enhanced en pause sur Thor. Sur la Thor à 1 240 × 1 080, vérifier les six lignes, le sélecteur de pack, le transfert et la bascule des visuels. Éprouver le rythme, R2 en mode DS et adaptatif, le retrait de la manette et la reprise en jeu.
- **P1 · M01** [AUDIO-002](docs/planning/BACKLOG.md#audio-002) — Éprouver une sortie silencieuse native. Exécuter le test silencieux pendant 60 secondes puis vingt réouvertures sur la Thor autorisée à l’accueil éveillé. Aucun autre appareil n’est autorisé.
- **P1 · M03** [AUDIO-003](docs/planning/BACKLOG.md#audio-003) — Synchroniser les événements sonores invités. La comparaison PC sous perte de sortie passe. Terminer l’essai de rappel natif Android AUDIO-002 avant la qualification du chemin mobile.
- **P1 · M07** [SAVE-005](docs/planning/BACKLOG.md#save-005) — Caractériser une copie WatermelonDS de référence. Les deux copies créées par le lecteur passent les contrôles. Il manque une copie réellement utilisée par WatermelonDS, avec version et méthode d’export.
- **P1 · M07** [SLOT-007](docs/planning/BACKLOG.md#slot-007) — Mettre à jour la Thor en conservant la partie du joueur. La Thor est connectée en veille. Attendre l’accueil éveillé des deux écrans avant de mettre Preview à jour et de vérifier la copie de la progression sans remplacer de partie.
- **P1 · M10** [UI-003](docs/planning/BACKLOG.md#ui-003) — Intégrer les vues approuvées et les polices lisibles. Validation explicite des maquettes requise après UI-002, avant toute nouvelle interface.
- **P2 · M00** [GFX-021](docs/planning/BACKLOG.md#gfx-021) — Vérifier les visuels fournis des quinze nouvelles formes. Fournir les sources locales des portraits et animations des nouvelles formes. Les motifs synthétiques ne valident pas leur apparence.

Voir les [jalons](docs/planning/MILESTONES.md), les [dépendances](docs/planning/DEPENDENCIES.md) et les [critères de fin](docs/planning/ACCEPTANCE_CRITERIA.md). Une tâche prête ne garantit ni un parcours de jeu validé, ni la disponibilité immédiate du matériel.
