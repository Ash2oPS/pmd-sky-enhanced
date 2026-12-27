# Succès, complétion et statistiques par partie

**Cible fonctionnelle.** Le joueur peut savoir ce qu’il a accompli sur une partie précise, suivre un objectif et comparer ses tentatives avec ses propres résultats de même contexte. L’ensemble fonctionne hors ligne. Cette fonctionnalité est facultative et reste à implémenter. [Le contrat des événements et l’essai synthétique](../architecture/ACHIEVEMENTS.md) décrivent les preuves disponibles.

## Consulter sans révéler la suite

L’entrée depuis la sélection des parties ouvre la dernière génération confirmée du slot choisi. Depuis le menu de la session, montrer aussi les progrès en cours et distinguer ce qui reste à sauvegarder. Le retour rétablit le menu ou la partie d’origine avec le bon focus et la position de défilement. Aucun besoin d’ouvrir l’historique pour continuer à jouer.

- Donner la période couverte, la partie, le profil et les règles actives. Distinguer une première partie, un import partiel, un suivi suspendu, une annexe à récupérer et un objectif réellement incomplet.
- Permettre le filtrage par catégorie, état, progrès récent et objectif suivi. Pour un succès progressif, afficher la quantité mesurée, le seuil et la portée de l’effort. Séparer « sur cette tentative » et « au total ».
- Masquer titre, description, icône révélatrice, valeur cible et emplacement des objectifs secrets jusqu’à leur condition de révélation. Prévoir un masquage des totaux s’ils divulguent un épisode ou une zone. Une recherche, un filtre ou une notification ne doit pas révéler une entrée cachée.
- Donner aux notifications leurs propres options de visibilité, durée, emplacement, écran, son et vibration. Respecter les réglages globaux. Limiter les interruptions pendant un dialogue ou une accélération. En cas de rafale, afficher un résumé et garder le détail dans l’historique. Une notification désactivée n’interrompt pas la collecte.
- Permettre de désactiver séparément l’observation des succès et les statistiques facultatives lorsqu’elles ne dépendent pas l’une de l’autre. En cas de dépendance, montrer ce qui reste nécessaire ou sera suspendu. Conserver les données existantes et signaler les périodes non couvertes.

## Mesurer la complétion

**Règle proposée.** Pour une catégorie et une version de catalogue, établir l’ensemble `E` des identifiants distincts atteignables avec la configuration considérée. Établir l’ensemble `P` des preuves acquises dans la branche. La fraction est `|P ∩ E| / |E|`. Afficher aussi les deux nombres. Calculer le pourcentage à partir des entiers, sans arrondir une fraction incomplète à 100 %.

| Catégorie | Unité du dénominateur | Preuve qui compte une fois | Exclusions à justifier |
|---|---|---|---|
| Recrutements | Identité recrutable définie par le catalogue | Intégration confirmée au groupe persistant, même si le membre le quitte ensuite | Invités temporaires, formes non indépendantes, entrées techniques et recrutements impossibles dans ce profil |
| Rencontres | Identité dont une rencontre qualifiante est possible | Première rencontre effective reconnue par la simulation | Prévisualisation, illustration, apparition purement scénaristique si elle ne satisfait pas le critère annoncé |
| Donjons terminés | Donjon ou variante jouable avec objectif de fin distinct | Fin validée selon sa règle explicite | Étages de test, doublons techniques et variantes inaccessibles. Une défaite ou une sortie anticipée ne vaut pas victoire. |
| Objets découverts | Type d’objet identifiable disponible dans la configuration | Première découverte confirmée selon la règle publiée, par exemple identification effective | Références invalides, emplacements réservés, objets techniques ou non obtenables. Une pile compte une fois. |
| Jalons | Identifiant stable de progression éligible sur la branche | Transition confirmée ou état persistant suffisant pour la démontrer | Branches incompatibles avec une décision irréversible déjà prise et contenus exclus du profil |
| Succès | Objectif actif de la version de règles applicable | Première attribution attestée | Objectifs retirés ou rendus impossibles par la configuration. Les objectifs répétables alimentent des compteurs séparés. |

Une entrée future, verrouillée par la progression mais encore atteignable, reste éligible. Une entrée démontrée inaccessible est exclue avec une raison consultable sans spoiler. Une accessibilité inconnue n’est jamais assimilée silencieusement à une exclusion. Si une configuration empêche de déterminer le total, afficher un nombre confirmé et un total indéterminé. Un ensemble vide donne « sans objet ». Si la couverture des preuves est incomplète, qualifier la fraction de minimum observé.

Ne pas additionner des rencontres et des objets pour produire un pourcentage global ambigu. Un total des succès utilise l’union des identifiants d’objectifs admissibles, même lorsqu’un succès apparaît dans plusieurs filtres. Un changement de population après choix irréversible ou modification de règles conserve l’ancien résultat avec sa version et explique l’écart.

