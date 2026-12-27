# EXP-0094 · Appuis pendant un impact et un départ en sprint

Deux moments du trajet de l’[EXP-0093](EXP-0093-run.md) interrompaient le repère d’équipe. Les commandes déjà affichées sont distinctes des données en cours de préparation.

- Au pas 1 452, les neuf commandes matérielles restent identiques. La liste préparée est vidée mais le jeu a déjà réservé les quatre dessins du prochain impact. Le [lecteur](../../crates/sky-nds/src/world/dungeon/motion/impact.rs) exige le premier instant de la réaction, la pose précédente complète vérifiée en mémoire vidéo et le disque matériel. Il ne rend aucune phase anticipée.
- Au pas 2 753, les corps et disques restent ceux du pas 2 752. La caméra préparée a progressé de 26 pixels. Un contrôle porte déjà le décalage d’impact et un autre garde deux pixels de décalage transversal. Le [calcul de l’appui](../../crates/sky-nds/src/world/dungeon/motion/run.rs) vérifie les quatre tuiles d’impact en attente, l’ancienne case de chaque équipier, les deux commandes et l’unicité de l’association. Le décor et les personnages ne sont jamais récupérés sur une ancienne image.

## Vérification

Les [tests de réservation](../../crates/sky-nds/src/world/dungeon/motion/tests/impact.rs) et de [départ](../../crates/sky-nds/src/world/dungeon/motion/tests/run.rs) refusent entre autres une commande ambiguë, une mauvaise tuile, un décalage incompatible ou une case inconnue.

En lecture continue sur PC, les pas 1 450 à 1 454 et 2 750 à 2 754 gardent chacun quatre contours et quatre ombres. Les 4 256 et 5 626 contacts aux deux instants concernés restent inchangés. Neuf autres départs en sprint conservent leurs compteurs. Sans historique au seul pas 2 753, un quatrième acteur ambigu ne reçoit pas de repère. La vérification de phase précédente reste indispensable pour lui.

---

## TLDR

- Les deux impacts observés conservent les repères pendant le jeu en continu.
- La lecture isolée reste prudente si deux poses sont impossibles à départager.
