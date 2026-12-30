# Les cinq familles jouables

**Brindibou, Feunnec, Grenousse, Rocabot et Zorua** peuvent devenir le héros ou le partenaire. Leurs dix évolutions rejoignent les rencontres et l’équipe. Le [banc initial](../experiments/BAL-004-familles.md) a servi à reconstituer ces familles. Les [données de conception](../../tools/balance/families.json) et les [contrôles en jeu](../experiments/BAL-005-familles.md) détaillent les choix retenus.

## Jouer dans sa partie habituelle

Sur Windows comme sur Thor, lancer le jeu normalement et choisir **Continuer**. Les nouvelles espèces font partie du jeu dès l’ouverture. Vous conservez le héros, le partenaire, les recrues, l’inventaire et la progression. Si vous aviez interrompu un donjon, l’étage en cours garde ses rencontres. Les nouveautés arrivent lors de la génération des prochains étages éligibles.

Pour incarner une des cinq espèces dès le départ, choisir **Nouvelle partie** dans un autre emplacement. Le questionnaire se présente au début de l’aventure. Une partie déjà avancée peut recruter les nouvelles espèces sans recommencer.

Sur PC, le [lecteur Windows](../BUILD.md) s’ouvre avec `target/release/sky-desktop.exe`. Sur Android, installer la mise à jour par-dessus la même application, avec son certificat d’origine. Conserver l’application existante et ses données. Deux applications Android portant des identifiants différents ont des sauvegardes distinctes. Sur la Thor de test, la partie est disponible dans **Sky Player**. Les prochaines sauvegardes PC et Android restent indépendantes.

**Aspect provisoire.** En attendant les dessins des nouvelles formes, les sprites, portraits et animations de remplacement viennent de la cartouche fournie. On peut donc voir un autre Pokémon à la place du personnage dont le nom et les capacités sont affichés. Les indications de pose des fiches restent des intentions graphiques.

Dans **Options Enhanced → Visuels Pokémon**, ouvrir **PMD Collab** puis choisir **Installer le ZIP** pour [charger l’archive locale](../experiments/GFX-028-zip.md). Les catégories disponibles sont activées automatiquement. Pour un dossier déjà extrait, on peut aussi préparer un [pack](../experiments/GFX-026-visuels.md) avec `./tools/art/pack.ps1 -Source $source -SetName monpack`, puis choisir **Autre pack**. Le réglage **Compléter** privilégie le véritable portrait fourni pour une nouvelle forme. Les poses manquantes et les scènes non reconnues conservent leur dessin de remplacement.

## Le questionnaire

Huit questions sont tirées parmi les 64 du jeu. Avant la question sur le genre, deux situations inédites précisent le trait qui ressort de vos réponses. Chaque réponse compte aussi dans le système de tempéraments d’origine. Le jeu garde l’aura, le nom, les deux genres et tous les anciens résultats. Chaque nouveau héros a sa propre description de personnalité en français.

| Héros possible | Trait mis à l’épreuve | Situations |
|---|---|---|
| Brindibou | Observer les petits détails | Une partie de cache-cache qui s’éternise, un oiseau absent |
| Feunnec | Improviser et faire preuve de tact | Une panne en pleine fête, un secret oublié |
| Grenousse | Retomber sur ses pattes | Une glissade en classe, un bus sur le départ |
| Rocabot | Rester aux côtés d’un ami | La dernière part de gâteau, un duo qui a le trac |
| Zorua | Faire rire en jouant un rôle | Une erreur de numéro, une fête surprise menacée |

Le jeu répartit les cinq nouveaux partenaires parmi les 21 précédents. Il écarte les candidats qui partagent un type avec le héros, y compris le second type de Brindibou. Un nouveau partenaire compatible apparaît dès la première page. Les autres pages se parcourent normalement.

## Les rencontres de la Forêt Trompeuse

Les quinze formes peuvent apparaître dans les treize étages ordinaires. Le jeu tire ses rencontres à chaque visite. Il n’y a aucune apparition garantie. L’examen conserve sa restriction de recrutement. **Revenez après le diplôme** pour recruter. La salle de la Guilde et la Source Lumineuse gardent leur fonctionnement d’origine.

