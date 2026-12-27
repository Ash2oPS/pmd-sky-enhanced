# EXP-0102 · Parois, végétation et salles de donjon

**27 décembre 2026 · GFX-015 · J05 partiel.** Les essais exploitent les observations européennes privées du [premier banc de relief](EXP-0086-relief.md). Le réglage reste facultatif. La collision, les tirages, la découverte de la carte et les règles de combat restent ceux de la simulation.

## Familles et visibilité

- **Tuiles modulaires.** Parmi les identifiants 1 à 143, quinze thèmes isolent des arbres à partir des entrées de palette actives et des raccords. Le Bois aux Pommes sépare écorce, feuillage et fruits. Deux motifs du sol de la même banque restent sous les couronnes. Les morceaux d’un tronc de part et d’autre d’une couture se rejoignent. Le brouillard et le voile interrompent la silhouette. Si la géométrie dépasse la réserve, le socle visible est conservé.
- **Autres parois.** Douze familles couvrent les rochers, aiguilles, strates, dunes, cristaux, glace, maçonnerie, bois, feuillage bas, herbes, braises et nuages. Les hauteurs aux raccords sont partagées. L’eau, la lave, les bords bas, les trous et le vide gardent leur signe. Le numéro 0 et les identifiants intermédiaires non qualifiés gardent le rendu de base.
- **Peintures fixes.** Vingt-sept salles ont un profil dédié. Vingt-six fonds de scénario identiques réutilisent les mêmes appuis. La carte 36 ne correspond pas exactement à l’arène 174 et reste séparée. Les rives, le ciblage, les transitions de palette, les ombres et la carte se lisent encore dans les plans actifs.
- **Pinacle du Temps.** Pour les cinq tableaux 69 à 73 et les deux fonds fixes 179 et 183, le ciel est séparé des îlots, des marches, des quatre colonnes et du portail. Le contrôle des deux paires avec les tableaux 72 et 73 porte sur 317 952 pixels par peinture. La variante 183 n’est pas une preuve de combat accessible dans le scénario.

La [description des raccords](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dma/README.rst#L24-L67), les [fonds de donjon](https://wiki.skytemple.org/Dungeon_Background) et le [répertoire des lieux](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L15444-L15460) ont guidé la lecture. Une ressemblance de couleur ne justifie ni le matériau ni la collision. Les classifications proviennent des vérifications sur le support fourni.

## Contrôles sur Windows

Les relevés restent dans `target/evidence/relief-lab`. Les associations de textures et les captures ne sont pas distribuées.

- **Motifs et raccords.** Le banc vérifie 890 motifs des quinze familles d’arbres et l’ensemble des 199 identifiants du catalogue, y compris les témoins. Les positions des 2 168 appuis de salles contrôlés ne sont pas relevées. Aucun triangle inversé sur le balayage paramétrique. Les données d’action manquent dans les deux cas 196 et 197. Les captures restent nécessaires pour qualifier la totalité des combats.
- **Parcours.** Les 605 observations initiales et les 263 du Bois aux Pommes conservent les commandes et les pixels du chemin 2D. Au bois, 93 observations ont tous leurs plans et 170 ont un plan graphique manquant dans la trace. Les résultats des 170 cas sont partiels. Les deux séries, avec et sans l’éclairage complémentaire, sont archivées dans `dungeon-review` et `dungeon-lit`.
- **Visibilité.** À 1 280 × 720, la première série comporte 1 276 phases et 5 219 apparitions de personnages. Aucune disparition complète, aucun trou et aucun objet ou effet entièrement perdu. Le premier plan recouvre 202 pixels sur 17 974 372 pixels de corps avant les fenêtres. L’autre série conserve ses 5 207 apparitions. Le test porte sur les entrées capturées. Aucun scénario prolongé n’a été joué sur l’appareil pour cette révision.
- **Premier écart.** Un raccord long contre deux facettes plus courtes laissait passer le fond à la précision du raster. Un recouvrement de 0,012 pixel sur les sommets ordinaires et la vérification à 720p et 1080p corrigent ces points. Pour les [escaliers](EXP-0101-flights.md), l’ouverture utilise sa propre marge.
- **Cache.** Sur les 263 observations, les données restent identiques octet pour octet après réemploi des arbres. Dans ce test sur Ryzen 7 7745HX, le temps médian de préparation passe de 3,27 à 2,83 ms. La clé tient compte du thème, de l’origine, des surfaces et du masque de végétation public. Les personnages, la lumière et les escaliers sont composés après la partie réutilisée.

Pour les cas publics, lancer `cargo test --locked --release -p sky-relief -p sky-nds -p sky-player` et `cargo xtask validate --android`. Le [banc des scènes](EXP-0098-places.md) détaille les mesures graphiques, les limites Android et le fonctionnement du témoin. Une mesure de dessin seul ne donne pas la cadence du jeu sur les deux écrans.

---

## TLDR

- Le Bois aux Pommes sépare les arbres, les autres parois suivent leurs tuiles et le Pinacle garde un ciel indépendant.
- Les relectures PC couvrent les combats et les menus. La cadence soutenue en partie sur Thor reste à qualifier.
