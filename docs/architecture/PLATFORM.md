# Hôtes Android et bureau

Le [banc JNI de reprise](../experiments/M06-jni-resume.md) traverse le même contrat Java et Rust dans trois processus Windows. Le premier publie une partie et les suivants relisent la même génération. Chaque ancien identifiant est refusé à la fermeture de sa session. Ces essais ne mesurent pas les pilotes de la Thor.

La [Preview 0.3.8](../experiments/M06-preview.md) conserve le paquet et la clé des Preview 0.3.5 à 0.3.7. La Thor conserve le lecteur principal et la nouvelle installation dans des espaces de stockage séparés. Contrôler le nom de version, le code, la signature et les données de l’application avant une mise à jour.

La [comparaison Android sur hôte](../experiments/M06-displays-host.md) vérifie que les demandes de présentation et les pertes de panneau ne modifient pas les trames invitées. Le sélecteur d’écran et les contacts sont exercés sous Android simulé, le chemin JNI sur Windows. Les fréquences réelles restent à mesurer.

L’[admission Android](../experiments/M06-import.md) vérifie la cartouche avant de publier le répertoire de données privé. Une paire existante à la racine reste prioritaire et les slots restent à leur emplacement. Le service peut être testé sur JVM sans ouvrir de partie. Le sélecteur visuel et son cycle de vie nécessitent une validation distincte.

Le [lecteur Windows](../experiments/M03-displays.md) possède ses fenêtres, le minuteur local et les [commandes](../experiments/M03-input.md) sur le fil de la session. Un [second fil](../experiments/M03-route.md) possède seul le périphérique sonore. Le cœur ne reçoit que le masque de boutons et le contact résolus à l’échéance invitée.

**Architecture proposée.** La plateforme transforme les événements du système en messages Rust et exécute les demandes de services. Elle possède les fenêtres, les autorisations et les ressources du système. Une session de jeu appartient au cœur, indépendamment de la durée de vie de l’activité Android ou de la fenêtre PC.

## Périmètre vérifié

| Élément local | Rôle observé | Limite |
|---|---|---|
| [Manifeste du laboratoire](../../apps/android-lab/AndroidManifest.xml) | Une activité et un récepteur réservés aux appelants disposant de `android.permission.DUMP`, orientation paysage, minimum API 26, cible 36, Vulkan requis. Sauvegarde système désactivée. | Ce paquet de test se ferme automatiquement. Il ne contient pas la partie, l’import, la navigation ou les services attendus du produit. Ces niveaux d’API ne fixent pas à eux seuls le support futur. |
| [Stockage privé](../experiments/EXP-0021-sandbox.md) | Java obtient le répertoire privé et exécute la sonde Rust sur un fil distinct, sans fenêtre. | Aucun accès aux documents partagés. Aucun slot joueur. |
| [Assemblage](../../tools/android/build.ps1) | Compile la bibliothèque ARM64 et Java, produit le DEX, assemble, aligne et signe localement. Vérifie les segments ELF, l’ABI, les permissions et la liste des fichiers du paquet. | Le contrôle d’alignement ne remplace pas un démarrage sur un noyau à pages de 16 Kio. La clé du laboratoire n’est pas une clé de livraison. |
| [Hôte](../../apps/android-lab/java/LabActivity.java) et [pont natif](../../apps/android-lab/src/lib.rs) | Java appelle les services Android et passe les fenêtres au rendu. L’horloge de démonstration appartient au thread d’activité, les sorties à leurs propres fils. | Une recréation de l’activité peut réinitialiser cette horloge. La récupération d’une session vivante et d’un slot après mort du processus reste à construire. |
| [Banc de temps](../experiments/EXP-0005-time.md) et [sonde GPU](../experiments/EXP-0007-gpu.md) | Les mêmes calculs Rust et la même mire hors écran s’exécutent sur Windows et Android. | Aucun de ces résultats ne garantit la compatibilité des fenêtres, du focus ou du stockage sur un autre système. |

