# Rejouer une partie et localiser un écart

L’[essai de deux reprises isolées](../experiments/M04-isolated-replay.md) repart de deux images de sauvegarde explicitement autorisées. Le rejeu consomme l’interruption dans sa propre mémoire. Le dossier source conserve ses générations et ses droits.

**But.** Redémarrer depuis une origine connue, appliquer les mêmes actions dans le même ordre et trouver la première différence observable. Un journal de rejeu ne contient aucun état restaurable du moteur. Il ne permet ni chargement instantané en cours de partie, ni retour arrière par capture de mémoire.

La [trace v1](../experiments/EXP-0029-trace.md) compare des observations en mémoire et indique le premier écart. Elle distingue une instruction terminée, une attente, une projection et un refus. Le [journal v1](../experiments/M02-replay.md) conserve les événements et les observations de contrôle d’un modèle synthétique. Le raccordement au chargement d’une partie réelle reste à vérifier.

## Ce qui a été démontré

**VERIFIED.** [EXP-0005](../experiments/EXP-0005-time.md) rejoue sur Windows et sur Thor sept parcours de 60 000 étapes fictives. [Le banc Rust](../../experiments/trace-probe/src/main.rs) calcule une trajectoire en mémoire depuis la graine 70 019. Il compare chaque transition au même calcul soumis à d’autres cadences. Un test inverse un bit d’inventaire à la seule étape 103. La comparaison échoue à cette étape, même si les étapes suivantes redeviennent identiques. La trajectoire de contrôle est jetée. Aucun fichier persistant n’a été produit.

**VERIFIED.** [EXP-0011](../experiments/EXP-0011-boundaries.md) détecte deux fautes qui laissent l’état final intact dans un modèle de processeur réduit. [EXP-0015](../experiments/EXP-0015-entry.md) atteint la même limite du programme européen avec des nombres d’instructions différents selon la stimulation du compteur vidéo. Comparer seulement la fin d’un parcours manquerait ces différences.

**Limite.** Une erreur commune au témoin et à la variante peut passer inaperçue. L’accord des cadences, la reproductibilité entre hôtes et la fidélité à une référence indépendante exigent trois contrôles distincts. Aucune de ces sondes ne couvre une partie complète, son générateur aléatoire réel ou la reprise d’une sauvegarde par le jeu.

## Origine et isolement proposés

**VERIFIED par lecture.** Le [registre de configuration](../../crates/sky-core/src/config/registry.rs) décrit `progress.replay` comme une option d’observation de coût moyen estimé, sans dépendance de module facultatif. Elle est inactive en Vanilla et Enhanced. Le [résolveur](../../crates/sky-core/src/config.rs) permet de la choisir en Custom et demande un rechargement pour changer son état. Ce réglage prépare la politique de session. Il ne rend pas un enregistreur disponible. Les tests de laboratoire peuvent comparer séparément les profils sans modifier leurs options.

| Origine admise | Préparation avant le premier événement |
|---|---|
| Nouvelle partie | Fixer le parcours de démarrage, le contenu de départ reconnu, les paramètres et les réponses externes initiales. Inclure les actions jusqu’à la première décision jouable. |
| [Sauvegarde native normale](SAVES.md) | Identifier une [génération locale précise](SAVE_SLOTS.md), son contexte et l’empreinte des données natives. Charger et valider cette génération puis emprunter au jeu son parcours normal de reprise. Une génération plus récente n’est pas interchangeable. |

L’enregistrement commence à cette origine. Pour étudier un incident déjà survenu, n’accepter un démarrage antérieur que si tout le préfixe requis est disponible. Une activation en cours de session ne permet pas de reconstruire les décisions passées. Proposer alors de préparer la prochaine ouverture normale. Un changement incompatible de contenu ou de règles clôt la capture.

**Enregistrement d’une partie ordinaire.** Les écritures normales restent sous la responsabilité du gestionnaire de slots. Le journal est un consommateur facultatif. Il ne peut ni retenir une transaction ni modifier la séquence des actions. Référencer une génération conservée localement et signaler si elle devient indisponible après nettoyage de l’historique.

