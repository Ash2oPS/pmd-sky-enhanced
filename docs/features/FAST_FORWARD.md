# Avance rapide

**Objectif · [ADR-0005](../decisions/ADR-0005-fast-forward.md).** Le joueur choisit une vitesse, l’active par maintien ou bascule, voit la vitesse obtenue et peut revenir immédiatement à ×1. Le jeu traite toujours les mêmes étapes, y compris les décisions, dépenses et sauvegardes. Une accélération ne répond jamais à la place du joueur.

## Disponibilité dans la fondation

| Élément | Vérifié | Limite |
|---|---|---|
| [Horloge Rust](../../crates/sky-core/src/clock.rs) | Six vitesses finies, calcul entier et dette nominale conservée. | Ni régime illimité ni mesure des cycles d’une machine complète. |
| [Configuration](../../crates/sky-core/src/config.rs) et [EXP-0016](../experiments/EXP-0016-options.md) | Valeurs par défaut, plafond, maintien ou bascule, dépendances, conflits et transitions de profil. Le retour en Vanilla conserve la dette nominale acquise. | La résolution d’un réglage ne détecte pas un bouton et ne commande pas un périphérique. |
| [EXP-0005](../experiments/EXP-0005-time.md) | Sept trajectoires synthétiques concordent étape par étape sur Windows et sur Thor. À ×8, le pic de dette atteint 32 trames nominales sous les délais injectés et le plafond de douze étapes par réveil. | Les délais sont imposés. Aucun débit soutenu de jeu n’en découle. |
| [EXP-0010](../experiments/EXP-0010-audio.md) | Les essais sur marqueurs révèlent une insuffisance de données après certaines bascules, même sans reste périmé. | Aucun son écouté et aucune latence acoustique mesurée. |
| [Laboratoire Android](../../apps/android-lab/src/lib.rs) | La démonstration appelle l’horloge à vitesse normale. [EXP-0004](../experiments/EXP-0004-thor.md) décrit les sorties physiques. | Aucun raccourci d’accélération en jeu, affichage de vitesse réelle ou essai d’endurance jouable. |

**UNKNOWN.** Le facteur maximal soutenable sur la Thor Base, le coût d’une scène réelle et le délai entre relâchement physique et retour perceptible à ×1 restent à mesurer.

## Réglages et profils

**VERIFIED par lecture.** Le [registre](../../crates/sky-core/src/config/registry.rs) classe ces trois options comme aides au joueur. Les niveaux de coût sont des estimations. Les frontières indiquent le premier moment admissible pour une modification de configuration cohérente.

| Identifiant | Vanilla | Enhanced | Custom et dépendances | Application et coût estimé |
|---|---|---|---|---|
| `time.fast_forward` | Inactif | Disponible | Activable séparément | Immédiate, élevé. |
| `audio.mute_fast` | Inactif | Inactif | Exige l’accélération, incompatible avec la conservation de hauteur. | Immédiate, faible. |
| `audio.preserve_pitch` | Inactif | Inactif | Exige l’accélération, incompatible avec le silence forcé. | Prochaine scène, élevé. |

- Les vitesses sont **×1, ×1,5, ×2, ×3, ×4 et ×8**. Le facteur demandé `fast` et le plafond `cap` valent tous deux ×2 par défaut. Le déclencheur `trigger` est le maintien. Au repos, `Config::speed(false)` rend ×1. Enhanced autorise la commande sans l’enclencher au démarrage.
- Les [réglages personnalisés](../architecture/CONFIGURATION.md) passent par Custom. Le schéma 1 refuse un facteur supérieur au plafond. Conserver la dernière configuration valide en cas d’erreur. Un plafond énergétique ou thermique plus bas peut ensuite réduire la consigne de travail sans réécrire la préférence.
- Changer le mode de déclenchement impose de libérer l’ancien geste. La désactivation de l’option et de ses dépendances s’applique ensemble à la frontière requise par l’ensemble. **Le retour à ×1 est une commande de session toujours disponible.** Il n’attend jamais la prochaine scène ou la reconfiguration du traitement audio.
- Le régime **sans plafond demandé** est expérimental et absent du format actuel. Une version suivante pourra le représenter explicitement si la cession de temps aux services, le contrôle thermique, le retour à ×1 et le déterminisme sont établis. Ne pas employer zéro, une valeur flottante infinie ou un crédit de temps arbitraire.