Java est limité à la partie qui reçoit directement les événements du cadre Android. L’[audit de plateforme](../research/ANDROID.md) compare GameActivity, NativeActivity, une seconde activité et cet hôte standard. Une nouvelle dépendance native doit résoudre une difficulté observée. Le code portable conserve ses tests sans JVM ni GPU.

## Services et dépendances

Les noms suivants décrivent un contrat à introduire au premier appelant réel. Les garder dans l’application tant que la séparation en bibliothèque n’apporte pas un deuxième utilisateur ou une frontière de sûreté.

- `HostFacts` annonce les capacités présentes et leurs limites. Réévaluer affichages, fréquences, contrôleurs et périphérique audio à la reprise. Distinguer une fonction non disponible, un refus temporaire et un service défaillant.
- `HostEvent` porte la génération de l’hôte, un numéro d’ordre, la date monotone et l’événement. Les messages récurrents de taille ou de fréquence peuvent être remplacés par leur dernière valeur. Une annulation et un retrait de surface ont une voie prioritaire. Ils ne peuvent rester bloqués derrière une file de chargements.
- `HostRequest` retourne par un identifiant unique un résultat borné ou une erreur structurée. Les accès au sélecteur de documents, au focus audio et aux fenêtres passent par le fil imposé par Android. Une réponse d’une ancienne fenêtre ne doit rouvrir ni un dialogue ni une source de données. Le résultat d’une écriture déjà lancée appartient au service de stockage de la session.
- La [frontière FFI](FFI.md) contient JNI, les références globales justifiées et la prise de possession des handles. Ne conserver ni référence locale ni `JNIEnv` après l’appel. Traiter les exceptions Java et statuts natifs avant de poursuivre. Une panique interceptée invalide le service concerné. Le code de reprise ne réutilise pas un état partiellement modifié.

Les délais de confirmation, l’attente des écritures, l’état de l’hôte et l’interface moderne suivent le temps réel. Seul l’[ordonnanceur](TIME_MANAGEMENT.md) transforme un intervalle actif en temps du jeu. L’heure civile, si elle affecte la partie, devient une donnée externe explicite enregistrée pour le rejeu.

## Cycle de vie

Ne pas déduire l’état de la session d’un unique booléen de focus. Suivre séparément activité visible, droit d’interaction, disponibilité des [sorties](DISPLAYS.md), focus [audio](AUDIO.md) et identité de la session.

```mermaid
stateDiagram-v2
    [*] --> Dormant
    Dormant --> Bound: Hôte rattaché
    Bound --> Running: Session et sortie prêtes
    Running --> Interrupted: Interaction externe
    Interrupted --> Running: Retour autorisé
    Running --> Suspended: Dernière fenêtre masquée
    Interrupted --> Suspended: Veille ou arrêt
    Suspended --> Bound: Reprise ou nouvel hôte
    Bound --> Dormant: Fin de session
    Running --> Dormant: Fermeture contrôlée
    Suspended --> Dormant: Session libérée
```

La perte d’un processus peut survenir dans tout état sans transition finale. Le retour après cet événement suit le démarrage à froid.

