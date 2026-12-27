# EXP-0091 · Dégâts qui traversent la jauge

**Vérifié dans le lecteur local 0.3.2.** Sur un trajet du premier étage, un nombre monte devant le bandeau des PV. Son sommet passe de la ligne 9 au pas 2 095 à la ligne 0 au pas 2 144. Son opacité descend jusqu’à 10 sur 31. Le bandeau perdait son ancrage pendant 50 pas. La caméra du donjon et les valeurs des PV restaient justes.

## Distinguer les deux dessins

La jauge et les dégâts utilisent la même couche géométrique. Avant le balayage, [le lecteur](../../crates/sky-nds/src/video/presentation/layers/floating.rs) reconnaît au plus seize carrés de 8 × 8 alignés sur des pixels. Il vérifie les quatre coins, les attributs du polygone, la texture, la palette, la couleur, le signe du diviseur et la profondeur. Il n’examine que les huit premières lignes et les deux lignes de garde.

Après le balayage, la [géométrie](../../crates/sky-nds/src/video/geometry.rs) permet de confronter la commande à l’auteur du pixel réellement affiché. Une commande opaque exige la profondeur 401 608 et la même couleur. Une commande translucide exige l’identifiant 33, l’opacité annoncée, un fond plus lointain et un mélange reproductible. La liste préparée pour le pas suivant ne décide jamais de l’image terminée.

Seuls les pixels prouvés sortent du [contrôle de la jauge](../../crates/sky-nds/src/video/presentation/layers.rs). Le [relief](../../crates/sky-nds/src/video/presentation/relief/planes.rs) les rattache aux autres chiffres du même effet. Le bandeau suit son ancrage, les nombres suivent l’impact. Un autre dessin dans les lignes de garde continue à empêcher cette séparation.

## Contrôles

- Les [tests synthétiques](../../crates/sky-nds/src/video/presentation/layers/tests/rising.rs) couvrent cinq hauteurs et quatre opacités, une liste remplacée pendant le retour vertical et neuf contre-exemples. Aucun changement de teinte seul ne qualifie un chiffre.
- Sur PC, les deux parcours contrôlés avec et sans perspective gardent les 3 671 scènes de donjon, dont 18 pas de transition. Du pas 848 au pas 4 500, le bandeau reste ancré sur 3 653 pas.
- Sur la Thor, avec le code de l’APK installé et une copie de travail des données de progression isolée, le rendu hors écran à 1 920 × 1 080 conserve les deux panneaux, la jauge, les ombres et le relief pendant les 3 653 pas. Aucun rejet de publication. Les prises aux pas 2 094, 2 095, 2 102, 2 118, 2 128, 2 144 et 2 145 entourent le passage du chiffre et son effacement.
- Le banc produit 1 295 présentations intermédiaires. Le temps médian et le 95e centile du moteur sont de 11,753 et 17,390 ms pour un pas du jeu. Pour le rendu graphique, ils sont de 3,490 et 4,289 ms par présentation. Ces durées proviennent d’un parcours en laboratoire et ne garantissent pas la cadence du panneau physique.

---

## TLDR

- Le nombre peut monter et s’effacer devant les PV sans déplacer le bandeau.
- Le contrôle porte sur l’effet et le trajet observés. Les autres dessins géométriques restent soumis à la validation habituelle.
