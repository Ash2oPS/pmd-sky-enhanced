# Améliorations visuelles à valider

Le [menu de référence](../experiments/M03-video.md) sert de témoin au rendu sans transformation. Une substitution visuelle doit conserver la priorité du curseur, le texte et les pixels des plans non modifiés.

## Portraits et sprites facultatifs

Le [gestionnaire de visuels](../experiments/GFX-026-visuels.md) de la pause sépare l’installation des choix de rendu. Le mode **Compléter** vérifie chaque expression précise de la cartouche avant de consulter le pack. Le mode **Pack** donne la priorité aux dessins installés. Pour les animations, une pose incertaine garde son rendu natif. Préparer les variantes par forme exacte dans l’ordre Alternate, AltColor puis classique. La cartouche reste la dernière source de repli.

**Spécification fonctionnelle.** Le joueur ouvre les réglages graphiques depuis les paramètres généraux ou le menu de pause. Il choisit le panneau à régler, examine le résultat à la taille réelle, compare à l’original, puis applique ou annule. Les options non compatibles indiquent la raison et le cadrage de repli. La préparation d’une autre scène ou d’un pack attend une transition sûre. Les parcours restent à maqueter et à valider avant réalisation.

**M01.** La [référence native](../experiments/EXP-0031-native-video.md) vérifie la composition des deux écrans sur des motifs synthétiques. L’équivalence d’un effet Enhanced demande encore une comparaison en situation.

Le [rendu](../architecture/RENDERER.md) conserve les deux images de référence. Les [essais GPU](../experiments/EXP-0007-gpu.md) portent sur une mire synthétique. Les calculs de cette page sont géométriques. Aucun rendu amélioré du jeu ou gain de fluidité ne découle de ces essais.

## Relief facultatif des lieux et des donjons

Avec le lecteur Android en affichage adaptatif, maintenir R3 ou utiliser F6 pour activer le relief. Incliner le [stick droit](../experiments/GFX-025-camera.md) vers le côté à regarder, dans un village ou en donjon. Le relâcher pour revenir au centre. Le nord reste en haut, le stick gauche garde le déplacement et les menus restent fixes. L3 + R3 ouvre les options.

Le [mobilier en volume](../experiments/GFX-024-volumes.md) apparaît avec le réglage de relief existant. Les barreaux se détachent des poteaux dans la guilde. Les étals, les coffres et le pont ont leurs propres appuis à Bourg Trésor. Sur les autres cartes, les [silhouettes](../experiments/GFX-024-appuis.md) qui se frôlent peuvent se dresser séparément. Les menus, la logique et les sauvegardes restent indépendants de ces formes.

Sur les [cartes hors donjon](../experiments/EXP-0098-places.md), la perspective légère respecte le dessin des façades et les zones de marche. Les bâtiments, les rochers et le mobilier des lieux les plus fréquentés ont des formes indépendantes. Les autres cartes utilisent les plans et les contours reconnus. Les dialogues passent au premier plan.

Les [parois et les salles spéciales](../experiments/EXP-0102-scenery.md) suivent les motifs des tuiles. Au Bois aux Pommes, le feuillage se détache du tronc. Au Pinacle, le ciel défile derrière les colonnes. Les [escaliers](../experiments/EXP-0101-flights.md) comportent cinq marches qui montent ou s’enfoncent dans le sol.

Sur les [hauteurs rocheuses](../experiments/EXP-0104-contours.md), le contraste des facettes diminue vers le sommet pour garder les aplats du dessin.

Les [bassins et gouffres](../experiments/EXP-0105-bassins.md) suivent les contours du décor. L’eau descend de 9 pixels et dépose un peu d’écume sur les rives. La lave descend de 8 pixels, avec des veines dorées entre les croûtes et une lueur sur la roche. Les gouffres descendent de 25 pixels dans une brume animée. Les salles peintes conservent les dénivelés déjà présents. Les commandes et les règles de traversée ne changent pas.

