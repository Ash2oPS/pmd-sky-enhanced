# Carte interactive et respect du brouillard

**Spécification fonctionnelle · §§8 à 11, 18 à 20.** Le joueur doit pouvoir retrouver sa position, examiner une zone découverte puis reprendre l’exploration avec la même orientation. La carte ne doit divulguer aucun renseignement supplémentaire à cause du zoom, de la taille de l’écran ou du mode de commande. Les règles de visibilité du jeu et les parcours physiques restent à valider.

## Informations autorisées

**DOCUMENTED.** Les [annotations de l’overlay 29](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L641-L700) distinguent mini-carte, affichage dans le monde, visibilité et ciblage avec des entrées européennes. Les descriptions des [cases révélées et visitées](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L786-L794) et des [autorisations par catégorie](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L896-L914) motivent les distinctions suivantes. Les traces de la version européenne et de chaque profil devront établir les règles effectives. Aucune adresse n’appartient à l’interface.

| État de référence | Ce que la carte moderne peut proposer |
|---|---|
| Terrain inconnu | Une représentation neutre identique pour les positions indiscernables. Aucun détail, contour de salle, prolongement de couloir ou repère de bord caché. |
| Terrain révélé sans visite | Seulement les attributs de terrain déjà révélés, distingués des zones visitées si la référence le fait. Aucun droit supplémentaire sur le contenu. |
| Terrain visité | Géométrie et souvenirs conservés par la référence. La visite passée n’autorise pas à suivre une entité mobile disparue. |
| Joueur, allié, ennemi, objet, piège, escalier ou objectif | Évaluer séparément présence sur la carte, catégorie, position, identité et détails autorisés. Un symbole générique peut rester anonyme. Un repère de carte ne rend pas sa cible visible ou attaquable dans le monde. |
| Effet temporaire ou restriction | Appliquer les changements d’autorisation à leur étape effective. Retirer sélection, détails, annonce et surbrillance devenus interdits. Une autorisation portant sur le terrain ne révèle pas à elle seule les ennemis. |
| Village, mission ou scène | Limiter les repères aux lieux, services et objectifs connus dans le contexte courant. En dialogue ou cinématique, suspendre toute consultation susceptible d’annoncer un événement. Conserver les vues d’origine si la scène n’est pas identifiée. |

**Règle de publication.** L’adaptateur de la [simulation](../architecture/SIMULATION.md) construit une vue de carte limitée aux connaissances du joueur avant toute mise en page. L’interface ne reçoit pas la liste complète des entités à filtrer au dernier moment. Associer session, partie, instance d’étage, acteur de référence, profil de contenu et révision visible. Deux étages de même numéro peuvent être différents. Une transition invalide les anciennes coordonnées et sélections.

## Examiner puis quitter

Par défaut en donjon enrichi, le rôle principal conserve exploration, alertes et dialogues. Le rôle information montre la carte et permet de rejoindre l’équipe, ses PV et états, les capacités et l’[inventaire](INVENTORY.md). Les [règles d’affichage](../architecture/DISPLAYS.md) prévoient l’inversion et un mode à une seule sortie. La même consultation doit être réalisable sans toucher les deux dalles simultanément.

| Action logique | Tactile et souris | Manette et clavier | Effet attendu |
|---|---|---|---|
| Ouvrir ou donner le focus à la carte | Commande dédiée sur la vue d’information | Raccourci contextuel ou navigation de menu | Garder le contexte de retour et les consignes utiles. Suspendre les commandes de déplacement qui appartiennent à cette navigation. |
| Parcourir | Glisser depuis une zone admissible | Stick droit quand la carte a le focus, croix ou flèches en mode curseur | Déplacer seulement la vue cartographique. Dépasser le seuil de glissement annule la sélection provisoire. |
| Agrandir ou réduire | Commandes de zoom à un doigt ou molette. Pincement à qualifier séparément. | Commandes réaffectables avec répétition bornée | Conserver sous le pointeur ou le curseur la même position logique tant que les limites publiques le permettent. |
| Recentrer | Commande dédiée | Action de recentrage | Revenir sur le joueur. Le suivi automatique est réglable. Un déplacement manuel suspend le suivi jusqu’à recentrage ou changement d’étage selon la préférence. |
| Consulter | Contact puis relâchement sur une position valide | Déplacer le curseur puis demander le détail | Afficher uniquement les renseignements permis. Si plusieurs repères autorisés coïncident, proposer leur sélection sans en déduire d’autres. |
| Lire la légende et filtrer | Ouvrir les catégories et régler leur visibilité | Naviguer, basculer une catégorie et revenir | Proposer icônes, motifs et libellés français distinguables sans dépendre de la couleur. N’énumérer aucune catégorie secrète. |
| Revenir | Fermer le détail puis la carte | Annuler puis rendre le focus | Retrouver la scène, le panneau et la direction d’origine. Aucune cible, déplacement, dépense ou répétition de bouton implicite. |

Le zoom, le déplacement de la vue, les filtres et la consultation ne consomment aucun tour supplémentaire. L’écoulement éventuel du temps reste celui de la scène de référence. La sélection cartographique ne déclenche ni marche automatique, ni attaque, ni déplacement du personnage. Toute future action de jeu devra passer par une intention distincte et une vérification d’éligibilité.

### Entrées et actualisation

