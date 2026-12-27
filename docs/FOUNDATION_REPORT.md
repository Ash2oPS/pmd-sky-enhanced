# Rapport de fondation · 27 décembre 2026

**La première mission livre une base technique reproductible. Aucun jeu jouable n’est intégré.** Les outils Windows et le diagnostic Android compilent. Les expériences établissent plusieurs prérequis matériels. La fidélité de la machine, le coût d’une partie complète et la compatibilité des sauvegardes réelles demeurent les plus grandes inconnues.

## 1. Faisabilité, matériel et audit initial

**VERIFIED.** À l’ouverture du dossier, une seule image personnelle et aucun moteur, dépôt Git ou fichier de sauvegarde. La [lecture locale](experiments/EXP-0001-cartridge.md) établit 134 217 728 octets, C2SP, révision 0, SHA-1 concordant avec le [manifeste européen pret](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/pmdsky.eu/rom.sha1). Le SHA-256 mesuré avant et après est identique. Sa valeur et le détail brut restent privés. Les 36 modules ARM9 se partagent six bases. Aucun module ARM7 dans sa table. L’image contient 346 répertoires, 8 728 noms et 3 760 scripts SSB contrôlés structurellement. La structure européenne comprend les tables françaises. Le texte en jeu reste à vérifier.

**VERIFIED sur sources.** Les [fiches des projets](research/EXISTING_PROJECTS.md) distinguent inspection et exécution. Lecture ciblée des révisions, arbres, règles de build, sous-modules, générateurs, intégration continue, problèmes, correctifs et licences accessibles. Les règles du poste interdisent les copies de travail. Aucun clone n’a été créé. Les [références](research/REFERENCES.md) exposent les limites. Aucun téléchargement de contenu de jeu, aucune donnée privée transmise.

