# Simulation et ordre des effets

La [course libre](../experiments/QOL-006-course.md) distingue le centre continu du corps et l’occupation de la carte. Les déplacements et les contacts sont évalués à chaque pas actif du contrôleur. Lors du franchissement d’une limite, le jeu reçoit une direction et arbitre la nouvelle occupation, les objets, pièges, échanges, escaliers et coûts. Le contrôle final de portée peut faire manquer une frappe déjà dirigée sur un adversaire. Les cibles, jets et débits de PP restent ceux du jeu. L’état continu ne fait partie ni de l’EEPROM ni du mode classique.

Le [temps réel tactique](../experiments/QOL-005-temps-reel.md) ajoute des échéances indépendantes aux occasions d’action de l’étage européen. Seul un retour vérifié de l’attente du meneur autorise une décision autonome. Le contrôleur distingue la fin de cette attente et le début du prochain tour du meneur. Une bascule vers le mode classique pendant une animation termine cette distinction avant de retirer le dernier contrôle.

L’ordre des effets d’une attaque reste celui du programme, y compris les débits tardifs. Un nouveau propriétaire de case, une autre apparition, un changement d’étage, de meneur ou de capacité invalide la préparation correspondante. Le mode, les délais et les indications de charge ne sont pas ajoutés aux octets de sauvegarde.

La [consommation observée](../experiments/M05-progress.md) commence avant la sortie de l’objet du sac. Le compteur de tour progresse 177 trames après le début de l’action. Une fenêtre fixe de 120 trames manque donc cet effet.

Le [parcours de 200 tours](../experiments/M05-turns.md) distingue les commandes refusées des actions valides. Une collision, la consultation de la carte et un raccourci sans capacité assignée laissent le compteur inchangé.

Pour le [premier étage](../experiments/M05-floor.md), suivre les écritures de toutes les largeurs sur les deux processeurs et les transferts. Des écritures courtes interviennent avant les premiers déplacements. Le seul état final ne suffit pas à vérifier l’ordre des tirages.

Pour la [reprise et la partie continue](../experiments/M04-resume.md), aligner les points du scénario indépendamment du temps écoulé depuis le démarrage. Deux contrôles prennent les écrans entiers et quatre portent sur le masque des dialogues. Le temps simulé reste celui de chaque exécution.

La [comparaison du prologue](../experiments/M04-story.md) retarde une confirmation de 200 trames. Les changements de progression et les écritures suivent ce décalage. Le temps invité continue pendant le choix. Les octets de la sauvegarde restent donc comparés à l’origine du même parcours.

Sur les [deux branches du questionnaire](../experiments/M04-start.md), le choix du partenaire diverge avant le premier étage. L’identité de la branche et l’instant de chaque entrée font partie du contrôle de reproductibilité.

Le [parcours de menu](../experiments/M03-game.md) impose une perte puis une reprise du focus. La commande suivante est interprétée une seule fois à l’échéance invitée suivante. Une deuxième fenêtre ne change pas le nombre de trames.

La [boucle de démarrage](../experiments/M02-parity.md) contrôle cinq trames par un ordonnanceur de référence puis compare les chemins du lecteur sur 66 trames. La sixième contient des accès au micrologiciel qui limitent l’interprétation du résultat.

Dans le [journal de rejeu](../experiments/M02-replay.md), le temps invité, la phase et le rang global déterminent l’ordre des actions. Le vérificateur recalcule chaque observation sans l’injecter dans la partie.

**Proposition.** Une seule session modifie la partie. Elle ordonne les commandes, les effets du programme et les réponses externes. Le rendu, l’interface et les observateurs consomment des résultats déjà établis. La disparition d’un écran ne crée ni ne supprime un tour.

**M01.** Le [témoin de fusion](../experiments/M01-timing.md) compare le préfixe publiable après chaque tranche. Une collision bloque le groupe entier au premier instant ambigu. La priorité ARM9 du moteur reste une hypothèse.

## Ce qui existe

