# Rythme des donjons, raccourcis de capacités, textes et cinématiques

Le [temps réel](../experiments/QOL-005-temps-reel.md) est facultatif. En pause, choisir « Rythme en donjon » puis valider. Le lecteur mémorise le choix. Les dialogues, la ville et les menus conservent leurs commandes.

En [course libre](../experiments/QOL-006-course.md), incliner le stick gauche pour doser la vitesse et le relâcher pour s’arrêter. A permet de frapper en courant. La gâchette gauche ou C donne une courte ruée dans la direction du déplacement. La ruée ne rend pas invulnérable. Pour éviter une frappe annoncée, quitter sa trajectoire avant l’impact. Le partenaire peut contourner la zone dangereuse dans la même salle ou attendre. R2 ouvre toujours le losange.

**Spécification fonctionnelle · §§11, 12, 18 à 20.** Le [losange des capacités](../experiments/QOL-004-losange.md) a été éprouvé dans le premier donjon et pendant la rencontre sur la plage. L’accélération de texte et le passage de scène restent à qualifier.

[La navigation commune](../architecture/UI.md) définit l’annulation, la confirmation unique et la reprise. Les règles propres au [sac](INVENTORY.md) et à la [carte](INTERACTIVE_MAP.md) sont séparées.

## Déclencher une capacité

Au tour du meneur, maintenir la gâchette et appuyer sur le bouton de la capacité. L’ordre suit les quatre lignes de « Cap. ». Réorganiser cette liste change donc les raccourcis. Le geste fonctionne dès l’appui, sans attendre la fin de l’animation. Relâcher la gâchette seule annule.

**La direction reste celle du personnage.** Aucune cible à désigner. La croix ne déplace ni ne tourne le meneur pendant le choix. Les commandes ordinaires de direction, le favori L + A, les capacités liées et les détails restent accessibles hors du losange.

| Accès | Geste |
|---|---|
| Android en affichage adaptatif | R2 puis A, B, X ou Y pour les emplacements 1 à 4. R3 permet de revenir à l’affichage DS et aux commandes d’origine. |
| Android en affichage DS et en temps réel | R2 ouvre également le losange. Sa position dépend de la place disponible et du nombre d’écrans. |
| Manette XInput sous Windows | RT puis A, B, X ou Y. Les boutons suivent la disposition Xbox. |
| Clavier Windows | Maj puis l’une des quatre premières touches numériques au-dessus des lettres. |
| Toucher ou clic | Toucher le rappel lorsqu’il apparaît puis une capacité. Le bouton central annule. Un glissement hors de la case annule l’appui. |

Les [profils de contrôle](../architecture/INPUT.md) personnalisables restent un chantier distinct. Les étiquettes Android correspondent à la disposition Thor. Le mode Xbox du système et les manettes externes sur Android restent à vérifier.

1. **Armer.** La gâchette seule ne lance rien. Un bouton tenu avant elle doit être relâché puis pressé de nouveau. Dans le même lot au même instant, traiter le modificateur avant le bouton. Réunir les signaux axe et bouton décrivant une même gâchette.
2. **Choisir.** Capturer l’emplacement jusqu’au relâchement. En menu, donner la priorité au menu. Empêcher qu’une combinaison refusée en exploration produise à la place une action ordinaire. Ne mettre aucune seconde attaque en attente.
3. **Vérifier.** Transmettre acteur, emplacement, capacité attendue, direction, contexte et cible éventuelle. Relire PP, statut, portée, liens éventuels entre capacités, interdictions du lieu et demande de confirmation. Ne pas deviner l’existence d’une cible dissimulée pour griser une commande.
4. **Décider.** Conserver les étapes d’orientation et de choix exigées. Si l’identité de l’acteur, la capacité ou la proposition change, demander une nouvelle décision. Une annulation avant engagement ne dépense aucune ressource. Une sortie du menu ne répète pas la dernière pression.
5. **Comparer.** Après engagement, appliquer le traitement de référence, y compris si l’attaque échoue ou manque sa cible. Vérifier tours, PP, PV, objets affectés, direction, cibles, effets secondaires, événements et état du générateur aléatoire. Rendre les coûts effectifs lisibles avant la décision suivante.

