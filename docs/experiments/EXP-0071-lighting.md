# EXP-0071 — Ombres de silhouettes en donjon

**VERIFIED · Windows et Thor ARM64, 27 décembre 2026.** Le [joueur](../../apps/android-player/src/lib.rs) active la variante B validée. La commande de dessin reste distincte de la simulation. Les diagnostics peuvent conserver la présentation d’origine.

## Aspect et règles

La [passe Rust](../../crates/sky-nds/src/video/presentation/sprites/lighting.rs) prend le masque opaque de la pose actuelle, y compris les morceaux attestés par les [commandes vidéo](EXP-0073-resident.md). Un morceau arrière peut remplir un trou sans effacer le premier. Un dessin local ne peut remplacer la pose que si [l’action et la phase](EXP-0066-motion.md) sont sûres et si le [fichier hors ligne](EXP-0069-local-motion.md) fournit le même sujet. L’ancrage au sol et l’ordre de dessin viennent du moteur.

- Projection à droite de 0,63 et vers le bas de 0,34 par pixel de hauteur au-dessus du pied. La direction du soleil est fixe. La silhouette, la position et la taille suivent l’animation. Le profil de départ décroît depuis environ 46 %. Le filtre séparable utilise les poids 1, 4, 1.
- Contact elliptique d’opacité maximale 55 %, de demi-largeur 5,5 à 9,5 pixels. Le relief de [pied de mur](EXP-0062-contact.md) et la projection partagent une teinte sombre. La plus forte des deux opacités l’emporte au point de contact. Un angle ne cumule pas deux assombrissements.
- Contour extérieur d’un pixel logique, or pour le chef et cyan pour ses partenaires, opacité 166 sur 255. Aucun contour ajouté aux adversaires. La commande du disque est remplacée uniquement après réservation complète et validation du corps et de son appui.
- Les fenêtres et la grille de ciblage conservent leurs propriétaires. Une pose ambiguë, une palette de sol vide ou une allocation insuffisante ne justifient aucune invention. La silhouette peut donc rester native si les preuves manquent. Chaque image repart de ses propres données.

## Comparaisons

Le même trajet couvre 3 909 pas consécutifs de donjon, du pas 2 914 au 6 822. Deux machines ont reçu les mêmes commandes avec et sans lumière. Le banc alterne l’ordre de passage. Les deux sorties vidéo natives, chaque bloc stéréo, la scène, le cadre central et l’ancrage du HUD sont identiques à chaque pas. Les 18 transitions où les contacts sont désactivés ne changent pas le format de la scène.

| Sortie | Pas avec contacts | Pixels de contact cumulés | Ombres | Liserés | Surcoût médian PC | 95ᵉ centile du surcoût |
|---|---:|---:|---:|---:|---:|---:|
| 1 920 × 1 080 | 3 891 | 12 593 100 | 17 785 | 15 509 | 0,208 ms | 1,487 ms |
| 5 120 × 2 160 | 3 891 | 13 754 084 | 17 785 | 15 509 | 0,204 ms | 1,064 ms |

Le calcul porte sur les différences appariées, hors composition physique. La charge du poste a varié. Le compteur de quatre liserés est atteint sur 3 871 des 3 888 pas affichant les quatre fiches. Les 17 autres correspondent à des occultations ou à une décomposition incertaine par le menu. Pas de dessin forcé au-dessus du menu. Sur les deux échanges de cases contrôlés, une seule ombre occupe le point commun.

Deux pilotes OpenGL ES 3.2 sur PC ont rendu 25 vues en milieu et fin de pas à 1 920 × 1 080, soit 207 360 000 positions. Aucun écart hors des zones semi-transparentes. Par rapport à la composition entière de référence, écart maximal d’un niveau par canal sur Radeon 610M et résultat exact sur RTX 4070. Par rapport à Canvas en fin de pas, trois vues atteignent deux niveaux sur un total de 250 pixels par pilote, dans des mélanges successifs. Le résultat avec transparence ne doit donc pas être qualifié d’identique au bit près.

Le contrôle sur Thor utilise le code de l’APK signé et une surface hors écran. Les mêmes compteurs ont été retrouvés à 60 et 120 Hz en 1 920 × 1 080. Le [banc Android](../../tools/android/tests/PlayerEngineCheck.java) ne commande pas la fréquence de l’écran. La capture physique dans un donjon forestier confirme le placement des deux volets et la disparition des disques au profit des ombres. Aucun nouvel éclairage de compétence n’est activé par ce lot.

## Reproduction

Lancer `cargo test --locked -p sky-nds --lib lighting::`, puis `cargo test --locked -p sky-player`. La matrice synthétique vérifie les protections du sol, les limites du masque, les deux fragments, les silhouettes, les rôles, la substitution et l’abandon d’une réservation. Les reproductions visuelles emploient le matériel personnel directement dans le répertoire privé. Aucune image ni donnée de partie n’entre dans Git.

---

## TLDR

- L’ombre épouse la pose. Le contact suit le pied des murs et épargne les menus.
- Les deux formats conservent les mêmes images de jeu natives et le même son.
- La direction est fixe. Plusieurs sources mobiles nécessitent une autre expérience.
