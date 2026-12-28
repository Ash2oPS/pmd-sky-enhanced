# Budgets de performance sur Thor Base

La [première campagne J01](../experiments/M02-startup-cost.md) mesure la lecture, la vérification, la construction et le coût de cinq trames sur PC. Une boucle initialisée ne suffit pas à valider le délai jusqu’à la première commande acceptée.

**Priorité.** Tenir une présentation régulière à 60 Hz en charge soutenue, sans modifier la logique ni compromettre les données. Le mode 120 Hz reste facultatif. Les échéances de 16,67 et 8,33 ms viennent des objectifs du projet. Les répartitions et seuils internes ci-dessous sont des **hypothèses de travail** pour le premier parcours jouable. Aucun plafond de cette page ne vaut autorisation de supprimer une étape logique, un contrôle de compatibilité ou une écriture durable.

## Cadences

| Régime demandé | Échéance par sortie active | Condition d’évaluation |
|---|---|---|
| Référence 60/60 | 16,667 ms en haut et en bas | Tester les deux vues animées, puis une carte statique et enfin la disparition du second panneau. |
| Candidat 120/60 | 8,333 ms en haut, 16,667 ms en bas | Tester une échéance haute seule puis une échéance où les deux vues se mettent à jour ensemble. Exiger un bénéfice visible ou de latence et une tenue thermique acceptable. |
| Vue au repos | Sur changement, ou plafond réduit si le contenu reste animé | Une interaction invalide la vue immédiatement. Viser une présentation à la prochaine échéance possible. Exclure les périodes sans demande du décompte des échéances manquées. |
| Suspension | Aucune présentation ou progression logique en arrière-plan suspendu | Arrêter les réveils périodiques inutiles. Ne jamais rattraper la durée de veille. Vérifier la libération des anciennes surfaces. |