| Signal | Réponse requise |
|---|---|
| Création ou changement de configuration | Attribuer une génération au nouvel hôte. Rattacher la session existante si son identité reste valable. Recalculer tailles, langue, marges et cartographie tactile. Ignorer les demandes tardives de l’ancien hôte. |
| Déplacement interne du focus | Transférer la destination des [commandes](INPUT.md), annuler les contacts devenus invalides. Garder une seule simulation active. |
| Volet système, sélecteur de fichier, perte d’interaction externe | Réinitialiser les maintiens et l’accélération, suspendre les décisions du joueur. Conserver le contexte d’une confirmation sans la valider. Les opérations de sauvegarde déjà acceptées suivent leur propre transaction. |
| Arrière-plan, capot fermé ou veille | Arrêter l’accumulation de temps logique, la production graphique et l’audio. Retirer les écouteurs non indispensables. Relâcher les ressources d’affichage dans l’ordre requis. À la reprise, réinitialiser l’ancre temporelle sans simuler la durée d’absence. |
| [Pression mémoire](https://developer.android.com/reference/android/content/ComponentCallbacks2) | À interface cachée, libérer les grandes ressources d’affichage inutilisées. En arrière-plan, évincer davantage de caches reconstructibles. Traiter les niveaux par ordre décroissant de gravité et seuil, sans attendre une notification pour respecter les plafonds. |
| Perte du processus | [Android peut supprimer le processus](https://developer.android.com/guide/components/activities/process-lifecycle) sans ultime sauvegarde. Relire le dernier [slot validé](SAVE_SLOTS.md), vérifier le profil et proposer la récupération disponible. Ne jamais fabriquer de point de reprise à partir de la mémoire perdue. |

**Risque de blocage.** Le laboratoire attend l’acquittement du retrait sur le thread d’interface. Le délai dépend notamment du travail GPU et du partage entre panneaux. Une telle attente peut rendre [l’application non réactive](https://developer.android.com/topic/performance/anrs/keep-your-app-responsive). Pour la suite, arrêter les acquisitions en amont et supprimer toute dépendance du rendu envers un aller-retour sur le thread d’interface. Instrumenter le pire délai par surface. L’expiration d’une minuterie ne permet jamais de rendre la main à `surfaceDestroyed` en laissant un accès actif.

## Stockage et livraison

Le [sélecteur de documents](../research/ANDROID.md) fournit une URI. Importer localement depuis un flux borné et validé, en gérant refus, troncature et permission révoquée. Le [VFS](VIRTUAL_FILESYSTEM.md) ne reçoit qu’une source stable en lecture seule. La sélection des ressources personnelles reste extérieure au paquet. Prévoir un export local explicite des données autorisées, avec vérification et compte rendu des erreurs avant de conseiller une désinstallation.

Le paquet de distribution doit fonctionner sans réseau après import. Auditer manifeste, composants exportés, droits, bibliothèques liées, règles de transfert et contenu effectif. Écarter sondes, enregistrement de traces privées, clés de test et fonctions de lancement diagnostique. Vérifier la réinstallation d’une mise à jour par la même identité, en conservant les données. Isoler les variantes qui nécessitent profilage ou débogage. Les commandes reproductibles figurent dans [BUILD](../BUILD.md).

## Portabilité et essais d’acceptation

- **Windows x64.** Hôte de développement prioritaire. Éprouver le mode à deux fenêtres et le mode composite au même débit de simulation. Injecter retrait d’écran, changement de DPI, raccourcis clavier, manette et fermeture d’une fenêtre durant une écriture.
- **Android ARM64.** Vérifier [la Thor](../experiments/EXP-0004-thor.md) et les limites de version séparément. Sur Android 15 et suivants, tester les [barres superposées au contenu](https://developer.android.com/develop/ui/views/layout/edge-to-edge) avec la cible actuelle. Le plein écran ne garantit pas une zone entièrement utilisable. Inclure rotation, redimensionnement, seconde sortie absente, rappels en ordre inverse et perte du processus.
- **Linux et WSL2.** Réutiliser les tests Rust et les traces, puis qualifier les fenêtres et la persistance sur Linux natif. WSL2 sert aux essais d’outils et d’intégration. Les pilotes virtualisés, le montage de fichiers Windows et le transfert USB modifient les conditions. Consigner ce contexte et conserver les résultats séparés.

**Conditions de passage.** Une seule session après cent cycles de rattachement synthétiques, aucune entrée collée, aucun accès après retrait, aucun rattrapage de veille, aucune perte du dernier slot valide lors d’une interruption et absence de fuite croissante sur les cycles physiques mesurés. Ces critères restent à démontrer au-delà du laboratoire.

---

## TLDR

- L’activité Android et les fenêtres PC hébergent la même logique Rust. Une recréation de fenêtre ne doit pas créer une partie supplémentaire.
- Une interruption suspend le jeu sans interrompre une transaction acceptée. Une perte du processus exige un retour au dernier slot valide.
- Le paquet de laboratoire sert au diagnostic. La livraison hors ligne et les essais de récupération restent des étapes distinctes.