**Relecture et comparaison.** Après lecture sous verrou de la génération, utiliser une image native privée en mémoire et un service de stockage isolé. Toutes les écritures invitées, y compris les conséquences éventuelles d’une reprise consommable, restent confinées à cette session. Les lectures suivantes doivent voir ces écritures. Le lecteur ne détient aucune capacité de publication dans un slot. Ne modifier ni [succès](ACHIEVEMENTS.md), ni statistiques, ni historique de la partie, ni dernière utilisation. Ne pas permettre à un journal de choisir un chemin hôte, d’ouvrir un service externe ou de lancer une commande système. Fermer la session et libérer ses données à l’arrêt.

## Contrat de données à éprouver

Le [lecteur](../../crates/sky-core/src/replay.rs) valide les versions, l’origine, le profil, le contenu et l’intégralité des lignes avant de donner accès aux événements. Le schéma suivant décrit la cible d’intégration au jeu. Garder les références locales et leurs empreintes privées. Ne pas inclure de ROM, de ressources, de sauvegarde native, de chemin personnel ou de vidage de mémoire dans le journal.

| Partie | Contenu et invariant |
|---|---|
| `ReplayHeaderV1` | Version du format et des actions, moteur et modèle de temps, révision du contenu, région, langue, [profil résolu et mods ordonnés](MODS.md), paramètres logiques, origine, politique de démarrage, phase initiale et sources de hasard requises. Séparer le contexte à reproduire des informations de diagnostic sur l’hôte et le compilateur. |
| `AppliedInput` | Date effective d’application en [unités simulées](TIME_MANAGEMENT.md), phase, rang stable, source logique, action et paramètres normalisés. Inclure les fronts de pression et de relâchement, les annulations observées par la machine et la cible d’une décision. |
| `AppliedSetting` | Modification compatible d’un [réglage](CONFIGURATION.md) qui influe sur le parcours. Utiliser l’identifiant stable, la valeur validée et la date de publication effective. Une préférence exclusivement graphique reste dans le protocole de mesure. |
| `ExternalResult` | Même ordre temporel, type et identité de la requête, valeur externe observée ou erreur admise. Une réponse manquante, dupliquée ou adressée à une autre requête interrompt le rejeu. |
| `Observation` | Date, phase et séquence de l’effet acquis, sous-système, version des champs contrôlés, empreinte ou compteurs de vérification. Ces données servent exclusivement à comparer. Elles ne pilotent jamais le programme. |
| `End` | Date de fin même en l’absence d’action récente, dernières séquences, nombres d’enregistrements, contrôle d’intégrité et statut de clôture. Un journal sans fin valide est incomplet. |

Une séquence d’admission unique départage les commandes, réglages et réponses à date et phase identiques. Les rangs sont attribués par la [simulation](SIMULATION.md). L’ordre d’écriture asynchrone du fichier ne doit pas les modifier. La séquence des faits de domaine est indépendante. Pour identifier un acteur, une action ou une fenêtre de décision, utiliser des identifiants reproductibles. Ne pas réinjecter un pointeur, un numéro de connexion Android ou l’identité temporaire d’une session.

### Entrées et sources externes

- Consigner l’action résolue après [routage](INPUT.md). Pour une commande de stylet, enregistrer le contact et la position logique déjà transformée. Un changement de dalle, de disposition ou de clavier ne doit pas requérir de recalcul tactile. Si la machine voit un état de boutons simultané, conserver cet état indivisible.
- Un geste ignoré avant admission reste dans le diagnostic de l’hôte. Un refus que le programme traite ou un relâchement synthétique qui lui parvient doit être reproductible. Les contrôles de lecture, dont pause, arrêt et [vitesse](../features/FAST_FORWARD.md), sont réservés au lecteur. Ils ne deviennent pas des entrées invitées.
- Distinguer une horloge civile dérivée de l’origine et du temps simulé d’une lecture réelle fournie par l’hôte. Dans le premier cas, conserver l’origine et la règle. Dans le second, reproduire chaque valeur observable avec sa requête. Si une panne extérieure de stockage influence le programme, en reproduire la réponse dans le service isolé. Une durée de disque sans effet logique reste une mesure.
- Le calendrier vidéo, les interruptions internes, les lectures de mémoire et les changements de module se recalculent. Substituer une suite de réponses attendues à ces calculs masquerait un défaut. Dans une expérience à périphérique fictif, déclarer séparément le modèle injecté. Les durées de maintien en lectures d’EXP-0015 appartiennent uniquement à cette expérience.