**Exemple synthétique.** Un catalogue contient six entrées. Deux sont inaccessibles par configuration. Une autre est atteignable plus tard. Deux identifiants éligibles ont été observés, dont un trois fois. Une preuve importée concerne l’une des deux entrées exclues. La complétion actuelle vaut **2 sur 4, soit 50 %**. Si la dernière entrée future devient inatteignable par choix irréversible, la nouvelle portée devient 2 sur 3 sans nouvelle attribution. Si son statut reste inconnu, afficher deux découvertes et un total indéterminé.

## Statistiques et records

| Mesure | Départ et fin | Cas à distinguer |
|---|---|---|
| Temps réel actif | Intervalles mesurés entre activation de la partie et pause, perte de focus, mise en veille ou fin de session | Le temps d’attente hors partie n’est pas ajouté au réveil. Suivre séparément les menus actifs si la définition du record les exclut. |
| Temps simulé | Somme des étapes effectivement avancées selon l’horloge de simulation | L’accélération augmente la vitesse de progression simulée. Elle ne multiplie ni le temps réel ni le nombre d’événements. |
| Temps par donjon | Ouverture d’une tentative identifiée jusqu’à sa clôture ou sa suspension | Reprendre la même tentative après sauvegarde native si sa continuité est prouvée. Préserver les segments réels et simulés. |
| Explorations, victoires et défaites | Une ouverture et au plus une conclusion par tentative | Distinguer réussite, défaite, abandon, interruption et résultat inconnu. Ne pas déduire une défaite d’un arrêt brutal. |
| Historique et records | Date connue de validation, identité de tentative et contexte de calcul | Meilleurs temps réels et simulés distincts, séries, records par donjon et défi. Conserver les valeurs brutes pour comparer sans erreur d’arrondi. |

L’historique permet de retrouver la date, la progression alors confirmée, la règle applicable, l’origine de la preuve et l’éventuelle filiation de la partie. Une date civile inconnue reste inconnue. La date d’import ne devient jamais la date d’obtention d’un succès. En cas d’égalité de record, conserver une attribution stable selon l’ordre des événements.

## Contexte des résultats

- **Présentation et confort.** Indiquer les aides pertinentes, comme un agrandissement révélant une zone, une commande simplifiée ou une accélération. Un changement de palette sans influence démontrée sur le défi conserve la même règle de comparaison.
- **Équilibrage et randomizer.** Séparer les records selon les règles de jeu, la version de génération et le résultat aléatoire effectif. Un contenu retiré par la configuration ne pénalise pas le total. La [validation du randomizer](MODDING.md) conditionne la population disponible.
- **Défis d’observation.** Une condition telle que finir sans utiliser une famille d’objets observe chaque utilisation qualifiante pendant une tentative définie. Une période sans collecte rend cette tentative non vérifiable.
- **Règles contraignantes.** Une interdiction effective d’action ou une règle de recrutement agit sur la simulation dans un profil distinct. Le suivi facultatif peut être désactivé sans supprimer la règle active ni modifier le fichier natif.

## Reprise et critères de non-régression

| Parcours à tester | Résultat requis |
|---|---|
| Création hors ligne puis fermeture et réouverture | Aucun appel réseau, mêmes objectifs et mêmes progrès confirmés, même historique, aucune seconde notification d’une ancienne attribution. |
| Import sans annexes | Reconstruire seulement les faits établis par les champs validés. Une équipe actuelle ne donne ni tous les anciens recrutements, ni le nombre de défaites, ni les conditions d’un record. |
| Duplication puis progression indépendante | Conserver les faits hérités avec leur origine. Une nouvelle attribution dans la copie ne modifie aucun compteur de la source. |
| Restauration ou fermeture pendant l’écriture | Les données modernes et natives reprennent à la même génération. Ne jamais réunir les récompenses de deux branches incompatibles. |
| Migration des définitions et changement de mods | Préserver l’ancien contexte, expliquer la variation du total et tester les preuves admises par la nouvelle version. Une règle inconnue reste non évaluée. |
| Désactivation puis réactivation | Les intervalles non observés sont visibles. Aucune invention d’événements intermédiaires. Le jeu reste utilisable même en cas d’annexe indisponible. |
| Rejeu technique, accélération, écran détaché et veille | Même séquence de faits métier à entrées égales. Aucune attribution dans le slot actif pendant un rejeu de diagnostic. Les notifications peuvent varier sans modifier la partie. |
| Spoilers, langue et liste longue | Aucun texte caché dans les notifications, la recherche ou l’accessibilité. Conserver navigation et focus avec une liste défilante et des libellés français longs. |
| Population vide, inconnue, doublon ou élément retiré | Respecter les fractions ci-dessus, éviter division par zéro, doublons et faux 100 %. |

La validation finale exige aussi un comparatif du coût CPU, des allocations, de la taille des annexes et de la latence de sauvegarde avec et sans suivi sur PC et Thor. Aucun comportement en jeu n’est encore revendiqué.
