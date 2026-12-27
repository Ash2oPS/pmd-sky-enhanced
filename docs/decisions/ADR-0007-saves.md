# ADR-0007 · Conserver les octets natifs dans des générations de slot

**Accepted · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Une sauvegarde normale doit pouvoir repartir vers son émulateur d’origine. Un import, un défaut d’écriture ou une restauration ne doit jamais altérer la dernière copie valide. Les extensions de gameplay peuvent modifier le schéma interne.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Écraser un fichier en place | Peu d’espace requis | Dernière copie exposée aux erreurs |
| Réencoder tous les champs connus | Accès direct à la progression | Des bits ou extensions inconnus peuvent être perdus |
| Générations immuables et annexes distinctes | Conservation des données et restauration vérifiable | Coût en stockage, synchronisation et collecte différée |

## Décision et justification

Conserver l’image native et l’enveloppe reconnue dans un slot lié à un contexte validé. Préparer une génération temporaire dans le même parent, contrôler et publier sous verrou. Restaurer dans une nouvelle génération. Réserver les données de suivi à des annexes versionnées. Exclure les savestates.

## Conséquences et risques

Demander la sauvegarde à la logique du jeu. Revalider avant import, export, restauration et reprise. Les preuves obtenues couvrent des fichiers synthétiques bruts et DSV v0, des interruptions de processus et des échecs injectés. Les sommes de régions sont des diagnostics.

Le comportement d’un fournisseur Android peut différer du stockage privé. Un succès de renommage n’établit pas à lui seul la résistance à une panne physique. Toute identité nouvelle, illisible ou ambiguë doit empêcher une restauration automatique.

## Réévaluation

Avant usage réel, exiger un cycle WatermelonDS vers le jeu puis retour, essais avec copies, profil modifié et panne avant et après publication. Ajouter vérification des annexes, de la rétention et de la reprise avant nettoyage.

## Sources et expériences

[Formats et sources](../research/SAVE_FORMATS.md), [transport](../architecture/SAVES.md), [stockage et versions](../architecture/SAVE_SLOTS.md).

[EXP-0003](../experiments/EXP-0003-saves.md) · [EXP-0009](../experiments/EXP-0009-integrity.md)
