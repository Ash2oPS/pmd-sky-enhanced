# Travail disponible

<!-- Generated from docs/planning/backlog.json by cargo xtask plan --write. -->

Les tâches sont classées par priorité, jalon puis ordre technique du [registre](docs/planning/backlog.json). `cargo xtask next ID` affiche la fiche. Après toute modification du registre, lancer `cargo xtask plan --write` puis `cargo xtask plan`.

## À reprendre

- **P0 · M01** [EXEC-004](docs/planning/BACKLOG.md#exec-004) — Définir la trace commune de démarrage. Un doublon, une inversion, une instruction non terminée et une génération périmée sont distingués au bon indice, même à état final égal.
- **P0 · M01** [MEM-002](docs/planning/BACKLOG.md#mem-002) — Créer la carte du bus ARM9 à accès contrôlés. Les bornes, débordements, alignements et accès chevauchants sont testés. Aucun accès refusé ne modifie la mémoire.
- **P0 · M01** [TIME-002](docs/planning/BACKLOG.md#time-002) — Faire avancer VCOUNT sans affichage. Une lecture avant, à et après le retour de ligne est expliquée. Aucun écran ou multiplicateur ne change l’ordre des événements.
- **P0 · M01** [CORE-001](docs/planning/BACKLOG.md#core-001) — Constituer les vecteurs ARM et Thumb indépendants. Les cas de retenue, signe, zéro, décalages limites et changement de mode ont des résultats attendus indépendants. Les formes non connues sont refusées.
- **P0 · M01** [ROM-002](docs/planning/BACKLOG.md#rom-002) — Relier les programmes EU à leurs plages de chargement. Les 36 entrées ARM9 sont classées sans convertir une entrée vide en routine. Les plages inconnues restent non exécutables.
- **P0 · M01** [TEST-002](docs/planning/BACKLOG.md#test-002) — Définir un témoin indépendant du premier démarrage. Le témoin synthétique refuse un enregistrement tronqué, une phase de démarrage différente ou une valeur manquante. Les inconnues CP15 sont listées champ par champ.
- **P0 · M01** [EXEC-005](docs/planning/BACKLOG.md#exec-005) — Caractériser l’entrée ARM7 séparément. Le protocole sépare ARM7 et ARM9 et reproduit le même premier point d’arrêt. Le cas d’entrée mal alignée ou hors programme est rejeté.
- **P0 · M01** [SIM-002](docs/planning/BACKLOG.md#sim-002) — Ordonner deux processeurs et leurs événements. Le premier ordre indéterminé est signalé, les ordres établis reproduisent la référence à chaque tranche et aucune dette ne disparaît.
- **P0 · M01** [MEM-003](docs/planning/BACKLOG.md#mem-003) — Indexer les pages modifiables et invalider les blocs. La prochaine instruction après mutation utilise la bonne génération ou rend la main. Aucun effet de l’ancienne génération ne survit.
- **P0 · M01** [SAVE-003](docs/planning/BACKLOG.md#save-003) — Éprouver le protocole de mémoire de sauvegarde. Une commande tronquée ou hors plage préserve la version publiée. Une séquence valide est relue à l’octet près sans toucher un fichier personnel.
- **P1 · M01** [GFX-003](docs/planning/BACKLOG.md#gfx-003) — Calculer deux images de référence DS sur PC. Les deux images complètes sont identiques au témoin scalaire sur toutes les configurations annoncées. Les variantes non prises en charge échouent explicitement.

## À vérifier

- **P1 · M00** [AUDIO-006](docs/planning/BACKLOG.md#audio-006) — Proposer trois profils de rendu sonore. Original conserve les vecteurs initiaux. Les deux autres produisent 48 000 paires par seconde et respectent les registres et la taille des blocs.
- **P1 · M00** [UI-004](docs/planning/BACKLOG.md#ui-004) — Régler les options Enhanced en pause sur Thor. Les choix sont réversibles avant validation. Les raccourcis isolés restent disponibles. Le son change sans recharger la machine.

## Dix prochaines tâches disponibles

- **P1 · M01** [AUDIO-002](docs/planning/BACKLOG.md#audio-002) — Éprouver une sortie silencieuse native. Déconnexion, perte de focus et redémarrage ne laissent pas de file ancienne. Les fonctionnalités refusées par le pilote sont signalées.
- **P1 · M01** [ROM-003](docs/planning/BACKLOG.md#rom-003) — Muter systématiquement les parseurs. Aucun plantage ni allocation proportionnelle à une taille non vérifiée. Chaque erreur reproductible a un test minimal.

## Blocages explicites

- **P1 · M07** [SAVE-005](docs/planning/BACKLOG.md#save-005) — Caractériser une copie WatermelonDS de référence. Aucune sauvegarde WatermelonDS fournie. Attendre une copie autorisée ou un parcours natif de test capable de la produire.
- **P1 · M10** [UI-003](docs/planning/BACKLOG.md#ui-003) — Intégrer les vues approuvées et les polices lisibles. Validation explicite des maquettes requise après UI-002, avant toute nouvelle interface.

Voir les [jalons](docs/planning/MILESTONES.md), les [dépendances](docs/planning/DEPENDENCIES.md) et les [critères de fin](docs/planning/ACCEPTANCE_CRITERIA.md). Une tâche prête ne garantit ni un parcours de jeu validé, ni la disponibilité immédiate du matériel.