### Hasard

Le générateur pseudo-aléatoire, ou RNG, peut être initialisé par plusieurs sources. Conserver les données externes nécessaires à chaque source identifiée. Recalculer les tirages internes dans leur ordre. Comparer, là où le sens est établi, l’identifiant du flux, le nombre d’appels, l’état vérifiable et les résultats déterminants. Pour une génération de contenu modifiée, inclure graine, version d’algorithme, paramètres et ordre de résolution. Une graine seule ne précise ni l’algorithme ni les appels.

Une donnée aléatoire externe non enregistrée rend le parcours non reproductible. Un flux interne encore inconnu limite la portée du diagnostic. Ne jamais écraser l’état réel avec une valeur attendue pour faire poursuivre un test. Le hasard purement décoratif reste extérieur au programme.

## Lecture, comparaison et première différence

1. **Précontrôler.** Valider en flux borné le format, la clôture, les tailles, les séquences et le contexte avant d’ouvrir la session. Refuser toute version obligatoire inconnue. Lors d’une comparaison entre moteurs, autoriser uniquement la variation explicitement expérimentée. Noter les deux versions et exiger les mêmes règles observables.
2. **Repartir de l’origine.** Vérifier le départ, puis exécuter jusqu’à la première échéance observable ou la prochaine admission. Appliquer la séquence à la date et à la phase prévues. Toute admission impossible ou tardive est une divergence. Interdire les entrées de jeu concurrentes de l’utilisateur.
3. **Comparer.** À chaque décision et événement critique, puis à intervalles simulés fixes, comparer les champs ci-dessous. Contrôler aussi les effets ordonnés entre ces points. Un simple comptage peut manquer deux effets intervertis. À la fin, vérifier la consommation de tous les enregistrements et l’absence d’effet supplémentaire jusqu’à la date de clôture.
4. **Isoler.** Au premier écart, signaler contexte, date, phase, rang, type d’effet, dernier point commun et champ divergent. Garder un court historique circulaire des événements utiles. Si seules des empreintes diffèrent, refaire le parcours depuis l’origine avec contrôles plus fins sur l’intervalle suspect. Une recherche sur le seul état final de sous-intervalles est insuffisante quand les parcours peuvent converger à nouveau.
5. **Classer.** Distinguer accord sur les observations couvertes, différence constatée, incompatibilité préalable et expérience incomplète. Préciser les domaines non observés dans chaque résultat. Une preuve interne ne suffit pas pour annoncer une fidélité au programme.

| Domaine | Observations de référence à qualifier |
|---|---|
| Machine | Position commune, phases des périphériques, interruptions demandées et prises, ordre des écritures, chargements de modules, captures et événements sonores logiques. |
| Progression et donjons | Étape du scénario, variables et drapeaux pertinents, mission, étage, géométrie, entités, cases, directions, transitions et ordre des apparitions. |
| Combats et décisions | Acteur, cible, action de l’intelligence artificielle, ordre des tours, résultat et coût, points de vie et d’utilisation, statuts, objets, argent, récompenses et tirages. |
| Sauvegarde | Ordre et résultat des opérations visibles, octets de l’image native au même point de publication et résultat d’un rechargement normal en session isolée. |