Utiliser les périodes exactes `1 / fréquence` pour mesurer. Les valeurs affichées sont arrondies. Une préférence envoyée à Android peut être refusée. Consigner fréquence demandée, mode signalé, cadence de soumission et cadence physique prouvée séparément selon le [protocole des deux écrans](PROFILING.md#deux-ecrans). Les essais disponibles figurent dans [EXP-0004](../experiments/EXP-0004-thor.md).

Le [modèle de temps](../research/FAST_FORWARD.md) avance nominalement à environ 59,8261 trames DS/s. À 60 présentations/s, montrer deux fois le dernier état peut être normal. L’animation d’origine, le temps simulé et la présentation ne partagent pas nécessairement la même fréquence. La vitesse effective est le nombre de cycles logiques exécutés divisé par `33 513 982 × secondes actives` dans ce modèle. Mesurer aussi la dette en cycles, le temps suspendu et les changements de consigne. Si la durée des trames varie, le compte de cycles prime.

**Accélération.** À ×2, ×4 et ×8, une trame nominale doit coûter en moyenne moins de 8,36, 4,18 et 2,09 ms, respectivement, tous travaux obligatoires compris. Un objectif de 4 ms de simulation à ×1 laisse donc ×8 ouvert. [EXP-0005](../experiments/EXP-0005-time.md) vérifie un calendrier synthétique. Le multiplicateur demandé ne devient une capacité soutenue qu’après mesure de la progression effective en charge.

<a id="temps-par-systeme"></a>
## Temps par système

**Proposition pour les scènes animées à ×1.** Déclencher une analyse si le P95 d’un poste dépasse son enveloppe par unité de travail. Comparer ensuite les intervalles réels, leurs extrêmes et les files d’attente. Une somme de percentiles ne donne pas le percentile du chemin complet.

| Poste | Référence 60/60 | Essai 120/60 | Unité et justification |
|---|---:|---:|---|
| Simulation, bus, vidéo et son observables par le programme | 4,00 ms | 4,00 ms | Par trame logique nominale, y compris les appels FFI. Environ un quart du temps nominal à ×1. Les interruptions et les effets visibles doivent rester ordonnés. |
| Entrées, publication de l’état visible et notifications de jeu | 0,50 ms | 0,35 ms | Par échéance de présentation. Les événements irréversibles restent dans la simulation. Les vues reçoivent un état cohérent. |
| Interface, texte, carte et navigation | 1,00 ms | 0,60 ms | Pour les deux vues à mettre à jour. Réutiliser la mise en page et les glyphes inchangés. |
| Ressources prêtes à publier, transferts préparés | 0,30 ms | 0,20 ms | Temps sur la voie critique. Décodage, montage et préchargement s’effectuent en amont. |
| Préparation CPU du rendu jusqu’à la soumission | 2,00 ms | 1,25 ms | Pour les sorties dues ensemble. Isoler attente d’acquisition, contention, encodage, appels au pilote et retour de présentation. |
| Indicateurs visibles | 0,20 ms | 0,10 ms | Affichage et collecte additionnels. Une fois masqués, aucun réveil, passage GPU ou collecte coûteuse propre à ces indicateurs. |
| Travail GPU des vues dues ensemble | 4,00 ms | 2,50 ms | Temps GPU des passes, transferts pertinents inclus si mesurables. Ventiler principal, secondaire, composition et effets. |

Le scénario conservateur à 60 Hz consacre 4 ms à la simulation, 4 ms aux autres postes CPU et 4 ms au GPU s’ils se succèdent. Il reste environ **4,67 ms** pour réveils, acquisitions, variabilité et synchronisation. Les travaux qui se recouvrent ne se comptent pas deux fois dans le délai mesuré. Les captures doivent établir ce qui se trouve réellement sur ce chemin.

À 120/60, les autres postes CPU totalisent 2,50 ms et le GPU 2,50 ms. Ajouter 4 ms de simulation en série donnerait **9 ms**, au-delà de 8,33 ms. Évaluer ce mode avec simulation découplée, états publiés et réutilisation de la vue secondaire. Mesurer le retard de l’état présenté. Revenir à 60 si l’augmentation de cadence allonge la file ou empêche la progression normale.

**Repères expérimentaux.** [EXP-0002](../experiments/EXP-0002-execution.md) favorise des lots sur quatre blocs simples. [EXP-0011](../experiments/EXP-0011-boundaries.md) montre un surcoût avec interruptions et traces. Les deux doivent rester des témoins distincts. [EXP-0007](../experiments/EXP-0007-gpu.md) mesure sur Thor environ 0,18 ms de GPU avec deux appels contre 2,14 ms avec 4 096 pour la même mire hors écran. La préparation CPU jusqu’à la soumission passe d’environ 0,88 à 6,68 ms dans ce protocole avec relecture. Le regroupement des appels mérite donc un budget explicite et un contrôle de l’ordre des transparences. Aucune durée du tableau n’est prouvée pour une scène de jeu par ces sondes.

### Travaux indépendants de la présentation

| Service | Budget initial à éprouver | Ce qui motive le choix |
|---|---|---|
| Sortie audio | P99 du travail du rappel inférieur à la moitié de `trames demandées / fréquence obtenue`. Aucune rupture en régime stable. Suivre la taille de file et la latence séparément. | La seconde moitié laisse une marge de planification. [EXP-0010](../experiments/EXP-0010-audio.md) révèle des places manquantes à la bascule même sans dette résiduelle. Le retour audible reste à qualifier. |
| Sauvegarde | Aucune écriture durable sur la voie critique. Viser un signal de progression dès l’acceptation et une confirmation vérifiée en moins de 100 ms au P95 sur un slot brut local en conditions normales. | [EXP-0003](../experiments/EXP-0003-saves.md) mesure environ 14 ms de médiane dans le shell de la Thor. [EXP-0021](../experiments/EXP-0021-sandbox.md) relève environ 17 ms dans le dossier privé de l’application. Les 100 ms laissent six périodes vidéo pour la file et le stockage. Un dépassement n’est jamais un délai d’abandon d’une transaction. |
| Premier écran interactif | Premier objectif sur Thor de 3 s après démarrage à froid du processus, 1 s à chaud. Séparer premier import, vérification de profil, création GPU et première interaction acceptée. | Hypothèses pour organiser le travail. La création du périphérique seule prend déjà de l’ordre de 100 ms dans [EXP-0007](../experiments/EXP-0007-gpu.md). Chronométrer aussi le premier pixel et la première commande utile. |
| Transition de scène | Aucune compilation de pipeline imprévue dans une scène interactive. Viser moins de 250 ms de travail non masqué ajouté à une transition d’origine, hors durée narrative obligatoire. | Le remontage maximal synthétique de [EXP-0014](../experiments/EXP-0014-vfs-scale.md) dépasse 120 ms sur Thor. Éviter de refaire ce travail à chaque étage. Comparer préparation à froid et préchargement. |

<a id="memoire"></a>
## Mémoire

**Enveloppes de conception.** Les valeurs en Mio (1 048 576 octets) sont des points de revue à mesurer, sans prétendre connaître la mémoire que le système accordera. Ne pas additionner RSS, PSS, estimations d’objets CPU et compteurs de pilote. Ils peuvent décrire les mêmes pages. Le relevé du processus complet reste indispensable.

| Poste suivi | Premier point de revue | Action avant de l’augmenter |
|---|---:|---|
| État de la machine, registres annexes et événements actifs | 16 Mio | Distinguer les [4 900 Kio de zones recensées](../architecture/MEMORY.md), miroirs, tables et coûts de suivi. Éviter les duplications par vue. |
| Tables de décodage et code dérivé en mémoire | 32 Mio | Mesurer entrées vivantes et invalidations par module. [EXP-0008](../experiments/EXP-0008-scale.md) mesure des objets de compilation, pas leur résidence en session. |
| Inventaire et index du VFS, hors contenu décodé | 16 Mio en cas courant, 96 Mio transitoires pour le cas limite synthétique | [EXP-0014](../experiments/EXP-0014-vfs-scale.md) relève une hausse de RSS d’environ 10,4 Mio pour 8 728 noms longs et 76,78 Mio pour 65 536, avec deux vues. Les enveloppes laissent une réserve. Vérifier les sommes de tailles avant allocation et préférer un index partagé. |
| Ressources décodées CPU | 64 Mio en scène, 96 Mio pendant échange | Distinguer données en lecture seule, caches reconstruisibles et doublons de génération. Mesurer les pics de décodage et évincer le contenu non référencé. |
| Cibles d’affichage et de composition | 64 Mio estimés | Le [calcul RGBA8](../research/RENDERING.md) donne 39,06 Mio pour trois paires d’images complètes. Une autre paire ajoute environ 13,02 Mio. Confirmer les formats, allocations internes et usages réels. |
| Atlas et textures de remplacement | 64 Mio de ressources demandées au GPU en régime établi | Mesurer niveaux de détail, bordures et remplacements simultanés. Suspendre un effet facultatif trop coûteux avant la publication de la nouvelle scène. |
| Tampons temporaires de transfert | 8 Mio pour les opérations ordinaires | Réutiliser les zones en respectant les commandes en vol. Fractionner les chargements importants. Les transferts exceptionnels se mesurent à part. |

Dans le VFS, `MountBudget` limite déjà le programme de laboratoire à 16 Mio de noms et 131 072 déclarations cumulées par empilement, en plus du plafond de données fourni. Ce contrôle d’admission porte sur les entrées. Le coût résident des vues admises reste à mesurer séparément. Après ce contrôle, le cas limite valide d’[EXP-0014](../experiments/EXP-0014-vfs-scale.md) prend encore 127,010 ms sur la Thor en médiane.

En régime stable, viser **zéro allocation évitable par trame** dans la simulation, la préparation des lots et le rappel audio de l’application. Compter allocations, libérations et octets par boucle avec un build instrumenté. Les traces et files de diagnostic doivent avoir une capacité explicite et signaler les pertes. Mesurer un plateau après échauffement, puis répéter les mêmes cycles de scène, de montage et de retrait de fenêtre. La dernière lecture d’un processus isolé ne démontre ni une fuite ni son absence.

<a id="energie"></a>
## Énergie

Les profils énergétiques règlent la présentation et la charge facultative. Ils sont indépendants des profils Vanilla, Enhanced et Custom. Conserver une commande logique identique et comparer sur le même trajet.

- **Économie.** Essayer un plafond de 60 en jeu, 30 pendant les animations lentes de l’interface et mise à jour sur changement des contenus statiques. Réduire les passes et le plafond d’accélération selon les mesures.
- **Équilibré.** Commencer par 60/60, réduire les réveils du second panneau statique, puis restaurer la cadence dès l’interaction.
- **Performances.** Essayer 120/60 sur les scènes admissibles. Revenir au profil équilibré si le délai de commande, les saccades, le débit logique ou la chauffe se dégradent.
- **Personnalisé.** Enregistrer les plafonds, la fréquence d’interface, la résolution des effets, les sorties et la politique d’accélération réellement appliqués. La suspension conserve ses protections.

Comparer la décharge par heure et le temps avant limitation au scénario de référence. Sans mesure fiable hors alimentation, aucune autonomie en heures ou puissance en watts ne peut être annoncée. La température de la batterie n’est pas celle du processeur. Suivre le [protocole d’endurance](BENCHMARKS.md#endurance) et les [seuils de régression](REGRESSIONS.md#seuils).

---

## TLDR

- La priorité reste une présentation régulière à 60 Hz. À 120 Hz, les hypothèses actuelles exigent de découpler calcul et présentation.
- Les temps et volumes proposés indiquent où chercher un dépassement. Leur tenue en jeu et en session prolongée reste à mesurer.
- Les effets, les diagnostics et les chargements peuvent être réduits ou déplacés. La logique, le son observable et les écritures restent protégés.
