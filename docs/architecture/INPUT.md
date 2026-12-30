# Entrées, raccourcis et retour haptique

En [course libre](../experiments/QOL-006-course.md), le stick gauche conserve ses deux composantes après une zone morte radiale. Les valeurs signées vont de −127 à 127, avec Y positif vers le bas. La croix et le clavier fournissent la direction à pleine vitesse quand le stick est neutre. L2, LT ou C donne une impulsion sur le front d’appui. Les boutons DS restent disponibles pour le mode classique, les menus et le choix d’orientation. Le stick droit garde sa fonction de caméra. Le lecteur transmet une seule mesure par pas et le contrôleur la consomme même hors donjon.

Le [losange du meneur](../experiments/QOL-004-losange.md) capte R2 et le premier appui admissible du même périphérique. Le relâchement annule le choix. Les directions et boutons capturés doivent revenir au neutre avant de reprendre leur rôle ordinaire. Les fenêtres de décision gardent la priorité. Un refus ne se transforme jamais en attaque normale.

La combinaison L3 et R3 ouvre les options. Les [quatre réglages initiaux](../experiments/M00-options-paint.md) sont complétés par [Rythme en donjon](../experiments/QOL-005-temps-reel.md). Les directions modifient une sélection temporaire. A applique le choix et B annule. Sous Windows, F1 et la barre d’aide ouvrent aussi le panneau. Le changement de rythme exige une nouvelle pression après la reprise.

En temps réel, le retrait de la manette active en donjon ouvre les options. Un appui antérieur ne doit pas les valider. Sur une animation engagée, garder la gâchette enfoncée ouvre le losange à la prochaine décision valide du meneur. Après un menu du jeu, seul l’affichage peut se réarmer, jamais la capacité. L’attente sur la carte ou dans le losange ne crée aucune action à rattraper. B + A garde son sens de repos volontaire avec répétition cadencée.