| Preuve | Portée exacte |
|---|---|
| [EXP-0005](../experiments/EXP-0005-time.md) et [trace-probe](../../experiments/trace-probe/src/main.rs) | Un état fictif évolue sur 60 000 étapes. Les deux hôtes donnent la même trajectoire à six vitesses et avec des alternances. Le code de transition est commun aux parcours. |
| [EXP-0011](../experiments/EXP-0011-boundaries.md) | Deux exécuteurs synthétiques traitent les changements de module, les écritures et les interruptions. Deux des cinq fautes injectées conservent le même état final. |
| [EXP-0013](../experiments/EXP-0013-input.md) | La transformation tactile et l’annulation des contacts invalides sont testées sans fenêtre. La livraison des actions à la partie reste à implémenter. |
| [EXP-0015](../experiments/EXP-0015-entry.md) | À l’entrée du programme européen, la progression dépend d’une lecture du compteur vidéo. La première lecture de contrôle CP15 est une limite d’observation. Les processeurs et périphériques complets ne fonctionnent pas ensemble à ce stade. |

**UNKNOWN.** La correspondance avec les tours du jeu, le nombre de générateurs aléatoires, les effets des scripts, les fenêtres d’acceptation d’une commande et la fidélité des combats ne sont pas établis. Les contrats suivants organisent le travail à vérifier. Les noms proposés ne désignent pas des API disponibles.

## Responsabilités

```mermaid
flowchart TD
    Profile[Profil effectif et origine de partie] --> Owner[Session de simulation]
    Controls[Actions normalisées] --> Intake[Admission ordonnée]
    External[Réponses externes observables] --> Intake
    Replay[Rejeu isolé] --> Intake
    Intake --> Owner
    Clock[Budget de temps] --> Owner
    Owner --> Machine[Machine, mémoire et périphériques]
    Machine -->|Temps et effets acquis| Owner
    Owner --> Facts[Faits confirmés dans la branche]
    Owner --> View[Vue immuable à révision datée]
    Owner --> LogicalAudio[Blocs audio datés]
    Owner --> Trace[Journal de vérification facultatif]
    Facts --> Track[Suivi facultatif]
    Owner --> Save[Publication native demandée par le jeu]
    Track -->|Annexes de même séquence| Save
```

- **Session.** Possède l’identité de partie et de branche, les paramètres logiques, les files d’admission, la position temporelle commune et la [machine](GAME_EXECUTION.md). Toute mutation passe par un emprunt exclusif sur le fil de simulation. Une reconstruction de surface ne réinitialise pas ces données.
- **Machine.** Possède les registres et la [mémoire](MEMORY.md) nécessaires au programme. Tant que le comportement d’origine fait autorité, ne pas maintenir une seconde copie mutable de l’inventaire, des points de vie ou de la position pour les besoins de l’interface. Un remplacement qualifié établit explicitement la nouvelle autorité, ses effets et ses conditions de retour.
- **Ressources.** La session retient une vue immuable du [profil résolu](MODS.md). Le décodage hors du fil de simulation produit un candidat associé au bon contexte. Une tâche tardive ne peut pas modifier la partie ou changer son ordre. Si une ressource requise manque à une échéance, attendre ou signaler l’échec selon le contrat du service.
- **Hôte.** Les [entrées](INPUT.md), fenêtres et services Android publient des observations bornées. Ils ne lisent pas les registres pour décider des actions. Le temps hôte et les cycles exécutés se raccordent uniquement par le [contrat des horloges](TIME_MANAGEMENT.md).

## Cycle de vie

