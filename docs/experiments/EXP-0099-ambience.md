# EXP-0099 · Lumière des donjons, profondeur et impacts

Ce contrôle complète les [essais du relief](EXP-0086-relief.md) et la [stabilité des changements d’étage](EXP-0097-arrival.md). Il utilise uniquement le support européen fourni et des copies privées des entrées de test. Aucune image, séquence de jeu ou donnée de sauvegarde n’accompagne ce document.

## Lieu et mouvement

Le [catalogue](../../crates/sky-nds/src/video/presentation/ambience/catalog.rs) est écrit pour ce moteur. La section choisit le climat, le thème le nuance à l’intérieur d’un parcours et la salle fixe distingue quelques substitutions. L’étage intervient dans le placement. Les bits de placement de l’arrivée et de la sortie sont exclus. L’inventaire privé a croisé la [définition des étages](https://wiki.skytemple.org/Dungeon_Floor) et celle des [salles fixes](https://wiki.skytemple.org/Fixed_Room) avec les tables de l’exemplaire fourni.

| Contrôle | Résultat |
|---|---|
| 1 816 rangs actifs du catalogue européen | 174 sections, 223 couples section et thème. Chaque couple possède sa propre palette. |
| 5 variantes de salle ou de parcours | 228 vues comparables au total. |
| 34 rangs de démonstration | 6 profils supplémentaires, hors galerie principale. |
| Identifiants de section de 0 à 255 et thèmes 0, 1, 198, 199, 65 535 | Les 1 280 combinaisons respectent les domaines admis. |

La couverture décrit des entrées de table. Elle ne démontre ni l’accès à tous les étages ni leur ordre dans le scénario. La galerie privée utilise des salles témoins et des plans fixes. Les [seize familles de mouvement](../../crates/sky-nds/src/video/presentation/ambience/motion.rs) incluent des lucioles qui dérivent, des braises qui montent, du pollen, des filaments de brume, des cristaux et des éclats de surface. Une cellule de cinq cases de côté limite la densité. L’animation avance avec les pas du jeu. Un second affichage du même pas ne déplace aucune source.

Le test de mouvement compare trois séquences de 256 pas avec les mêmes conditions de départ, à puissance égale. Il relève la position du pixel le plus lumineux de chaque particule et son absence éventuelle. La première version avait 12 trajectoires pour 16 familles. Les prismes, les étoiles et les horloges gardaient la même ordonnée pendant 970 des 1 024 phases à cause de deux divisions entières successives. La correction donne une trajectoire propre à chacune des 16 familles et règle le rythme selon le profil. La vapeur s’élargit en montant, les braises montent avec une courte traînée, les étoiles traversent le champ en diagonale et les particules temporelles oscillent.

Les [principes de durée de vie et de dispersion](https://docs.godotengine.org/en/stable/tutorials/2d/particle_systems_2d.html) sont appliqués ici en arithmétique entière. La durée dépend du cycle de la salle et d’un décalage stable par site. Le point repart quand il s’éteint. Aucune horloge de l’hôte ni suite aléatoire du jeu n’intervient. Sur les 228 profils hors démonstration, les 228 séquences de positions se distinguent même à puissance égale. Les variations de rythme comptent dans ce total. Deux captures fixes peuvent se ressembler.

Un second contrôle isole les halos, les particules puis leur somme sur dix instants de 0 à 345 pas. Dans le centre de 256 × 192 pixels, chacune des trois composantes distingue les 228 vues, sur le même plan, sur les 152 décors de référence et sur un plan avec graine commune. Ces mesures portent sur les intensités avant composition. La sensibilité aux écarts de rythme sur écran physique reste à apprécier.

## Relief et visibilité

Le [masque de terrain](../../crates/sky-nds/src/world/dungeon/terrain.rs) exige un sol, de l’eau ou de la lave entièrement reconnus et éclairés. Il vérifie la découverte et les quatre coins. Les deux portées courtes gardent leur portée logique respective. Les contrôles en mémoire volatile donnent le même voile graphique pour les rayons un et deux. Le modèle conservateur laisse au plus 14 pixels de plus dans l’ombre par quadrant de couloir et 4 par coin de salle sur les formes mesurées. Le voile prime sur toute couleur de l’ambiance. Les conditions de lumière naturelle et forcée ont été vérifiées séparément.

Comme pour les [intervalles de visibilité](https://www.redblobgames.com/articles/visibility/), les [rangées éclairées](../../crates/sky-nds/src/video/presentation/ambience/occlusion.rs) excluent les obstacles. Ici, le calcul se limite à 103 lignes de 103 bits par source, en pixels logiques. La somme des contributions dirige les ombres. Le [cache de projection](../../crates/sky-nds/src/video/presentation/relief/shadow.rs) accompagne les corps entre deux pas. Il accepte 12 masques de 64 × 24 pixels, quatre par zone de 16 × 16. Un mouvement incohérent ou un dépassement conserve la projection statique.

Le dessin du corps participe au test de profondeur. Le bonus de priorité de 64 unités ne concerne plus que le repère des objets. Sur la vue de forêt signalée à 960 × 540, le premier plan masque 78 pixels opaques. Le contrôle initial de 1 135 phases donne 233 vues avec recouvrement par la végétation, sans trou, corps entièrement perdu, objet ni effet supprimé. Comparaison séparée des ombres mobiles sur 317 projections, dont 23 déplacements rapides. La projection finale est identique à la référence à la phase entière.

## Éclats des attaques

Le [lecteur de combat](../../crates/sky-nds/src/world/dungeon/emission.rs) compare l’action, la capacité, le type, l’animation et la phase. Les [descriptions d’effets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/common.h#L1685-L1775) et les [énumérations](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L2172-L2564) ont guidé les sondes. La décision repose sur les observations locales. Une information de dégâts ancienne ne suffit jamais.

Le [témoin des effets](../../crates/sky-nds/src/video/presentation/sprites/effects/flash.rs) valide le groupe et sa texture avant le balayage. Après le balayage, il ne retient que les pixels lumineux attribués aux objets de ce groupe. Attendre la fin pour examiner les textures perdait des impacts lors du recyclage des banques. Une capacité incertaine garde la couleur mesurée. Le poison et les coups simples peuvent partager la même image. La coloration violette demande un état et un décompte vérifiés sur la cible.

Le [halo](../../crates/sky-nds/src/video/presentation/ambience/bloom.rs) est local. Il reprend le principe de [sélection des hautes lumières](https://learnopengl.com/Advanced-Lighting/Bloom) et calcule une enveloppe par effet, sans flou global. Deux masques de 96 × 96 pixels partagent les lignes libres de la texture existante. Leur persistance courte est annulée sur rupture de séquence ou changement d’étage. Une colonne de Lance-Boue peut traverser le panneau en entier. La position de la bande validée identifie l’effet, tandis que les pixels de sa pointe visible déterminent le centre de la lueur.

- Quatre parcours PC de 3 666 pas donnent 98 impacts, 8 traînées, 13 anneaux et 20 jets admissibles avant filtrage du terrain. Le premier lecteur n’en retenait que 55. Neuf présentations sous une fenêtre ou trop faibles ne déclenchent rien sur le trajet témoin.
- Sur 6 163 pas de deux parcours, 211 occurrences d’animation apparaissent dans la mémoire, dont 185 avec un témoin de dessin indépendant. Le lecteur retrouve ces 185 occurrences. Plusieurs peuvent être présentes dans une seule image. Ces chiffres ne comptent pas les lampes.
- Écume, Charge, Lance-Boue, les coups simples et le poison sont les cas vérifiés en combat. Le [choix des profils](../../crates/sky-nds/src/video/presentation/ambience/spectrum.rs) prévoit d’autres éléments. Une animation sans famille graphique qualifiée n’ajoute aucune source. Les chiffres de dégâts, le journal et les fenêtres ne sont jamais traités comme des lampes.

Sur PC, 60 comparaisons supplémentaires en 1 280 × 720 appliquent le champ observé pour Écume à quatre décors peints avec des positions contrôlées. L’éclat agit sur les 60 204 pixels de corps exposés. Les 17 626 pixels voilés et les 38 949 pixels du côté masqué restent intacts dans le parcours inverse. La surface au premier plan reste la même sur 55 296 000 pixels. Ce test des programmes graphiques utilise une coupure artificielle pour l’obstacle. Il ne démontre pas qu’un combat a eu lieu dans ces quatre salles.

## Mesures

Le [passage 2D](../../crates/sky-nds/src/video/presentation/ambience/paint.rs) ne modifie que le fond qualifié. En relief, les deux puissances occupent six bits chacune dans les métadonnées existantes. La couleur, les ombres de mouvement et les halos n’ajoutent ni texture, ni surface, ni envoi JNI. Les tests comparent les masques de découverte, les canaux voisins et les messages. Les deux images natives ne changent pas.

Sur la Thor, neuf scènes de 1 920 × 1 080 ont été mesurées hors écran avec 20 tours de chauffe, puis 50 tours alternés chacune. Le banc isole le monde et la lentille. Les plans de fenêtres sont contrôlés séparément. La géométrie et les pixels du journal restent identiques. La version sans lumière reproduit exactement les 18 662 400 pixels du témoin précédent sur le même terrain.

| Première passe GPU sur Adreno 740 | Médiane | 95e centile |
|---|---:|---:|
| Ancien programme, données déjà chargées | 5,647 ms | 6,629 ms |
| Nouveau programme inactif, données déjà chargées | 6,506 ms | 7,454 ms |
| Ambiance active, données déjà chargées | 7,333 ms | 8,228 ms |
| Ancien programme avec transfert | 6,588 ms | 7,709 ms |
| Nouveau programme inactif avec transfert | 7,452 ms | 8,294 ms |
| Ambiance active avec transfert | 8,197 ms | 9,210 ms |

Quand un donjon ordinaire ne publie aucun pixel de carte, le [lecteur](../../apps/android-player/src/PlayerReliefGl.java) peut omettre la lecture du masque vide. La décision accompagne la texture chargée jusque dans les phases intermédiaires. Le programme complet prend le relais dès qu’un marqueur ou une carte revient, pour les scènes spéciales et en cas de refus du pilote. Sur quatre scènes de la Thor, cette variante conserve les 8 294 400 pixels et gagne 0,124 ms en médiane appariée avec transfert. Les variantes qui changeaient l’échantillonnage du centre ont été écartées.

Les quatre combinaisons courantes avec ou sans projection mobile et avec ou sans premier éclat ont des programmes dédiés. Deux éclats, une scène spéciale ou un refus de compilation conservent le chemin général. Le banc comparatif sur Thor couvre neuf images, trois phases et 432 paires par passe. La spécialisation y gagne 0,233 ms en médiane avec le décor déjà chargé et 0,251 ms avec transfert. Les 81 comparaisons de variantes sont exactes avant et après le flou. Ces gains isolés ne s’additionnent pas directement à ceux de la carte. La reprise des programmes du lecteur sur PC donne 78 comparaisons identiques à géométrie constante, dont des essais des deux emplacements d’éclat.

Sur le rejeu PC de 4 400 pas avec changement d’étage, les 3 430 pas de donjon conservent le relief et les 3 370 pas hors fondu conservent aussi les fiches du panneau inférieur. Les 141 pas de chargement gardent les images natives. Les mesures graphiques excluent l’exécution du jeu, le second écran et la composition Android. Elles ne démontrent pas 120 images par seconde sur écran physique.

## Premier dessin sur Thor

La [préparation des programmes](../../apps/android-player/src/PlayerReliefGl.java) s’effectue sur le fil de la surface principale, pendant que le moteur ouvre ses entrées, si le relief et la vue adaptative sont demandés. Elle ne publie aucune image, ne retient aucune trame et ne crée aucun contexte partagé. La surface garde son contexte et le premier dessin garde l’allocation des textures. La préparation tardive reste disponible pour un changement d’option ou de surface. Cette adaptation du [principe de précompilation pendant un chargement](https://docs.unity3d.com/Manual/shader-prewarm.html) utilise directement OpenGL ES.

Sur une surface hors écran de 1 920 × 1 080, deux processus ont dessiné les mêmes neuf paquets à trois phases. Le premier dessin a pris 332,013 ms à froid et 15,029 ms après 315,838 ms de préparation. Un second appel de préparation a pris 1 µs. Les 27 signatures de lecture RGBA concordent et le dessin 2D avant et après préparation reste identique. Ce déplacement du travail ne supprime pas le coût de compilation. Le recouvrement exact avec l’ouverture du jeu dépend du démarrage.

Sur le même type de surface, les 189 comparaisons du banc complet donnent des pixels identiques avant et après flou. Une première comparaison entre deux cibles différentes avait donné jusqu’à un niveau sur 255 d’écart. Changer la seule destination de la même texture reproduit cette différence. Les neuf scènes ont été reprises avec une destination identique, sans tolérance. La passe de relief du lecteur, transfert inclus, donne 7,996 ms en médiane et 8,305 ms au 95ᵉ centile. La même passe avec les données déjà présentes sur la carte graphique donne 6,993 et 7,222 ms. Le banc exclut le moteur, le dessin des fenêtres et les écrans physiques.

## Version installée

Le 27 décembre 2026, le paquet ARM64 signé 0.3.3-local, code 8, a été produit avec `tools/android/build.ps1 -BuildPlayer`. Le contrôle a comparé l’APK sur disque à celui installé sur la Thor et les 28 fichiers persistants suivis avant et après remplacement. Ils concordent, y compris les sept générations de la partie principale. Les tests lancés ensuite lisent des copies privées et écrivent dans des emplacements temporaires. Aucun réveil, lancement à l’écran, changement de fréquence système ou envoi de commande à la partie réelle.

Le banc reprend [PlayerEngineCheck](../../tools/android/tests/PlayerEngineCheck.java) avec lecture des paquets de relief et contrôles du cadrage et des masques. Exécution dans le contexte de l’application via `app_process` sur la Thor ARM64, Android 13, pages de 4 Kio et Adreno 740. Chaque ligne représente un rejeu hors écran. Le test vérifie l’horloge du jeu à chaque échéance, lit les pixels présentés sur dix pas de marche et compare les deux panneaux natifs tous les 60 pas ainsi que le flux audio complet. Le panneau inférieur est dessiné pour les captures. Les durées de dessin incluent l’attente du GPU, sans rafraîchissement matériel.

| Parcours | Pas du jeu | Images suivies en donjon | Phases supplémentaires | Moteur médian et 95ᵉ centile | Dessin médian et 95ᵉ centile |
|---|---:|---:|---:|---:|---:|
| Forêt en relief, 1080p, 120 Hz simulés | 4 500 | 3 653 | 1 248 | 13,462 et 15,737 ms | 6,111 et 7,008 ms |
| Combat en relief, 1080p, 120 Hz simulés | 4 500 | 3 653 | 1 300 | 13,404 et 16,978 ms | 6,021 et 7,127 ms |
| Marche en relief, 1080p, 60 Hz simulés | 1 800 | 953 | 0 | 11,865 et 15,673 ms | 5,850 et 7,061 ms |
| Même marche en relief, 1080p, 120 Hz simulés | 1 800 | 953 | 503 | 11,880 et 16,096 ms | 5,921 et 7,011 ms |
| Même marche en 2D, 5 120 × 2 160, 120 Hz simulés | 1 800 | 953 | 503 | 9,501 et 11,463 ms | 2,796 et 3,257 ms |

Les deux longs parcours prennent environ 90 s chacun sur ce banc séquentiel. À partir du pas 848, le relief, les repères et les fiches restent actifs sur les 7 306 pas surveillés, sans retour au cadre natif. Le test de combat observe un éclat actif sur 183 pas. Les échantillons des images natives et le flux audio concordent avec la version 0.3.2 sur ce même parcours. Les 75 paires de panneaux et les 3 610 464 paires d’échantillons stéréo ne constituent pas une comparaison intégrale des états internes.

La marche produit dix dessins différents sur dix pas à 60 Hz simulés, vingt à 120 Hz simulés, avec le même son et les mêmes contrôles des panneaux natifs. La 2D conserve son cadrage étendu sur la surface ultralarge. La caméra de relief de cette version reste en 16:9. Chaque essai est un contrôle ponctuel. La tenue de 120 images par seconde sur écran physique, la consommation en jeu et le parcours prolongé ne sont pas établis.

Pour reproduire la partie publique, exécuter `cargo test --release -p sky-nds -p sky-relief -p sky-player --locked` et les [contrôles Java](../../tools/android/tests). Les journaux privés de la console se trouvent dans `target/evidence` sous les préfixes `jni11` à `jni15`. Les données de la galerie et les bancs isolés restent hors du dépôt.

---

## TLDR

- Les 1 816 entrées actives ont un profil. Les essais en jeu portent sur un sous-ensemble.
- Les lumières suivent les zones découvertes et les attaques effectivement visibles.
- Les ombres suivent les déplacements entre deux pas. Le feuillage passe devant les personnages situés derrière lui.
- La 0.3.3 a été vérifiée hors écran sur la Thor. La cadence sur les écrans physiques reste à mesurer.
