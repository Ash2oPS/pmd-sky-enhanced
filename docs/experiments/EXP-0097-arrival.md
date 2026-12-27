# EXP-0097 · Entrée sur le nouvel étage

Sur le [trajet précédent](EXP-0096-turns.md), trois pas du nouvel étage revenaient brièvement à la disposition originale. Les pixels natifs du premier pas sont identiques aux précédents sur les deux écrans. Les deux derniers sont identiques à leur tour à la dernière vue large. La file de dessin est vide et la position précédente de chaque membre contient une sentinelle.

Le [lecteur](../../crates/sky-nds/src/world/dungeon/scanout.rs) demande quatre membres distincts sur leur formation de départ, deux caméras concordantes, les deux luminosités égales, les contrôleurs et les deux positions de chaque corps. Lors de la première réservation, un seul équipier doit rejoindre la position libérée par le chef. Le filtre reste strict sur les autres mouvements. Les [tests de perturbation](../../crates/sky-nds/src/world/dungeon/tests/scroll/walk/spawn.rs) couvrent les coordonnées, le départ, les membres, les deux moteurs et le plan de fond.

Après correction, le même trajet PC de 4 400 pas conserve la vue étendue et le relief de 848 à 3 885 puis de 4 027 à 4 400, soit 3 430 pas. Le chargement de 141 pas garde l’écran natif. Le panneau B reste réservé aux 3 370 pas de jeu. Aucun maintien d’image antérieure.

---

## TLDR

- Les trois retours à la disposition originale à l’entrée du troisième étage disparaissent sur ce trajet.
- Ce contrôle ne qualifie pas encore les autres formations de départ.