Une capacité liée, remplacée en cours de menu ou ajoutée au-delà des quatre premiers emplacements reste accessible par la sélection d’origine tant que son traitement rapide n’est pas qualifié. Conserver un moyen d’ouvrir cette sélection avec tout profil.

## Régler les textes

Proposer **originale, lente, normale, rapide, très rapide et instantanée**. Le [schéma v1](../architecture/CONFIGURATION.md) valide déjà ces six valeurs et conserve par défaut la vitesse originale. Les quatre vitesses intermédiaires règleront le débit de révélation des seules portions de texte reconnues. Leur débit précis sera fixé après essais de lecture en français. Le mode instantané révèle la portion autorisée jusqu’à la prochaine barrière.

- Ouvrir depuis les réglages, prévisualiser sur un texte synthétique, appliquer à la prochaine portion sûre ou abandonner. Changer la vitesse dans une conversation conserve la portion déjà affichée, le locuteur, la page, les choix et la réponse attendue.
- Découper selon les commandes du format, puis selon les caractères perçus par le lecteur. Préserver les accents combinés, ligatures, couleurs, noms variables, icônes de commande et retours de paragraphe. L’[annexe Unicode sur la segmentation](https://www.unicode.org/reports/tr29/) fournit un point de départ pour les groupes de caractères. Vérifier séparément la composition de la police chargée.
- Une pause obligatoire, une attente d’entrée, un choix, une instruction de script, une synchronisation sonore ou animée gardent leur effet et leur ordre. Une pression qui révèle la fin d’une ligne ne doit pas accepter le premier choix devenu visible. Les répétitions système restent sans effet sur la réponse.
- Les délais du scénario suivent l’[horloge de référence](../architecture/TIME_MANAGEMENT.md). L’interaction moderne et les confirmations restent au temps réel. Distinguer vitesse de texte et accélération globale. Vérifier à ×1 puis aux multiplicateurs soutenus que masquer des présentations intermédiaires ne supprime aucune étape.
- Face à une commande inconnue, à une table linguistique incomplète ou à une attente impossible à distinguer d’un effet logique, conserver le lecteur d’origine pour le passage. Aucune hypothèse de compatibilité à partir du seul nombre de tables européennes.

**Référence documentaire.** [Ren’Py sépare les attentes et les pauses du texte](https://www.renpy.org/doc/html/text.html) et [distingue les préférences de passage avant et après un choix](https://www.renpy.org/doc/html/screen_actions.html). Cette distinction aide à construire les cas d’essai. Les commandes propres au jeu doivent être caractérisées sur leur format réel.

## Passer une cinématique sans perdre de décision

**Portée.** Permettre le passage dès la première lecture pour les segments dont les effets ont été vérifiés. À l’entrée d’une scène et pendant sa lecture, une commande réaffectable ou son équivalent tactile ouvre la proposition. Indiquer si elle mène au prochain choix ou à la fin de la scène, sans révéler la suite. Expliquer une indisponibilité sur place.

| Situation | Comportement attendu |
|---|---|
| Demande en cours de scène | Arrêter à une limite de décision sûre. Ne jamais interpréter le déclencheur comme une réponse. Demander confirmation avec retour accessible sans délai imposé. |
| Annulation avant confirmation, contrôleur perdu ou mise en veille | Abandonner la demande. Retrouver la lecture au point atteint, avec ses attentes et sans nouvel effet. À la reprise, exiger un retour au neutre. |
| Passage confirmé | Exécuter les instructions nécessaires dans leur ordre. Omettre seulement les présentations identifiées comme facultatives. Respecter les effets, attentes logiques et transitions. Préserver les événements [audio](../architecture/AUDIO.md) utiles au scénario et éviter la restitution tardive de sons périmés. Interdire toute nouvelle confirmation concurrente. |
| Choix, saisie de nom, sélection de récompense, stockage ou décision irréversible | Reprendre le parcours normal **avant** cette étape. Attendre la réponse explicite. Le passage ne donne aucune autorisation générale pour la suite. |
| Annulation après le début du passage | Arrêter de masquer les présentations au prochain point sûr. Ne rétablir aucun état antérieur et ne rejouer aucune instruction déjà engagée. |
| Segment inconnu ou profil incompatible | Laisser la scène se dérouler normalement. Si une limite imprévue apparaît pendant l’exécution, rendre la présentation dès la prochaine limite sûre, conserver l’état atteint et suspendre cette fonction pour le segment. |

**Garde-fou proposé.** Qualifier les segments par révision du contenu, script, intervalle, préconditions d’entrée et point d’arrêt. Invalider la qualification après changement du script, des ressources nécessaires ou de la logique exécutée. Une instruction opaque susceptible d’agir sur la progression interdit de proposer le passage en amont. Interdire les sauts arbitraires de compteur de programme, la fixation directe de drapeaux et l’injection d’un état final préfabriqué.

**Recette comparative.** Depuis la même sauvegarde normale ou le même départ reproductible, rejouer chaque branche par lecture complète puis avec passage demandé au début, au milieu et juste avant la limite. Donner les mêmes réponses. Comparer à chaque décision et à la sortie les variables et drapeaux, mission, récompenses, objets, argent, équipe, PV et PP, acteur, position, direction, scène suivante, événements, état aléatoire et disponibilité de la sauvegarde. Comparer le résultat d’une sauvegarde normale puis d’un rechargement. Toute différence persistante inexpliquée retire le segment de la liste qualifiée.

Conserver pour chaque version le nombre de segments recensés, qualifiés, bloqués et inconnus, les branches réellement essayées et le premier écart de chaque échec. Une scène partiellement qualifiée ne compte pas comme entièrement franchissable. Une scène de mod n’hérite pas du résultat de la scène remplacée.

## Activation indépendante et essais à mener

| Option de la [configuration](../architecture/CONFIGURATION.md) | Changement et repli | Coût et risque à mesurer |
|---|---|---|
| `controls.moves` | Appliquer hors geste et décision active, après retour au neutre. Repli par le menu des capacités. | Délai de prise en compte, double déclenchement, refus puis fuite vers la commande ordinaire. |
| `qol.text_speed` | Appliquer au prochain segment reconnu. Repli sur la vitesse et les commandes originales. | Construction du texte, appels de script, lisibilité française, synchronisation des voix et animations éventuelles. |
| `qol.skip` | Activer à une frontière de scène. En cours de lecture, proposer l’action aux points sûrs qualifiés. Repli par lecture normale. | Durée CPU du passage, files audio, mémoire de transition, délai avant retour ou choix. |

- **Vanilla** maintient les trois comportements d’origine. Dans le [registre](../architecture/FEATURE_FLAGS.md), **Enhanced** active les raccourcis et le réglage de vitesse. Le passage de scène demeure désactivé dans ce préréglage. **Custom** permet de le demander séparément. Pour les deux options immédiates, publier entre deux actions et respecter toute échéance plus tardive du lot. Un réglage de confort seul ne modifie pas les données natives ni ne déclenche un succès.
- Tester les huit combinaisons activées ou désactivées sur une scène témoin, avec et sans interface moderne. Inclure deux commandes simultanées, maintien pendant un changement de menu, échec coûteux, choix sans réponse, annulation et perte d’écran. [EXP-0005](../experiments/EXP-0005-time.md) et [EXP-0013](../experiments/EXP-0013-input.md) fournissent les bases synthétiques. Les scénarios de jeu restent ouverts.
- Répéter par [niveau de modification](../research/MOD_COMPATIBILITY.md) avec portrait ou police, capacité et traduction, script et choix ajoutés, table étendue, puis instruction ou exécutable modifié. Distinguer refus prudent, repli fonctionnel et équivalence démontrée. Un succès sur un niveau ne valide aucun des suivants.

---

## TLDR

- Le raccourci respecte la direction, les PP, les confirmations et le coût réel du tour.
- Le texte instantané s’arrête aux pauses, synchronisations et choix obligatoires.
- Une scène peut être passée dès la première lecture après vérification de ses effets. Les scènes inconnues restent en lecture normale.
