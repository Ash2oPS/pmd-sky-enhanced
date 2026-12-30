# Interfaces, décisions et traduction française

Depuis le choix de partie, **START** ou **F1** ouvre les options à sept lignes. La pastille est réservée à une [publication compatible plus récente](../RELEASES.md). **A** ouvre la fiche, lance le transfert ou confirme l’installation selon l’état affiché. **B** revient à la page précédente. Les visuels restent dans la pause en jeu.

Dans **Options Enhanced → Visuels Pokémon → Crédits des artistes**, le [lecteur des crédits](../experiments/GFX-027-credits.md) affiche les contributions des packs installés. Les flèches et le toucher parcourent les pages. Le jeu reste en pause. Les noms que la police de la cartouche ne sait pas dessiner passent par la police de l’hôte.

Le [sélecteur de reprise](../experiments/SLOT-006-auto.md) propose deux choix uniquement si une auto plus récente coexiste avec une manuelle vérifiée. La version sélectionnée pilote l’heure, le lieu, l’étage, la durée de jeu, les noms et les niveaux. Une ligne montre un à quatre portraits. L’expression joyeuse s’affiche après 552 ms de sélection continue. Un déplacement du curseur rend immédiatement les portraits précédents à leur état neutre. La scène de repos conserve les deux protagonistes de l’histoire.

Les six lignes des options tiennent dans le panneau validé à 1 240 × 1 080. La dernière ouvre [Visuels Pokémon](../experiments/GFX-026-visuels.md). Elle distingue la sélection d’un fichier, la progression, les choix de rendu et les crédits. On peut quitter les options pendant un téléchargement. Revenir aux dessins natifs garde le pack sur l’appareil.

La [cinquième ligne](../experiments/QOL-005-temps-reel.md) conserve le choix du rythme. Les flèches laissent la place à « Tour par tour ». La zone d’aide indique qui agit lorsque le meneur s’arrête. Windows montre les paramètres fixes du lecteur sans flèches et propose le même choix de rythme sur le panneau d’informations, même inversé ou détaché. Les fondus reprennent les durées du losange.

Le signal de préparation d’un coup colore uniquement le corps visible de l’adversaire identifié, jamais la carte cachée, le journal ou un cadre de visée. Aucun nouveau calque interactif sur la grille.

Le [losange des capacités](../experiments/QOL-004-losange.md) est une aide temporaire de l’hôte. Sa maquette du 29 décembre a été validée puis précisée par le retrait du viseur et de toute commande de visée. Chaque capacité conserve son emplacement, même vide ou inutilisable. Seuls les contrôles du jeu déterminent la portée et les cibles. Le rappel, l’ouverture et le retour ne font pas avancer le tour.

L’[import Android](../experiments/M06-flow.md) n’occupe que l’écran principal. Les [maquettes de choix, progression et refus](../experiments/M06-paint.md) ont été validées le 28 décembre 2026. Le bouton A choisit le fichier. B annule la copie ou ferme l’écran. La transmission au lecteur attend la fin de validation et le retour au premier plan.

**Proposition · §§8 à 11, 18 à 20.** Le joueur doit pouvoir commencer une action sur une vue, consulter son coût sur l’autre, revenir à son point de départ ou confirmer une seule fois. La disparition d’un écran ne doit ni engager l’action ni empêcher sa sortie. Ce document fixe le comportement attendu. Les maquettes en contexte, leur validation et l’implémentation restent à venir.

## Périmètre vérifié