En affichage adaptatif, le menu L3 + R3 permet d’activer le relief. Le raccourci est un appui long sur R3 ou F6. La [qualification hors écran](../experiments/EXP-0086-relief.md) distingue les étages observés des décors d’essai. Les menus, la carte, les chiffres et le journal ont des couches dédiées. La prochaine vérification porte sur les combats avec les deux sorties de la Thor, avec et sans relief.

## Ambiances des donjons

En relief, les [228 ambiances](../experiments/GFX-023-ambiances.md) varient avec le décor réellement chargé, l’étage et la météo active. La lumière se fixe sur les salles découvertes. Dans le Bois aux Pommes, le soleil perce le feuillage. Dans la Caverne Saline, le sel accroche la lumière sur les rives. Les ombres des personnages suivent la direction de la lumière et réagissent aux attaques.

Le rendu adaptatif 2D conserve la [passe de lumière](../experiments/EXP-0099-ambience.md) et ses halos le long des [contours des parois](../experiments/EXP-0104-contours.md). Il reste disponible si la projection échoue. Dans les deux modes, le voile garde la priorité et les chiffres et les fenêtres disposent de leurs propres couches.

Les effets vérifiés émettent brièvement selon leur intensité, le type et la phase de la capacité. Les cas de test en combat comprennent Écume, Charge, Lance-Boue, les coups ordinaires et les dégâts de poison. Le catalogue des lieux et la reconnaissance des animations ont des couvertures distinctes. Les réglages graphiques fins décrits ci-dessous restent une cible de conception.

## Quatre grandeurs indépendantes

- **Image du jeu.** La référence de chaque écran mesure 256 × 192 pixels. Toute donnée vidéo consultable par la logique reste fidèle au moteur invité.
- **Ressource.** Une texture ou une police peut proposer plus de détails. Sa taille physique ne change ni son point d’ancrage, ni sa durée, ni sa zone d’interaction logique.
- **Composition.** Les tuiles peuvent occuper une grille de pixels entiers, les textes une couche à haute définition et les lumières une cible réduite. Chaque couche doit conserver son ordre, ses masques et son alignement avec les autres.
- **Présentation.** Chaque sortie possède sa propre surface, sa fréquence et ses marges. La cadence des animations et les étapes de la simulation restent indépendantes de la fréquence demandée par l’écran.

## Cadrage fidèle sur Thor

Pour une surface utile `w × h`, utiliser `k = floor(min(w/256, h/192))` en agrandissement entier. Centrer le rectangle de dimensions `256k × 192k`. Répartir un pixel de marge impair toujours du même côté. Les chiffres ci-dessous supposent les [dimensions complètes en paysage](../research/AYN_THOR.md), sans barre ni découpe. Recalculer à partir de la surface réellement visible.

| Surface | Référence pixel par pixel, filtre au plus proche | Marges de chaque côté (horizontal, vertical) | Ajustement proportionnel fractionnaire |
|---|---|---|---|
| Haut, 1 920 × 1 080 | ×5, image de 1 280 × 960 | 320 et 60 pixels | 1 440 × 1 080, marges de 240 et 0 |
| Bas, 1 240 × 1 080 | ×4, image de 1 024 × 768 | 108 et 156 pixels | 1 240 × 930, marges de 0 et 75 |

Le premier mode donne à chaque pixel source la même empreinte. Le second remplit davantage la dalle mais peut rendre les traits irréguliers. Si `k = 0` dans une petite fenêtre, réduire proportionnellement ou agrandir temporairement la vue active. Conserver tous les contrôles accessibles. Un recadrage qui masque un choix, un indicateur vital ou du texte est refusé. Inverser les vues recalcule les deux géométries et les [coordonnées tactiles](../architecture/DISPLAYS.md).

### Étendre le champ visible

Conserver 192 lignes et viser exactement 16∶9 demanderait 341⅓ colonnes. Une grille entière ne peut satisfaire ces deux contraintes. Deux essais permettent de trancher sans déformer les pixels.

