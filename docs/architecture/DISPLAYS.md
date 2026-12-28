# Deux rôles de jeu, une ou deux sorties

Le [retrait d’une manette ou d’un écran tactile](../experiments/M06-controller.md) invalide les gestes de ce périphérique dans le menu et sur les deux surfaces. La réutilisation de son identifiant ne permet pas de terminer un appui antérieur.

Le [banc de changement d’écran Android](../experiments/M06-displays-host.md) contrôle une commande relâchée avant le pas suivant. Chaque surface possède son contact. Un changement de géométrie invalide son point et ses boutons virtuels en attente. L’autre écran reste utilisable même avec le même identifiant de périphérique.

[Sur Windows](../experiments/M03-displays.md), F2 passe des panneaux côte à côte à la vue verticale puis aux deux fenêtres. F3 inverse les rôles. Le changement invalide les prises du pointeur et tous les jetons remplacés avant d’admettre les nouveaux événements.

La [commande PC](../experiments/M03-input.md) utilise le même placement que le rendu. Le panneau inférieur conserve le rôle tactile après permutation. Le retrait d’une disposition invalide les événements tardifs.

**Architecture proposée.** La vue principale porte l’action et tout ce qui conditionne une décision immédiate. La vue d’information porte les détails consultables et les commandes complémentaires. Le joueur peut les inverser, les réunir, n’en agrandir qu’une ou conserver la disposition d’origine. La disparition d’un panneau ne doit supprimer ni un choix, ni une sortie de menu, ni la possibilité d’annuler.

Les parcours ci-dessous décrivent des besoins et des états à éprouver. La validation des maquettes et de l’ergonomie interviendra avant toute implémentation d’interface de jeu.

## Ce qui existe

**VERIFIED, code de laboratoire.** [LabActivity](../../apps/android-lab/java/LabActivity.java) place une `SurfaceView` dans l’activité et une autre dans une `Presentation` quand il trouve un seul affichage secondaire actif autorisé pour les présentations. Deux fils de rendu disposent chacun d’une boucle Android. Un seul rappel de l’activité donne le temps écoulé à Rust. Le [pont natif](../../apps/android-lab/src/lib.rs) partage l’appareil graphique et distingue la surface de chaque fil. La mire est synthétique. Chaque vue produit sa propre image de test.

Le laboratoire ignore un ensemble ambigu de candidats. À lui seul, un seul candidat ne prouve pas qu’il s’agit du panneau intégré. Le mode à une surface du labo ne compose pas encore les deux vues de jeu. Consulter [EXP-0004](../experiments/EXP-0004-thor.md) pour les essais physiques, [la recherche Thor](../research/AYN_THOR.md) pour les démarrages depuis le bas et [l’audit Android](../research/ANDROID.md) pour la portée de `Choreographer`.

**Résultat sur la Thor.** La mire réglée à 60/60 donne environ 59,34 et 59,01 présentations par seconde observées par le compositeur. À 120/60, la sortie principale manque 49 intervalles sur la fenêtre mesurée. Garder 60 Hz comme cible. Les [transformations de coordonnées](../experiments/EXP-0013-input.md) du futur mode combiné ont été testées séparément.

## Identifier les sorties

| Objet proposé | Propriétaire | Ce qui le rend périmé |
|---|---|---|
| `DisplayDescriptor` | [Plateforme](PLATFORM.md). Identifiant d’exécution, type de connexion si disponible, état, tailles, rotation, densité, modes et fréquence courante. | Retrait, changement d’affichage ou nouvelle énumération. Les identifiants 0 et 4 observés sur la machine ne figurent pas dans un profil. |
| `SurfaceToken` | Hôte de la fenêtre. Génération de la fenêtre, compteur de vie de la surface et dimensions en pixels. | Destruction ou remplacement du producteur, changement incompatible de dimensions. L’adresse de l’objet ne donne aucun droit de réutilisation. |
| `LayoutRevision` | Coordinateur d’affichage Rust. Affectation des rôles, rectangles utiles, marges, destinations de dialogue et transformations de coordonnées. | Inversion, retrait, redimensionnement, changement des barres système ou du zoom qui modifie les cibles. |
| `ViewRevision` | [État d’interface](UI.md). Scène, contexte de décision et données visibles, associés à une étape de simulation. | Transition logique ou modification des actions proposées. Une cadence plus lente n’autorise pas des actions sur des données périmées. |

