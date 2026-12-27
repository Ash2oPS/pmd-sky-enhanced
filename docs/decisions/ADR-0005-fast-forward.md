# ADR-0005 · Accélérer uniquement la simulation

**Proposed · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Une partie doit rester identique à entrées et instants invités égaux. Le joueur doit pouvoir relâcher la commande à tout instant. Le stockage, les confirmations, l’interface moderne et les limites thermiques exigent des délais réels.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Réduire arbitrairement les mises à jour | Gain apparent de débit | Perte d’effets et désynchronisation |
| Multiplier toutes les horloges | Commande simple | Délais dangereux et saturation audio |
| Multiplier le crédit invité et fusionner les vues | Ordre logique préservé et débit mesurable | Nécessite des limites par lot et une transition sonore maîtrisée |

## Décision et justification

Proposer ×1, ×1,5, ×2, ×3, ×4 et ×8 par crédit rationnel, puis un régime libre distinct seulement s’il reste contrôlable. Régler la vitesse demandée et mesurer séparément l’avancement effectif. Un retour à ×1 reprend la production sonore normale dans une nouvelle génération.

## Conséquences et risques

Les sept séquences synthétiques comparent les états à chaque étape. À l’avenir, rejouer depuis une origine native vérifiée, avec la même signature de contenu et les événements externes. Le support en maintien ou bascule n’est pas encore raccordé à une manette.

La sonde audio utilise des marqueurs. Le rejet des anciennes données laisse un trou possible. Conserver un plafond par profil et réduire la présentation uniquement entre états sans effet à reproduire. Prévoir retour à ×1 sur perte de focus.

## Réévaluation

Bloquer tout multiplicateur avec divergence de sauvegarde, d’IA, d’ordre ou d’événement. Mesurer le délai de relâchement, les craquements, la puissance et le débit à chaud sur les parcours J09 et J13 avant activation par défaut.

## Sources et expériences

[Étude des émulateurs](../research/FAST_FORWARD.md), [commande](../features/FAST_FORWARD.md), [rejeux](../architecture/REPLAYS.md), [sortie audio](../architecture/AUDIO.md).

[EXP-0005](../experiments/EXP-0005-time.md) · [EXP-0010](../experiments/EXP-0010-audio.md) · [EXP-0016](../experiments/EXP-0016-options.md)