1. **Extension latérale seule.** À ×5, utiliser par exemple 384 × 192 unités sur la dalle du haut, soit 1 920 × 960 avec 60 pixels libres en haut et en bas. Le cadre d’origine reste centré. Le champ affiche au plus 64 unités supplémentaires de chaque côté.
2. **Extension 16∶9 complète.** À ×5, composer 384 × 216 unités. Le rectangle d’origine commence en (64, 12). L’aire supplémentaire atteint 68,75 %. Les 12 unités au-dessus et au-dessous exigent aussi des données fiables et un contrôle de visibilité.

Ces deux variantes exigent des éléments identifiables au-delà du framebuffer. N’inventer aucune tuile pour remplir une zone inconnue. La [recherche sur les caméras et les symboles](../research/RENDERING.md) distingue visibilité, mini-carte et ciblage. Séparer la caméra logique immuable de la caméra de présentation. Aucun élément nouveau ne doit modifier le comportement d’un script, les appels au générateur aléatoire, les distances d’activation ou les objets ciblables.

| Situation à éprouver | Ce qui peut être montré | Motif de repli |
|---|---|---|
| Bord de carte ou salle plus petite que la vue | Zone connue, entourée de marges stables si nécessaire. | Lecture hors carte, copie en boucle du décor, changement de cadrage qui déplace un repère de gameplay. |
| Donjon avec brouillard, couloir ou pièce non visitée | Informations déjà autorisées au joueur. Appliquer le masque aux objets, ennemis, alliés, escaliers, pièges, ombres, lumière et particules. | Une silhouette, un halo, une tuile ou une animation divulgue une information que la référence cache. |
| Cible en limite de vision, attaque de zone | Intention, trajectoire et portée reconnues sans étendre les droits de sélection. | Une cible hors de la portée de référence devient sélectionnable ou un indice modifie la décision tactique. |
| Script de village, entrée d’un acteur, téléportation | Décor qualifié tant que le placement scénique et les déclencheurs restent sûrs. | Acteur visible avant son entrée, déclencheur anticipé, mouvement hors décor ou nouvelle scène. |
| Cinématique, fondu, transition d’étage, effet plein écran | Images natives et masques d’origine lorsqu’aucune extension spécifique n’est validée. | Bord du masque visible, synchronisation incertaine, scène inconnue ou contenu modifié sans capacité déclarée. |

Le repli s’applique avant publication de l’image concernée. Ne rétablir l’extension qu’au prochain point stable. Vérifier qu’aucune information cachée n’apparaît pendant une seule image du changement. Un élargissement qui modifie l’information tactique sort du profil à équilibrage d’origine. Il reste indisponible jusqu’à qualification explicite comme modification de règles, avec traitement distinct des [résultats](../architecture/ACHIEVEMENTS.md).

## Catalogue fonctionnel proposé

Les identifiants suivants viennent du [registre des options](../architecture/FEATURE_FLAGS.md). Chaque ligne séparant plusieurs identifiants implique des réglages indépendants. Vanilla conserve le contenu d’origine, un cadrage proportionnel entier si possible et un filtre au plus proche. Les options enrichies commencent inactives tant que leur compatibilité n’est pas validée. Aucun réglage purement visuel ne modifie les octets du slot, la logique, les résultats ou les événements de la partie.

