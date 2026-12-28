# Critères de passage et de fin de tâche

Sur le [parcours Windows](../experiments/M05-desktop.md), distinguer les fenêtres masquées, les contrôles de sauvegarde et l’égalité des échantillons sonores des essais physiques. Les mesures de la boucle de test ne qualifient ni la cadence de présentation réelle ni une sortie audio.

Pour le menu, [TEST-004](../experiments/M03-regression.md) distingue un événement déplacé, une divergence logique, une couleur et un changement du masque de texte. La référence est produite dans un fichier neuf. Un écart laisse la référence intacte.

La [fiche](backlog.json) fixe le résultat attendu, sa validation et les preuves à conserver. Les règles suivantes s’appliquent aux domaines touchés. Pour chaque essai, préciser le résultat, la cible, la version, les entrées, la commande, les limites et le premier écart. Un résultat négatif peut clore une expérience de comparaison. Il ne valide pas la fonction refusée.

## Niveau réellement atteint

| Niveau à renseigner séparément | Preuve minimale |
|---|---|
| Implémenté | Chemin de code, périmètre, refus explicites et possibilité de retour. Identifier tout prototype isolé. |
| Compilé | Profil, cible, outils, verrou et résultat du build. Préciser si l’on a produit un objet, un exécutable ou un APK. |
| Testé automatiquement | Commande, nombre de réussites, échecs et exclusions. Inclure un cas invalide ou une divergence provoquée pour le risque principal. |
| Validé sur PC | Exécution locale, origine synthétique ou privée, contrôle indépendant et mesure pertinente. |
| Validé sur Android | API, ABI, pages mémoire, mode shell ou application, pilote et capacités nécessaires. Indiquer les configurations non essayées. |
| Validé sur Thor | Modèle, version, paramètres, durée, répétitions et observations physiques. Un test en ligne de commande ne valide ni les fenêtres ni le tactile. |
| Validé en session prolongée | Parcours J13 sur la configuration annoncée avec états initial et final, dérive, interruptions, mémoire, énergie et chaleur. |

Noter explicitement « non exécuté » avec le motif ou « sans objet » avec la justification. Pour les conclusions, distinguer observation directe (`VERIFIED`), source publiée (`DOCUMENTED`), déduction (`INFERRED`), hypothèse à éprouver (`HYPOTHESIS`) et inconnue (`UNKNOWN`).

## Parcours utilisables par jalon

Les [scénarios J01 à J13](../performance/BENCHMARKS.md#scenarios-de-jeu) décrivent la charge complète. Avant disponibilité de toutes les fonctions, noter **partiel**, le point de départ, la dernière action vérifiée et les étapes reportées. Une action requise par le critère propre de la fiche ne peut pas être omise.

| Étape | Sous-parcours mesurable | Complément à rejouer |
|---|---|---|
| M00–M02 | M00 mesure les sondes seules. À partir de la boucle, J01 du lancement à deux trames sans sortie. Ajouter le témoin CPU quand il existe. | Première image, première commande, sélection de slot et incidents de reprise. |
| M03–M05 | J02 sur les commandes natives accessibles. J07 sur les transitions normales. J01 avec sauvegarde normale dès que possible. J04 et J05 sur les tours réellement accessibles. | J03 avec boutique après GAME-008. Rencontres denses après GAME-009. Attendre les raccourcis, vibrations et sauts de scène pour les variantes enrichies. |
| M06–M07 | J10 par capacité disponible, avec une puis deux sorties. J01 sur les slots et les échecs de publication. | Ajouter les changements de route audio et de contrôleur dès raccordement. Mesurer la cadence 120/60 seulement sur un mode établi. |
| M08–M09 | J09 commence par le débit et les états, puis les bascules et le son. J11 couvre les profils reconnus et les refus. | Tester chaque vitesse retenue en charge. Un rejeu synthétique à ×4 ne prouve pas cette vitesse sur Thor. |
| M10–M11 | J06 par effet qualifié. J08 commence par la navigation approuvée. Compléter avec zoom et tri après MAP-001 et INV-001. J12 par service disponible. | Refaire J07 avec passage et annulation. Comparer les interactions entre services et le coût de leur désactivation. |
| M12–M14 | PERF-008 reprend J01 à J13 sur la version gelée. Rejouer après correction les scénarios affectés et les essais de migration. | Toute exclusion doit être motivée et visible dans le périmètre annoncé. |

## Avant de passer à DONE

1. Suivre [TESTING](../TESTING.md). Tester le changement, les erreurs, les limites et le retour arrière. Vérifier le premier effet divergent, les données persistées et les reprises. Conserver les contre-exemples synthétiques des parseurs.
2. Comparer Vanilla, Enhanced et Custom si concernés. Vérifier activation, désactivation, conflits, profils de mods, données de suivi et sauvegarde native sur copies. Aucun savestate. Pour une interface, conserver la validation préalable puis comparer la réalisation à la maquette à même échelle.
3. Mesurer à travail égal selon les [budgets](../performance/BUDGETS.md) et les [règles de régression](../performance/REGRESSIONS.md). Séparer dette nominale et cycles réellement exécutés. Documenter les mesures indisponibles. Une perte de données ou une divergence inexpliquée bloque la promotion.
4. Mettre à jour la documentation, les résultats publics agrégés et les références `proofs`. Conserver les données personnelles et dérivées hors Git. Compléter la fiche avec le statut vérifié. Réserver `REVIEW` aux vérifications ouvertes et `BLOCKED` à un obstacle identifié.
5. Exécuter `cargo xtask plan --write` puis `cargo xtask plan`, `cargo xtask docs` et `cargo xtask validate`. Ajouter les contrôles de cible concernés. Vérifier les fichiers destinés au commit et les prochaines tâches avec `cargo xtask next`. Une fiche reste ouverte tant qu’une preuve exigée manque.

---

## TLDR

- Indiquer séparément ce qui compile, fonctionne sur PC, fonctionne sur appareil et tient dans la durée.
- Un essai partiel ne qualifie que les actions réalisées. Reprendre le parcours complet avant livraison.
- Une tâche terminée possède un résultat reproductible et une preuve accessible sans donnée privée.
