# ADR-0004 · Dissocier l’avancement invité et la présentation

**Accepted · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Une boucle attend une ligne vidéo au démarrage européen. La console peut présenter sur un ou deux écrans à des cadences différentes et perdre une fenêtre. L’ordre des effets doit rester reproductible malgré les interruptions et le sommeil.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Une simulation par image | Mise en œuvre courte | Le débit et les entrées changent selon la dalle |
| Pas de 1/60 s flottant | Programmation familière | Dérive face à la période nominale et perte des échéances internes |
| Crédit entier et événements ordonnés | Conserve les fractions, testable hors écran | Nécessite des échéances explicites et une gestion de la dette |

## Décision et justification

Accepter la séparation et la comptabilité entière. L’horloge actuelle alloue des trames nominales de 560 190 cycles pour 33 513 982 cycles par seconde. Elle ne postule aucun nombre de tours de jeu par trame. Les interactions de bus nécessiteront une granularité plus fine. La proposition en demi-cycles de bus reste à valider.

## Conséquences et risques

Un seul propriétaire avance le temps logique. Les entrées reçoivent un instant et un ordre. Les vues observent le dernier état publiable. Les pauses, les échéances de stockage et les confirmations utilisent le temps réel approprié. Réinitialiser la référence de temps après suspension.

Éviter de perdre le reliquat de calcul lors d’un changement de vitesse. Un ordre arbitraire entre événements de même date pourrait être reproductible et matériellement faux. Mesurer séparément la dette et le temps accompli.

## Réévaluation

Revoir la granularité et les priorités avec les traces ARM7/ARM9, les périodes vidéo, minuteurs et transferts. En cas de divergence, figer la promotion du chemin concerné et localiser le premier événement.

## Sources et expériences

[GBATEK](https://problemkaputt.de/gbatek.htm#dsvideostuff), [comptabilité temporelle](../architecture/TIME_MANAGEMENT.md), [simulation](../architecture/SIMULATION.md).

[EXP-0004](../experiments/EXP-0004-thor.md) · [EXP-0005](../experiments/EXP-0005-time.md) · [EXP-0011](../experiments/EXP-0011-boundaries.md) · [EXP-0015](../experiments/EXP-0015-entry.md)
