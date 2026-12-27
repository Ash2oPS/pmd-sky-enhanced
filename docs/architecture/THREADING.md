# Propriété, ordre et concurrence

## Constats et frontières

**VERIFIED.** Dans le [laboratoire Android](../../apps/android-lab/java/LabActivity.java), l’activité reçoit le temps et des fils distincts traitent les sorties. Le [pont Rust](../../apps/android-lab/src/lib.rs) conserve l’horloge et la sortie dans des données locales au fil. Les capacités et la soumission GPU partagées demandent une synchronisation. Le [récepteur de stockage](../../apps/android-lab/java/SaveProbeReceiver.java) entraîne un travail temporaire séparé. La [sonde audio](../../experiments/audio-probe) mesure des marqueurs sur deux fils. Aucun de ces essais ne prouve la stabilité d’une boucle de jeu réunie.

**Proposition.** Commencer par un ordre séquentiel des deux processeurs invités et de leurs services. Ne paralléliser que les travaux dont les résultats peuvent être publiés à un point déterminé. La mesure doit tenir compte des réveils, du transfert de données, des files et de l’attente du pilote.

## Propriétaires proposés

| Propriétaire | Travail autorisé | Pression ou erreur |
|---|---|---|
| Fil Android ou boucle PC | Événements de cycle de vie, acquisition de fenêtres, identifiants de périphérique et entrée physique | Aucun accès disque ni attente d’un prochain rendu. Garder un chemin prioritaire pour retrait, annulation et perte de focus. |
| Session | Un seul mutateur des processeurs, bus, horloge logique, RNG et ordre des faits | Avancer au plus jusqu’à la prochaine échéance observable. Restituer la main régulièrement même en accélération libre. Signaler toute absence de progrès. |
| Préparation de contenu | Paires lecture et décodage bornées par les budgets. Résultat immuable étiqueté par génération | Annuler ou jeter un résultat dépassé. Si la donnée est indispensable, attendre à la frontière prévue, sans altérer l’ordre logique. |
| Présentation | Dernière vue cohérente, buffers par génération et ressources GPU liées à la sortie | Possibilité de remplacer une vue en attente. Aucun abandon d’entrée, de fait ou de transaction. Comparer un soumetteur et plusieurs producteurs avant de stabiliser le modèle. |
| Sortie audio | Consommation d’une file de blocs préallouée. Horloge de la sortie et compteur de ruptures | Pas d’allocation, d’E/S, de journal détaillé ni de verrou potentiellement bloquant dans le rappel. Produire du silence en manque et compter les échantillons. |
| Stockage | Une transaction complète active par slot avec retour identifié. Verrou interprocessus dans [sky-saves](SAVE_SLOTS.md) | Suspendre la demande suivante à un point sûr si la file est occupée. Distinguer achèvement et publication incertaine. Ne jamais substituer une sauvegarde à une autre. |
| Diagnostic facultatif | Compteurs agrégés et trace locale bornée | Compter les pertes de diagnostic. Une trace incomplète interdit d’en déduire une égalité. L’arrêt de la collecte retire son travail des chemins chauds. |

## Changement de surface pendant une session

```mermaid
sequenceDiagram
    participant H as Hôte
    participant S as Session
    participant R as Sortie
    participant W as Stockage
    H->>R: Retrait de la génération g
    H->>S: Annuler les contacts de g
    R->>R: Interdire toute nouvelle acquisition
    R->>H: Libération confirmée de g
    alt Autre sortie utilisable
        S->>S: Continuer avec les rôles disponibles
    else Suspension complète
        H->>S: Arrêt du crédit et des commandes
        S->>W: Finir la transaction déjà acceptée
        W-->>S: Résultat identifié si le processus survit
    end
    H->>R: Nouvelle surface de génération h
    R-->>H: Prête ou repli explicite
    H->>S: Nouvelle origine de temps et routage valide
```

Le propriétaire de la surface invalide sa génération avant détachement. Conformément au [contrat Android](https://developer.android.com/reference/android/view/SurfaceHolder.Callback#surfaceDestroyed(android.view.SurfaceHolder)), le rendu ne doit plus utiliser la surface à la sortie de `surfaceDestroyed`. La barrière de retrait ne doit dépendre d’aucun événement attendu sur le fil qui la demande. Interdire les cycles où le rendu attend l’interface et l’interface attend le rendu. La fermeture ne dépend jamais d’un nouveau rappel de présentation.

## Conditions à vérifier

- À chaque transfert, préférer une valeur possédée ou une vue immuable dont le dernier lecteur contrôle la libération. Ne jamais passer de référence JNI locale ni de pointeur invité à un autre fil. Éviter les verrous imbriqués. Aucune attente d’E/S, de message ou de rappel externe avec un verrou de session détenu.
- Les entrées de mouvement peuvent se regrouper si le geste garde le même sens. Préserver les frontières d’appui et de relâchement. En cas de perte impossible à récupérer, arrêter le geste et tracer le défaut. La file de faits obligatoires applique une pression en amont et garde son ordre.
- Rejouer chaque ordre critique avec barrières contrôlées. Imposer retrait pendant acquisition, fin de commande pendant perte de focus, file pleine, écriture interrompue et résultat tardif d’une autre génération. Vérifier absence de doublon, accès après retrait, attente circulaire et fuite. Un délai de contrôle déclenche un diagnostic, jamais une validation implicite.
- Mesurer sur les deux hôtes le coût séquentiel, puis le coût parallèle sur la même charge. Comparer les queues de distribution, la mémoire résidente et la chauffe selon les [budgets](../performance/BUDGETS.md). Un gain moyen qui augmente les blocages à l’affichage ou change le rejeu invalide l’optimisation.

---

## TLDR

- Une session donne l’ordre des événements. Les deux écrans n’ont aucun droit d’avancer la simulation.
- Les présentations périmées peuvent être remplacées. Chaque commande, fait obligatoire ou sauvegarde doit recevoir un résultat déterminé.