Les [contrôles de manettes Android](../experiments/M06-controller.md) suivent les identifiants séparément. Lors d’un [ajout, retrait ou changement de périphérique](https://developer.android.com/reference/android/hardware/input/InputManager.InputDeviceListener), l’activité annule les touches, les deux clics de stick, les contacts de jeu et le geste du menu de cette source. Un retour au neutre ne libère que le stick correspondant.

Un [contact Android bref](../experiments/M06-displays-host.md) reste disponible jusqu’à la prochaine trame de jeu. Redimensionner ou retirer la surface, annuler le geste ou débrancher le périphérique écarte aussi le contact déjà relâché. Le retrait d’une ancienne vue ne doit pas annuler un geste commencé sur sa remplaçante.

Le [menu des options](../experiments/M00-options-host.md) ne reçoit les actions que sur sa vue courante, pendant que l’activité est au premier plan. La perte de focus, la pause, le redimensionnement ou le changement d’hôte annulent le geste. Une pression ne peut se terminer sur un autre contact ou périphérique.

[INPUT-002](../experiments/M03-input.md) relie les touches physiques, les états XInput et la souris aux registres du jeu. L’échantillonnage suit la trame invitée. La perte de focus annule tous les appuis avant reprise.

Les [commandes de pause](../experiments/M00-profiles.md) conservent les clics isolés et permettent d’annuler les modifications. La combinaison des sticks et les zones tactiles sont vérifiées sur hôte. L’essai réel sur les deux écrans reste à faire.

**Architecture proposée.** Chaque action du joueur a un seul destinataire à un instant donné. La plateforme décrit ce qui a changé sur un périphérique. Le routeur Rust décide quelle commande cela représente dans le contexte actif. La [simulation](SIMULATION.md) décide si une action de jeu est légale.

**État vérifié.** Le [laboratoire Android](../../apps/android-lab/java/LabActivity.java) sait injecter localement un contact au centre de chaque vue et une paire enfoncement/relâchement sur le bouton Android A. Les [observations matérielles](../experiments/EXP-0004-thor.md) précisent les essais réellement effectués. L’injection directe dans une vue ou une activité ne traverse pas toute la chaîne des contrôleurs. Les profils, le routage final et les vibrations restent à qualifier. Les [modes de la Thor](../research/AYN_THOR.md) et les [bibliothèques candidates](../research/ANDROID.md) motivent cette découpe.

[EXP-0013](../experiments/EXP-0013-input.md) vérifie la transformation des coordonnées et les pertes de contact sur données synthétiques. Le laboratoire de mesures se ferme au toucher réel afin de rendre la main. Ses compteurs techniques ne constituent pas une calibration.

## Options Enhanced sur Thor

Cliquer sur les deux sticks ensemble ouvre le [menu de pause](../experiments/EXP-0081-options.md). Le clic isolé agit au relâchement. L3 change la fluidité, R3 change la disposition et R3 maintenu au moins 600 ms commande le relief. Dans le menu, haut et bas sélectionnent la ligne, gauche et droite changent la valeur. A applique et B annule. Les flèches et les actions en bas sont tactiles. Le mode DS suspend le relief sans effacer sa préférence.

## Des événements physiques aux commandes

1. **Capturer.** Un propriétaire par source copie dans un tampon borné le type de périphérique, son identifiant de connexion, la fenêtre et sa génération, l’horodatage monotone, le numéro d’ordre, le code, la phase et la valeur brute. Aucun objet Java emprunté ne franchit le rappel. Enregistrer aussi l’instant de réception pour distinguer attente système et attente interne.
2. **Normaliser.** Le profil de connexion convertit axes et boutons vers des positions physiques, par exemple sud, est, ou gâchette droite. Les lettres présentées dépendent du contrôleur et du mode Thor ou Xbox. Éviter de déduire une position de la seule lettre A. L’[identifiant de contrôleur Android](https://developer.android.com/reference/android/view/InputDevice#getControllerNumber()) peut changer. Le [descripteur](https://developer.android.com/reference/android/view/InputDevice#getDescriptor()) peut être commun à plusieurs collections. Les préférences du profil ne servent jamais d’identité d’une connexion active.
3. **Arbitrer.** Consulter une table immuable préparée depuis la [configuration](CONFIGURATION.md). Ordre proposé, du plus prioritaire au moins prioritaire, pour les événements appartenant à l’application. Annulation de sécurité, capture de réaffectation, décision modale, navigation active, raccourci de contexte, commande ordinaire. L’interface consomme une action au plus une fois. Les commandes système restent à l’hôte.
4. **Dater.** Appliquer à la prochaine échéance d’entrée encore ouverte par le moteur, dans un ordre stable si deux événements ont la même date. Les [dates Android](https://developer.android.com/reference/android/view/InputEvent#getEventTime()) utilisent la base [uptime](https://developer.android.com/reference/android/os/SystemClock), qui exclut le sommeil profond. Réétablir l’ancre à la reprise. Ne pas comparer directement des millisecondes Android à un `Instant` Rust. Pour le [rejeu](REPLAYS.md), consigner l’action résolue, ses paramètres, son ordre et son cycle effectif.
5. **Acquitter.** Le moteur retourne un résultat identifié, une demande de confirmation ou un motif de refus. L’[interface](UI.md) affiche le résultat et les coûts constatés. Elle n’anticipe aucune dépense. Un contrôle affiché depuis un état trop ancien doit être revalidé avant toute mutation.

Les mises à jour successives d’un axe peuvent être regroupées seulement après extraction des franchissements de seuil importants. Ne jamais écraser une transition enfoncé/relâché ou un début/fin de geste. Réserver un chemin prioritaire d’annulation. En cas de débordement irrécupérable, neutraliser la source et demander une nouvelle position neutre avant reprise. Signaler l’interruption dans la trace. Mesurer les pertes, le délai réception → étape d’application et le délai jusqu’à l’image visible.

## Deux configurations de départ

Les associations ci-dessous servent aux premiers essais. Aucun mappage physique particulier de la Thor n’est présumé. Changer les touches de navigation sans changer les règles du jeu doit rester possible dans les deux profils.

| Usage | Manette ou Thor | Clavier et souris sur PC | Tactile |
|---|---|---|---|
| Déplacement et direction | Croix. Stick gauche en option, huit directions en déplacement et quatre en menu par défaut. | Flèches simultanées pour les diagonales. Bloc de déplacement secondaire réaffectable selon la disposition du clavier. | En vue d’origine, un contact unique vers la zone du stylet. Aucun geste de caméra implicite. |
| Actions d’origine | ABXY, L/R, Start et Select selon le profil de référence. | Exemple de départ, positions physiques correspondant à Z/X/A/S sur clavier US pour ABXY, Q/W pour L/R, Entrée et Retour arrière pour Start et Select. Afficher les légendes locales. | Clic primaire ou contact sur l’image tactile. Garder la correspondance après inversion. |
| Confirmer, annuler, naviguer | Boutons indiqués par le profil et rappels des commandes disponibles. | Entrée, Échap et flèches dans l’interface moderne. La saisie de texte reçoit le texte composé, sans raccourcis de jeu. | Une seule activation au relâchement dans la cible après un contact admissible. |
| Capacités | R2 sur Thor ou RT sous Windows puis A/B/X/Y pour les emplacements 1/2/3/4. | Maj et positions 1 à 4 de la rangée numérique, ou clic sur le losange. | Rappel R2 et cases affichées sur le panneau de jeu adaptatif. |
| Carte, raccourcis et accélération | Stick droit pour parcourir la carte quand elle détient le focus. L2 en maintien pour accélérer si disponible et libre. L3, R3 et touches supplémentaires accessibles si l’hôte les expose. | Glisser et molette dans la carte. Exemple de maintien pour accélérer, Tab hors navigation de formulaire. | Pincement, glissement et sélection distincts. Aucune commande ne demande simultanément une main sur chaque dalle. |

Le profil Vanilla expose les commandes d’origine et la correspondance du stylet. Les gestes et raccourcis enrichis restent inactifs par défaut. Enhanced ajoute les commandes autorisées par les capacités reconnues du moteur. Custom permet de définir les associations par contexte et périphérique, le maintien ou la bascule, les zones mortes, l’inversion des axes et les répétitions de navigation. Un changement de profil annule les touches déjà maintenues. Bloquer les conflits ambigus et préserver un moyen d’annuler ou de réinitialiser sans manette.

Sur PC, [winit](https://docs.rs/winit/0.30.13/winit/event/struct.KeyEvent.html) distingue position physique, touche logique, texte et répétition. Tester AZERTY et QWERTY puis les manettes filaires et sans fil. Les profils exportés contiennent les identifiants d’action et les préférences versionnées. Écarter numéros de connexion temporaires et identifiants matériels personnels.

## Résoudre les cas ambigus

- **Gâchette et croix dupliquées.** Regrouper les variantes bouton, axe de gâchette, frein ou accélérateur pour un même contrôle après calibration. Idem pour les axes de croix et les touches directionnelles. Utiliser la [plage déclarée](https://developer.android.com/reference/android/view/InputDevice.MotionRange) et une hystérésis. Exemple à éprouver, activation à 0,65 et relâchement à 0,45 sur une course normalisée. Un seul front au passage du seuil, même en mode mixte. Une valeur analogique résiduelle ne doit pas entretenir un maintien.
- **Directions simultanées.** Pour la commande moderne, deux directions adjacentes forment une diagonale. Deux directions opposées neutralisent l’axe en cause. Pour le chemin d’origine, préserver le comportement observé du programme, y compris les combinaisons licites. Distinguer maintien continu et répétition de menu temporisée en temps réel. Ignorer les répétitions du système pour les décisions, dépenses et bascules.
- **Capacité rapide.** Dès que la gâchette est active en exploration et qu’un emplacement est sollicité, capturer le bouton jusqu’au relâchement. Le modificateur seul ne déclenche aucune action ordinaire. Si le bouton était déjà consommé avant la gâchette, exiger un nouveau front. En cas de simultanéité dans le même lot et au même instant, traiter le modificateur en premier. Hors contexte, préserver la commande du menu. Un bouton refusé en contexte ne devient jamais une attaque ordinaire.
- **Résolution du tour.** L’intention porte l’acteur, la direction, l’emplacement et l’identité attendue de la capacité, avec la révision du contexte. Vérifier de nouveau PP (points d’utilisation), statut, restrictions, capacité liée, cible, portée et confirmation requise. L’autorité d’exécution suit le même traitement que la commande d’origine, y compris en cas d’échec. Comparer tour, PP, cibles, effets et état aléatoire à ce parcours. Deux boutons dans la même fenêtre de décision ne créent pas deux tours en attente. Si l’équivalence d’un mod est inconnue, revenir à la sélection d’origine.
- **Carte ou inventaire tactile.** L’identité du geste associe périphérique, panneau, génération de mise en page et `pointerId`. Capturer la destination au début. Les indices de doigts peuvent changer. Le début d’un pincement annule le clic potentiel. Sur `ACTION_CANCEL`, disparition de la surface ou transformation périmée, annuler sans sélection. Appliquer le [calcul inverse de l’affichage](DISPLAYS.md) puis les règles de la [carte](../features/INTERACTIVE_MAP.md) ou de l’[inventaire](../features/INVENTORY.md).
- **Perte de focus.** Sur retrait d’un périphérique, synthétiser les relâchements pour ses contributions seules. Annuler les gestes de la fenêtre sortante. Lors d’une interruption externe, vider les raccourcis, revenir à ×1 et exiger le retour au neutre. Un événement retardé d’une ancienne connexion reste invalide, même si le système réutilise le numéro.

## Vibrations et vérification

Conserver le choix de l’utilisateur, l’intensité, la durée maximale et les catégories d’événements dans le profil. Associer une impulsion à un événement acquitté. Coalescer les sollicitations rapprochées pendant l’accélération. Choisir le contrôleur actif si son service est disponible. Ne pas faire vibrer l’appareil principal par surprise en cas de déconnexion d’une manette. En l’absence d’amplitude réglable ou de permission, appliquer le repli prévu par le profil ou rester silencieux. Interrompre la commande à la pause, au retrait et à la désactivation.

Les tests du routeur doivent comparer le journal attendu à des flux synthétiques couvrant un doublon axe/bouton, un relâchement perdu, deux contacts intervertis, une inversion des écrans, un changement de profil et un ancien contexte. Puis répéter physiquement les mêmes cas en mode Thor, Xbox, clavier et manette externe. Vérifier que le son ou la vibration intervient au plus une fois et qu’une déconnexion n’active ni commande ni dépense.

---

## TLDR

- Une pression doit produire une seule action, même si le système fournit plusieurs événements pour le même geste.
- Le raccourci de capacité utilise les mêmes restrictions, confirmations et tours que la commande d’origine.
- Les associations proposées restent remappables et demandent encore une vérification physique par profil.