Le coordinateur conserve les préférences par rôle, sans confondre emplacement physique et rôle logique. Sur la Thor, sélectionner en priorité le panneau intégré reconnu. Un écran externe ou une destination incertaine exige un choix exprès avant toute diffusion de données de partie. Si le jeu démarre sur la dalle du bas et que la principale ne peut accueillir de présentation, conserver les deux vues sur la dalle disponible. Éprouver séparément un lancement contrôlé sur l’autre affichage sans créer de seconde session.

## Parcours à vérifier

Répartition initiale pour le profil enrichi. « Haut » et « bas » désignent ici les emplacements avant inversion. Les choix modaux ont toujours une destination active unique et restent actionnables à la manette. Les informations nécessaires au choix suivent le focus.

| Entrée et intention | Haut | Bas | Sortie ou repli |
|---|---|---|---|
| Rejoindre un étage, s’orienter et combattre | Exploration plein panneau dans le cadrage autorisé, déplacements, animations, cible, messages, alertes et dialogues. | [Carte découverte](../features/INTERACTIVE_MAP.md), équipe, PV et états. Accès aux statistiques, inventaire et capacités avec PP. | Retour à l’exploration après fermeture du détail. Si le bas disparaît, les alertes essentielles et le moyen de consulter la carte restent accessibles. |
| Examiner une case, une capacité ou un objet | Conserver la scène et la direction. Signaler si une cible ou une confirmation est requise. | Sélection, restrictions, coûts, quantité et détail. Lancer la même intention que le [raccourci physique](INPUT.md). | Annuler ne consomme aucun tour supplémentaire. Sur changement de scène, fermer la sélection périmée. |
| Entrer au village, chercher un lieu ou un personnage | Déplacement, bâtiments et interlocuteur courant. | Carte ou repères déjà connus, objectif actif et accès aux services disponibles. | Fermer le détail conserve l’orientation. Une interaction prend priorité sur les repères sans révéler un événement futur. |
| Ouvrir un menu ou l’[inventaire](../features/INVENTORY.md) | Contexte, catégorie et liste active selon la place. | Description de l’entrée courante, comparaison, actions et éventuelle cible. | Revenir à la même catégorie et au même élément s’il existe encore. En mono, le détail remplace temporairement la liste en conservant la sélection. |
| Entrer en boutique, décider d’une transaction | Offre ou inventaire, prix, quantité et fonds disponibles. | Description, capacité restante, total et sélection de quantité. | Un seul écran demande la validation finale avec le montant relu. En cas de retrait, réafficher le choix sans réémettre l’achat. |
| Lire ou accepter une mission | Liste, statut, objectif et résultat de la décision. | Étage, destination, contraintes et récompense connue de la mission sélectionnée. | Le retour restaure le défilement. Une mission expirée ou modifiée est vérifiée avant acceptation. |
| Suivre un dialogue ou une cinématique | Dialogue complet, étapes obligatoires et choix de scénario. | Informations compatibles, rappel des commandes ou simple image d’origine. Masquer les données susceptibles de divulguer la suite. | Une coupure, un changement de langue ou une inversion n’avance pas le texte. Les plans non reconnus reviennent aux deux images natives. |
| Sélectionner une équipe, une cible ou un profil | Liste et contraintes globales. | Caractéristiques de l’élément, comparaison, explication d’un refus. | Un changement de sélection met à jour les deux vues sans confirmer. Une sélection devenue invalide rend la validation indisponible. |
| Sauvegarder, reprendre ou exporter | Slot, profil de mods, conséquences de l’action, progression de l’écriture et erreur récupérable. | Détails compatibles et état du dernier point validé. | Une confirmation suit la fenêtre restante. Une opération déjà publiée n’est jamais rejouée. Le [service de slots](SAVE_SLOTS.md) reste propriétaire du résultat. |

