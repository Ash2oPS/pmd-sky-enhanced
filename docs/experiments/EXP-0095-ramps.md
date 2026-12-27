# EXP-0095 · Hauteurs des murs en mouvement

La préparation du relief consommait davantage lors du premier pas de chaque mouvement. Le moteur reconstruit alors la géométrie des colonnes et des pans de murs. Il peut déjà réutiliser celle-ci à caméra immobile.

## Calcul

Deux colonnes peuvent partager la première rampe si le prédicat de paroi est le même sur toutes leurs lignes, y compris les marges. La [préparation](../../crates/sky-relief/src/heights.rs) commence les deux contraintes de pente horizontales aux changements de groupe. Dans un groupe, elle s’arrête dès que la hauteur ne change plus. La dernière contrainte verticale reste ordonnée du bas vers le haut. Les encres du sol et le raccord des coins restent traités au pixel. Le [maillage](../../crates/sky-relief/src/mesh.rs) réutilise les coins voisins et garde l’ordre des faces.

## Fidélité et coût

L’[oracle scalaire](../../crates/sky-relief/src/oracle.rs) recalcule les trois balayages, les hauteurs, la présence du sol, les coordonnées et l’ordre des faces. Il inclut des cas sans marge, la saturation d’une rampe et les coins de tuiles. Sur PC, les 4 500 découpages de 1 × 1 à 424 × 320 sont identiques. Les flux complets de paquets, atlas et commandes concordent octet par octet sur 385 états dans chaque sens. Le sens inverse change l’ordre des observations et ne simule pas un trajet supplémentaire.

Sur le même processeur logique du PC x86-64, après chauffe, les deux préparations reçoivent les mêmes données. Leur ordre alterne à chaque mesure. Le tableau indique la médiane et le 95e centile en millisecondes.

| Préparation de la géométrie seule | Observations | Avant | Après |
| --- | ---: | ---: | ---: |
| Marche | 96 | 2,307 / 2,571 | 1,311 / 1,505 |
| Sprint | 192 | 2,256 / 2,604 | 1,409 / 1,607 |
| Mouvement, ensemble | 288 | 2,279 / 2,586 | 1,387 / 1,569 |
| Même ensemble inversé | 288 | 2,339 / 4,226 | 1,364 / 2,405 |

Les 288 mesures dans le sens direct et 283 dans le sens inverse s’améliorent. Le coût médian de la liste complète en mouvement passe de 4,495 à 3,623 ms au premier essai. Son 95e centile varie avec la charge. Il passe de 5,812 à 7,536 ms lors d’une répétition en charge. Ces mesures excluent l’exécution du jeu, le transfert et la présentation matérielle.

---

## TLDR

- Le calcul des rampes et du maillage gagne environ 39 % en médiane sur PC en mouvement.
- Aucune différence de sortie n’apparaît sur ce corpus. Le gain de cadence sur la Thor reste à mesurer.
