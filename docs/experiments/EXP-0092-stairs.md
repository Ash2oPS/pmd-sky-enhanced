# EXP-0092 · Escaliers et soin pendant le transfert de la carte

Le témoin [EXP-0089](EXP-0089-team-scanout.md) refusait cinq passages sur une nouvelle reprise du deuxième étage. Les pixels du panneau B étaient encore ceux du pas précédent dans les cinq cas, soit 245 760 pixels contrôlés. L’état interne commençait déjà à changer.

- Aux pas 1 924 et 2 739 un équipier libère l’escalier. Aux pas 2 230 et 3 610 le chef arrive dessus. La [sonde](../../crates/sky-nds/src/world/secondary/party.rs) vérifie la position donnée par le générateur, la découverte normale, l’absence d’objet, l’occupant et les seize pixels du symbole de chaque côté du transfert. Elle neutralise la différence de symbole uniquement pour vérifier l’échange de marqueurs. Le plan affiché reste celui de B.
- Au pas 2 752 l’équipe a réservé les nouvelles cases. Un équipier en mouvement gagne un PV juste avant le début de la mise à jour des chiffres. Il faut le témoin précédent, un échange de positions exact et un seul soin prouvé. Le second panneau reprend les valeurs courantes. L’écran A demande sa propre preuve de défilement.

Les [tests](../../crates/sky-nds/src/world/secondary/party/tests.rs) déplacent ou altèrent chaque pixel, l’objet, la destination, le type et l’occupant de la case. Ils refusent aussi un soin sur place sans début de mise à jour, la réutilisation du témoin au pas suivant et une carte incomplète.

Sur PC, 30 lectures rapprochées donnent 25 reconnaissances directes et cinq avec témoin. Les 108 observations antérieures conservent 83 lectures directes et 25 avec témoin. Avec la correction simultanée de la caméra, le parcours de 4 500 pas maintient le panneau aménagé sur les 3 653 pas de jeu attendus, en 2D et en perspective.

---

## TLDR

- Le panneau d’équipe ne disparaît plus sur les cinq passages observés.
- La carte garde ses pixels. Une case inconnue ou un transfert incohérent reste refusé.
