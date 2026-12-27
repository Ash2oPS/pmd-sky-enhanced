# EXP-0090 · Repère d’équipe pendant le choix d’une capacité

**Corrigé dans la version locale 0.3.2.** Sur une reprise au deuxième étage, le chef et deux équipiers avaient déjà un contour discret dans la grille de visée. Un quatrième membre horizontal conservait le disque jaune. Le défaut se voyait à la fois sur le plan natif aménagé et dans la vue en relief.

## Origine et correction

Le [lecteur des poses affichées](../../crates/sky-nds/src/world/dungeon/motion/resident.rs) ne retenait que des corps hauts de 32 pixels. La pose en cause a une seule cellule de 32 × 16, avec un disque séparé. Elle appartient à un équipier au repos, animation 7, grille de visée active, priorité matérielle 2. Le lecteur accepte cette forme dans ces conditions précises. Il exige toujours le corps et son disque, leurs attributs, la position et la concordance des commandes avant de laisser le [rendu](EXP-0088-coverage.md) les traiter.

Les [témoins synthétiques](../../crates/sky-nds/src/world/dungeon/motion/tests/resident.rs) couvrent les deux sens horizontaux, une nouvelle page décalée de 24 pixels et des commandes manquantes. Ils refusent une autre taille ou priorité, une partie de corps supplémentaire, un non-membre, une autre animation ou une vue sans grille.

## Mesures

- Sur 385 observations, les 379 autres publications en relief sont identiques octet pour octet. La carte, les fenêtres, le bandeau et les deux panneaux natifs restent identiques sur les 385 observations.
- Aux pas 3 198, 3 199, 3 200 et 3 220, le contour gagne 50 pixels et le disque en perd 63. Au pas 3 200, les 250 pixels du corps sont conservés. Aux pas 3 201 et 3 202, le contour gagne 47 pixels et le disque en perd 50.
- Sur la Thor, avec les classes et la bibliothèque de chaque APK dans un tampon hors écran de 1 920 × 1 080, on retrouve le même défaut au pas 3 200 de la 0.3.1. Dans le rectangle inclusif (899, 869) à (1 019, 899), les trois encres du disque occupaient respectivement 1 122, 290 et 616 pixels. Chacune disparaît dans la 0.3.2. Le coéquipier reste visible sous le menu.
- Les 2 443 pas de jeu contrôlés à partir du pas 848 gardent les panneaux aménagés, le bandeau et l’éclairage. Le relief est présent sur 2 434 pas. Ce compteur distingue la surface en perspective du cadrage étendu en 2D. Le test ne mesure pas un rafraîchissement physique à 120 Hz.

---

## TLDR

- Le dernier disque observé dans Capacités disparaît et le contour de l’équipier reste visible.
- Le test couvre la pose horizontale rencontrée sur ce trajet. Une nouvelle forme de sprite demande sa propre vérification.
