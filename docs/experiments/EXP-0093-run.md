# EXP-0093 · Sprint réservé avant le déplacement de la caméra

**Contrôle sur PC.** Sur le même parcours que dans [EXP-0092](EXP-0092-stairs.md), le pas 2 752 revenait au cadre natif. L’équipe a terminé deux pixels de marche et réservé un pas de 24 pixels. La position du chef en mémoire a 26 pixels d’avance. Les deux positions de caméra et les corps envoyés au matériel correspondent encore à la fin de la marche.

Le [lecteur](../../crates/sky-nds/src/world/dungeon/scanout.rs) demande la file désactivée, le chef, sa direction, les deux derniers décalages de caméra et la reprise de son ancienne case par un équipier. Pour chaque membre présent, les anciennes et nouvelles positions, les cases découvertes et les contrôles d’animation doivent concorder. Chaque axe admet un reste de deux pixels maximum parmi trois valeurs. Aucune image n’est conservée.

Les [tests](../../crates/sky-nds/src/world/dungeon/tests/scroll/walk.rs) vérifient les huit directions et refusent les mutations de file, de carte, de position et d’identité. Les 2 073 600 pixels reconstitués au pas 2 752 coïncident avec ceux du pas 2 751. Les cinq observations centrées sur la réservation ont zéro écart sur le rectangle natif sans habillage. Le balayage suivant conserve son propre contrôle de sprint.

---

## TLDR

- Le pas anticipé conserve le cadrage du défilement effectivement affiché.
- Le passage sur l’escalier et la lecture de la carte restent vérifiés séparément.