L’écran **Sauvegardes** s’ouvre après la vérification de la cartouche et avant la première commande du jeu. La sélection agit sur la fiche. Une validation distincte ouvre la session. Le [catalogue](SAVE_SLOTS.md#catalogue-du-lecteur) reste le seul à décider des opérations autorisées. Le [rendu commun](../../crates/sky-nds/src/selection/view.rs) utilise la police de la cartouche, les portraits des membres et les cadres du lecteur. Sur un seul écran, la fiche occupe le centre et B rend la main à la ligne sélectionnée.

La zone animée du panneau de 1 240 × 1 080 occupe les lignes 196 à 588. Le [décor de repos](../experiments/SLOT-005-selection.md) suit la progression de la partie sélectionnée. Deux sprites de paillasse restent sous le duo, même en extérieur. La pose de sommeil de chaque membre vient de son propre jeu d’animations. Les deux images sont préparées au changement de duo ou de halte. Le rendu alterne selon la durée des poses. L’horloge de présentation s’arrête en arrière-plan. La sélection, le sommeil et le retrait d’une dalle ne font avancer aucun processeur invité.

- [EXP-0013](../experiments/EXP-0013-input.md) vérifie huit tests du routeur Rust sur Windows et sur Thor. Composition, inversion, marges, capture d’un contact par rôle et rejet d’une ancienne sortie sont couverts sur des séquences synthétiques. Le pincement, la latence et le parcours tactile physique restent ouverts.
- [EXP-0004](../experiments/EXP-0004-thor.md) caractérise les sorties de la Thor et les limites du laboratoire. Le [contrôle des ressources](RESOURCES.md) reconnaît les tables linguistiques dans 3 760 scripts européens. Il n’atteste ni la qualité du texte français, ni sa mise en page, ni la fidélité des commandes de dialogue.
- L’accès aux données de jeu, les opérations sémantiques décrites ci-dessous et les interfaces modernes sont **à valider**. Une image native composable, une structure décodable et une commande sûre sont trois capacités distinctes.

## De la simulation à la décision

| Responsabilité | Données et contrat proposés |
|---|---|
| Adaptateur du jeu | Seul lecteur de l’état utile. Associer schéma, révision du contenu, profil actif, étape simulée, scène, acteur et possibilités démontrées. Publier exclusivement les informations autorisées au joueur. Aucune adresse, valeur brute de pointeur ou règle de coût dupliquée dans un écran. |
| État de consultation | Publier un instantané immuable avec une `ViewRevision`. Distinguer une liste vide, un chargement, une information non révélée et une fonction indisponible. Garder hors de l’instantané les détails cachés. Une option absente ne vaut jamais permission. |
| Présentation et traduction | Construire les messages et données formatées à partir de valeurs typées. Le même objet occupe la liste et le détail. Les textes, pictogrammes, descriptions accessibles et états de commande dérivent de la même révision. |
| Navigation | Garder séparément l’écran d’origine, le focus, la catégorie, l’élément sélectionné et une ancre de défilement. À la fermeture, retrouver l’identité puis sa position. Si elle a disparu, sélectionner un voisin sans valider. Offrir un retour même si la liste devient vide. |
| Interaction | Suivre les [priorités d’entrée](INPUT.md). Traduire un geste ou un bouton en une intention de consulter, désigner, revenir, préparer ou confirmer. Les commandes accessibles à la manette disposent d’un chemin sans geste complexe. Le texte en cours de saisie empêche les raccourcis du jeu. |
| Destination | Les [rôles principal et information](DISPLAYS.md) sont indépendants du numéro de dalle. `SurfaceToken` et `LayoutRevision` protègent l’emplacement. `ViewRevision` protège le sens de l’action. Changer la présentation ne fait avancer ni scène ni simulation. |

Le format proposé est versionné. Accepter un champ facultatif inconnu seulement s’il ne change ni l’autorisation d’afficher, ni la signification d’une commande. Un schéma majeur, un coût, une règle de visibilité ou une identité non reconnus font revenir le parcours concerné à son comportement d’origine. Conserver les protections des données. Si l’exécution elle-même n’est pas prise en charge, signaler le blocage avant d’ouvrir la partie.

### Du premier geste au résultat

1. **Consulter.** Une seule destination détient le focus de décision. Les deux vues peuvent présenter des détails du même instantané. Une modification de survol, de zoom, de catégorie ou de langue ne vaut jamais confirmation.
2. **Préparer.** La demande porte une identité de session et de décision, une commande unique, la révision lue et les identités attendues de l’acteur, de l’objet et de la cible. La [simulation](SIMULATION.md) reçoit la commande à la prochaine échéance d’entrée autorisée, avec l’ordre de sa source. L’interface ne génère ni séquence de boutons à l’aveugle ni écriture dans la mémoire du jeu.
3. **Vérifier.** Le moteur peut refuser, demander une précision ou proposer une confirmation assortie des coûts et restrictions connus. L’acceptation doit viser cette proposition exacte. Si prix, quantité, PP, cible, portée ou état changent, l’ancienne réponse expire. Redonner le choix. Une pression maintenue ne confirme pas la question qu’elle vient d’ouvrir.
4. **Engager.** Une intention soumise reste indisponible jusqu’à sa réponse. Dédupliquer les activations simultanées tactile et manette sur la même décision. Le moteur applique les règles du parcours d’origine, y compris les échecs coûteux. Un ancien acquittement ne peut s’appliquer à une autre session. En revanche, la fermeture du panneau ne doit pas faire perdre le résultat d’une opération encore active dans la session courante.
5. **Restituer.** Actualiser le résultat et les dépenses effectivement constatées. Son, vibration, statistique et [succès](ACHIEVEMENTS.md) découlent du fait autorisé, au plus une fois. Représenter la vue, reconnecter un contrôleur ou reprendre l’activité ne rejoue aucun effet.

**Annuler.** Avant engagement, abandonner la préparation puis rendre le focus à l’élément d’origine. Pendant une opération déjà engagée, fermer un panneau n’annule pas une transaction du moteur. À la reprise, interroger le résultat par identité. Si celui-ci est inconnu, bloquer la répétition jusqu’à rapprochement. Pour les écritures, seul le [service de slots](SAVE_SLOTS.md) établit la génération publiée et les restaurations possibles.

**Interrompre.** À la perte de focus, neutraliser les maintiens, l’accélération et les vibrations. Annuler les gestes invalidés. Une nouvelle géométrie exige un nouveau contact. Une décision encore valable réapparaît avec ses informations essentielles sur la sortie restante. Un dialogue attend toujours la réponse initiale. Un retour à la scène précédente invalide les commandes en attente de l’ancienne scène.

## Coexistence et profils

Les [parcours par scène](DISPLAYS.md) couvrent exploration, village, menu, boutique, dialogue, cinématique, mission, sélection et sauvegarde. Étudier une migration par parcours complet. Une vue moderne peut accompagner une scène d’origine en lecture seule. La prise de contrôle exige une correspondance démontrée entre la commande moderne et celle de référence. Une seule interface reçoit les commandes d’une décision donnée.

- **Vanilla** conserve les deux images et les commandes de référence, y compris le stylet après inversion. Les contrôles d’intégrité et d’interruption restent actifs.
- **Enhanced** suit les choix fixes du [registre](FEATURE_FLAGS.md), sans mod de contenu ni nouvelle règle de jeu. Un parcours inconnu reste disponible par son chemin d’origine. Un écran unique conserve les commandes essentielles.
- **Custom** part sans option facultative. Pour modifier Enhanced, reprendre ses choix dans un nouveau [profil Custom](../features/PROFILES.md). La [configuration](CONFIGURATION.md) valide les dépendances avant publication. Dans l’interface cible, distinguer option demandée, disponibilité et état effectif. Un refus indique le motif et le chemin de repli. Aucun changement de profil en pleine confirmation, dépense ou écriture.

L’[inventaire](../features/INVENTORY.md) et la [carte](../features/INTERACTIVE_MAP.md) dépendent de `ui.modern` et restent indépendants l’un de l’autre. Changer ces trois options à une frontière de scène. Refuser `ui.modern` avec `displays.original` et refuser le retrait d’une dépendance encore requise. La police `ui.font` s’applique au rechargement. Les options de [confort](../features/QUALITY_OF_LIFE.md) ont leur propre calendrier. Une touche rapide reste possible sur un parcours d’origine si l’adaptateur reconnaît l’intention. Une carte purement informative reste possible quand les actions de jeu ne sont pas reconnues.

## Français et textes variables

**Distinguer les sources.** Les messages de l’application appartiennent à un catalogue local versionné. Les textes européens du jeu restent dans les ressources fournies localement et suivent leur propre décodage. Une traduction de mod n’est consultée que dans le profil correspondant. L’identifiant d’une capacité ou d’un objet ne dépend jamais du libellé traduit.

- Retenir le français comme langue d’acceptation initiale de l’interface moderne. Conserver le choix explicite. À une frontière sûre, reconstruire les textes sans perdre focus, sélection, destination ni étape de dialogue. Modifier la langue de présentation ne réécrit pas le réglage de la partie. Pour une ressource absente, revenir à la traduction disponible du parcours d’origine et signaler la limite avant un choix sensible.
- Employer des messages complets à paramètres nommés. Garder le signe, la quantité, la cible, l’unité et la distinction entre certitude et probabilité. Employer « points de vie » pour PV et expliciter les PP comme le nombre d’utilisations disponibles d’une capacité. Distinguer catégorie d’objet, exemplaire et quantité restante. Les noms du joueur et des mods sont des valeurs littérales. Aucune commande ne peut provenir de leur contenu.
- Vérifier les accents en capitales, `œ`, apostrophes, espaces insécables, 0, 1, 2 et les plus grands nombres admis. Prévoir retour à la ligne, détail consultable et défilement. Préserver montant, signe, conséquence, choix et commande de retour lorsque le texte grandit. Éprouver le changement de taille avec la [police d’origine et la police haute définition](../features/VISUAL_ENHANCEMENTS.md).
- Un choix dont le texte ou le coût est ambigu reste sur le parcours fiable. Une clé interne, un fragment de balise et une valeur absente présentée comme zéro sont des échecs de recette.

**DOCUMENTED · pistes examinées.** [Fluent pour Rust 0.16.0](https://docs.rs/fluent-bundle/0.16.0/fluent_bundle/) fournit des catalogues et arguments nommés. Ses [sélecteurs](https://projectfluent.org/fluent/guide/selectors.html) permettent des variantes numériques selon la langue. Comparer un petit catalogue typé à cette solution sur les mêmes messages, le temps de préparation, le poids Android, les allocations et la qualité du repli. Aucune bibliothèque de traduction n’est intégrée. Les [couches de commandes de Steam Input](https://partner.steamgames.com/doc/features/steam_controller/action_set_layers) illustrent l’activation contextuelle. L’application doit rester hors ligne et conserver son propre arbitrage sur les deux plateformes.

## Coût et critères d’acceptation

- Préparer hors du dessin les références de ressources et les textes répétitifs. L’[essai de résolution](../experiments/EXP-0014-vfs-scale.md) mesure les lectures d’octets, sans inclure la composition typographique. Invalider les résultats selon révision du contenu, langue, police, largeur et données visibles. Borner les caches et libérer ceux d’une autre partie.
- Mesurer séparément construction de l’état, traduction, composition, dessin, mémoire, allocations et délai entrée → image. En veille visuelle, ralentir uniquement les présentations dispensables. Réagir à la prochaine interaction et à toute modification pertinente. Tester les profils d’énergie, deux cadences, inversion et retour mono. Les confirmations et délais de protection restent au temps réel.
- Le diagnostic de performances est facultatif. Masqué, mesurer son coût résiduel. Visible, indiquer les mesures indisponibles. L’inspection détaillée des événements et états appartient aux builds de développement. Exclure les données privées et les informations cachées des exports ordinaires.
- Rejouer les intentions de jeu aux mêmes étapes simulées. Comparer dépenses, progression, événements et état aléatoire sur chaque combinaison entérinée. Les lectures seules ne créent aucun événement de jeu. Un doublon de transaction, une divulgation, une impasse de navigation ou une divergence logique bloquent l’activation du parcours.
- Avant implémentation, présenter pour validation les maquettes dans leur contexte d’entrée et de sortie, avec données absentes, peu nombreuses, longues, défilantes, périmées, refus et reprise. Puis comparer les captures à même échelle, avec commandes physiques et tactiles sur les deux écrans.

---

## TLDR

- Une seule décision peut engager une dépense. Un écran débranché ou redessiné ne la confirme jamais.
- Le français, les commandes, les données visibles et la destination d’affichage relèvent de responsabilités distinctes.
- Le routage synthétique est testé. Les parcours du jeu, le français à l’écran et les maquettes restent à valider.
