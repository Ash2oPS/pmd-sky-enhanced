# ADR-0008 · Garder les services Android hors du cœur

**Accepted · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Le développement se fait sous Windows et les mesures décisives sur un appareil Android ARM64 à deux panneaux. Le laboratoire doit pouvoir fonctionner sans ROM, sans réseau et sans modifier les données d’une autre application.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Activity Java, Presentation et JNI réduite | Accès direct au cycle de vie des fenêtres et aux événements | Deux langages et règles de libération des handles |
| NativeActivity ou GameActivity | Boucle native pratique pour une fenêtre | Gestion supplémentaire de la seconde sortie et du stockage |
| Fenêtre démarrée dans une seconde activité | Tâches et interaction indépendantes | Focus, synchronisation et cycle de vie plus complexes |

## Décision et justification

Partager le cœur sans dépendance Android. Utiliser une activité Java minimale pour la sonde, la seconde fenêtre étant une Presentation créée sur un affichage valide. Garder la simulation sur un seul propriétaire, avec une file de rendu par surface. L’APK de validation reste distinct du futur APK joueur.

## Conséquences et risques

Le build rassemble les éléments autorisés, contrôle les segments ELF et le ZIP à 16 Kio, la signature, l’identité et les permissions. La sonde révisée exige que l’appelant possède `android.permission.DUMP`. La sonde elle-même ne demande pas cette permission. La clé de test demeure privée et remplaçable localement avant la première installation.

La destruction attend le rendu. Un blocage du pilote rendrait ce choix dangereux. L’APK actuel sans lanceur ne peut servir à la livraison. Le stockage privé, le sélecteur de documents, le retour de veille prolongé et le cas d’un noyau 16 Kio nécessitent d’autres essais.

## Réévaluation

Tester perte de périphérique et de surface, fenêtres inversées, écran unique, saisie simultanée et coût des rappels. Revoir l’hôte si ces scénarios imposent une seconde activité. Préparer séparément la signature de publication et exclure tout point d’entrée de diagnostic du produit.

## Sources et expériences

[Plateforme](../architecture/PLATFORM.md), [analyse Android](../research/ANDROID.md), [permission de l’appelant](https://developer.android.com/guide/topics/manifest/activity-element#prmsn), [pages mémoire](https://developer.android.com/guide/practices/page-sizes).

[EXP-0004](../experiments/EXP-0004-thor.md) · [EXP-0007](../experiments/EXP-0007-gpu.md) · [EXP-0013](../experiments/EXP-0013-input.md)
