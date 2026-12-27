# EXP-0041 · Champ élargi et mouvement indépendant de la simulation

Le 27 décembre 2026, banc privé du programme européen. [La machine](../../crates/sky-nds/src/machine.rs) garde ses deux images de 256 × 192. [La présentation](../../crates/sky-nds/src/video/presentation.rs) prépare en plus une liste pour une surface hôte. Elle ne modifie aucun registre du jeu.

## Principes vérifiés

La [documentation de bsnes-hd](https://github.com/DerKoun/bsnes-hd#widescreen) attire l’attention sur les objets absents des bords étendus. [Zelda64Recomp](https://github.com/Zelda64Recomp/Zelda64Recomp#widescreen-and-ultrawide-support) distingue le cadrage de la scène du placement des compteurs et signale les limites des cinématiques. Ni leur matériel cible ni leur rendu ne conviennent directement. Ces exemples servent à définir les contrôles. Le code de lecture et les mesures de ce dépôt sont indépendants.

1. Lire la caméra des [décors](EXP-0035-ground.md) ou du [donjon](EXP-0034-dungeon.md) avant les lignes visibles. Vérifier les couches du fond, leur origine et les tables de carte. Revenir aux deux écrans en cas d’ambiguïté. Exclure les illustrations sans acteurs.
2. Choisir un facteur entier commun aux deux axes. Conserver les 256 × 192 pixels initiaux dans le champ et ajouter les tuiles de la carte. À 1 920 × 1 080, le champ courant est de 384 × 216 avec un facteur 5. À 3 840 × 2 160 il conserve ce champ au facteur 10. À 5 120 × 2 160 il peut atteindre 512 × 216. Rapprocher la caméra d’un bord de carte, puis l’y fixer. Sur une petite carte, augmenter l’échelle dans la limite imposée par le panneau complet. Ne jamais fabriquer de terrain au-delà des données disponibles. Le donjon possède ses propres murs extérieurs et règles de visibilité.
3. Associer chaque pixel original à sa couche ou à son objet gagnant. Toute modification en cours de ligne conserve la valeur issue du matériel simulé. Au-delà de trois lignes de corrections, abandonner le champ large. Les ombres, acteurs et fragments ne sont suivis que si leurs identités et leurs entrées matérielles concordent sans doublon. Les effets et textes sans cette preuve restent des pixels d’écran.
4. Le dessin consomme au plus 256 rectangles et un atlas de 1 024 × 1 024. La phase 65 536 correspond à l’instant courant. Les phases intermédiaires déplacent caméra et objets identifiés en pixels physiques entiers. Elles réutilisent les graphismes du pas courant. Aucune fusion d’images, extrapolation de commande ou seconde exécution de la logique. Un saut, une transition, un redimensionnement ou une rupture de séquence annule le suivi.

## Reproduction

Avec une cartouche et un parcours privés déjà validés, exécuter [sky-run](../../crates/sky-nds/src/bin/sky-run.rs) deux fois sur des emplacements de test distincts de même état initial. Conserver `SKY_VERIFY=60` et les mêmes entrées. Ajouter `SKY_SURFACE=5120x2160` au second passage. À chaque capture indiquée par `SKY_SHOTS`, [la sonde](../../crates/sky-nds/src/bin/sky-run/presentation.rs) compare chaque pixel du rectangle initial avec celui du panneau DS. `SKY_PHASES=1` ajoute les états de départ et de mi-parcours. `SKY_STAGE_OUT=1` écrit localement les pixels et commandes pour le [contrôle GLES](EXP-0037-gles.md). Ne jamais distribuer ces sorties.

| Parcours sans attente de présentation | Pas | Deux panneaux seuls | Décor | Donjon | Avec mouvement | Bords documentés sur toute la surface |
|---|---:|---:|---:|---:|---:|---:|
| Windows ×64, 5 120 × 2 160 | 78 088 | 19 927 | 39 773 | 18 388 | 8 508 | 42 198 |
| Thor ARM64, 1 920 × 1 080 | 78 088 | 19 927 | 39 773 | 18 388 | 8 508 | 57 095 |
| Thor ARM64, 1 920 × 1 080, reprise | 3 050 | 2 045 | 1 005 | 0 | 76 | 1 005 |

Les 1 301 contrôles du parcours long sur chaque machine concordent avec la référence sans extension pour les images DS, les échantillons, les états suivis et la sauvegarde. Sur la reprise ARM64, les 50 contrôles concordent aussi. Aucune correction de fond comptée. Sur le parcours long de la Thor, la génération des rectangles et le pas complet ont pris 6,068 ms à la médiane, 8,414 ms au 95e centile, 11,757 ms au 99e et 13,728 ms au maximum. Sur la reprise ARM64, le même calcul prend 4,962 ms à la médiane, 10,073 ms au 95e centile et 11,608 ms au 99e. Sans extension, respectivement 4,595, 9,799 et 11,199 ms. La comparaison de ces deux passages n’isole pas les effets thermiques.

## Limites

Les contrôles périodiques portent sur les données DS. Seules les captures sélectionnées comparent aussi le dessin final pixel par pixel. Les durées excluent notamment le transfert vers le GPU et la présentation. Un décor fini peut laisser des marges. Un acteur totalement retiré des listes du jeu peut manquer. Une carte reconnue ne garantit pas la composition voulue de toutes les cinématiques. Le mode en deux panneaux reste nécessaire. La [carte découverte](EXP-0039-party.md), les fenêtres et la cadence visible relèvent de validations séparées.

---

## TLDR

- La caméra affiche des tuiles supplémentaires du jeu dans les scènes reconnues. Les limites des cartes restent visibles.
- Les contrôles de progression et du temps de jeu sont indépendants de la résolution.
- Ces mesures portent sur la machine et la préparation du rendu. Il reste à qualifier chaque sortie visible.
