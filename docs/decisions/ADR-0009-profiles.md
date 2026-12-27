# ADR-0009 · Valider un profil entier avant sa publication

**Accepted · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Une option de rendu, une aide de jeu et une règle de progression n’ont pas la même portée. Un import incomplet, une activation simultanée ou un profil lié à une partie ne doivent pas publier un état incohérent.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Booléens lus à chaque appel | Ajout local rapide | Règles dispersées et transitions difficiles à annuler |
| Préréglages figés | Peu de configurations à tester | Pas de personnalisation fine |
| Registre typé et valeur calculée | Contrôle des dépendances et coût réduit à la lecture | Maintien des versions et des combinaisons critiques |

## Décision et justification

Conserver un registre de descripteurs Rust. Valider le document entier, les droits de l’utilisateur, les contraintes et la frontière d’activation avant remplacement. Vanilla reste le témoin. Enhanced prépare des améliorations sans imposer de mod. Custom exprime des choix compatibles.

## Conséquences et risques

Chaque option a un identifiant stable. Le document généré décrit les dépendances, les effets, les coûts supposés et le moment d’application le plus proche. Un slot en cours interdit les transitions touchant son contenu ou ses règles. L’absence d’implémentation dans la version courante doit rester visible.

Les 2 809 couples ordonnés ne couvrent pas les interactions à trois facteurs ou davantage. Un champ accepté par le validateur n’établit aucun effet de jeu. Les essais de migration et de restauration restent indispensables.

## Réévaluation

Réexaminer à l’approche de la capacité du masque, lors d’un changement de format, d’un effet sur une sauvegarde ou d’une dépendance cyclique. Mesurer le chemin inactif avant tout branchement dans une boucle chaude.

## Sources et expériences

[Configuration](../architecture/CONFIGURATION.md), [registre](../architecture/FEATURE_FLAGS.md), [profils](../features/PROFILES.md).

[EXP-0016](../experiments/EXP-0016-options.md) · [EXP-0006](../experiments/EXP-0006-vfs.md) · [EXP-0003](../experiments/EXP-0003-saves.md)