- Appliquer la transformation inverse de la sortie vers le rôle, puis celle de la carte vers ses coordonnées logiques. Vérifier les marges, le recadrage, les limites et la révision de la carte avant de sélectionner une case. La caméra de jeu et la caméra cartographique restent indépendantes.
- [EXP-0013](../experiments/EXP-0013-input.md) démontre qu’un second contact du même périphérique sur un rôle annule la sélection provisoire. Le pincement n’est donc pas disponible dans ce routeur. Avant d’ajouter ce geste, identifier les contacts par [identité de pointeur Android](https://developer.android.com/develop/ui/views/touch-and-input/gestures/multi), annuler tout clic provisoire et éprouver les changements d’ordre, le retrait d’un doigt et l’interruption du geste.
- Recalculer les faits visibles après chaque étape pertinente, même si une présentation intermédiaire est omise. Afficher la plus récente vue complète compatible avec le contexte. Quand un repère disparaît, annuler son détail et son annonce. Les mouvements interpolés ne doivent pas tracer une position cachée entre deux observations.
- Si une sortie ralentit ou se perd, invalider toute interaction périmée. Prioriser le retrait d’une donnée révoquée sur les animations. En l’absence d’une nouvelle vue fiable, afficher une surface neutre au prochain rendu. À la réapparition, présenter la vue courante. Une veille ou une inversion annule le geste commencé. Ne jamais interpréter le dernier relâchement comme une sélection sur le nouvel étage.

## Prévenir les révélations indirectes

**Test de référence proposé.** Préparer deux états de test aux mêmes informations autorisées, avec une seule différence cachée. Exemple, un piège absent dans un cas, présent mais non révélé dans l’autre. Appliquer les mêmes gestes, zooms et déplacements. À entrées identiques, les vues publiées et réponses observables doivent être identiques jusqu’à la révélation permise.

1. Comparer les tuiles, masques, détails, icônes, ombres, effets, libellés, curseurs et repères hors cadre. Recouper avec les [essais de champ de vision étendu](VISUAL_ENHANCEMENTS.md). Une texture ou un thème de mod ne peut contourner le masque.
2. Comparer l’ordre de navigation, la possibilité de sélectionner, les catégories de légende, compteurs, indications d’absence, sons, vibrations, textes accessibles et notifications de [succès](ACHIEVEMENTS.md). Un filtre vide ne doit pas confirmer la présence d’un objet caché.
3. Vérifier que les bornes du déplacement, le zoom minimal, le cadrage d’ensemble et le recentrage ne trahissent ni étendue inconnue, ni objectif caché. Utiliser uniquement des limites déjà publiques ou une fenêtre neutre. Un calcul de chemin ou de distance passant par une zone inconnue reste indisponible.
4. Activer temporairement une seule permission, puis la retirer. Vérifier que le terrain et les catégories non concernés restent identiques. Purger les détails devenus interdits, y compris les résultats de recherche et les aides hors écran.
5. Répéter après changement d’acteur, d’étage, de slot, de profil et de langue. Empêcher la réapparition d’une connaissance d’une autre partie au même numéro d’étage. Une préférence de zoom n’embarque aucune carte découverte.

## Activation, coûts et qualification

**Vanilla** conserve la mini-carte et les commandes d’origine. **Enhanced** demande `ui.map` et sa dépendance `ui.modern`. **Custom** permet de choisir la carte sans activer le sac moderne. Le [registre actuel](../architecture/FEATURE_FLAGS.md) autorise ce changement à une frontière de scène. Prévoir des réglages distincts de suivi, de catégories, de zoom et de légende sans changer les permissions. Une catégorie ou une règle de visibilité inconnue impose de masquer le détail incertain et, si la fidélité de la carte entière est douteuse, de revenir à la vue d’origine. Appliquer les changements de présentation hors geste. Recharger la vue lors d’un changement de contenu autorisé.

- Tester indépendamment carte, inventaire, raccourcis, caméra étendue et effets visuels. Une autre option désactivée ne doit pas faire disparaître le seul chemin de retour. La carte moderne ne modifie pas la sauvegarde native, le générateur aléatoire ni la progression des objectifs.
- Refaire les tests par [niveau de mod](../research/MOD_COMPATIBILITY.md) avec icônes agrandies, effets de révélation modifiés, placement scripté, grille et catégories étendues, puis logique exécutable remplacée. Vérifier aussi un étage aléatoire portant le même identifiant de catalogue.
- Mesurer publication de la vue, calcul des changements, dessin, mémoire d’index, délai de mise à jour après révélation et délai de retrait après révocation. Comparer carte fermée, stable, parcourue et mise à jour sous accélération, avec une ou deux sorties. Réduire les présentations statiques sans modifier les règles du jeu.
- L’acceptation exige zéro information interdite dans les cas comparés, zéro commande de jeu issue d’un geste de consultation, et concordance des informations autorisées avec la référence. Le seuil de latence tactile et le budget de calcul restent à mesurer sur les appareils cibles.

---

## TLDR

- La carte distingue le terrain découvert, les repères visibles et les cibles autorisées.
- Le joueur peut explorer la carte sans déplacer son personnage. Un écran unique et un seul doigt suffisent au parcours prévu.
- Le pincement et les règles réelles de brouillard restent à éprouver. Une scène non reconnue retrouve sa présentation d’origine.