## Publication et interruption

1. **Préparer.** La plateforme énumère les affichages autorisés et crée les vues avec le contexte de leur destination. En attente de taille valide, conserver le dernier agencement utilisable. Ne jamais configurer une surface de dimension nulle.
2. **Publier.** Calculer une affectation cohérente des rôles et les transformations tactiles. Publier leur révision ensemble. Les deux sorties consomment des états complets et immuables. Une liste et son détail doivent être liés à la même identité d’élément. Il peut exister un décalage visible entre les panneaux. Revalider chaque action sur l’état courant.
3. **Réagir.** Une nouvelle fréquence modifie l’échéance de la sortie concernée. L’invalidation d’un panneau statique par une entrée ou un message prioritaire demande une présentation dès que possible. Il n’existe aucune barrière qui oblige une image rapide à attendre un panneau statique.
4. **Retirer.** Sur perte de surface, invalider son jeton et annuler ses interactions. Arrêter les accès du [rendu](RENDERER.md) et acquitter le retrait avant de rendre la main à Android. Recalculer le repli, déplacer un dialogue actif avec son identité et rétablir les indications de navigation. Un relâchement tardif ne peut confirmer le dialogue déplacé.
5. **Revenir.** Réattribuer le panneau revenu avec de nouveaux jetons. Ne pas rejouer les contacts précédents, les images manquées ou les transactions. Une application sans aucune fenêtre visible suit la procédure de suspension de la [plateforme](PLATFORM.md).

### Du doigt au point logique

Partir du point local à la vue qui l’a effectivement reçu. Appliquer seulement les transformations encore nécessaires après conversion par l’hôte. Retrancher le décalage de la zone utile une seule fois. Pour une image de largeur `W` et hauteur `H` dans `[x₀, x₀+w[ × [y₀, y₀+h[`, rejeter les marges, puis calculer `floor((x−x₀)×W/w)` et `floor((y−y₀)×H/h)`. Les bornes droites et basses sont exclues. Une rotation ou un zoom supplémentaire demande l’inverse de la transformation réellement publiée. Refuser toute transformation dégénérée. L’interface haute définition utilise ses propres rectangles sans conversion intermédiaire en 256 × 192.

Vérifier quatre coins intérieurs, première position extérieure de chaque bord, centre, marges, zoom, inversion et apparition des barres système. Un test de boucle aller-retour sur chaque centre de pixel d’une image native doit retrouver son indice en agrandissement. En réduction, plusieurs pixels peuvent tomber dans le même point physique. Prévoir un agrandissement temporaire et tester la sélection au clavier.

## Reproduire sur PC

Prévoir deux fenêtres redimensionnables, puis une fenêtre regroupant deux rectangles. Simuler 1 920 × 1 080 et 1 240 × 1 080, des densités différentes, déplacement entre moniteurs, inversion, réduction, fermeture de la seconde fenêtre, entrée tactile simulée par souris et cadences inégales. Un test sans fenêtre injecte les changements de topologie dans le coordinateur. Ni ce test ni deux fenêtres sur un seul moniteur ne prouvent la synchronisation des deux dalles de la Thor.

---

## TLDR

- Le rôle de chaque écran se règle indépendamment du panneau physique et de son taux de rafraîchissement.
- Si une sortie disparaît, les actions nécessaires et la confirmation en cours restent accessibles sans double validation.
- Le laboratoire teste les surfaces. Les parcours, les transformations tactiles et le repli complet décrits ici restent à qualifier.
