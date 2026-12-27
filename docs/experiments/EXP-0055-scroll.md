# Conserver la caméra de donjon pendant une course ou un choix de capacité

Le 27 décembre 2026, la version locale 0.2.0 bascule vers la présentation d’origine pendant un sprint et dans les capacités. L’essai utilise le même itinéraire privé sur Windows, à 1 920 × 1 080. Le jeu, ses données et les clichés de mémoire restent hors du dépôt.

## Mesure et correction

| État | Écart entre RAM et matériel | Vérification |
|---|---|---|
| Menu Capacités | Le plan A2 cesse de pointer vers des entrées nulles. Il affiche la cible sur le défilement d’A3. | Caractère vide transparent, index du sélecteur admis, contrôle de chaque caractère affiché, bords partiels compris. |
| Course, pas 5 890, 5 892, 5 894 et 5 896 | La caméra avance de 24 pixels un pas avant que le décor et les objets natifs changent. | Contrôler aussi les coordonnées et le défilement antérieurs, puis recouper chaque descripteur A3 visible. |
| Fin de marche, pas 5 522 | La dernière position affichée se trouve à deux pixels du centre de la case. La course place la caméra 26 pixels plus loin. | Autoriser exclusivement les résidus 0 et ±2 pour cette transition. Réserver la marge supplémentaire seulement en course. |
| Pages suivantes | La caméra et les chiffres suivent le partenaire. Le meneur et l’ordre de l’équipe restent inchangés. | Vérifier les liens de l’équipe et les chiffres du membre visé. Pendant le remplacement des compteurs, seule l’invalidation simultanée des quatre valeurs autorise la lecture de la scène, sans publier de statistique par ce chemin. |
| Changement de page, pas 6 693–6 694 et 6 758–6 759 | Les deux positions logiques peuvent changer avant le matériel. | Identifier sans ambiguïté le membre correspondant au défilement réellement affiché. Refuser les cellules non validées et interrompre l’interpolation sur les sauts de sélection. |

Le [type de caméra documenté](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L844-L915) a servi à formuler les hypothèses. Les comparaisons entre les pas observés déterminent les conditions appliquées à [l’édition fournie](../../crates/sky-nds/src/world/dungeon.rs). La lecture n’écrit aucun registre. Le rendu conserve les pixels de ciblage du jeu.

## Résultat

Sur les 6 078 premiers pas, la version antérieure étendait 3 027 vues de donjon. Les 3 165 pas continus depuis la première scène établie au pas 2 914 restent maintenant en donjon. Sur l’itinéraire prolongé jusqu’au pas 6 822, les 3 909 vues de cette séquence gardent le facteur cinq. Aucune case latérale sans source et aucune correction de pixel du fond natif dans ce relevé. La vérification inclut deux combats, une course en couloir, les trois pages et deux panneaux d’actions.

Les tests [de défilement](../../crates/sky-nds/src/world/dungeon/tests/scroll.rs) utilisent des entrées synthétiques, des coordonnées signées et des mutations isolées. Les exécuter avec `cargo test -p sky-nds --lib --locked --release world::dungeon::tests::scroll`. La commande de dessin reste distincte de l’horloge du jeu. Les résultats décrivent ce parcours, sans extrapolation aux étages spéciaux ni aux dalles physiques.

---

## TLDR

- Sur le trajet d’essai, le donjon reste étendu pendant les 3 909 pas, y compris au changement de membre.
- La caméra suit les registres réellement affichés. L’équipe conserve son meneur.
