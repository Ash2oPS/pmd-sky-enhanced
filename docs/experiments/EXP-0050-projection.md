# EXP-0050 · Replacer les fenêtres natives sur l’écran principal

**VERIFIED, Windows x86-64, JDK 17.0.21, 27 décembre 2026.** Les commandes de projection conservent les pixels des fenêtres du menu principal et du sac court sur les deux références comparées. Le sac paginé a été contrôlé avec une page synthétique pour la géométrie et avec les éléments fixes de la référence pour les pixels. Ce contrôle JVM ne mesure ni le GPU ni les écrans de la Thor.

## Contrat et repli

[PlayerProjection](../../apps/android-player/src/PlayerProjection.java) reçoit la trame du [pont Android](EXP-0045-display-clock.md), les [rectangles natifs](EXP-0038-windows.md) et le [plan des fenêtres](../../crates/sky-nds/src/video/presentation/layers.rs). Il ne lit aucun caractère. Le texte, les ombres, les flèches, les boutons, les numéros de page et les emblèmes restent des pixels de la trame courante. Il n’y a ni police de remplacement ni contenu de la maquette dans le programme.

- Vérifier le format du [paquet](../../apps/android-player/src/packet.rs), la taille réellement préparée, le type de scène, la liste complète de A et le signal de séparation en position 41. La dernière commande doit désigner une surface de 256 × 192 dans l’atlas. Toutes les commandes antérieures, y compris les deux positions de chaque objet mobile, sont reprises sans modification.
- Un masque de 6 Kio délimite les fenêtres de A. Les encarts appartiennent à leur parent, les fenêtres de B gardent leur propre sortie. Refuser toute opacité intermédiaire ou tout pixel visible hors de l’union prévue. Les coins transparents restent transparents. Les rectangles de destination n’ont aucune surface commune.
- La sortie contient au plus 256 rectangles. Une incohérence, un atlas incomplet, une géométrie de sac inconnue ou un dépassement rendent zéro. L’appelant dessine alors la liste d’origine. Aucun résultat partiel ne sert au toucher.
- Le propriétaire sérialise `compose`, le dessin, `hit` et `clear`. Le masque est réduit aux pixels opaques après contrôle. Les seules données nécessaires au toucher sont ce masque, les commandes copiées et les coordonnées verticales des bandes. Aucun emprunt de `PlayerFrame` n’est conservé. `hit` renvoie `x | (y << 8)` en coordonnées natives, ou −1 dans un trou, une marge ou après effacement. Appeler `clear` en quittant la projection.

## Placement retenu

Pour le menu principal en 1 920 × 1 080, la liste occupe le rectangle `[65,46,432,528]`, le lieu `[1095,46,760,160]` et le grade `[895,810,960,224]`. Les facteurs entiers sont 6, 5 et 4. Les marges diminuent si le format se resserre. La réduction des facteurs s’applique si les fenêtres ne tiennent plus ensemble.

Le sac réserve dès l’ouverture la place des actions. Pour un facteur entier `s`, leur bord gauche vaut **xSac + 164 × s**, leur bord supérieur vaut **ySac**. Le sac mesure 160 pixels natifs de large. L’écart vaut donc 4 × s, même sur la page longue. Le détail reste sous la liste. Les coordonnées désignent les coins des cadres, avec leurs pixels transparents.

| Écran | Facteur | Sac | Actions | Espace | Début du détail court / long |
|---|---:|---|---|---:|---:|
| 2 560 × 1 080 | 5 | 88, 55 | 908, 55 | 20 px | 425 / 815 |
| 5 120 × 2 160 | 10 | 176, 110 | 1 816, 110 | 40 px | 850 / 1 630 |

Le sac et son détail partagent huit lignes natives. Sur les relevés, chacun des 1 280 pixels de la jonction correspond à l’une des deux bordures intactes à la même colonne. Le lecteur vérifie cette égalité avant de réutiliser seulement les bandes décoratives. Un signe inattendu à la jonction annule la projection. Le haut du sac, son pied et le corps du détail gardent leurs propres pixels et leurs ancrages tactiles.