## Interaction proposée

Le joueur règle le facteur, le plafond et le raccourci hors geste actif. Un aperçu doit distinguer vitesse préférée et limite effective. Prévoir un moyen d’annuler l’accélération sans utiliser le périphérique initial. Les raccourcis candidats sont L2 si disponible et libre sur manette, ou Tab hors navigation de formulaire sur PC. Ils restent [réaffectables](../architecture/INPUT.md). Aucun bouton particulier de la Thor n’est présumé disponible.

| Événement | Effet attendu |
|---|---|
| Maintien | Accélérer au premier enfoncement admissible. Lier le geste à sa source et à sa génération de connexion. Au relâchement ou à son annulation, repasser à ×1. |
| Bascule | Une pression distincte active, la suivante désactive. Les répétitions système et les doubles signaux axe et bouton d’un seul geste ne changent rien. |
| Retour explicite à ×1 | Prioritaire sur toute activation simultanée. Réveiller immédiatement le régulateur, neutraliser la bascule et attendre une nouvelle pression après retour au neutre. |
| Décision ou confirmation moderne | Ne transmettre aucune pression de raccourci comme réponse. Garder les gestes, confirmations et réglages en temps réel. En cas de conflit, rendre la priorité à l’annulation puis à la décision. |
| Dialogue, transition ou écriture normale | Les instructions de scénario restent ordonnées. Le passage de scène et la [vitesse du texte](QUALITY_OF_LIFE.md) ont leurs propres autorisations. Une sauvegarde acceptée reste suivie jusqu’au résultat. |
| Perte du contrôleur actif, changement de profil, perte externe d’interaction ou veille | Annuler l’accélération, invalider les événements de l’ancienne source et revenir à ×1. Reprendre sans crédit lié à l’absence. Une bascule active n’est jamais enregistrée dans le slot. |
| Transfert de focus entre deux vues internes | Garder une seule session. Annuler les gestes de la vue perdue. Préserver une commande physique indépendante encore valide. La seule perte de focus audio concerne la sortie sonore. |

Au déclenchement, montrer la consigne et le débit effectivement observé. Si ×4 est demandé mais que le plafond actif est ×2 et que le débit mesuré est ×1,8, distinguer les trois valeurs et la cause de la limite. Au retour, montrer la nouvelle consigne immédiatement et renouveler la fenêtre de mesure. Sans fenêtre valide, signaler que la mesure manque. La vitesse utile au joueur reste disponible sans l’outil développeur `debug.metrics`.

## Ce qui peut accélérer

1. **Acquérir le temps.** Clore l’intervalle actif avec le facteur précédent avant chaque bascule. [Le contrat temporel](../architecture/TIME_MANAGEMENT.md) distingue crédit disponible, dette nominale et durée effectivement parcourue. Exécuter des lots bornés par les événements et les échéances de l’hôte. Vérifier entre deux unités sûres le relâchement, les annulations et la suspension.
2. **Exécuter les effets.** Accélérer la [simulation](../architecture/SIMULATION.md), y compris les délais originaux, les deux processeurs, les transferts, les scripts, les tirages et les périphériques observables. [L’attente de VCOUNT au démarrage européen](../experiments/EXP-0015-entry.md) impose une progression vidéo indépendante des dalles. Même sans image envoyée, conserver le balayage, les interruptions et les captures visibles du programme.
3. **Réduire les présentations.** Donner à chaque [sortie](../architecture/DISPLAYS.md) sa propre échéance. Réutiliser la dernière vue cohérente ou omettre une composition devenue inutile. Si les effets d’une opération de rendu sont inconnus, conserver l’opération et accepter une vitesse plus faible. Les entrées physiques, l’interface moderne et les services Android restent traités en temps réel.
4. **Préserver les écritures.** Respecter la séquence de la machine et la barrière de chaque [sauvegarde normale](../architecture/SAVES.md). Les délais de publication et de sécurité ne changent jamais avec la vitesse. Suspendre à une limite sûre si une opération indispensable est en retard. Une expiration ne vaut ni validation ni autorisation de recommencer l’écriture.
5. **Relâcher.** Cesser d’accorder du temps accéléré et sortir du lot à la première limite sûre. Conserver les fractions et la dette déjà acquise. Plafonner aussi le travail futur au régime normal pour empêcher un rattrapage accéléré après le relâchement. Mesurer séparément la réception, le changement de consigne, la fin du dernier lot accéléré, la première image à jour et le premier son correct.

