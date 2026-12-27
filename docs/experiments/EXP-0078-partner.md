# EXP-0078 · Garder la fiche quand la caméra suit le partenaire

**Vérifié sur PC, le 27 décembre 2026.** Pendant la séquence de montée de niveau, la fiche d’équipe est sélectionnée sur 509 des 514 pas auparavant envoyés vers l’aide. Elle reste disponible sur 450 de ces pas sans carte. Les cinq autres conservent les commandes du jeu.

## Caméra et rôle

Le [lecteur](../../crates/sky-nds/src/world/dungeon.rs) vérifie que la cible active occupe la case visée. Le profil de dialogue impose une caméra centrée et immobile, les valeurs `3/0/0/0` aux offsets `0x20/0x2F/0x35/0x2C` et les compteurs courants validés par `team(false)`.

Le [test synthétique du dialogue](../../crates/sky-nds/src/world/dungeon/tests/scroll.rs) cible le deuxième membre et conserve le premier comme chef. Neuf mutations isolées et l’effacement des compteurs doivent provoquer un refus. Les journaux du parcours mesurent les effets de cette règle sans enregistrer le pointeur de caméra.

Le [rôle](EXP-0067-role.md) maintient l’affectation des écrans. Face à un seul panneau de commandes B reconnu, [PlayerBoard](../../apps/android-player/src/PlayerBoard.java) demande la scène de donjon, l’étage et les portraits courants pour afficher la fiche. Sans ces données, `GUIDE` conserve les commandes. [PlayerDungeon](../../apps/android-player/src/PlayerDungeon.java) vérifie les changements de présence de carte et de compteurs avant de réutiliser un dessin. Le panneau ne compare et ne mémorise le tableau de carte A que si elle est présente.

## Mesures

Le banc privé Robolectric utilise le moteur réel à 1 920 × 1 080. Les journaux `litnative`, `levels` et `dual` sont rapprochés de leurs tables CSV par numéro de pas. Les trois parcours comptent chacun 54 918 pas consécutifs. L’option combinée 11 de `dual` active le [dédoublage](EXP-0074-map-layer.md).

| Sélection sur les 19 147 pas de rôle donjon | Référence initiale | levels | dual |
| --- | ---: | ---: | ---: |
| Fiche avec carte A | 16 497 | 16 556 | 16 556 |
| Fiche sans carte A | 0 | 1 323 | 1 323 |
| Aide générale | 2 645 | 0 | 0 |
| Commandes de donjon sans fiche | 0 | 1 263 | 1 263 |
| Panneau B natif | 5 | 5 | 5 |

- Du pas 38 172 au 38 685, la référence garde le rôle sans scène reconnue. Les deux autres séries retrouvent 59 fiches avec carte et 450 sans carte. Seuls les pas 38 172, 38 173, 38 307, 38 684 et 38 685 restent en `GUIDE`. Les 873 autres fiches sans carte correspondent à des scènes déjà reconnues.
- Le changement de PV du deuxième emplacement est consigné au pas 38 308, contre 38 686 auparavant. Au pas 38 400, la fiche reste sélectionnée sans carte.
- Du pas 47 086 au 47 134, les 49 pas sans scène ni étage restent en `GUIDE`.

Les séries `levels` et `dual` concordent à chaque pas sur le rôle, la scène, l’étage, la présence de carte, les indicateurs de portraits et le mode de panneau. Des compteurs d’éclairage et de géométrie diffèrent. [PlayerActivity](../../apps/android-player/src/PlayerActivity.java) exige une vue principale de 192 lignes et une surface secondaire prête et visible avant de demander le dédoublage.

---

## TLDR

- La fiche reste sélectionnée sur 1 323 pas sans carte, dont 450 pendant la séquence du partenaire.
- Les cinq interruptions de cette séquence conservent les commandes. Le test sur PC ne mesure pas ce que les dalles ont effectivement affiché.
