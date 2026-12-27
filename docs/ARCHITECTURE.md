# Architecture du projet

Le principe directeur est la fidélité observable. La même entrée appliquée au même instant simulé doit produire les mêmes effets visibles par le jeu, indépendamment de l’hôte, de la fréquence des écrans et des améliorations facultatives. La [vue d’ensemble](architecture/OVERVIEW.md) distingue les modules existants et la cible. La [matrice](TECHNICAL_DECISIONS.md) expose les choix encore révisables.

## Lire le système par cas d’usage

| Travail | Contrats à réunir | Premier témoin |
|---|---|---|
| Ouvrir la source européenne | [Ressources](architecture/RESOURCES.md), [fichiers virtuels](architecture/VIRTUAL_FILESYSTEM.md), [profils de mods](architecture/MODS.md) | [Inventaire](experiments/EXP-0001-cartridge.md), [ordre et conflits](experiments/EXP-0006-vfs.md) |
| Exécuter un programme | [Exécution](architecture/GAME_EXECUTION.md), [mémoire](architecture/MEMORY.md), [frontières natives](architecture/FFI.md) | [Entrée locale](experiments/EXP-0015-entry.md), [invalidations](experiments/EXP-0020-generated.md) |
| Avancer et rejouer | [Simulation](architecture/SIMULATION.md), [horloge](architecture/TIME_MANAGEMENT.md), [relectures](architecture/REPLAYS.md), [accélération](features/FAST_FORWARD.md) | [Trajectoires synthétiques](experiments/EXP-0005-time.md) |
| Composer deux vues | [Rendu](architecture/RENDERER.md), [écrans](architecture/DISPLAYS.md), [évolutions visuelles](features/VISUAL_ENHANCEMENTS.md) | [Mire sur console](experiments/EXP-0004-thor.md), [transparence](experiments/EXP-0018-atlas.md) |
| Réagir aux commandes | [Entrées](architecture/INPUT.md), [interface](architecture/UI.md), [ergonomie](features/QUALITY_OF_LIFE.md), [carte](features/INTERACTIVE_MAP.md), [inventaire](features/INVENTORY.md) | [Coordonnées et générations](experiments/EXP-0013-input.md) |
| Changer d’appareil ou perdre le focus | [Plateforme](architecture/PLATFORM.md), [concurrence](architecture/THREADING.md), [audio](architecture/AUDIO.md) | [Files audio](experiments/EXP-0010-audio.md) et cycle court Android |
| Sauvegarder et récupérer | [Octets natifs](architecture/SAVES.md), [générations par slot](architecture/SAVE_SLOTS.md), [protocole externe](research/SAVE_FORMATS.md) | [Pannes injectées](experiments/EXP-0003-saves.md), [dossier privé Android](experiments/EXP-0021-sandbox.md) |
| Ajouter des fonctions | [Réglages](architecture/CONFIGURATION.md), [registre](architecture/FEATURE_FLAGS.md), [profils](features/PROFILES.md), [suivi des événements](architecture/ACHIEVEMENTS.md) | [Transitions refusées](experiments/EXP-0016-options.md), [référence indépendante](experiments/EXP-0019-events.md) |

## Changements structurants

1. Décrire le cas observable, le chemin de référence, l’erreur à éviter et les [budgets applicables](performance/BUDGETS.md).
2. Préparer un témoin qui détecte effectivement la faute. Tester la désactivation du nouveau chemin et le retour à l’ancien.
3. Isoler l’expérience dans un programme de mesure tant que sa couverture et sa stabilité ne sont pas établies. Qualifier chaque plateforme [séparément](planning/ACCEPTANCE_CRITERIA.md).
4. Faire évoluer les contrats et la [décision concernée](TECHNICAL_DECISIONS.md#registre-des-décisions). Ne supprimer un chemin de référence qu’avec un autre moyen de vérifier les mêmes effets.

---

## TLDR

- Le cœur Rust est portable. Les sondes vérifient des contrats séparés.
- Le prochain assemblage concerne le programme européen, le bus mémoire et le temps invité. Le rendu de jeu, les commandes et les sauvegardes de partie nécessitent encore cette exécution.