- [pret et pmdsky-debug](research/DECOMPILATION.md) orientent les comparaisons. Les écarts d’adresses entre régions varient selon le composant.
- [SkyRecompiled](https://github.com/DarthMDev/pmd-sky-recomp/tree/df34307b31fff0e6552ece32b0e395a1ff7460e7) identifie l’édition EU. Son code spécialisé, ses banques et les dépendances du générateur ne constituent pas une base indépendante. [Étude détaillée](research/RECOMPILATION.md).
- Les travaux sur d’autres jeux, melonDS, WatermelonDS et les outils SkyTemple fournissent des critères de comparaison. Aucune compatibilité universelle ne s’en déduit.

**INFERRED.** Les briques Rust, ARM64, stockage et double écran rendent crédible une première version jouable. La présence d’un moteur complet et fidèle reste à démontrer. Il n’existe pas de pourcentage de jouabilité défendable au stade actuel.

## 2. Langage et architecture

[Neuf décisions](TECHNICAL_DECISIONS.md#registre-des-décisions), dont six acceptées et trois proposées. Le cœur portable, les outils et le premier générateur sont en Rust stable 1.100.1. Une partie Java gère le cycle de vie Android et JNI. Le C sert de témoin isolé. Le domaine reste sans unsafe. Les [exceptions natives](architecture/FFI.md) sont limitées et documentées.

**HYPOTHESIS.** La [matrice pondérée](TECHNICAL_DECISIONS.md) place l’approche hybride progressive à 3,79 sur 5 devant la référence interprétée seule à 3,60. Donner plus de poids à la maintenance inverse l’ordre. D’où la décision de construire d’abord une référence interprétée avec bus commun et échéances observables. Tester ensuite des blocs générés localement en Rust sur les seuls chemins coûteux. Un coût de construction excessif rouvrirait les sorties C ou objets directs.

La recompilation statique complète suppose que les cibles indirectes, changements de modules et modifications du code soient gérés correctement. La décompilation intégrale ou le remplacement immédiat des systèmes imposeraient un coût de validation élevé avant le premier démarrage. Aucun des essais ne justifie d’imposer ces voies. [EXP-0015](experiments/EXP-0015-entry.md) atteint la première lecture CP15 sur 789 calendriers vidéo de l’entrée réelle. [EXP-0017](experiments/EXP-0017-control.md) déduit symboliquement huit bits forcés à zéro et 24 préservés. Le registre n’a été ni lu réellement par un processeur modélisé, ni écrit.

## 3. Compatibilité, affichage et données

| Domaine | Résultat limité | Validation suivante |
|---|---|---|
| Europe | Programme reconnu localement et première attente franchie | Contexte CP15, ARM7, bus, vraie chronologie, menu français |
| SkyTemple 1 et 2 | Substitution synthétique des graphismes et données en mémoire avec rôles préétablis | Vérifier les formats, variantes et parcours réels |
| SkyTemple 3 | Structures de scripts inventoriées, exécution et substitution de scripts refusées dans le VFS actuel | Comparer les effets, choix et appels induits |
| SkyTemple 4 et 5 | Extensions, nouveaux fichiers et code inconnu refusés par le prototype | Vérifier schéma, limites, invalidations et éventuelle régénération par profil |
| Sauvegardes | Images brutes de 128 Kio et enveloppes DSV synthétiques, métadonnées séparées, verrou et restauration par nouvelle génération | Cycle réel WatermelonDS, documents Android et vérification des autres émulateurs |
| Accélération | Sept parcours de 60 000 étapes synthétiques, six facteurs de ×1 à ×8 et alternances, avec comparaison à chaque étape | Débit utile en partie, bascules, son, chauffe et mode libre |
| Modernisation | Deux textures, deux surfaces et atlas transparent testés. Transformations tactiles simulées sur PC et Thor | Rendu fidèle, grandes cartes sans fuite d’information, interpolation, effets et maquettes approuvées |

Les [cinq niveaux](research/MOD_COMPATIBILITY.md), la [validation des slots](architecture/SAVE_SLOTS.md) et les [parcours de compatibilité](research/SAVE_FORMATS.md) sont distincts. Aucune lecture de sauvegarde externe ou validation de hack en jeu ne figure dans les résultats.

## 4. Mesures et personnalisation

Les [budgets](performance/BUDGETS.md) sont des objectifs. À 60 Hz, viser 16,67 ms par présentation et réserver initialement 4 ms de simulation par trame logique et 4 ms de GPU pour les deux vues dues ensemble. Une sortie à 120 Hz n’offre que 8,33 ms. L’affichage ne cadence pas la simulation.

| Mesure sur la Thor | Observation | Conséquence |
|---|---|---|
| [Deux panneaux](experiments/EXP-0004-thor.md) de 1 920 × 1 080 et 1 240 × 1 080 | Sur fenêtre courte, compositeur à 59,340 et 59,014 images/s pour 60/60. À 120/60, 115,043 et 60,020, avec 49 échéances logicielles manquées en haut. | Viser d’abord 60 Hz. Aucun chiffre n’établit la latence de la dalle. |
| [Blocs générés](experiments/EXP-0020-generated.md) | 565 056 parcours synthétiques concordants par lancement. Cas mixte, durée réduite de 26,2 % sans trace, augmentée de 23,8 % avec trace. Trois fautes sur six invisibles dans l’état final. | Comparer les effets intermédiaires. Mesurer aussi sans collecte. |
| [Deux passes Vulkan](experiments/EXP-0007-gpu.md) | Temps GPU médian 184,06 µs pour deux appels contre 2 139,58 µs pour 4 096. [Atlas transparent](experiments/EXP-0018-atlas.md), réduction d’environ 193 µs de 108 appels à deux. | Regrouper les dessins en conservant l’ordre. Vérifier les pixels et le coût complet en situation. |
| [Sauvegardes privées](experiments/EXP-0021-sandbox.md) | Neuf passages. Médianes de 17,485 ms à la création, 16,554 ms à la mise à jour et 17,069 ms à la restauration. | Sortir ces opérations de la boucle graphique. |
| [Index de progression](experiments/EXP-0019-events.md) | Sur 1 024 règles et 768 faits, 87 544 visites contre 786 432. Même ordre de 651 attributions. | Conserver le suivi par événements. Ne pas inventer un dénominateur pour un profil incomplet. |

Le [registre](architecture/FEATURE_FLAGS.md) comporte 53 options, trois profils et des frontières de publication. Les 2 809 paires ordonnées sont exercées en mémoire. Les effets de jeu, l’import des succès et les écrans de personnalisation restent ouverts. Les [profils de compilation](experiments/EXP-0012-profiles.md) ne désignent pas de gagnant universel. Le [cas extrême du VFS](experiments/EXP-0014-vfs-scale.md) motive des limites avant allocation.

## 5. Preuves, reprise et audit

| Étage | Verdict du 27 décembre |
|---|---|
| Implémentation | Dix paquets, [outils](../tools/), [bibliothèques](../crates/), [expériences](../experiments/) et [hôte Android](../apps/android-lab/). Les [21 fiches](performance/BENCHMARKS.md#bancs-disponibles) donnent matériel, protocoles, décisions et limites. |
| Compilation | Windows x64 MSVC, Android ARM64, Java 17, SDK 36 et NDK r27c. Alignements et signature de laboratoire contrôlés. Le paquet final de 4 764 124 octets a été reconstruit avec la même empreinte dans deux dossiers de sortie sur ce poste avec la même clé. |
| Contrôles Windows | 132 tests réussis dans chacun des deux profils, aucun ignoré. Formatage, Clippy, analyse ARM64 et banc de 40 séries exécutés. Contre-exemple de ralentissement détecté. |
| Thor physique | Android 13 API 33, Adreno 740, Vulkan 1.3.128. 105 tests réussis dans 11 exécutables sur la révision précédant les quatre nouveaux tests d’inspection et de stockage. Mires, essais de suspension, retrait, recréation, stockage et bancs ARM64 documentés par version. |
| Dernière révision | Les correctifs de confidentialité et de synchronisation des parents ont changé le binaire après la campagne. L’APK installé correspond au relevé de stockage antérieur. Le contrôle strict a refusé la nouvelle passe faute de focus reconnu sur une des sorties. Ne pas attribuer les résultats précédents au nouveau binaire. |
| Endurance et autres matériels | Essai interrompu après 297 s sur 300. Pas de tenue de jeu prolongée, de seconde console, de machine DS indépendante ni de noyau Android 16 Kio validés. |

**Reprise.** Un autre processus PowerShell dans le dossier existant a utilisé un dossier de compilation initialement vide, les dépendances en cache et la détection automatique des outils. Les commandes [setup, doctor, builds et run](BUILD.md) ont fonctionné. Après correctifs, les tests optimisés, la reconstruction, `cargo xtask next` et `cargo xtask next EXEC-004` ont été rejoués. Les [consignes](../AGENTS.md) indiquent les contrôles de clôture.

**Contrôle final du dépôt.** La validation combinée a vérifié 104 pages Markdown et 2 904 liens locaux, les 38 sections, le graphe des tâches et les 53 identifiants d’options. Le comparateur a accepté les 40 mesures d’un rapport comparé à lui-même. Cette vérification du comparateur ne prouve pas une accélération. Le binaire installé lors de l’[essai de stockage](experiments/EXP-0021-sandbox.md) porte le préfixe SHA-256 `839CEEF44283`. La reconstruction avec les corrections de stockage porte le préfixe `45CEB0C3F798`.

**Indépendance.** [Audit des dépendances](research/LICENSES.md) sur 147 paquets externes. Aucun échec de licence, source ou interdiction selon la politique de laboratoire, six avertissements de versions multiples et aucune correspondance exacte avec les avis de l’instantané OSV étudié. Ces résultats ne valent ni garantie de sécurité ni autorisation de diffusion. Les scripts contrôlent les fichiers locaux et l’index. Une revue distincte de l’historique recherche les formats inattendus et les marqueurs privés connus. Les versions, limites et révisions sont datées. Aucun envoi vers le dépôt distant.

## 6. Suite opérationnelle

Le [registre](planning/BACKLOG.md#répartition) suit 145 tâches en 15 jalons. Les priorités se répartissent en 68 P0, 59 P1, 17 P2 et une P3. À la clôture de la fondation, 27 tâches sont terminées, 13 prêtes, 103 en réserve et deux bloquées. Aucune tâche en cours ou en revue. Ces nombres ne donnent pas un pourcentage du jeu.

La [file de reprise](../TODO.md) commence par les dix P0 suivantes.

1. [EXEC-004](planning/BACKLOG.md#exec-004) · Définir la trace commune de démarrage.
2. [MEM-002](planning/BACKLOG.md#mem-002) · Créer la carte du bus ARM9 à accès contrôlés.
3. [TIME-002](planning/BACKLOG.md#time-002) · Faire avancer VCOUNT sans affichage.
4. [CORE-001](planning/BACKLOG.md#core-001) · Constituer les vecteurs ARM et Thumb indépendants.
5. [ROM-002](planning/BACKLOG.md#rom-002) · Relier les programmes EU à leurs plages de chargement.
6. [TEST-002](planning/BACKLOG.md#test-002) · Définir un témoin indépendant du premier démarrage.
7. [EXEC-005](planning/BACKLOG.md#exec-005) · Caractériser l’entrée ARM7 séparément.
8. [SIM-002](planning/BACKLOG.md#sim-002) · Ordonner deux processeurs et leurs événements.
9. [MEM-003](planning/BACKLOG.md#mem-003) · Indexer les pages modifiables et invalider les blocs.
10. [SAVE-003](planning/BACKLOG.md#save-003) · Éprouver le protocole de mémoire de sauvegarde.

**Décisions ultérieures.** Une copie autorisée d’une sauvegarde WatermelonDS sera requise pour SAVE-005. La maquette en contexte devra être approuvée avant UI-003. Ni l’une ni l’autre n’empêche de commencer la référence. La diffusion externe et une signature de production restent hors mission. Les [conditions de passage](planning/MILESTONES.md) séparent démarrage, menu PC, premier parcours, Thor et qualification stable.

---

## TLDR

- Le laboratoire se compile et plusieurs hypothèses ont été éprouvées sur la Thor. La première mission ne livre pas le jeu.
- Le prochain risque est de reproduire le démarrage européen et ses accès matériels. Une référence vérifiable permettra ensuite de décider où la recompilation apporte un gain réel.
- Le premier parcours jouable sur Thor correspond à M06. L’APK stable local correspond à M13.
