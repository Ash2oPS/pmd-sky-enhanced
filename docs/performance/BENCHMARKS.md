# Bancs de mesure et scénarios reproductibles

Ce catalogue sépare les expériences disponibles et les parcours à construire. Les commandes partent de la racine du dépôt. Les versions et prérequis sont dans [BUILD](../BUILD.md). Les [budgets](BUDGETS.md) décrivent les cibles et les [règles de comparaison](REGRESSIONS.md) déterminent les suites à donner à un écart.

## Bancs disponibles

**VERIFIED, périmètre de la fondation.** Les liens de chaque ligne indiquent le protocole détaillé, les observations et les limites. Les expériences 0001, 0015 et 0017 peuvent lire la ROM fournie, exclusivement sur PC et sur demande. Les autres utilisent des charges synthétiques. Les expériences 0004 et 0021 s’exécutent sous l’identité propre de l’APK. Un programme lancé dans le shell Android mesure le matériel ARM64 sans reproduire les contraintes de stockage, fenêtres ou focus d’une activité.

| Expérience | Exécution reproductible | Mesure ou vérification décisive |
|---|---|---|
| [0001 · source européenne](../experiments/EXP-0001-cartridge.md) | PC, `cargo test --locked -p sky-inspect` sans données. Lecture de l’image locale uniquement selon le protocole privé. | Reconnaissance, bornes, stabilité entre lectures et contrôles négatifs. Aucun temps de démarrage de partie. |
| [0002 · moteurs et FFI](../experiments/EXP-0002-execution.md) | PC, `cargo xtask benchmark`. Thor, mode `Exec`. | 8 192 comparaisons différentielles. Durée par bloc pour interprétation, Rust généré et C généré avec lots de 1 et 64. Distinguer coût par appel et simplification par le compilateur. |
| [0003 · stockage](../experiments/EXP-0003-saves.md) | PC, `cargo run --release --locked -p sky-saves --bin save-probe`. Thor, mode `Saves`. | Publication, mise à jour et restauration. Une chauffe et sept processus mesurés. Vérifier séparément les arrêts brutaux et les erreurs injectées du paquet `sky-saves`. |
| [0004 · Thor et fenêtres](../experiments/EXP-0004-thor.md) | APK de laboratoire uniquement lorsque l’appareil est disponible. [Procédure dédiée](PROFILING.md#deux-ecrans). | Identité matérielle, cycle de vie, surfaces, lectures de couche et limites du passage réel. Un essai interrompu reste partiel. |
| [0005 · horloges](../experiments/EXP-0005-time.md) | PC, `cargo xtask run`. Thor, mode `Trace`. | Sept parcours de 60 000 étapes, dette conservée et comparaison à chaque étape. Le coût d’une transition fictive ne prédit pas celui du jeu. |
| [0006 · substitutions](../experiments/EXP-0006-vfs.md) | PC, `cargo test --locked -p sky-core vfs::`. Thor, mode `Test`. | Publication indivisible, collisions, ordre, profil et refus sans mutation. Coût étudié en 0014. |
| [0007 · deux cibles Vulkan](../experiments/EXP-0007-gpu.md) | PC, `cargo xtask benchmark --gpu`. Thor, mode `Gpu`. | Deux textures hors écran. Deux, 128 ou 4 096 appels. Trente passages de chauffe et 1 200 mesures par cas. Vérification de points de la mire, CPU, GPU et relecture synchrone. |
| [0008 · échelle de génération](../experiments/EXP-0008-scale.md) | Windows avec outils C et NDK, `cargo run --locked --release -p exec-probe --bin scale-probe -- --require-all`. | De 32 à 1 024 blocs. Compilation, symboles, sections et tailles des objets. Les objets Android de ce protocole ne sont pas exécutés. |
| [0009 · intégrité native](../experiments/EXP-0009-integrity.md) | PC, `cargo test --locked -p sky-saves --lib integrity::`. | Trois zones synthétiques contrôlées indépendamment. Aucun diagnostic ne remplace un test d’interopérabilité. |
| [0010 · file audio](../experiments/EXP-0010-audio.md) | PC, `cargo run --release --locked -p audio-probe`. Thor, mode `Audio`. | Quatre stratégies, 20 retours à ×1 par stratégie, bascules, interruptions et deux fils. Marqueurs anciens, retard restant et manque au premier rappel. Aucune sortie acoustique. |
| [0011 · interruptions](../experiments/EXP-0011-boundaries.md) | PC, `cargo run --release --locked -p exec-probe --bin boundary-probe`. Thor, mode `Boundary`. | 376 704 cas par cible, comparaison des effets ordonnés et durées de parcours avec traces. Toute conclusion sur les lots de 0002 doit tenir compte de ce témoin. |
| [0012 · compilation et comparaison](../experiments/EXP-0012-profiles.md) | Hôte, `cargo xtask profile` ou `cargo xtask profile --pgo` avec les outils LLVM correspondants. | Six variantes de compilation, sept avec PGO. Temps de build, relance inchangée, tailles et médianes de cinq exécutions. L’entraînement et l’évaluation PGO emploient ici la même charge. |
| [0013 · géométrie et événements](../experiments/EXP-0013-input.md) | PC, `cargo test --locked -p sky-core input::tests`. Thor, mode `Test`. | Deux sorties ou composition portrait/paysage, inversion et retrait. Les tests injectent les événements. Le délai tactile physique reste inconnu. |
| [0014 · échelle du VFS](../experiments/EXP-0014-vfs-scale.md) | PC, `cargo run --release --locked -p trace-probe --bin vfs-probe`. Thor, modes `Vfs` et `VfsMemory` séparés. | Croiser 8 728 ou 65 536 noms avec 16 ou 240 octets. Chronométrer montage, sélection, accès et refus. Distinguer contenu, index multiples et mémoire résidente après libération. |
| [0015 · entrée ARM9](../experiments/EXP-0015-entry.md) | PC, `entry-probe` avec chemin et empreinte locale vérifiés. | Première attente sur la ligne vidéo. Vérifier 789 calendriers, le témoin figé et l’arrêt à la lecture CP15. |
| [0016 · profils](../experiments/EXP-0016-options.md) | PC, `cargo test --locked -p sky-core --lib config::`. Thor, mode `Test`. | Registre de 53 options, paires, rejet atomique et transitions. Ne mesure pas les effets futurs. |
| [0017 · contrôle ARM9](../experiments/EXP-0017-control.md) | PC, même procédure que 0015 avec `--control`. | Calcul symbolique des bits préservés ou forcés, arrêt avant écriture. |
| [0018 · atlas texturé](../experiments/EXP-0018-atlas.md) | PC, `cargo run --release --locked -p gpu-probe -- --atlas`. Thor, mode `Atlas`. | Comparer les pixels, le coût de deux couches, les transferts et les lots en ordre alterné. |
| [0019 · événements](../experiments/EXP-0019-events.md) | PC, `cargo run --release --locked -p trace-probe --bin events-probe`. Thor, mode `Events`. | Contrôler attributions, ordre et coût de l’index face au balayage intégral. |
| [0020 · échéances et code généré](../experiments/EXP-0020-generated.md) | PC, `cargo run --release --locked -p exec-probe --bin boundary-probe -- --generated`. Thor, mode `Generated`. | Comparer 565 056 parcours et six fautes injectées. Séparer coûts avec et sans traces. |
| [0021 · stockage privé](../experiments/EXP-0021-sandbox.md) | Thor, `display.ps1 -Serial $serial -IfIdle -Storage -Repeat 9` après installation. | Écriture et restauration dans le répertoire privé de l’application sans activité affichée. |

Les modes Thor sont ceux du [lanceur](../../tools/android/probes.ps1). Le mode `Test` sélectionne les exécutables indiqués dans ce script. Les répétitions internes diffèrent entre expériences. Ne pas multiplier arbitrairement leurs effectifs pour fabriquer des percentiles d’image. Le [comparateur automatisé](REGRESSIONS.md#comparateur-actuel) suit un sous-ensemble des résultats de 0002, 0005 et 0007.

## Conditions communes

**Protocole proposé à partir du premier parcours jouable.** Réserver un point de départ local et immuable pour chaque cas, sous forme de nouvelle partie ou de sauvegarde native autorisée. Travailler dans un emplacement de test isolé. Fixer la révision du moteur, l’identité et la langue des données, la version de configuration, le contexte de partie, les mods ordonnés et les sources d’aléa nécessaires. Consigner les entrées au cycle simulé auquel elles prennent effet. Les interactions avec l’interface et le système ont en plus un horodatage réel. Les [relectures](../architecture/REPLAYS.md) doivent permettre de retrouver les deux dates.

1. Confirmer d’abord les résultats logiques et visuels attendus sur la référence du scénario. Prévoir un contrôle négatif qui altère une seule étape pour vérifier que l’outil la détecte. Les captures et les traces contenant des données personnelles restent locales.
2. Distinguer le démarrage du processus, le premier passage dans une scène, le régime chaud et le retour depuis l’arrière-plan. Exécuter un parcours d’échauffement séparé. Pour le jeu animé, viser trois passages mesurés de 180 s par cas à ×1, sur des processus indépendants et dans un ordre alterné entre témoin et candidat. Prolonger si le nombre d’observations est insuffisant.
3. Pour un parcours accéléré, conserver le même nombre de cycles et les mêmes entrées. Mesurer sa durée réelle. Pour l’endurance, conserver au contraire la durée réelle et mesurer la progression obtenue. Garder les deux résultats distincts.
4. Capturer par surface et génération les dates demandées, travail CPU, passages GPU, intervalles observables et manques. En parallèle, consigner l’état logique, les files, les allocations, les pics mémoire et l’état thermique. Effectuer une répétition sans instrumentation lourde. Les [procédures de profilage](PROFILING.md) précisent les compteurs manquants.

<a id="scenarios-de-jeu"></a>
## Scénarios de jeu

**HYPOTHESIS.** Ces scénarios sont un protocole d’acceptation. Le jeu et les interfaces correspondantes ne sont pas encore exécutés par les bancs de fondation. Les effectifs servent à reproduire une charge. Rattacher chaque parcours à une référence locale versionnée dès qu’elle est disponible.

Avant intégration complète, ne mesurer que la portion du scénario disponible au jalon. Consigner point de départ, dernière action couverte et étapes absentes selon les [critères de qualification](../planning/ACCEPTANCE_CRITERIA.md). La validation intégrale reste requise pour le parcours annoncé.

| Cas | Départ et actions à répéter | Résultat et coût à comparer |
|---|---|---|
| J01 · Démarrage et reprise | Dix démarrages de processus puis dix retours à chaud. Choisir le dernier slot valide. Refaire avec profil absent et après interruption d’une publication synthétique. | Première image, première commande acceptée, octets lus, pic de validation, diagnostic correct, aucune reprise automatique avec un profil incompatible. |
| J02 · Menus et textes | Liste courte puis liste défilante. Cent changements de sélection, dix consultations de détail, retours et confirmations annulées. Texte français long, pause imposée et choix. | Temps de mise en page, cache de glyphes, allocations, focus conservé, ralentissement au repos puis reprise au premier geste. |
| J03 · Village et boutique | Même circuit avec entrées et sorties de bâtiments, dialogues, consultation de mission et cinq achats simulés dans le slot de test. | Chargements à froid et à chaud, compilations de pipelines, nombre de transactions, inventaire et fonds. Aucune scène annoncée à l’avance par le cadrage. |
| J04 · Donjon léger | Étage connu, déplacements et attente pendant 200 tours. Carte visible puis ouverte en détail. | Coût minimal par tour et par présentation, état aléatoire, visibilité autorisée, découverte et coût du second panneau. |
| J05 · Donjon chargé et combats | Même état initial dense avec plusieurs adversaires, alliés et objets. Déclencher dix séquences d’attaques multiples ou de zone, refus compris. Comparer raccourci et sélection ordinaire. | Ordre des événements, cibles, PV, PP, IA et tours. Pics du fil de simulation, recouvrement des sprites, transparence, effets, son et vibration. |
| J06 · Météo, lumière et caméra | Reprendre J05. Tester séparément météo graphique, éclairage, ombres, particules, interpolation, extension de champ, puis combinaison coûteuse compatible. | État identique pour les variantes purement visuelles. Captures à la même étape, masques, coût par passe et absence de révélation hors champ. |
| J07 · Transitions et scripts | Répéter 30 transitions d’étage ou de zone, premier passage puis retour. Cinématique normale, tentative de saut puis annulation et passage autorisé. | Temps de préparation, pic de deux générations de ressources, premières images longues, scripts, choix, récompenses et reprise exacte du contrôle. |
| J08 · Navigation rapide | Répéter 50 boucles carte → zoom → déplacement → inventaire → tri → détail → retour. Alterner tactile et manette. Inverser les vues avec un doigt actif. | Latence jusqu’au changement visible, activation unique, sélection conservée ou annulée proprement, aucune fuite de cible ou dépense supplémentaire. |
| J09 · Accélération et audio | Parcours fixe à ×1, ×1,5, ×2, ×3, ×4, ×8 et régime libre si disponible. Cent bascules vers ×1, dont une pendant dialogue, transition et opération de sauvegarde. | Vitesse réelle, dette, premier état différent, échantillons anciens, ruptures, première sortie correcte. Les délais de confirmation et de stockage restent en temps réel. |
| J10 · Deux panneaux et interruptions | Comparer une vue, composition de deux vues, deux surfaces 60/60 puis 120/60. Retirer et rattacher le bas, basculer le focus, débrancher le contrôleur, changer la route audio, fermer puis rouvrir le capot. | Intervalles par panneau, réponses au toucher, libération des ressources et retour au neutre. Un seul cœur, aucun rattrapage de veille, aucune confirmation tardive. |
| J11 · Mods, données et mémoire | Base, substitution graphique, profil chargé et candidat incompatible. Alterner 30 montages et retours. Ajouter pression mémoire et refus en fin de montage. | Temps et mémoire avant publication, cache froid puis chaud, identité du profil et de la sauvegarde, refus explicite et conservation des références encore vivantes. |
| J12 · Services facultatifs | Comparer une même trace avec suivi des succès, statistiques, relecture, vibrations et indicateurs désactivés puis activés un à un. Importer et réexporter des réglages de test. | Coût éteint contre build sans la fonction. Un seul événement compté, aucune notification en double après reprise, aucune ressource incluse dans l’export. |

## Endurance

**J13 · Session longue à venir.** Après stabilisation, exécuter au moins 60 minutes continues sur l’appareil, avec les deux panneaux dans l’état prévu. Boucle de dix minutes répétée six fois, avec 1 min de navigation, 2 min de village, 2 min d’exploration, 3 min de combats et effets, 1 min de transitions et 1 min au repos. Faire une seconde série dédiée à l’accélération soutenue avec un facteur fixé, puis un témoin au repos sous les mêmes réglages d’écran. Consigner les durées réelles de toute interruption.

Comparer les dix premières et les dix dernières minutes à composition identique. Par minute, suivre débit logique, percentiles des deux sorties, occupation maximale des files, mémoire, état thermique, décharge disponible et réglages appliqués. Comparer le niveau mémoire au même endroit du cycle après libération. Répéter une série à température initiale comparable avant de conclure à une dérive. La simulation mathématique d’une heure et plusieurs processus courts ne remplacent pas cette session.

## Matrice minimale par jalon

- **Chaque jalon.** Tests de correction, banc CPU et comparaison avec le dernier témoin comparable. Ajouter le banc GPU si le rendu, la fenêtre, les pilotes ou les dépendances graphiques changent. Rejouer les parcours touchés et inscrire explicitement ceux qui restent impossibles.
- **Avant qualification Android.** Refaire les tests ARM64, puis les cas concernés dans l’APK en stockage privé. Distinguer Android générique et Thor physique. Comparer l’interface d’origine et l’interface moderne à réglages documentés.
- **Avant promotion d’un profil.** Croiser Vanilla, Enhanced et Custom avec un ou deux écrans, au moins une combinaison de mods compatible et un refus attendu. Couvrir les couples sensibles, notamment accélération et audio, météo et éclairage, grand écran et brouillard, sauvegarde et perte de focus. Inclure J13 pour les réglages de cadence et de puissance.

---

## TLDR

- Vingt et une expériences ciblent des risques concrets. Le comparateur automatique n’en chronomètre qu’une partie.
- Les treize parcours de jeu définissent les validations suivantes, avec une référence privée reproductible.
- Comparer la même progression pour la vitesse et la même durée réelle pour l’endurance.