La vitesse effective est la durée invitée effectivement parcourue divisée par la durée réelle active. Compter une seule fois la progression commune des processeurs. Inclure les attentes subies en premier plan. Exclure les pauses explicites. Le nombre d’images envoyées, la taille du crédit et le multiplicateur demandé ne sont pas des mesures de ce débit.

## Son et changement de régime

**Proposition.** Conserver les événements, la phase et les écritures logiques de la [machine audio](../architecture/AUDIO.md). Adapter uniquement la sortie. Comparer les [quatre politiques étudiées](../research/FAST_FORWARD.md) sur un même parcours.

| Politique | Ce que le joueur entend et ce qu’il faut vérifier |
|---|---|
| Son accéléré | La hauteur change avec la vitesse. Réguler le débit sur celui réellement produit, mesurer la stabilité et les variations audibles. |
| Hauteur conservée | Évaluer d’abord ×1,5 et ×2. Mesurer coût CPU, délai de traitement et artefacts. Ne pas promettre ×8 par extrapolation. |
| Atténuation | Réduire le volume avec une rampe. Traiter séparément l’excédent de données. Le seul changement de gain ne réduit pas la file. |
| Silence | Garder le fonctionnement interne. Ne jamais accumuler du son accéléré à rejouer ensuite. Repli proposé quand le débit n’est pas qualifié ou trop irrégulier. |

Au changement de régime, renouveler la génération de sortie. Écarter les anciens blocs, y compris ceux livrés tardivement. Réinitialiser la conversion de durée, réamorcer depuis la position courante et mesurer le manque réel au premier rappel. Les données déjà remises au matériel ont leur propre délai. Prévoir des files bornées et aucune attente bloquante dans le rappel sonore.

**VERIFIED · [EXP-0010](../experiments/EXP-0010-audio.md).** Sur vingt retours à ×1, le témoin garde jusqu’à 16 ms de décalage simulé. Avec régulation et changement de génération, aucun ancien marqueur n’est livré. Le premier rappel frais arrive en 4 ms simulées au plus, mais il manque jusqu’à 3 ms de contenu. À 44,1 kHz, des bascules toutes les 17 ms laissent environ 8,22 % des places sans donnée. Le prochain essai doit distinguer silence ajouté volontairement, rupture de flux et retard audible.

## Plafond soutenu et température

**HYPOTHESIS.** Choisir la consigne la plus basse entre demande, plafond utilisateur, [profil énergétique](../performance/BUDGETS.md) et limites disponibles. Un arriéré qui croît durablement impose de réduire les prochaines demandes de travail. Réduire d’abord les présentations facultatives. En cas de limitation thermique sévère, interrompre l’accélération et respecter les décisions de la plateforme. Éviter les oscillations par une remontée progressive après stabilisation. Déterminer les seuils sur mesures. Ne jamais contourner la protection thermique de l’appareil.

