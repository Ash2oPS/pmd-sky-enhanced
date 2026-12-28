# État au 27 décembre 2026

**Sky Player 0.3.4-local sur Thor.** Le [relief facultatif](experiments/EXP-0098-places.md) s’étend aux lieux hors donjon. Les [arbres, parois et arènes](experiments/EXP-0102-scenery.md), les [escaliers](experiments/EXP-0101-flights.md) et les [ambiances](experiments/EXP-0099-ambience.md) partagent le même affichage adaptatif. La mise à jour ARM64, code 9, a été installée avec conservation des données sur la Thor en veille, API 33, pages de 4 096 octets. La signature correspond à la version précédente. L’empreinte de l’APK installé correspond au paquet compilé et les 29 fichiers privés sont inchangés. Le jeu n’a pas été lancé pendant la mise à jour. La cadence sur les deux écrans reste à qualifier.

**Équilibrage expérimental sur PC.** [BAL-001](experiments/EXP-0100-balance.md) rejoue une action du meneur avec des paramètres privés temporaires. [BAL-002](experiments/EXP-0103-combat.md) vérifie la dépense de PP après refus de recrutement. [BAL-003](experiments/EXP-0103-combat.md) compare les profils défensifs et les distances. Le banc ne publie aucune espèce dans une partie. Les effets inédits et les combats prolongés restent à vérifier.

## Reprise du 28 décembre 2026

Les onze fiches M01 reprises sont vérifiées dans les limites des [bancs PC](TESTING.md). Le [catalogue EU](experiments/M01-memory.md) distingue quatre emplacements vides. La [sonde ARM7](experiments/M01-cpu.md) identifie la première écriture IME sans la réaliser. Le [témoin d’ordre](experiments/M01-timing.md) traite aussi le dernier demi-cycle représentable. Les [coupures de sauvegarde](experiments/M01-save.md) et les [deux images Vulkan](experiments/M01-graphics.md) concordent sur les cas synthétiques.

Les commandes `cargo xtask validate` et `cargo xtask test --release` donnent chacune 764 réussites, aucun échec et un test d’équilibrage ignoré qui exige des entrées privées distinctes. Les binaires de test du moteur, des sondes d’entrée, du cœur, du stockage et de l’inspecteur compilent pour Android ARM64, API 26. Les essais physiques cités remontent au 27 décembre. Aucun nouveau lancement sur Thor. Le contexte CP15 à la remise en main et l’ordre matériel des événements simultanés restent ouverts.

## Point de départ de la fondation M00

Les constats suivants décrivent le laboratoire initial. À ce stade, le premier essai européen franchissait l’attente vidéo sur PC puis rencontrait une lecture du registre de contrôle CP15. La [projection symbolique](experiments/EXP-0017-control.md) ne configurait pas encore le processeur. Les expériences ultérieures du lecteur sont présentées en tête de page.

| Disponible | Limite de la preuve |
|---|---|
| Rust stable Windows et Android ARM64, scripts de contrôle, [paquet](BUILD.md) | Diagnostic uniquement, sans icône ni ROM. Une validation de livraison exigera un autre paquet. |
| Deux surfaces wgpu/Vulkan, calendrier, coordonnées, comparaison de pixels | Mires et cas synthétiques. Le cycle complet de jeu, la cadence soutenue, le son et les commandes du joueur restent ouverts. |
| [Options Enhanced](experiments/EXP-0081-options.md) par L3 + R3 | Lecteur installé sur Thor. Comparaison visuelle et commandes testées sur hôte, essai en jeu sur console à confirmer. |
| [Trois profils audio](experiments/EXP-0076-audio.md), Enhanced par défaut | Tests synthétiques PC et compilation ARM64. Écoute, latence et stabilité sur Thor à vérifier. |
| Sauvegardes synthétiques, restaurations, protections et contexte | Aucune partie WatermelonDS importée, jouée puis réexportée. |
| Couches virtuelles, profils de configuration et index de faits | Aucune modification validée en jeu. Les options n’impliquent pas l’existence de leur effet. |

## Reprise autonome

1. Lire [AGENTS](../AGENTS.md). Vérifier le dépôt local et exécuter `cargo xtask next`.
2. Vérifier les fiches en revue lorsque les conditions sont réunies. Les deux priorités techniques suivantes sont [EXEC-006](planning/BACKLOG.md#exec-006) pour le contexte de contrôle ARM9 et [MEM-004](planning/BACKLOG.md#mem-004) pour les premiers registres matériels.
3. La [file générée](../TODO.md) et les [dépendances](planning/DEPENDENCIES.md) identifient les travaux indépendants. La copie de sauvegarde externe et les maquettes ne bloquent pas le démarrage.

Le [rapport de fondation](FOUNDATION_REPORT.md) fige les résultats de la campagne. Les [risques](RISKS.md) et le [registre des tâches](planning/backlog.json) pilotent les sessions suivantes.

---

## TLDR

- La version expérimentale 0.3.4 du lecteur est installée sur la Thor. Le relief couvre aussi les décors hors donjon reconnus. Les sauvegardes sont inchangées.
- Le banc vérifie les déplacements et des combats hors écran. La tenue de 120 images par seconde en jeu reste à mesurer.
