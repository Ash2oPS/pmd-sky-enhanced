# État au 27 décembre 2026

**Sky Player 0.3.3-local sur Thor.** En affichage adaptatif, [GFX-014](experiments/EXP-0099-ambience.md) ajoute des ambiances propres aux donjons, des ombres mobiles et des éclats d’attaque. Le [relief facultatif](experiments/EXP-0086-relief.md) laisse le décor masquer un personnage qui passe derrière lui. L’installation a conservé la progression. Les rejouages sur la console utilisent des copies isolées, sans fenêtre. La cadence sur les écrans physiques et le parcours intégral restent à qualifier.

**Équilibrage expérimental sur PC.** [BAL-001](experiments/EXP-0100-balance.md) rejoue une action du meneur avec des paramètres privés temporaires. [BAL-002](experiments/EXP-0103-combat.md) vérifie la dépense de PP après refus de recrutement. [BAL-003](experiments/EXP-0103-combat.md) compare les profils défensifs et les distances. Le banc ne publie aucune espèce dans une partie. Les effets inédits et les combats prolongés restent à vérifier.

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
2. En l’absence de tâche interrompue, commencer par [EXEC-004](planning/BACKLOG.md#exec-004). Fixer le contrat de comparaison avant d’étendre le chemin d’exécution. Relire [EXP-0015](experiments/EXP-0015-entry.md), [EXP-0017](experiments/EXP-0017-control.md) et [EXP-0020](experiments/EXP-0020-generated.md).
3. La [file générée](../TODO.md) et les [dépendances](planning/DEPENDENCIES.md) identifient les travaux indépendants. La copie de sauvegarde externe et les maquettes ne bloquent pas le démarrage.

Le [rapport de fondation](FOUNDATION_REPORT.md) fige les résultats de la campagne. Les [risques](RISKS.md) et le [registre des tâches](planning/backlog.json) pilotent les sessions suivantes.

---

## TLDR

- La version expérimentale 0.3.3 du lecteur est installée sur la Thor. Les ambiances couvrent les 1 816 entrées actives de la table des étages.
- Le banc vérifie les déplacements et des combats hors écran. La tenue de 120 images par seconde en jeu reste à mesurer.
