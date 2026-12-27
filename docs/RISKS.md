# Risques et décisions de repli

Les priorités expriment l’impact d’un échec. La probabilité reste inconnue faute de jeu intégré. Lever d’abord les risques qui empêchent d’obtenir une référence fiable.

| Priorité et risque | Indice d’échec et expérience suivante | Décision en cas d’écart |
|---|---|---|
| P0 · amorçage EU | Première lecture différente de la trace, attente sans échéance ou bit inventé. EXEC-004, TEST-002, EXEC-006. | Arrêter à la première donnée inconnue. Reprendre le contexte matériel, les deux processeurs et le bus. |
| P0 · invalidation ou ordre incorrect | Un transfert indirect atteint une ancienne génération ou une interruption rejoue un effet. MEM-003, TEST-003, EXEC-007. | Restreindre l’optimisation et revenir à la référence à une frontière avant effet. |
| P0 · perte de partie | Dernière copie absente, consommation de reprise incorrecte ou profil ambigu. SAVE-003 à SAVE-006, SLOT-003. | Conserver les générations, isoler la candidate et refuser l’activation ou l’export annoncé. |
| P0 · confidentialité et provenance | Fichier propriétaire, clé, diagnostic sensible ou moteur spécifique requis. TEST-001, LIC-002. | Suspendre la livraison et retirer la dépendance concernée. Examiner index, historique et paquet. |
| P0 · perte de surface ou cycle de vie | Attente circulaire, fuite ou rattrapage de veille. DISPLAY-003, THOR-002. | Suspendre la session, retirer la génération, réacquérir les ressources ou utiliser une seule sortie. |
| P1 · coût de l’interpréteur | Le premier donjon dépasse le [budget](performance/BUDGETS.md). PERF-003, EXEC-008. | Profiler sans trace détaillée. Compiler uniquement les chemins qualifiés et mesurer aussi la taille et la chauffe. |
| P1 · audio et accélération | Rupture à ×1, commandes retardées, divergence ou débit instable. FF-001, AUDIO-005, PERF-005. | Réduire le plafond, isoler la sortie et préserver tous les événements logiques. |
| P1 · profil modifié ou règle bloquante | Taille inattendue, nouvel appel, état impossible après restauration. SKY-001 à SKY-004, SAVE-008, RAND-001. | Refuser le contexte, conserver la base, modifier les règles uniquement dans un profil distinct vérifié. |
| P1 · rendu et ergonomie | Zone cachée révélée, texte tronqué, choix devenu inaccessible. GFX-006, UI-002, QA-002. | Revenir au cadrage et à la navigation d’origine. Faire valider les vues concernées. |
| P1 · énergie et mémoire | Échéances manquées, mémoire croissante ou état thermique critique. PERF-004, PERF-008. | Réduire surdessin, taille des caches, fréquence et effets. Mesurer de nouveau le parcours identique. |
| P1 · dérive de maintenance | Un changement casse une ancienne version ou la procédure de reprise. REL-002, QA-003, DOC-002. | Geler la promotion, garder la version vérifiée et décrire la migration ou le refus. |

Les identifiants renvoient à la [liste des preuves attendues](planning/BACKLOG.md). Une hypothèse réfutée entraîne aussi la révision de la [décision associée](TECHNICAL_DECISIONS.md).