1. **Préparer.** Résoudre source, révision, langue, ordre des mods, règles de partie et version du modèle de temps. Vérifier la [génération native](SAVE_SLOTS.md) sélectionnée ou le parcours de nouvelle partie. Un échec de préparation laisse la session active intacte.
2. **Ouvrir.** Initialiser la machine selon le profil explicitement vérifié. Affecter une nouvelle identité de session. Distinguer une partie normale, une vérification comparative et un [rejeu](REPLAYS.md) sans publication. Une donnée de démarrage inconnue ne reçoit pas une valeur arbitraire.
3. **Avancer.** Admettre les commandes aux dates définies. Choisir la prochaine limite d’exécution. Traiter les effets dus et retourner l’avancement obtenu. Un lot peut finir au milieu d’une trame logique ou traverser plusieurs événements. Une échéance de présentation ne clôture pas un tour.
4. **Attendre.** Séparer attente du programme, pause imposée par la plateforme et attente d’une opération hôte. Un processeur qui attend un périphérique laisse progresser les autres agents et les échéances. Une pause utilisateur gèle le temps invité. Une attente de stockage extérieur ne fabrique ni cycles invités ni tirages aléatoires.
5. **Suspendre et reprendre.** Révoquer les maintiens physiques et l’accélération selon les [règles de plateforme](PLATFORM.md). Terminer les effets engagés jusqu’à une limite sûre. Reprendre la session vivante avec une nouvelle ancre de temps. Après mort du processus, ouvrir uniquement la dernière sauvegarde normale valide. Aucun instantané arbitraire de l’exécuteur.
6. **Fermer ou isoler une faute.** Arrêter l’admission, conserver le premier défaut utile, régler l’état des demandes de persistance et libérer les références après fin des consommateurs. Une publication incertaine exige réouverture et contrôle avant réessai. Une reprise ne doit jamais dupliquer une transaction.

## Admission et ordre à une même date

**Contrat à éprouver.** Le calendrier interne utilise une position simulée entière en demi-cycles de bus. L’ordre ne dépend pas du nombre de fils, des adresses en mémoire hôte ou de l’itération d’une table non ordonnée.

| Élément | Rôle |
|---|---|
| `Command` | Porte l’action logique, ses paramètres normalisés, le contexte de décision affiché et son ordre au sein de la source. Une opération sur un objet vérifie aussi son identité et sa disponibilité actuelle. |
| `AppliedInput` | Indique quand la commande a réellement été appliquée et dans quel ordre. Une action devenue caduque est rejetée avec sa raison. L’absence de répétition automatique est indispensable pour les achats et confirmations. |
| `MachineEvent` | Repère la date, la phase du périphérique, la source et l’ordre local. Les règles de concurrence du bus et la priorité à date égale font partie du modèle versionné. |
| `Fact` | Événement de domaine émis une fois l’effet acquis. Il porte le contexte, la branche, une version, une séquence monotone, la date simulée et les identifiants utiles. La séquence métier et les opérations internes de la machine sont des compteurs distincts. |
| `ViewRevision` | Vue à durée de validité explicite. Une révision vue par l’utilisateur ne permet pas de modifier un autre contexte après une transition. |

**Une transition proposée.** À chaque échéance, traiter les effets déjà engagés selon les règles de la machine. Examiner les commandes destinées à l’échéance d’entrée encore ouverte. Refuser les révisions obsolètes et départager les simultanéités par les priorités documentées puis par un numéro stable. Un retour tardif ne peut être antidaté. Les événements nouvellement produits à la même date doivent suivre un ordre causal explicite. Borner les enchaînements sans progrès et diagnostiquer la première boucle.

Par exemple, une commande d’utilisation confirmée sur une ancienne liste d’objets devient caduque si la transition précédente a déplacé l’objet. Vérifier de nouveau la cible. Une seule consommation produit un effet, puis un fait de domaine. Le redessin des deux vues, la répétition du bouton physique et le nouvel envoi d’une notification n’autorisent aucune seconde consommation.

**Limite.** L’ordre retenu dans le banc d’interruption est une convention synthétique. Le réemployer pour un conflit réel entre les deux processeurs, le contrôleur vidéo et un transfert direct en mémoire demande une trace indépendante. Garder la date de demande d’une interruption distincte de celle de son traitement.

## Hasard et reproductibilité

Le générateur pseudo-aléatoire, abrégé RNG, produit une suite déterminée par son état et ses appels. Dans [le test de trajectoire](../../experiments/trace-probe/src/main.rs), le générateur est fictif et avance une fois par étape. Cette propriété ne décrit aucune routine du jeu.