**DOCUMENTED · 27 décembre 2026.** [PowerManager](https://developer.android.com/reference/android/os/PowerManager) expose les changements de statut thermique depuis l’API 29 et une estimation de la charge thermique via `getThermalHeadroom` depuis l’API 30. La valeur 1 marque le seuil de limitation sévère. Ce rapport n’est pas une température. Sur la Thor observée en API 33, ne pas compter sur l’écoute dédiée à cette estimation ajoutée en API 36. Interroger à faible cadence hors du chemin critique. Une réponse `NaN` ou un service absent laisse la mesure inconnue. Prévoir ce cas sur tout modèle, y compris les versions antérieures du système. La [documentation Android sur la thermique](https://developer.android.com/games/optimize/adpf/thermal) guide le choix de la cadence.

**Protocole physique à venir.** Relever modèle, version système, alimentation, ventilation, luminosité, réglages d’écran, conditions initiales et activité de fond. Distinguer température de batterie et capteur de processeur. Suivre chaque minute le débit obtenu, la dette, la charge des deux sorties, la mémoire, les ruptures audio, la décharge disponible et l’état thermique. Noter la première réduction de régime et sa cause. Répéter à conditions initiales comparables. Le [seuil d’analyse proposé](../performance/REGRESSIONS.md#seuils) est un écart de plus de 1 % sur 60 s stables au facteur annoncé. Un facteur n’est annoncé comme soutenu qu’avec sa durée, son scénario, sa dispersion, les limitations constatées et l’absence de dette croissante.

## Recette de validation

- **Aujourd’hui, sans jeu.** Lancer `cargo test --locked -p sky-core -p trace-probe -p audio-probe`. Reproduire les essais optimisés et les modes Android `Trace` et `Audio` selon EXP-0005 et EXP-0010. Le [banc d’interruptions](../experiments/EXP-0011-boundaries.md) complète ces contrôles sur des effets simultanés.
- **Équivalence à progression égale.** Depuis une même origine, [rejouer les mêmes actions aux mêmes instants simulés](../architecture/REPLAYS.md), à ×1 puis chaque facteur, avec des lots différents. Comparer progression, tirages aléatoires, positions, inventaire, PV, décisions d’IA, événements ordonnés, combats, donjons et sauvegardes natives. Recharger normalement le résultat isolé. Contrôler les faits de succès sans attribution en rejeu. En partie ordinaire, indiquer l’aide utilisée selon les [règles du défi](ACHIEVEMENTS.md).
- **J09, commandes et incidents.** Effectuer cent retours à ×1 dans les deux modes de déclenchement. Inclure dialogue, menu, transition, attaque, sauvegarde et changement de périphérique audio. Injecter retrait d’un écran, pression mémoire, déconnexion pendant maintien, perte de focus et veille. Vérifier absence de double commande, de rattrapage de veille, de donnée périmée et de perte de la dernière génération valide. Mesurer la latence du pire retour.
- **J13, endurance à durée réelle égale.** Suivre [le parcours d’une heure](../performance/BENCHMARKS.md#endurance) à ×1 puis à facteur fixé, avec témoin au repos et comparaison des dix premières et dernières minutes. Tester 60/60 puis 120/60 si accepté. Répéter sur PC et sur la Thor en séparant les résultats. Un calcul synthétique d’une heure ne remplace pas cette session.
- **Échec bloquant.** Un seul effet logique perdu ou dupliqué, une décision involontaire, une sauvegarde altérée, un retour à ×1 bloqué ou une divergence inexpliquée retire la combinaison testée des modes qualifiés. Un débit insuffisant demande d’abaisser le plafond annoncé et de publier les mesures réelles.

---

## TLDR

- Le cœur accepte six vitesses finies. Enhanced prévoit un maintien à ×2. L’activation physique et le régime libre restent à intégrer.
- Le retour à ×1 doit interrompre l’accélération sans perdre d’étape ni laisser de son en retard.
- Les sondes vérifient des calculs et des files synthétiques. Le débit de jeu et la tenue thermique sur Thor restent à mesurer.