Une liste de deux objets passe de 152 à 74 lignes natives uniquement quand les 78 lignes retirées sont identiques, avec un intérieur uni, sans entrée ni curseur à préserver. Toute page supplémentaire conserve la hauteur entière. Un signe en bas de liste ou une barre de défilement interdisent de couper dans la zone occupée. La réduction n’ajoute ni ligne ni numéro de page.

Les autres listes utilisent un facteur entier adapté à leurs dimensions. Les options sont centrées horizontalement. Un dialogue et son portrait conservent leur position relative dans un seul groupe ancré en bas. La séparation actuelle du cœur exige une fenêtre de menu active sur A. Les dialogues seuls restent donc sur le chemin d’origine. Un dialogue avec choix peut emprunter la projection si les autres contrôles passent.

## Résultats

Huit lots locaux de commandes correspondant au menu, au sac, à ses actions, à l’équipe et aux options ont été soumis aux calculs de placement en 1 920 × 1 080 et 5 120 × 2 160. Les deux tailles réemploient les mêmes pixels natifs dans le banc. Dans les seize cas, toutes les commandes antérieures au plan de fenêtres sont identiques. La comparaison ci-dessous porte sur les seuls rectangles des fenêtres. Elle exclut le décor en mouvement.

| Référence approuvée | Domaine comparé | Pixels opaques comparés | Écarts |
|---|---|---:|---:|
| Menu principal | Liste, lieu, grade et insigne | 521 344 | 0 |
| Sac court | Titres, objets, curseurs, commandes, détail et actions | 525 600 | 0 |
| Sac paginé | Cadres, parties fixes du titre, commandes, détail et actions | 450 400 | 0 |

Les deux images initiales du sac placent encore les actions à droite de l’écran. La comparaison aligne ce seul rectangle avec la nouvelle position validée. Les tests contrôlent ensuite sa position absolue et son écart de 20 ou 40 pixels. Le contenu d’exemple et le compteur de la page illustrée sont exclus du troisième décompte. Une vraie page longue reste à vérifier dans le lecteur.

Le témoin local applique les rectangles à facteur entier, sans filtrage, puis compare les couleurs des pixels opaques aux références à leur taille réelle. Il contrôle séparément le masque des angles et l’inversion tactile aux deux coins opposés de chaque cellule agrandie. Les 82 560 cellules vérifiées donnent 165 120 contrôles tactiles sans écart. Aucune image ni chaîne personnelle n’est intégrée aux tests.

Sur Ryzen 7 7745HX, après 2 000 appels de chauffe, les médianes de 15 lots de 300 appels `compose` et `hit` valent 33,5 µs pour le menu, 31,2 µs pour le sac avec actions et 29,2 µs pour les options. Sans plan séparé, la médiane de 15 lots de 10 000 appels vaut 53 ns. Le compteur d’allocation de la JVM sur le fil observé ne progresse pas pendant ces lots. Ces temps excluent la construction de la trame et son affichage.

## Reproduction sans données de jeu

Le [contrôle synthétique](../../tools/android/tests/PlayerProjectionCheck.java) vérifie dix tailles, les curseurs, le maintien des éléments en dernière ligne, les deux hauteurs du sac, les marges étroites, les recouvrements, les trames refusées et le recyclage immédiat du tampon. Il couvre aussi les emplacements du portrait et du dialogue indépendamment du choix de séparation du cœur. Depuis la racine avec le JDK 17 dans le chemin de recherche, exécuter les commandes suivantes.

```powershell
$sources = 'PlayerClock','PlayerLayout','PlayerFrame','PlayerProjection' | ForEach-Object { "apps/android-player/src/$_.java" }
javac --release 8 -Xlint:all -Werror -encoding UTF-8 -d target/projection-check @sources tools/android/tests/PlayerProjectionCheck.java
java -cp target/projection-check org.skyfoundation.player.PlayerProjectionCheck
```

---

## TLDR

- La liste et le détail du sac gardent leurs pixels natifs. Les actions suivent la liste avec l’écart demandé.
- La sélection tactile suit les fenêtres déplacées, y compris après réutilisation de la trame par le moteur.
- Les contrôles JVM passent sur dix formats. Le contenu d’une vraie page longue et le comportement physique relèvent des essais du lecteur.