| Étages | Nouvelles rencontres possibles | Niveau |
|---|---|---|
| 1 et 2 | Brindibou, Rocabot | 11 et 14 |
| 3 à 5 | Grenousse, Feunnec | 13 et 14 |
| 6 à 8 | Zorua | 16 |
| 9 | Efflèche, Roussil, Croâporal | 39 |
| 10 | Lougaroc Diurne et Nocturne | 40 |
| 11 et 12 | Archéduc, Goupelin, Amphinobi | 41 |
| 13 | Lougaroc Crépusculaire et Zoroark | 42 |

Après le chapitre 9, des retours dans les premiers donjons offrent aussi une chance de recruter les formes de base.

| Donjon | Étages | Rencontre |
|---|---|---|
| Mont Hérissé | 4 à 9 | Rocabot, niveau 8 ou 9 |
| Grotte Cascade | 5 à 8 | Grenousse, niveau 10 ou 11 |
| Bois aux Pommes | 6 à 9 | Brindibou, niveau 12 |
| Mont Corne | 1 à 5 | Feunnec, niveau 13 |
| Forêt Brumeuse | 6 à 11 | Zorua, niveau 15 ou 16 |

Les deux taux de base du jeu sont de 8,2 % et 16,4 % pour une forme initiale, de 1 % dans les deux cas pour une évolution. Les bonus et conditions habituels de recrutement s’appliquent.

## Une porte, cinq décisions

Deux ennemis arrivent en file indienne. Le partenaire n'a presque plus de PV. Que faire du prochain tour ?

| Meneur au niveau 20 | Décision | Ce que je risque |
|---|---|---|
| Brindibou | À quatre cases, viser le premier avec Tranch'Herbe. À deux, passer à Ombre Portée. | Un virage coupe la ligne. Le second ennemi reste intact. |
| Feunnec | Laisser approcher le premier et essayer de le brûler avec Feu Follet. Il bloque le second. | Si la brûlure échoue, Feunnec encaisse mal le contact. |
| Grenousse | Toucher de loin avec Vibraqua, puis finir à deux cases avec Vive-Attaque. | Dépenser les deux attaques sur un adversaire faible prive de portée à l'étage suivant. |
| Rocabot | Prendre la case de la porte et frapper au contact avec Jet-Pierres ou Morsure. | Impossible d'atteindre un tireur resté derrière. La défense spéciale est basse. |
| Zorua | Ralentir le premier avec Grimace et profiter du temps gagné pour reculer ou utiliser un objet. | Un adversaire qui attaque de loin reste dangereux. Feinte demande le contact. |

Avant d’attaquer à distance, vérifier que le partenaire laisse la ligne libre. Aucune des cinq familles ne reçoit de tour de déplacement gratuit.

## Comment lire les fiches

