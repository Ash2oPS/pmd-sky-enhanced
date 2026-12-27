# ADR-0002 · Isoler une référence et des blocs compilés remplaçables

**Proposed · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

La cartouche EU contient deux programmes, des entrées partagées entre modules et des appels indirects. Le contenu chargé peut varier selon le profil. Le jeu dépend de lectures de périphériques pendant les boucles. Il faut distinguer coût du calcul, coût des services et preuve de fidélité.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Interprétation seule | Observation par instruction et couverture tardive | Débit soutenu inconnu |
| Recompilation intégrale | Réduction potentielle du dispatch | Identification de cibles et invalidation avant chaque effet |
| Décompilation et port manuel | Accès direct aux systèmes identifiés | Coût élevé par fonction et risques d’écarts invisibles |
| Référence et optimisation par bloc | Repli par domaine avec tests différentiels | Double maintenance et versionnement des entrées |

## Décision et justification

Commencer par le moteur de référence Rust et une représentation intermédiaire minimale des opérations observées. Autoriser un bloc seulement si processeur, mode, adresse, version de traduction, génération de page et empreinte de profil concordent. Les services de bus et la sortie aux échéances sont communs. Les mesures de blocs purs et celles avec interruptions donnent des conclusions opposées.

## Conséquences et risques

Au premier manque, sortir avec l’emplacement exact du prochain effet. Reprendre par le chemin général uniquement si l’effet n’a pas déjà été exécuté. Si la référence ignore elle aussi l’opération, interrompre avec un motif testable. Un remplacement de haut niveau doit reproduire les écritures, l’ordre, les exceptions et le temps observable.

Le premier décodage est partiellement partagé entre trois témoins. Une erreur commune passerait les comparaisons. Utiliser des exemples indépendants, des injections de faute et des traces privées de référence. Aucun moteur spécifique ou générateur tiers ne fait partie du produit.

## Réévaluation

Réexaminer à la première boucle réelle, au menu, au premier donjon et sur chaque famille de modification de code. Rejeter le chemin rapide dès la première divergence. Basculer vers l’interprétation seule si ses performances suffisent et que le second chemin alourdit la maintenance.

## Sources et expériences

[Décompilation EU](../research/DECOMPILATION.md), [générateurs inspectés](../research/RECOMPILATION.md), [services et repli](../architecture/GAME_EXECUTION.md), [mémoire](../architecture/MEMORY.md).

[EXP-0001](../experiments/EXP-0001-cartridge.md) · [EXP-0002](../experiments/EXP-0002-execution.md) · [EXP-0011](../experiments/EXP-0011-boundaries.md) · [EXP-0015](../experiments/EXP-0015-entry.md)
