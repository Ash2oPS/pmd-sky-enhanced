# Choix techniques et matrice de décision

**Décision de travail du 27 décembre 2026.** Construire une référence pas à pas en Rust. Tester la génération locale de blocs lisibles en Rust lorsque les traces montrent un coût réel. Conserver un témoin en C isolé. Le premier point de comparaison avec le jeu est [l’entrée ARM9 européenne](experiments/EXP-0015-entry.md). Le [registre des décisions](#registre-des-décisions) donne la portée de chaque engagement.

## Conditions éliminatoires

Pour l’[import ZIP](experiments/GFX-028-zip.md), séparer l’ouverture du navigateur et le choix d’un fichier local. Transmettre uniquement le descripteur du fichier choisi au traitement hors ligne. Les noms de l’archive servent de clés de lecture et ne créent aucun chemin sur l’appareil. Vérifier la génération avant de publier le pack et son activation ensemble.

Pour les [quinze espèces et formes supplémentaires](experiments/BAL-008-parties.md), vérifier la cartouche avant de préparer les tables du jeu en mémoire. Les deux lecteurs gardent l’identité de sauvegarde de la source, le même catalogue et les index d’apparition antérieurs. Réserver les nouveaux index à la suite des anciens. Une erreur de montage interdit d’ouvrir les parties. Garder les questions initiales, les résultats des deux genres et le filtrage par type. Les données propres à Illusion et Explonuit restent dans l’annexe liée à la génération chargée.

Pour les [crédits des visuels](experiments/GFX-027-credits.md), résoudre les noms lors de la conversion locale. Un artiste intervient sur les dessins conservés pour une catégorie donnée. Préserver la provenance complète et lire uniquement les éléments d’affichage dans le menu. Exclure les coordonnées et identifiants de compte du texte présenté.

Pour les [sauvegardes automatiques](experiments/SLOT-006-auto.md), distinguer arrivée jouable, fin d’écriture et publication durable. Exécuter le sérialiseur du programme vérifié sur un bus privé. Préserver la sauvegarde manuelle et ne jamais consommer le point automatique à la lecture. Rouvrir dans une machine vierge et comparer la progression, le terrain, les acteurs et l’inventaire. Le choix du sélecteur autorise uniquement la reprise reconnue. Une entrée explicite du joueur ou un écran inhabituel garde la priorité.

Pour le [temps réel des donjons](experiments/QOL-005-temps-reel.md), distinguer les occasions d’agir, la commande du joueur et la résolution de l’action. Une attente autonome rend la main aux autres acteurs sans choisir le repos du meneur. Ne pas simuler B + A en boucle. La [course libre](experiments/QOL-006-course.md) arbitre le déplacement entre les centres et l’esquive. Garder les menus, l’occupation de l’étage, les coûts, les dégâts et la sauvegarde sous le contrôle du programme. Une échéance de présentation ou une seconde de veille n’ajoute aucune occasion d’agir.

Pour les [sauvegardes du lecteur](architecture/SAVE_SLOTS.md#catalogue-du-lecteur), séparer choix de partie et choix du jeu. Charger une génération vérifiée dans une machine vierge. Inventorier et afficher sans exécuter de pas. En cas de retour, attendre le menu d’origine et la fin des écritures. Toute copie doit conserver sa source. Un échec de lecture ne vaut jamais permission de recommencer à zéro.

Pour le [losange des capacités](experiments/QOL-004-losange.md), garder la direction native et résoudre la capacité par le chemin L + A de l’édition contrôlée. Réserver le seul bit de favori pendant un pas, puis rétablir les affectations avant la publication du stockage. Ne jamais programmer une deuxième attaque, modifier un coût ni déduire une cible d’informations cachées. Le menu reste accessible.

Pour les [ambiances des donjons](experiments/GFX-023-ambiances.md), calculer la lumière sur le décor à sa résolution d’origine. Conserver les silhouettes, les attaques et le texte dans la projection finale. Préparer les programmes dans un contexte indépendant. Deux contextes qui dessinent en partageant les mêmes objets ont provoqué des arrêts du pilote sur PC.

Pour les [bassins en relief](experiments/EXP-0105-bassins.md), mesurer la distance à la rive sur les matières publiées par le moteur. Garder les hauts-fonds, les fosses sèches et les ciels peints distincts des trois matières animées. L’animation suit les pas du jeu.

Pour les [contours de lumière](experiments/EXP-0104-contours.md), distinguer le site découvert, la silhouette du rocher et le voile mobile. Un changement du voile ne déplace aucune source. Ne jamais éclairer un pixel caché ni déduire une marche du seul état logique.

Dans les [lieux peints](experiments/EXP-0098-places.md), isoler le sol des silhouettes du premier plan. Garder les couleurs actives, les formes ancrées à la carte et les repères de caméra communs au toucher et au dessin. Une couleur seule ne détermine aucune hauteur.

Pour les [pièces indépendantes](experiments/GFX-024-volumes.md), conserver le composite des plans, limiter les réparations aux empreintes et choisir les poses des pales depuis la tuile active. Dissocier les [appuis](experiments/GFX-024-appuis.md) sans dresser les réserves du fond. Contrôler séparément le coût d’entrée, la projection, les faces transmises et le temps graphique.

Le [regard au stick droit](experiments/GFX-025-camera.md) suit le temps de présentation. Garder la carte orientée au nord, limiter le déplacement au décor disponible et appliquer au toucher la dernière projection acceptée. Entre deux trames du jeu, seul le point de vue change.

Pour les [salles fixes et les parois](experiments/EXP-0102-scenery.md), partager les appuis avec le scénario seulement après vérification des deux fonds. Séparer la géométrie des arbres de la surface continue sous leur feuillage. Invalider sa réutilisation dès que la visibilité, les tuiles, le thème ou le cadrage changent.

Pour le [relief des donjons](experiments/EXP-0086-relief.md), appliquer les transformations dans le lecteur après l’observation des plans natifs. Une fenêtre ou un effet non reconnu conserve ses pixels. Le choix graphique ne modifie ni la simulation ni les sauvegardes.

Pour les [ambiances](experiments/EXP-0099-ambience.md), le lieu et l’étage règlent les couleurs et les positions. Le temps du jeu anime les particules. La visibilité locale et la profondeur priment sur la lumière. Une attaque émet seulement si son effet est effectivement dessiné. Le moteur réutilise les masques de terrain pour les phases intermédiaires et laisse les panneaux de référence intacts.

Un candidat doit fonctionner hors ligne sur ARM64, pouvoir être testé sans données personnelles et protéger l’original, les sauvegardes et les profils. Aucun module exécutable fourni par un mod ne reçoit les privilèges du processus. Écarter une chaîne qui exige un moteur tiers propre au jeu, une copie de code, des ressources redistribuées ou une condition de licence non résolue pour l’usage envisagé. Une divergence fonctionnelle inexpliquée interdit de remplacer le chemin vérifié concerné. Ces règles s’appliquent avant toute note.

## Comparaison des voies d’exécution

| Repère | Périmètre évalué | Limite dominante |
|---|---|---|
| A | Recompilation statique intégrale en amont et services indépendants | Il faut retrouver toutes les cibles indirectes, invalider le code remplacé et gérer les profils inconnus. |
| B | Décompilation progressive et port des fonctions en code source propre | Les connaissances de symboles aident, la reconstruction complète des effets reste considérable. |
| C | Moteur de compatibilité indépendant, interprétation et modèle des services DS | Une seule voie observable mais le budget CPU sur la Thor reste incertain. |
| D | Moteur de l’option C plus blocs compilés localement et remplacements ciblés derrière le même bus | Deux voies à comparer et règles strictes de sortie des blocs. |
| E | Remplacement immédiat des systèmes par un moteur de haut niveau | Il faut retester manuellement les règles, les scripts, les formats et les interactions invisibles. |
| F | Port direct d’un runtime spécialisé existant | Comparateur exclu par l’indépendance. Services spécifiques, provenance, dépendances et contraintes de licence à vérifier. |

**HYPOTHESIS.** Notes ordinales de 1 (très défavorable) à 5 (très favorable) sur la trajectoire complète. Une note de 5 ne prouve aucune fonctionnalité. Calcul par colonne, somme de chaque note multipliée par son poids divisée par 100. Les poids privilégient d’abord l’exactitude et la conservation des données. Ils réservent ensuite une place au premier résultat, au débit et à l’évolutivité.

| Critère | Poids | A | B | C | D | E | F | Motif du poids et du classement |
|---|---:|---:|---:|---:|---:|---:|---:|---|
| Fidélité, Europe, comportement temporel | 17 | 2 | 3 | 4 | 4 | 2 | 2 | La perte d’un événement discrimine les chemins. Les tables EU et les interruptions sont à vérifier jusqu’au démarrage. |
| Intégrité, interopérabilité des sauvegardes | 11 | 3 | 2 | 4 | 4 | 2 | 3 | Le bus de sauvegarde observable et la conservation des octets aident davantage qu’un port manuel du format. |
| SkyTemple, modifications non prévues | 10 | 1 | 1 | 4 | 4 | 1 | 1 | Le code remplaçable et les overlays partagés pénalisent un chemin figé. Un interpréteur réduit la surface de régénération. |
| Déterminisme, rejeu et précision de l’accélération | 9 | 3 | 3 | 5 | 4 | 3 | 2 | L’échéancier commun et l’exécution pas à pas rendent les écarts localisables. Deux chemins réclament des comparaisons. |
| Maturité, effort, délai du premier jalon vérifiable | 11 | 2 | 1 | 3 | 3 | 1 | 2 | Une fonction portée ou un fragment traduit n’apporte pas les services DS. Toutes les options en demandent. |
| Débit CPU, vitesse maximale et autonomie | 10 | 5 | 4 | 1 | 4 | 5 | 4 | Hypothèse favorable au code natif groupé. Les sorties de blocs et la chauffe peuvent annuler ce gain. |
| Rendu, GPU, deux écrans, adaptations du jeu et UI | 9 | 3 | 5 | 2 | 4 | 5 | 3 | Un modèle très bas niveau livre d’abord des pixels. Des services identifiables donnent accès au champ de vision et aux commandes. |
| RAM, taille des binaires et démarrage | 5 | 2 | 4 | 4 | 3 | 4 | 2 | Les blocs générés inutilisés coûtent de l’espace. Le chemin mixte embarque deux modes. |
| Rust, sûreté, ARM64 et portabilité | 7 | 4 | 3 | 5 | 4 | 5 | 1 | Le même cœur stable réduit les frontières natives. Le coût d’une ABI ou de services externes varie avec leur surface. |
| Maintenance par session, débogage et validation | 8 | 2 | 2 | 4 | 3 | 2 | 1 | Le partage des tests réduit le risque. Le double chemin impose une surveillance permanente. |
| Dépendances et indépendance de la chaîne | 3 | 4 | 4 | 5 | 5 | 5 | 1 | Ce poids distingue les options recevables après exclusion des emprunts interdits. Une dépendance spécifique reste éliminatoire. |

| Pondération | A | B | C | D | E | F exclu |
|---|---:|---:|---:|---:|---:|---:|
| Base | 2,69 | 2,75 | 3,60 | 3,79 | 2,85 | 2,12 |
| Maintenance à 16, débit à 5, rendu à 6 | 2,51 | 2,56 | 3,81 | 3,71 | 2,61 | 1,91 |
| Débit à 17, portabilité à 4, maintenance à 4 | 2,84 | 2,86 | 3,36 | 3,83 | 2,97 | 2,33 |

**INFERRED.** Les deux premières voies à essayer partagent les mêmes travaux initiaux. Si le débit de D tombe de 4 à 2, son score passe à 3,59 et C le dépasse. L’écart justifie de conserver l’interprétation accessible et d’éviter un générateur complet avant le profilage. Un changement de pondération suffit aussi à modifier le classement. Les centièmes servent au contrôle du calcul.

## Éléments qui peuvent changer la décision

| Signal à vérifier | Preuve actuelle | Modification décidée si le signal se confirme |
|---|---|---|
| Blocs longs sans sortie observable | [EXP-0002](experiments/EXP-0002-execution.md) favorise des lots artificiels. [EXP-0011](experiments/EXP-0011-boundaries.md) inverse le classement avec les événements. | Promouvoir seulement les blocs sans divergence sous interruptions injectées et avec gain confirmé sur le chemin critique. |
| Coût de construction Rust excessif | [EXP-0008](experiments/EXP-0008-scale.md) montre un code objet ARM64 de même taille et un coût de construction différent. | Découper par unités invalidables. Rejouer la même suite avec sortie C ou objets directs avant ajout de dépendances. |
| Couverture EU, scripts et overlays modifiés | [Inventaire](experiments/EXP-0001-cartridge.md), [symboles](research/DECOMPILATION.md) et [SkyTemple](research/MOD_COMPATIBILITY.md) limitent les correspondances automatiques. | Identifier le contenu chargé par génération. Revenir au chemin général ou refuser explicitement avant écriture. |
| Budget de présentation | [EXP-0004](experiments/EXP-0004-thor.md) et [EXP-0007](experiments/EXP-0007-gpu.md) concernent des charges synthétiques. | Essayer d’abord la soumission par lots, mesurer les attentes, garder une vue unique de secours. Ouvrir un essai Vulkan direct seulement si la couche mesurée est limitante. |
| Fidélité des écritures et corruption | [EXP-0003](experiments/EXP-0003-saves.md) et [EXP-0009](experiments/EXP-0009-integrity.md) couvrent des enveloppes et des sommes synthétiques. | Bloquer le chargement en écriture au premier profil inconnu. Valider l’aller-retour réel séparément. |

## Registre des décisions

Le statut fait foi dans la fiche. Une proposition reste révocable. Un remplacement doit citer la fiche ancienne et conserver son historique.

| Domaine | Fiche | Objet |
|---|---|---|
| Langage | [ADR-0001](decisions/ADR-0001-rust.md) | Cœur et outils Rust stable, frontières du code natif |
| Exécution | [ADR-0002](decisions/ADR-0002-execution.md) | Interprétation et génération sélective |
| Affichage | [ADR-0003](decisions/ADR-0003-rendering.md) | Vulkan via wgpu, fenêtres indépendantes |
| Temps | [ADR-0004](decisions/ADR-0004-time.md) | Événements et simulation sans dépendance aux panneaux |
| Accélération | [ADR-0005](decisions/ADR-0005-fast-forward.md) | Crédits temporels, débit observé et retour au régime normal |
| Mods | [ADR-0006](decisions/ADR-0006-mods.md) | Couches validées par rôle et profil |
| Sauvegardes | [ADR-0007](decisions/ADR-0007-saves.md) | Original préservé et générations par slot |
| Plateforme | [ADR-0008](decisions/ADR-0008-platform.md) | Adaptateur Android fin et qualification de l’APK |
| Options | [ADR-0009](decisions/ADR-0009-profiles.md) | Paramètres versionnés et transitions contrôlées |

---

## TLDR

- Une référence Rust observable est le premier investissement commun.
- La génération reste conditionnée à des mesures sur de vrais chemins d’exécution.
- Les scores guident la recherche. Les tests de fidélité et de sécurité conditionnent toute promotion.