- **Évolution volontaire.** Les niveaux sont des minima. Les [verrous de la Source Lumineuse](https://bulbapedia.bulbagarden.net/wiki/Luminous_Spring) restent en place, y compris le verrou supplémentaire du duo de départ. Chaque base peut continuer à progresser sans évoluer.
- **Progression commune.** Même expérience et mêmes gains par niveau dans toute la lignée. Chaque évolution effectuée ajoute une fois 10 PV et 5 aux quatre autres statistiques, selon les [règles d’Explorateurs](https://bulbapedia.bulbagarden.net/wiki/Evolution_%28Mystery_Dungeon%29).
- **Quatre emplacements.** Les listes des descendants comprennent les attaques des parents. Les capacités propres à la nouvelle forme deviennent accessibles chez Élekable dès le niveau requis, même après une évolution tardive. L’évolution conserve les coups équipés. Chacune des cinq familles accepte la CT indiquée plus bas.
- **QI.** D et F donnent accès à Attaquant Seconde Ligne à 170 points, avec Contrôleur Trajectoire désactivé. Avant, demander une ligne libre. E peut protéger un allié en difficulté avec Garde du Corps à 65. G rend les affinités plus risquées avec Risque Tout. Voir les [groupes](https://bulbapedia.bulbagarden.net/wiki/IQ) et les [noms français](https://www.pokepedia.fr/Q.I.).

### Valeurs au niveau 20, avant évolution

| Forme | PV | Atq | Atq spé. | Déf | Déf spé. | QI | Quatre capacités à essayer |
|---|---:|---:|---:|---:|---:|:---:|---|
| Brindibou | 78 | 42 | 33 | 35 | 39 | D | Picpic · Tranch'Herbe · Ombre Portée · Rugissement |
| Feunnec | 70 | 32 | 42 | 30 | 40 | F | Flammèche · Choc Mental · Feu Follet · Rafale Psy |
| Grenousse | 73 | 40 | 41 | 34 | 32 | D | Écras'Face · Vive-Attaque · Brouillard · Vibraqua |
| Rocabot | 85 | 44 | 24 | 39 | 31 | E | Charge · Jet-Pierres · Morsure · Grondement |
| Zorua | 72 | 43 | 41 | 31 | 35 | G | Griffe · Feinte · Grimace · Provoc |

## Brindibou · surveiller un passage

**Autre rencontre** au Bois aux Pommes. Un tir depuis l'autre côté d'une clairière apprend à se mettre à couvert. En partenaire, conserver Picpic pour le contact et réserver Tranch'Herbe aux lignes ouvertes. Engrais rend les dernières attaques Plante plus dangereuses à bas PV. Synthèse donne ensuite une raison concrète de renoncer à ce bonus.

| Forme | Seuil et types | Attitude et lecture en donjon | Nouvelles possibilités |
|---|---|---|---|
| Brindibou | Départ · Plante/Vol | Boule presque immobile, visage orienté vers le bruit. Les feuilles s'écartent à la visée. | Picpic 4, Tranch'Herbe 9, Ombre Portée 14, Synthèse 28, Lame-Feuille 45. |
| Efflèche | 17 · Plante/Vol | Redresse sa mèche puis déploie une aile. | Cru-Aile 17 et Danse-Lames 30 donnent une raison de s'approcher. |
| Archéduc | 34 · Plante/Spectre | Capuche rentrée, aile tendue. Le tir doit rester lisible de dos. | Griffe Ombre 34 et Ball'Ombre 42. Ombre Portée profite du nouveau type, Picpic perd son bonus. |

**À terme.** Tranch'Herbe, Ombre Portée, Lame-Feuille, Synthèse. La CT Aéropique apporte une attaque physique avant son apprentissage naturel. Éviter de donner aussi une attaque qui nettoie une salle entière.

## Feunnec · choisir la menace à affaiblir

**Autre rencontre** au pied du Mont Corne. Feunnec semble sûr de lui tant que l'adversaire est à distance. Une fois acculé, ses oreilles se rabattent. Brasier sert de riposte de dernier recours. Contre une cible physique, essayer Feu Follet. Face à un lanceur spécial, investir un tour dans Mur Lumière pour soi.

| Forme | Seuil et types | Attitude et lecture en donjon | Nouvelles possibilités |
|---|---|---|---|
| Feunnec | Départ · Feu | Oreilles dressées avant la flamme, puis un pas de recul sur place. | Flammèche 4, Choc Mental 9, Feu Follet 13, Rafale Psy 17, Lance-Flamme 32. |
| Roussil | 16 · Feu | La branche pointe la cible. Une lueur fixe précède la concentration. | Météores 16 puis Plénitude 29. Préparer l'attaque seulement si le partenaire tient la porte. |
| Goupelin | 36 · Feu/Psy | La branche se lève pour protéger, s'abaisse pour viser. | Psyko 36 et Protection 46. Rafale Psy devient un tir de même type. |

**À terme.** Lance-Flamme, Rafale Psy, Feu Follet, Rune Protect. CT compatible · Ball'Ombre. Écarter Canicule du parcours naturel. En partenaire, éviter les protections répétées contre une cible qui tombera au coup suivant.

## Grenousse · économiser la bonne portée

**Autre rencontre** à la Grotte Cascade. Depuis la rive, il vise le chemin de terre. Garder une route d'accès à pied et éviter une apparition sur l'eau hors d'atteinte. Torrent crée un arbitrage à bas PV entre rester pour lancer Vibraqua et se dégager grâce à Brouillard.

| Forme | Seuil et types | Attitude et lecture en donjon | Nouvelles possibilités |
|---|---|---|---|
| Grenousse | Départ · Eau | Accroupi, une main sur sa mousse. Se redresse pour tirer. | Écume 4, Vive-Attaque 7, Brouillard 15, Vibraqua 20. Aqua-Jet 30 est une adaptation volontaire. |
| Croâporal | 16 · Eau | Corps déporté sur le côté, mousse ramenée vers le poignet. | Bluff 16 et Demi-Tour 28 donnent deux choix à deux cases. |
| Amphinobi | 36 · Eau/Ténèbres | Silhouette basse, mains séparées avant le lancer. | Tranche-Nuit 36 ouvre le contact physique de même type, Extrasenseur 44 apporte une couverture spéciale. |

**À terme.** Vibraqua, Aqua-Jet, Tranche-Nuit, Brouillard. CT compatible · Laser Glace. En partenaire, vérifier s'il dépense inutilement les PP d'Hydrocanon à une case. Aucun tour supplémentaire accordé par défaut.

## Rocabot · tenir la porte, puis choisir comment

**Autre rencontre** au Mont Hérissé. Rocabot vient au contact. Jet-Pierres porte à une case dans la version vérifiée. Le joueur peut l'attirer au lieu de subir un tir à distance. Plus tard, Hurlement permet de rouvrir une issue. Regard Vif limite les pertes de précision.

**À la Source, dès le niveau 25**, l'objet désigne une branche. Dans le menu de la Source, choisir la forme voulue. Seul l’objet de cette branche est consommé. Sans objet compatible, Rocabot reste Rocabot. Les trois branches ont les mêmes stats et le même coût d'une évolution. Cette adaptation remplace les [conditions horaires et de talent originales](https://www.pokepedia.fr/Rocabot).

| Forme Roche | Condition et talent | Attitude et lecture en donjon | Choix tactique |
|---|---|---|---|
| Rocabot | Départ · Regard Vif | Pattes plantées, oreilles vers la porte. | Jet-Pierres 9, Morsure 13, Hurlement 21, Éboulement 31. |
| Lougaroc Diurne | [Ruban Soleil](https://www.pokepedia.fr/Ruban_Soleil) · Regard Vif | Profil bas, départ en avant. | Vive-Attaque 25 et Poliroche 33. Intercepter un ennemi à deux cases avant le contact. |
| Lougaroc Nocturne | [Ruban Lune](https://www.pokepedia.fr/Ruban_Lune) · Esprit Vital | Dressé, bras ouverts pour encaisser. | Riposte 25 et Ténacité 33. Prendre le premier coup physique et rester éveillé. Faible contre les tirs spéciaux. |
| Lougaroc Crépusculaire | [Pierre Nuit](https://www.pokepedia.fr/Pierre_Nuit) · Griffe Dure | Crinière relevée, appui avancé, mâchoire basse. | Crocs Feu 25 puis Contre 33. Menacer un adversaire Plante au risque d'encaisser une attaque efficace. |

**À terme.** Éboulement et Hurlement en commun, plus les deux attaques de sa branche. CT compatible · Tunnel. Les ajouts d'une branche ne sont jamais rappelables par les deux autres.

## Zorua · faire perdre un tour, puis punir

**Autre rencontre** à la Forêt Brumeuse. Une ombre d'oreille dépasse du déguisement. L'adversaire doit comprendre que quelque chose cloche avant de prendre un coup. Aucune copie de nom, de portrait ou d'icône d'allié. Le rôle doit fonctionner même sans Illusion.

| Forme | Seuil et type | Attitude et lecture en donjon | Nouvelles possibilités |
|---|---|---|---|
| Zorua | Départ · Ténèbres | Ramassé, regard en coin. Sa queue reste visible dans la feinte. | Feinte 12 sécurise le contact. Grimace 16 donne du répit. Provoc 20 gêne le soutien. Tranche-Nuit 29 reste accessible sans évolution. |
| Zoroark | 30 · Ténèbres | Crinière déployée quand le leurre tombe. | Coup Bas 30 pour atteindre deux cases, Entrave 37 pour isoler une menace. À 40, Vibrobscur touche les adversaires voisins. |

**À terme.** Coup Bas, Tranche-Nuit, Machination, Vibrobscur. CT compatible · Larcin. En partenaire, garder un outil immédiat et éviter de cumuler Reflet et Machination pendant que le meneur est en danger.

## Les sept aboutissements au niveau 40

Les valeurs incluent les évolutions effectuées. Une famille à deux stades a reçu un bonus de moins. L’équilibre sur une campagne complète reste à mesurer.

| Forme | PV | Atq | Atq spé. | Déf | Déf spé. |
|---|---:|---:|---:|---:|---:|
| Archéduc | 138 | 75 | 66 | 67 | 71 |
| Goupelin | 128 | 64 | 76 | 62 | 70 |
| Amphinobi | 131 | 73 | 75 | 66 | 64 |
| Lougaroc, chacune des trois formes | 136 | 71 | 51 | 66 | 55 |
| Zoroark | 120 | 70 | 71 | 58 | 62 |

## Deux talents et cinq attaques signatures

Les deux talents complètent ceux du jeu. Chaque nouvelle attaque utilise un des quatre emplacements et dépense un PP par commande, même en cas de double impact. Tisse Ombre se rappelle dès le niveau 34, Feu Ensorcelé et Sheauriken au niveau 36, Vif Roc au niveau 25 et Explonuit au niveau 30.

| Talent ou attaque | Effet en donjon | Limite |
|---|---|---|
| **Illusion** · Zorua et Zoroark | Une fois par étage, le premier ennemi ordinaire qui viserait directement le porteur frappe son leurre. L'illusion se brise aussi dès que le porteur attaque. | Le joueur peut conserver le leurre pour protéger sa retraite ou ouvrir le combat. Pas de protection de zone, contre les boss ou pour les ennemis sauvages. |
| **Griffe Dure** · Crépusculaire | Bonus de 15 % sur la première Morsure, Mâchouille ou Crocs Feu réussie contre un ennemi adjacent par tour. | Liste fermée. Aucun bonus sur les projectiles, les renvois ou Contre. |
| **[Tisse Ombre](https://www.pokepedia.fr/Tisse_Ombre)** · Archéduc | Spectre physique, 9 PP, puissance 8. Premier ennemi en ligne à quatre cases maximum. En cas d'impact, bloque son prochain déplacement. | Il peut toujours attaquer. Aucun renouvellement tant qu'il est immobilisé. Boss insensibles à l'entrave. |
| **[Feu Ensorcelé](https://www.pokepedia.fr/Feu_Ensorcel%C3%A9)** · Goupelin | Feu spécial, 10 PP, puissance 7. À deux cases maximum, réduit d'un cran l'attaque spéciale de la cible touchée. | Ne brûle pas. Lance-Flamme garde l'avantage en ligne longue. |
| **[Sheauriken](https://www.pokepedia.fr/Sheauriken)** · Amphinobi | Eau spéciale, 8 PP, deux projectiles de puissance 2, jusqu'à quatre cases. Deux jets de précision contre la première cible. | Pas de troisième frappe ni de transfert après K.O. |
| **[Vif Roc](https://www.pokepedia.fr/Vif_Roc)** · Diurne et Crépusculaire | Roche physique, 11 PP, puissance 4. Frappe à une ou deux cases, avant que l'adversaire entre au contact. | Aucun tour gratuit, aucune interruption. La branche Nocturne garde Riposte. |
| **[Explonuit](https://www.pokepedia.fr/Explonuit)** · Zoroark | Ténèbres spéciale, 7 PP, puissance 8. Touche les huit cases adjacentes, avec 30 % de chance par ennemi touché de perdre un cran de précision. | Aucun allié touché. Vibrobscur reste plus puissant. Pas de cumul de baisse sur une cible déjà affectée par cette attaque. |

## Essai tactique à poursuivre

Tester **Rocabot et Brindibou** ensemble. Dans un couloir, Rocabot n'a pas besoin de quitter sa case pour se battre et Brindibou peut manquer de ligne de tir. Rejouer avec et sans Attaquant Seconde Ligne, puis inverser le meneur. Si le duo ne fonctionne qu'à QI élevé, déplacer la première rencontre vers une salle ouverte ou revoir les capacités précoces avant de gonfler les statistiques.