| Option | Paramètres et conditions | Effet attendu, coût à mesurer et application |
|---|---|---|
| `graphics.native_size`, `graphics.pixel_perfect` | Entier ou proportionnel, par rôle. Filtre au plus proche ou filtre testé séparément. Éviter les combinaisons qui brisent une demande de pixels stricts. | Taille native à la scène suivante, alignement des pixels immédiat. Vérifier motifs fins en mouvement et coût du filtre. |
| `graphics.widescreen` | Cadre natif, latéral ou étendu. Carte et catégories visibles validées. | À la scène suivante. Mesurer tuiles, objets, masques, mémoire et coût des zones supplémentaires. |
| `graphics.camera`, `graphics.smooth_motion`, `graphics.smooth_animation` | Caméra adoucie, positions intermédiaires et interpolation d’animations compatibles, séparément. Exclure événements de combat et poses discrètes non reconnues. | Activation à la scène suivante sur une paire d’états cohérents. Mesurer décalage d’une image, instabilité des contours et coût CPU. |
| `displays.120hz`, `displays.adaptive` | Plafond indépendant par sortie et réduction au repos. 120 seulement si compatible avec le mode et les mesures. | 120 Hz à la scène suivante, adaptation immédiate. Mesurer délais, images nouvelles, chauffe et consommation. |
| `graphics.lights`, `graphics.shadows`, `graphics.contact_shadows` | Nombre, rayon, couleur et intensité des sources, résolution des ombres portées et ombre sous personnage réglables. Les ombres portées demandent des sources et une géométrie connues. | Préparer à la scène suivante. Mesurer passes, recouvrement, cibles temporaires et lisibilité des personnages. |
| `graphics.weather`, `graphics.particles` | Conserver l’indication et la durée de la météo logique. Densité et plafond des particules purement visuelles, graine indépendante. | Changement à la scène suivante. Compter instances, couverture de l’écran et gêne des messages. |
| `graphics.depth`, `graphics.parallax` | Plans reconnus, amplitude plafonnée et décor disponible au-delà du bord. | À la scène suivante. Vérifier occlusions et absence de nouveaux indices à chaque bord. |
| `mods.shaders`, `graphics.post` | Variantes validées du moteur, intensité, résolution et ordre des passes. Exclure les textes sensibles du post-traitement. | Recharger les shaders avec leur profil de mods. Appliquer le post-traitement à la scène suivante. Mesurer compilation initiale, temps de passe et bande passante. |
| `ui.font` | Police adaptée à la langue, métriques compatibles et couverture des glyphes. | Recomposer le texte au rechargement. Vérifier accents, ligatures françaises, chaînes longues, variables et commandes de pause. |
| `graphics.packs` | Choix d’un [pack local](MODDING.md) validé, densité et empreinte de profil. Respecter palettes, origine, durée, transparence et références d’animation. | Rechargement contrôlé. Chiffrer stockage, temps de décodage, mémoire CPU/GPU et coût d’un retour à l’original. |

**Stabilité en mouvement.** Conserver les positions logiques précises. Calculer le déplacement relatif à la caméra avant l’arrondi de présentation. Pour une grille stricte, appliquer la même origine entière à tout le plan et dériver les limites partagées à partir des mêmes coordonnées. En mode adouci, déplacer si possible par pixels de sortie entiers. Comparer les tuiles voisines, les pieds des personnages et leur ombre pendant un panoramique lent puis rapide. Ne jamais interpoler entre deux étages, deux poses sans correspondance, une apparition et un état antérieur ou deux générations de ressources.

## Profils et portes de validation

Les [profils de jeu](PROFILES.md) et le niveau de charge graphique sont deux choix distincts. Un niveau économique limite les passes, la définition des effets et les réveils statiques. Le niveau équilibré vise une présentation régulière sur les deux panneaux. Le niveau performances peut solliciter 120 en haut lorsque [les mesures](../performance/BUDGETS.md) le permettent. Le mode personnalisé garde les paramètres compatibles indépendants. Toute réduction automatique respecte les commandes, la lisibilité et la progression logique.

1. Valider d’abord les deux images natives et les interactions à échelle entière sur les scènes de référence.
2. Ajouter la composition proportionnelle, les textes à haute définition et l’inversion des écrans. Comparer captures de même échelle, coordonnées tactiles et longueurs des textes français.
3. Isoler une couche à la fois, puis les mouvements et le cadrage élargi. Rejouer les mêmes étapes, vérifier source des éléments et informations visibles, puis comparer état logique et images de référence après désactivation.
4. Activer les effets progressivement. Répéter après changement de scène, pression mémoire, mise en veille, reprise, changement de pilote et retrait du pack. Comparer les fonctions éteintes à un build sans ces chemins. Une erreur laisse la dernière configuration valide accessible.

---

## TLDR

- Sur la Thor, les images natives tiennent à ×5 en haut et ×4 en bas avec des pixels réguliers.
- Un vrai cadrage large demande plus d’informations que l’image d’origine. Un élément ambigu impose un retour au cadrage sûr.
- Les effets, la définition des textes et les fréquences restent des choix indépendants, soumis à des essais de fidélité et de coût.