Encodage de comparaison explicite, champs d’entiers de taille fixe, collections ordonnées, absence et valeur nulle distinctes. Ne jamais comparer la représentation brute d’une structure Rust. Exclure les adresses hôtes, le remplissage, les caches, les files de présentation, la température et les durées réelles de diagnostic. Une différence d’octets natifs reste signalée même si elle semble provenir d’une date. La relier à une source vérifiée avant tout classement. Une empreinte permet de repérer une différence. Pour l’expliquer, comparer les champs ou les octets localement.

## Charge, incidents et validation

**Budget proposé.** Émettre les événements dans des blocs réutilisables et borner séparément nombre de blocs, octets en attente, taille totale et coût des observations. Hors enregistrement, aucune allocation de journal par étape. En mode actif, mesurer octets par seconde simulée, pic de file, temps de comparaison et effet sur la latence. Pour un débit de `r` événements par seconde simulée et `b` octets moyens par événement, un facteur soutenu `v` exige au moins `r × b × v` octets par seconde réelle avant métadonnées. Dimensionner aussi sur une rafale. Au premier débordement ou défaut d’écriture, signaler la capture incomplète et préserver la partie normale. Ne jamais présenter le préfixe comme une session valide.

- **Tests accessibles.** Exécuter `cargo test --locked -p trace-probe` et `cargo test --locked -p exec-probe --bin boundary-probe`. Reproduire les campagnes complètes selon [EXP-0005](../experiments/EXP-0005-time.md) et [EXP-0011](../experiments/EXP-0011-boundaries.md). Ces tests n’exercent pas encore le schéma proposé.
- **Format à tester.** Générer des journaux valides puis muter chaque longueur, rang, phase, type et version. Tronquer à chaque frontière, ajouter un bloc après la fin et tester les débordements de calcul. Le parseur soumis au fuzzing doit refuser sans panique ni allocation excessive. Vérifier l’absence de publication pour chaque échec.
- **Scénarios à tester.** Même départ à ×1 puis à toutes les vitesses, en lots variables, avec et sans image, audio ou observation des succès. Déplacer une action d’une unité autour d’une échéance. Inverser deux entrées simultanées, supprimer un relâchement, modifier un tirage ou ajouter une écriture idempotente. Vérifier que le premier écart attendu est localisé même après convergence.
- **Matériel à tester.** Produire un journal sur PC, le relire sur Android et Thor puis inverser les rôles avec le même contexte. Comparer ensuite les observations accessibles à une référence indépendante. Conserver localement les données privées. Les journaux d’entrées peuvent contenir des saisies personnelles. Toute exportation de diagnostic demande une sélection et une vérification préalables.

## Références techniques

Consultées le 27 décembre 2026. **DOCUMENTED.** [QEMU décrit la séparation entre événements externes et effets recalculés, ainsi que l’isolement des écritures](https://www.qemu.org/docs/master/system/replay.html). **VERIFIED par lecture.** DeSmuME conserve [des paramètres initiaux](https://github.com/TASEmulators/desmume/blob/b549f71b83287f265b6d74b9e77ef5d98a617190/desmume/src/movie.cpp#L230-L257), [des entrées logiques](https://github.com/TASEmulators/desmume/blob/b549f71b83287f265b6d74b9e77ef5d98a617190/desmume/src/movie.cpp#L1371-L1404) et [une règle d’horloge en lecture](https://github.com/TASEmulators/desmume/blob/b549f71b83287f265b6d74b9e77ef5d98a617190/desmume/src/rtc.cpp#L97-L116). L’étude [des cadences et des références](../research/FAST_FORWARD.md) précise les versions et limites. Notre contrat exclut toute reprise par instantané de machine.

---

## TLDR

- Un rejeu repart d’une nouvelle partie ou d’une sauvegarde normale identifiée. Ses écritures n’atteignent jamais le slot du joueur.
- Les entrées et valeurs externes sont datées dans le temps du jeu. Les effets et tirages internes sont recalculés puis comparés dans leur ordre.
- Les tests actuels détectent des écarts transitoires synthétiques. Le format durable et la fidélité en jeu restent à démontrer.
