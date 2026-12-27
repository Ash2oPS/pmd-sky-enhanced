# Profils et personnalisation

Un profil décrit comment jouer. Un slot contient une progression. L’identité de la configuration de jeu attachée au slot protège la compatibilité des données. Deux personnes peuvent partager un réglage graphique sans partager une partie.

| Profil | Départ et limites | Exemple de contrôle |
|---|---|---|
| Vanilla | Fidélité d’origine et aucun module facultatif. L’exécution correcte, les protections de données, la disposition d’origine et le français restent accessibles. | Charger sans pack, sans suivi ni raccourci. Retour à ×1. Le stockage conserve son historique. |
| Enhanced | Choix fixes du [registre](../architecture/FEATURE_FLAGS.md), sans mod de contenu, randomizer ou changement d’équilibrage. | Comparer les règles et les sauvegardes natives avec Vanilla pour les mêmes actions. Une amélioration indisponible doit être signalée. |
| Custom | Base vide de fonctions facultatives, puis sélection explicite. Une personnalisation d’Enhanced doit copier la liste effective dans un nouveau profil Custom. | Activer une seule aide, la désactiver, vérifier le retour aux commandes habituelles. Refuser un conflit ou une règle incompatible avec le slot. |

## Paramètres matériels envisagés

| Politique | Présentation et effets | Accélération et reprise |
|---|---|---|
| Économie | Viser 60 sur interaction, réduire les vues statiques et désactiver les effets coûteux. L’écran auxiliaire suit les modifications utiles. | Plafond initial ×1,5, réévalué en cas de chauffe. |
| Équilibré | Référence à 60, résolution et effets dans les [budgets](../performance/BUDGETS.md). | Plafond initial ×2. |
| Performances | 120 uniquement sur sortie vérifiée, avec retour stable à 60. | Essayer ×4 et ×8 sous instrumentation avant autorisation prolongée. |
| Personnalisé | Fréquence, résolution, cadence de l’interface, effets, disposition et plafond explicites. | Afficher la demande et la vitesse obtenue séparément. |

**HYPOTHESIS.** Ces politiques ne sont pas disponibles dans le jeu. Chacune doit suspendre le travail inutile en arrière-plan, préserver les délais réels de confirmation et les écritures, puis reprendre sans dette de veille. L’application n’impose aucune modification permanente au système.

## Tests attendus

- Prévisualiser une présentation temporaire et revenir automatiquement à la dernière vue utilisable si elle n’est pas confirmée en temps réel.
- Importer un réglage sur une machine avec un écran absent. Préserver la préférence et choisir une disposition utilisable. Ne pas modifier le contenu du slot.
- Tester affichage simple, deux sorties, inversion, langue française, accessibilité et manette déconnectée. Mesurer l’option active, désactivée et absente du chemin critique.
- Pour toute modification de règles, afficher l’effet sur la progression et les succès avant une nouvelle partie. Un conflit non résolu laisse la configuration antérieure active. Le [validateur](../architecture/CONFIGURATION.md) empêche déjà une transition directe sur un slot lié.
