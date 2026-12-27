# Exigences et critères observables

Ces exigences reprennent les 38 sections du cahier des charges adopté. Le [tableau de couverture](planning/BACKLOG.md#traçabilité-du-cahier-des-charges) associe chaque section à ses tâches. Le [registre des options](architecture/FEATURE_FLAGS.md) fixe les identifiants. Le [statut](PROJECT_STATUS.md) distingue demande et preuve disponible.

## Résultat pour le joueur

| Section | Condition à satisfaire | Contrat ou vérification |
|---|---|---|
| 1 | Toute session peut reproduire les résultats, contester les choix et reprendre sans historique. | [Consignes](../AGENTS.md) et essai de reprise. |
| 2 | Partir exclusivement de l’image européenne fournie, travailler aussi sans elle et viser ARM64 sur Thor Base depuis Windows. | [Inventaire](experiments/EXP-0001-cartridge.md), [chaîne](BUILD.md). |
| 3 | Conserver règles, histoire, IA, génération, combats, progression, contenu secondaire, animations, scènes, traductions françaises et sauvegardes. | [Vision](PROJECT_VISION.md), comparaison d’états et campagne M12. |
| 4 | Priorité aux données, à la fidélité et à la stabilité. Fonctionnement local et options indépendantes. | [Architecture](ARCHITECTURE.md) et repli par sous-système. |
| 5 | Comparer Rust intégral, sortie C, représentation intermédiaire et approche mixte avec coûts natifs explicites. | [Faisabilité Rust](research/RUST_FEASIBILITY.md), [FFI](architecture/FFI.md). |
| 6 | Mesurer CPU, GPU, mémoire, chargements, latence, files, énergie et dispersion par appareil. Cibler 60 Hz avant les 120 Hz facultatifs. | [Budgets](performance/BUDGETS.md), [scénarios](performance/BENCHMARKS.md), [régressions](performance/REGRESSIONS.md). |
| 7 | Partager le cœur PC et console. Vérifier capacités, interruptions, veille, reprise, stockage et APK local. Évaluer Linux et WSL2. | [Plateforme](architecture/PLATFORM.md) et [Thor](research/AYN_THOR.md). |
| 8 | En haut, action, combats et dialogues. En bas, carte, PV, équipe, capacités, objets et commandes. Adapter village, missions, menus, films et sauvegarde. Inverser, réunir ou restaurer la disposition. | [Deux sorties](architecture/DISPLAYS.md), retraits, fréquences et gestes indépendants. |
| 9 | Préserver les pixels d’origine. Séparer résolution, filtrage, champ réel, caméra, animation, interpolation, éclairage, ombres, météo, particules, profondeur, parallaxe, shaders, polices et packs. | [Rendu](features/VISUAL_ENHANCEMENTS.md), test des limites, brouillard, scènes et repli. |
| 10 | Exposer un modèle de vue versionné. Autoriser textes français haute résolution, tactile et manette. Conserver la navigation d’origine. | [Interface](architecture/UI.md), maquette approuvée puis capture à même échelle. |
| 11 | Gâchette et quatre boutons remappables, coûts et tours inchangés. Six vitesses de texte, scènes passables dès la première lecture si effets préservés, tri, favoris, comparaison, zoom, légende et recentrage. | [Confort](features/QUALITY_OF_LIFE.md), [inventaire](features/INVENTORY.md), [carte](features/INTERACTIVE_MAP.md). |
| 12 | ×1, ×1,5, ×2, ×3, ×4, ×8 et libre si qualifié. Maintien ou bascule, plafond, débit réel, retour immédiat et audio maîtrisé. Aucun effet logique perdu. | [Accélération](features/FAST_FORWARD.md) et relecture aux mêmes instants simulés. |
| 13 | Échange WatermelonDS dans les deux sens, puis autres émulateurs et profils. Détection SAV, SRM, DSV par contenu. Slots sans quota arbitraire, création, choix, renommage, duplication, suppression confirmée, détails, historique et récupération. Aucune capture d’état intégral. | [Formats](research/SAVE_FORMATS.md), [slots](architecture/SAVE_SLOTS.md), essais de défauts et migration. |
| 14 | Succès locaux facultatifs, cachés ou progressifs par slot. Recrutements, rencontres, donjons, objets, jalons, historique, dates, catégories, notifications et dénominateurs selon contenu accessible. Temps, records, défaites et défis. | [Progression](features/ACHIEVEMENTS.md), événements sans doublon et import vérifiable. |
| 15 | Évaluer séparément graphismes, données, scripts, structure et code des variantes EU et USA. Refus explicite ou régénération selon le rôle réel. | [Matrice SkyTemple](research/MOD_COMPATIBILITY.md) par version. |
| 16 | Profils isolés, ajout, retrait, ordre, dépendances, conflits et retour à la base. Thèmes, ressources, équilibrage, expérience, difficulté, Nuzlocke, règles et randomizer reproductible sans blocage. | [Gestion des modifications](features/MODDING.md) et validation des paquets. |
| 17 | Respecter les effets sonores fournis, volume, focus, changements de sortie et synchronisation aux bascules. | [Audio](architecture/AUDIO.md), mesures de rappel et essais d’écoute ultérieurs. |
| 18 | Séparer boutons, sticks, croix, touches supplémentaires, clavier, tactile et manette des actions. Profils, gestes simultanés, raccourcis, vibrations et déconnexion. | [Entrées](architecture/INPUT.md), aucune commande collée ou répétée à tort. |
| 19 | Reprise intelligente, profils d’énergie, cadence adaptative, caches de shaders, préchargement, compteurs, outils développeur séparés, relectures, vibrations, échange de réglages sans ressources. | SLOT-004, PERF-006, DISPLAY-004, GFX-011, GFX-008, PERF-007, TEST-006, REPLAY-003, INPUT-004 et CONFIG-003. |
| 20 | Vanilla, Enhanced, Custom. Règles globales et par partie, bascules compatibles, prévisualisation, migrations, réinitialisation et retour sûr. | [Profils](features/PROFILES.md), [configuration](architecture/CONFIGURATION.md), essais des paires et transitions. |

## Fabrication et continuité

| Section | Critère contrôlable |
|---|---|
| 21 | Examiner les [références primaires](research/REFERENCES.md), versions, code, licences, changements, plateformes et limites d’accès. Qualifier chaque conclusion. |
| 22 | Distinguer travaux propres, outils et composants généraux. Aucun moteur spécifique, contenu extrait ou dépôt de référence dans le build. [Provenance](research/LICENSES.md). |
| 23 | Identifier et borner les lectures de la source, préserver l’empreinte et réserver les sorties brutes à l’espace privé. |
| 24 | Comparer avec les mêmes critères, expliciter sensibilités et [expériences qui changeraient la décision](TECHNICAL_DECISIONS.md). |
| 25 | Fixer les responsabilités, interfaces, durées de vie, erreurs, types de temps, concurrence, versions et seuils. [Vue d’ensemble](architecture/OVERVIEW.md). |
| 26 | Outiller dépôt, construction, validation, diagnostic, profilage et comparaison. Vérifier les [commandes](BUILD.md) dans une session neuve. |
| 27 | Tester les hypothèses critiques avec la plus petite donnée suffisante. Reproduire les [expériences](performance/BENCHMARKS.md#bancs-disponibles) et préciser leurs limites. |
| 28 | Conserver la documentation française par sujet et les sources techniques en anglais. Contrôler pages et liens via `cargo xtask docs`. |
| 29 | Dater chaque décision structurante, identifier alternatives et conséquences, conserver les motifs de réexamen dans [les ADR](TECHNICAL_DECISIONS.md#registre-des-décisions). |
| 30 | Maintenir le [plan](planning/backlog.json), les jalons, fiches, preuves, dépendances et vues automatiques jusqu’à la maintenance. |
| 31 | Rendre [AGENTS](../AGENTS.md) autonome et signaler les essais omis ou incomplets à la relève. |
| 32 | Couvrir cas positifs et négatifs, fidélité, robustesse, intégration et endurance selon le [protocole](TESTING.md). |
| 33 | N’accepter une tâche qu’au niveau démontré par ses [preuves](planning/ACCEPTANCE_CRITERIA.md). |
| 34 | Décider les opérations réversibles, respecter les autorisations et poursuivre les branches indépendantes en cas de blocage. |
| 35 | Répartir recherche, prototypage et contrôle contradictoire entre responsables aux périmètres séparés. Revoir avant intégration. |
| 36 | Clore les étapes A à H par inventaire, audit, conception, essais, socle, plan, reprise et vérification finale. |
| 37 | Évaluer la première mission sur les preuves accessibles et identifier explicitement les travaux restant avant toute jouabilité. |
| 38 | Fournir le [rapport en six parties](FOUNDATION_REPORT.md), les blocages réels et les dix prochaines tâches. |

---

## TLDR

- Chaque section est reliée au travail prévu. La présence d’une fiche ne signifie pas que la fonctionnalité est jouable.
- La première mission établit les fondations. La progression jusqu’à une version stable figure dans la [feuille de route](../ROADMAP.md).
