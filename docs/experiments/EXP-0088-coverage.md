# EXP-0088 · Silhouettes, liserés et effets au-delà du cadre en relief

**VERIFIED, Windows x64 et Thor ARM64, C2SP, 27 décembre 2026.** Le relief reçoit désormais les silhouettes, objets et effets dont le prolongement a déjà été vérifié en 2D. La caméra, le mode de présentation et la vitesse de simulation restent indépendants de ces ajouts.

## Défaut reproduit

Les essais [des corps](EXP-0083-dungeon-edges.md), [des objets](EXP-0084-floor-items.md) et [des effets](EXP-0087-cut-effects.md) étaient valides dans le compositeur plat. Le [relief](EXP-0086-relief.md) terminait son paquet avant leur validation finale. Il redécoupait les seules commandes visibles dans les 256 × 192 pixels natifs. Le programme des sommets recoupait encore les coordonnées à ce rectangle pendant chaque phase du mouvement.

Au pas 5 896, 222 pixels de corps dont la position était dans le champ de la caméra en perspective manquaient dans le paquet. Les disques d'origine étaient redessinés sans les liserés. Au pas 28 142, les 16 pixels extérieurs de la particule et les 35 pixels intérieurs atténués par le voile manquaient ensemble.

## Chaîne de préparation

- Le [lecteur des pièces](../../crates/sky-nds/src/video/presentation/sprites/ink.rs) emprunte les coordonnées et couleurs du pas courant après le contrôle de l'effet. Il conserve le pivot complet d'un impact coupé.
- Le [regroupement](../../crates/sky-nds/src/video/presentation/relief/planes/coverage.rs) mesure l'encre visible avant de remplacer le corps, sa deuxième bande et le disque. Les couleurs centrales viennent du propriétaire natif. Un autre acteur ou un masque ne peut pas être recouvert par le liseré. Les rectangles négatifs restent signés. Un échec de réservation laisse les pièces natives en place.
- Sous le voile, le propriétaire de la couche sous-jacente, le noir semi-transparent et la couleur finale doivent concorder pour un effet déjà vérifié. Un décompte à la seule couleur sur deux vues aurait donné 48 pixels par vue au lieu des 30 appartenant réellement à la traînée.
- Le [paquet](../../crates/sky-relief/src/batch.rs) porte un bit par carte de sprite aux mots 10 et 11. Le [pilote](../../apps/android-player/src/PlayerReliefGl.java) sépare le terrain opaque des sprites. Le [programme graphique](../../apps/android-player/src/PlayerReliefShaders.java) conserve l'écrêtage pour les autres pièces. Les liserés utilisent 166/255 d'opacité. Seule l'encre solide des corps et des objets dépose l'ombre sur le relief. Une ombre déjà projetée en 2D ne peut donc pas la doubler.

## Mesures

Sur PC, 371 observations directes de 368 images distinctes, deux séries de 760 placements de corps, 160 placements d'objets confirmés, 32 témoins sans preuve et 544 placements d'effets donnent 2 627 observations. La référence est le relief avant raccordement, sur les mêmes données. Les empreintes de l'interface, du bandeau et de la carte restent identiques. Aucun paquet perdu, aucune extension sans pixel autorisé, aucun bit hors plage, aucun doublon supplémentaire.

- Les deux séries de corps retrouvent toute l'encre extérieure prévue. Les 760 placements éclairés retirent les anciens disques des silhouettes validées. Sans l'éclairage, le dessin d'origine reste disponible.
- Les effets retrouvent les 30 296 pixels extérieurs des essais de déplacement. Les 37 images de particules conservent leurs 236 pixels intérieurs attestés sous le voile.
- Les 32 témoins d'objets sans preuve ne publient aucun pixel extérieur. Sur le cadrage 16/9, 241 pixels dans deux images réelles et 3 951 dans 36 placements contrôlés dépassent encore les bornes du terrain de relief. Aucun ne se trouve dans le champ projeté estimé sur ces vues. Ce contrôle ne qualifie pas un champ plus large.
- Le test graphique distinct sur PC exerce les 42 indices, quatre rôles, cinq positions, trois opacités, trois phases et trois masques. Les 22 680 combinaisons passent, y compris les indices 31 et 32. Cette épreuve isole la première passe sur un contexte OpenGL hors écran. La lentille est contrôlée séparément sur console.

La [relecture de la marche](EXP-0085-walking.md) utilise les classes et la bibliothèque de l'APK. Dans le rendu final Thor de la première vue active échantillonnée du deuxième étage, les 989 centres de pixels opaques concordent et 194 centres de liseré sur 194 sont dans les plages du mélange prévu. Les décalages témoins de douze pixels donnent 34 à 48 correspondances. Les phases intermédiaires ne peuvent pas toujours être comparées directement à la pose de fin de pas.

## Limites

Une pièce inconnue, une entité cachée et un ordre de dessin ambigu restent soumis à la visibilité native. La taille maximale d'une carte est de 32 × 32 pixels après rognage, avec 42 cartes disponibles. La mesure porte sur les ressources et situations présentes dans les parcours locaux. Les [tests synthétiques](../../crates/sky-nds/src/video/presentation/relief/planes/coverage/tests.rs) vérifient également le rejet local et le transfert atomique des pièces.

---

## TLDR

- Le relief récupère les corps et particules vérifiés aux bords.
- Le liseré et l'ombre suivent le même corps. Un disque associé ne doit pas revenir dans un autre emplacement.
- La présence d'un dessin dans une marge reste conditionnée à sa visibilité dans le jeu.