- **Partie d’origine.** Conserver chaque source de hasard, ses valeurs initiales et la séquence exacte des appels dans le domaine qui la possède. Établir la signification par observation contrôlée avant d’exposer un état ou un compteur. Ne pas imposer une graine globale ni remplacer une routine sans preuve.
- **Règles facultatives.** Un générateur de contenu modifié possède sa graine, sa version d’algorithme, ses paramètres et son ordre de parcours. Les choix qui influencent la partie appartiennent au contexte déterministe. Une version différente doit être qualifiée avant reprise.
- **Présentation.** Les effets visuels modernes, l’interface et les vibrations disposent de leurs propres sources si nécessaire. Activer ou masquer un effet ne consomme aucun tirage du programme. Une animation originale qui emploie le hasard logique reste exécutée même si elle n’est pas montrée.
- **Vérification.** Relever la séquence ou les compteurs vérifiables de chaque source à des points déterminés. Un événement externe influençant l’initialisation fait partie du journal. Un état inconnu reste inconnu. Ne jamais corriger une divergence en forçant les valeurs attendues.

## Publication et limites de charge

Les files sont bornées par nombre d’éléments et volume. Les capacités et le coût doivent être mesurés après échauffement avec une scène chargée. Les politiques diffèrent selon la perte admissible.

| Consommateur | Conservation et saturation |
|---|---|
| Bus, scripts, périphériques et entrées acceptées | Aucun effet logique omis. Rendre la main avant de dépasser la capacité. Réserver la possibilité d’annuler les maintiens et de suspendre la session. Si l’ordre est perdu, arrêter avec diagnostic. |
| [Rendu](RENDERER.md) et interface | Publier des vues immuables après cohérence. Remplacer uniquement une présentation devenue inutile. Les lectures, captures et écritures vidéo visibles du programme sont traitées dans la machine. |
| [Audio](AUDIO.md) | Traiter intégralement l’état logique. La sortie peut abandonner des données périmées avec changement de génération, compteur de rupture et réamorçage. |
| [Succès et statistiques](ACHIEVEMENTS.md) | Consommer les faits sans parcourir la mémoire à chaque image. Un trou ou un doublon contradictoire empêche une attribution certaine. Les notifications peuvent être regroupées. |
| [Sauvegardes](SAVES.md) | La fin d’une écriture normale établit une barrière. Publier l’image et les annexes de la même séquence. Conserver chaque demande, suspendre à une limite sûre si la file est pleine et attendre le résultat identifié. |
| Diagnostic et rejeu | Budget séparé. Un diagnostic peut perdre du détail si cette perte est comptée. Un journal de rejeu incomplet doit être déclaré comme tel et ne peut servir de preuve. |

Aucun rappel de rendu ou d’observation ne réentre dans la simulation. Les sorties utilisent des buffers réutilisables et des références à durée bornée. Éviter les allocations par instruction. Quand le diagnostic détaillé est coupé, mesurer les branches et copies restantes avant de décider d’une spécialisation.

## Critères d’intégration

1. Rejouer les mêmes actions avec des tranches longues puis courtes. Ajouter une écriture et un changement de vue à la même date. Comparer les effets ordonnés, y compris les annulations et interruptions. Injecter une inversion d’ordre délibérée.
2. Comparer la [trajectoire de référence](REPLAYS.md) avec et sans sortie graphique ou sonore, observation de succès, accélération et chargement anticipé. Contrôler inventaire, positions, progression, points de vie, choix d’IA, traces de hasard et octets de sauvegarde.
3. Retarder volontairement une ressource, un retour de stockage et un changement de surface. Aucun délai hôte ne modifie les tirages ou la séquence des actions. Vérifier les plafonds de file, la latence des commandes prioritaires et l’absence de publication tardive.
4. Comparer une exécution européenne à un comportement indépendant sur le même profil. Le déterminisme interne et la fidélité sont deux preuves séparées. Toute donnée non observable réduit la portée du constat.

---

## TLDR

- Une seule session possède la partie. Les écrans, statistiques et diagnostics observent des résultats ordonnés.
- L’accélération peut omettre des présentations. Elle doit conserver les effets du programme, les tirages aléatoires et les écritures.
- Les essais actuels couvrent des modèles réduits et le début du programme européen. Les comportements complets restent à vérifier.
