# Performance

La [comparaison en donjon](experiments/M05-core-cost.md) porte sur les deux écrans natifs, avec le profil audio d'origine. Le regroupement des périodes de repos et le rendu par groupes de pixels réduisent le temps moyen sur Windows. Contrôler séparément le P95 en sortie de donjon, le relief et la présentation sur Thor.

Les [mesures de démarrage](experiments/M02-startup-cost.md) portent sur cinq trames sans rendu, avec ouverture et vérification de l’entrée. Les 480 essais donnent les mêmes résultats. Les mesures ne justifient pas de changer le profil de compilation par défaut.

La priorité sur Thor Base est de tenir **60 Hz en charge soutenue** avec une simulation fidèle. Le mode 120 Hz reste facultatif. Les [essais sur les écrans](experiments/EXP-0004-thor.md) et les [mesures manquantes](performance/PROFILING.md#mesures-manquantes) délimitent ce qui est démontré.

## Parcours rapide

1. Choisir la [cadence](performance/BUDGETS.md#cadences), les [temps par système](performance/BUDGETS.md#temps-par-systeme), les [enveloppes mémoire](performance/BUDGETS.md#memoire) et le [profil énergétique](performance/BUDGETS.md#energie).
2. Sélectionner une des [vingt et une expériences de fondation](performance/BENCHMARKS.md#bancs-disponibles) ou préparer les [scénarios de jeu](performance/BENCHMARKS.md#scenarios-de-jeu) et l’[endurance](performance/BENCHMARKS.md#endurance).
3. Mesurer sur [PC](performance/PROFILING.md#desktop), sur [Thor en ligne de commande](performance/PROFILING.md#thor) ou dans l’[APK à deux écrans](performance/PROFILING.md#deux-ecrans).
4. [Comparer les rapports](performance/REGRESSIONS.md#comparateur-actuel), examiner les [seuils](performance/REGRESSIONS.md#seuils) puis consigner la [décision](performance/REGRESSIONS.md#decision).

Les [recherches sur les outils et optimisations](research/OPTIMIZATION.md) expliquent les choix à expérimenter.

---

## TLDR

- Sur PC, `cargo xtask benchmark` produit un rapport CPU. Ajouter `--gpu` pour la mire Vulkan hors écran.
- Valider séparément la régularité des deux dalles, la latence et la tenue sur une heure de jeu.
