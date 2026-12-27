# EXP-0085 · Continuité pendant la marche en donjon

**VERIFIED, édition C2SP, Windows et Thor ARM64, 27 décembre 2026.** Sur deux parcours de la version 0.3.1, le banc Android a contrôlé 7 206 pas de jeu actifs. Aucun pas ne perd le donjon élargi, son relief, le bandeau, la carte ou les quatre fiches. Le joueur peut toujours demander la disposition native.

## Déclencheur

Dans la première relecture, douze pertes isolées du grand écran se produisaient aux pas 1 187, 2 143, 2 156, 2 313, 2 326, 2 339, 2 352, 2 365, 2 378, 2 391, 2 404 et 2 417. La dernière série revenait tous les treize pas. La simulation réservait déjà la case suivante. Les registres de défilement montraient encore les deux derniers pixels de la marche précédente. Un changement de direction pouvait placer ce décalage sur l'autre axe. Une hausse d'un PV faisait aussi perdre le panneau du bas.

La [lecture du donjon](../../crates/sky-nds/src/world/dungeon.rs) vérifie séparément la case occupée, la position fixe du chef, la réservation, le défilement et l'image des tuiles. Le [contrôle de la file](../../crates/sky-nds/src/world/dungeon/scanout.rs) demande les 112 entrées désactivées et une table valide avant d'admettre un changement de phase. Un suiveur qui rejoint la case du chef doit avoir une provenance voisine dans la carte. Une commande partiellement publiée a sa propre [preuve de début de pas](../../crates/sky-nds/src/world/dungeon/actors/edges.rs). Les images et les commandes graphiques sont relues à chaque pas.

Le lien avec la [carte et les fiches](EXP-0089-team-scanout.md) exige deux instants consécutifs du même étage et de la même surface. Une visée sur un coéquipier qui vient de gagner un niveau peut déplacer la caméra hors de la marge d'interpolation. La caméra coupe alors directement sur la bonne position. Le bas reste lié aux membres vérifiés du même groupe.

## Relectures

Chaque départ utilise une copie privée et indépendante d'une sauvegarde suspendue. La séquence inclut marche, changements de direction, sprint, arrêt, menus et pause simulée. La seconde passe par une montée de niveau. La dernière part du deuxième étage. La surface EGL de la console est hors écran, à 1 920 × 1 080, avec présentation demandée à 120 Hz. Le contrôle porte sur les pas logiques à partir du pas 848. Les images intermédiaires ne gonflent pas le dénominateur.

| Parcours | Plateforme | Pas actifs | Positions en attente | Sprint | Ruptures de disposition |
|---|---|---:|---:|---:|---:|
| Marche initiale | Thor, correctif 0.3.0 | 1 663 | 12 | 0 | 0 |
| Changements de direction | Thor 0.3.1 | 3 553 | 33 | 16 | 0 |
| Niveau et retour au chef | PC | 3 653 | N/D | N/D | 0 |
| Deuxième étage | Thor 0.3.1 | 3 653 | 37 | 14 | 0 |

Les deux essais Thor 0.3.1 ont donné 1 447 et 1 334 présentations intermédiaires. Le pilote n'a refusé aucune passe de relief. Les dix pas choisis en mouvement sur le premier trajet ont donné vingt images différentes. Sur le second, la même plage temporelle comporte des pauses et seulement cinq changements. La charge et les images réellement affichées dépendent des mouvements et du matériel.

## Dernière nuance du fondu

Avant le début de la marche, les pas 846 et 847 avaient des panneaux, registres, palettes et commandes matérielles identiques, avec un fond légèrement éclairci. La file préparée passait de douze entrées à zéro. Le contrôle des messages y voyait à tort un changement de membre. La dernière nuance commune du fondu, le chef centré sur une case fixe et les deux tables d'entités doivent maintenant concorder. L'équipe n'est publiée qu'avec les premiers chiffres, au pas 848. Ce complément est postérieur à la 0.3.1.

La nouvelle relecture PC conserve 3 671 images élargies de 830 à 4 500. Les 2 073 600 pixels de 846 et 847 concordent, avec et sans habillage. Le début plus clair, 829, conserve le rendu d'origine. Les [tests de transition](../../crates/sky-nds/src/world/dungeon/tests/scroll/walk.rs) couvrent aussi les refus sur origine étrangère, pointeur, case, position, file et acteur invalides.

## Limites

Ces suites ne couvrent pas tous les étages ni tous les effets. Les mesures de la 0.3.1 ne valident pas la dernière nuance du fondu. Un effet numérique qui monte dans le bandeau sur le trajet du niveau nécessite son propre contrôle de pixels. Les essais de présentation hors écran ne prouvent pas 120 images différentes par seconde sur la dalle.

---

## TLDR

- La marche, le sprint et les changements de direction gardent la vue élargie sur les trajets contrôlés.
- Une file de dessin transitoirement vide ne suffit plus à changer de disposition.
- Un changement réel de scène ou une identité ambiguë conserve le repli de sécurité.
