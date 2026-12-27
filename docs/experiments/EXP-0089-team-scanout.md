# EXP-0089 · Continuité de l’équipe et de la carte pendant le balayage de B

**Vérifié sur PC, édition européenne C2SP révision 0.** Sur le trajet continu du pas 848 au pas 4 500 inclus, les 3 653 pas donnent tous la scène de donjon sur A et la carte avec l’équipe sur B. Une première traversée de 1 663 pas avait déjà confirmé la montée de niveau. Les deux parcours partagent des situations et leurs effectifs ne s’additionnent pas. Ces résultats portent sur la reconnaissance par le moteur.

## Origine du changement de panneau

Le [sélecteur Android](../../apps/android-player/src/PlayerBoard.java) passe de l’équipe aménagée (mode 6) au panneau natif (mode 5) quand le lecteur ne peut plus associer les lignes aux membres. L’[EXP-0054](EXP-0054-party.md) vérifiait les valeurs d’équipe, les chiffres de la fenêtre en mémoire principale et les tuiles en mémoire vidéo. Les relevés suivants montrent que le jeu les actualise à des moments distincts. La fenêtre peut donc rester complète pendant que les chiffres cessent brièvement de coïncider.

| Pas observés | Écart localisé avant balayage |
| --- | --- |
| 925 à 931 | Un équipier gagne un niveau. Le texte en mémoire principale et en mémoire vidéo garde les valeurs précédentes. La caméra quitte le chef avant que le texte change au pas 932. |
| À partir de 1 087 | Les PV et le maximum du même équipier augmentent de trois points. Le jeu garde le panneau précédent pendant le message. Les fenêtres de portrait et de dialogue visibles à partir de 1 089 appartiennent à A. |
| 1 443 et 1 444 sur le trajet avec retour au chef | La caméra revient au chef. Un repère ennemi complet est en attente dans une case découverte. À 1 444, les 1 597 octets qui diffèrent des tuiles vidéo sont tous à zéro dans le tampon en cours de réécriture. |
| 1 687 et 2 170 | Un équipier gagne un PV. Le premier traitement de ce décalage n’admettait que le chef. À 2 170, 525 pixels du tampon de travail sont encore vides par rapport au texte complet suivant. |
| 1 953, 2 170, 3 437, 3 595, 4 043 et 4 293 | L’équipe a réservé les nouvelles positions et la caméra est encore sur la case de départ. Le soin coïncide avec le déplacement. À 3 437, 429 pixels du tampon de travail sont encore vides. |
| 2 363 | Le marqueur du chef reste en (19, 6), la nouvelle case est (19, 5). Un équipier quitte (19, 10), à quatre cases du repère affiché. La borne ordinaire de proximité est de trois. |
| 2 722 et 2 895 | Le registre de sprint est déjà revenu à zéro. L’origine précédente reste vérifiable par le défilement et la position précédente du chef. |

Les numéros de pas se rapportent aux parcours indiqués. Le trajet avec retour au chef diverge de celui qui laisse le message ouvert. Aucun nom, relevé, dessin ni condensat des données locales n’accompagne ce document.

## Ce qui autorise la continuité

Le [lecteur de B](../../crates/sky-nds/src/world/secondary/party.rs) vérifie à chaque pas le profil de carte et d’équipe, les registres, l’unique fenêtre de B, les quatre plans, les cellules découvertes, le marqueur matériel et toutes les lignes. Les [valeurs de l’équipe](EXP-0039-party.md) proviennent du même pas. Le [lecteur de glyphes](EXP-0040-letters.md) vérifie les nombres à leur position et les séparateurs. Il ne transcrit pas les noms. Le [dessin des fiches](../../apps/android-player/src/PlayerDungeon.java) échantillonne les noms sur le panneau courant et affiche les niveaux, les PV et les jauges avec les valeurs actuelles du jeu.

La [présentation](../../crates/sky-nds/src/video/presentation.rs) exige le pas immédiatement suivant, la même clé de scène, la même surface cible et une luminosité normale. Un déplacement de caméra de 48 pixels peut interrompre l’interpolation sur A sans interrompre cette continuité sur B. Le [relevé de présentation](../../crates/sky-nds/src/video/presentation/readout.rs) transmet uniquement le témoin d’un panneau accepté au pas précédent. Un refus coupe la chaîne.

Le témoin conserve les nombres effectivement lus, les indices de lignes, le centre, les positions de l’équipe, ses identifiants de génération et l’étape de mise à jour. Le [champ de génération à +0x26](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L719-L721) distingue les occupants successifs d’un même emplacement. Sur le chemin qui nécessite le témoin, les membres actifs doivent garder des générations non nulles et distinctes, leur espèce apparente, leur rôle et leur emplacement dans l’équipe.

Quand les valeurs divergent, le lecteur compare l’empreinte SHA-256 des **9 216 octets de tuiles vidéo au début du pas** à celle du panneau validé. Il relit aussi les chiffres de chaque ligne et exige le même ordre. L’empreinte reste en mémoire et ne figure dans aucun journal. Aucune image précédente ni chaîne de nom n’est conservée. Si le tampon de travail diffère de la mémoire vidéo, le lecteur utilise une zone temporaire de taille fixe pour examiner les seules tuiles vidéo. Le traitement ne demande aucune allocation sur le tas par image.

Un seul membre peut différer. Son nouveau triplet niveau, PV et maximum doit rester unique. Les trois évolutions admises sont limitées aux cas vérifiés.

- Un équipier gagne un niveau sans changement de PV, avec la caméra sur le chef ou cet équipier.
- Un équipier ciblé gagne trois PV et trois points de maximum à niveau constant. Le retour au chef conserve cette phase uniquement si les positions restent fixes, les compteurs sont en réinitialisation et le repère complet est en attente.
- Un seul membre gagne un PV à niveau et maximum constants, avec la caméra sur le chef. Cette transition exige une différence entre le tampon de travail et les tuiles vidéo. Elle expire au pas suivant.

Un message peut durer plusieurs pas tant que le même décalage reste intégralement vérifié. Le passage à une autre étape requiert un nouvel accord complet. Les valeurs numériques ci-dessus sont les écarts constatés et ne constituent pas une règle générale de progression.

## Carte et visibilité

Le lecteur conserve le contrôle des 448 tuiles de carte et de chaque case non vide dans l’un des deux états. Le masque de découverte doit valoir 3. Le rendu prend toujours la carte composée de B, y compris le clignotement du marqueur. La matrice en attente ne fournit aucun pixel à l’affichage.

Le chemin ordinaire de défilement garde sa limite de proximité et contrôle huit cases modifiées au maximum. Pour une réservation supplémentaire ou un échange plus éloigné, le lecteur vérifie les cases de départ et d’arrivée des membres. Les positions doivent être distinctes, connues et distantes d’au plus une case par axe pour chaque membre. Chaque position quittée doit correspondre au champ précédent de l’entité. Le chef possède son propre objet matériel. On l’exclut donc avant de comparer les ensembles de positions des équipiers. Les positions communes n’exigent aucun changement de repère.

Les entrées et les sorties doivent s’équilibrer. Un repère doit entrer sur la case précédemment occupée par le chef. Dans le chemin qui utilise la formation, chaque différence doit avoir la forme exacte de douze pixels sur seize, masque `0x6ff6`, au bon emplacement. Un déplacement d’un seul pixel à nombre constant échoue. Le cas du retour au chef accepte séparément un unique repère ennemi complet en attente. Il reste absent du panneau tant que le jeu ne l’a pas dessiné.

## Mesures et contrôles

Le banc isolé a d’abord comparé la lecture sans témoin à celle avec témoin sur 31 instants du premier parcours. Les 19 accords directs et les 12 décalages vérifiés ont tous donné un panneau. Pour le second passage, les 30 relevés du préambule avant 1 441 ont été suivis des 78 relevés du second parcours. Ce banc conserve le dernier témoin disponible entre les relevés. Il sert à isoler les conditions de lecture. Seul le parcours continu d’intégration vérifie les intervalles non capturés.

| Lecture isolée sur PC | Instants acceptés | Médiane | 95ᵉ centile |
| --- | ---: | ---: | ---: |
| Accord direct | 83 sur 83 | 62,2 µs | 68,6 µs |
| Avec le témoin précédent | 25 sur 25 | 77,6 µs | 97,7 µs |

Chaque valeur statistique porte sur les moyennes de 100 appels par instant, avec Rust 1.100.1 optimisé pour x86-64 Windows, tuiles contiguës déjà en mémoire. Les 10 800 appels reproduisent le même verdict et les mêmes lignes que la lecture initiale de chaque instant. L’acquisition, les accès par banques de la console, la constitution de l’équipe, la composition et l’affichage sont exclus. Les deux ensembles correspondent à des scènes différentes. Les écarts de temps ne mesurent donc pas à eux seuls le coût du témoin.

Les douze sorties natives de la seconde série aux pas 1 443, 1 444, 1 687, 1 953, 2 170, 2 363, 2 722, 2 895, 3 437, 3 595, 4 043 et 4 293 ont chacune été comparées à la sortie du pas immédiatement précédent. Sur **589 824 pixels**, les 456 changements se trouvent dans la colonne des PV, entre X = 166 et 200 et Y = 137 et 169. Les noms, les niveaux, le cadre et la carte n’ont aucun pixel différent. Au pas 1 444, les tuiles de départ sont inchangées mais les PV évoluent sur 126 pixels pendant le balayage. La comparaison porte sur les panneaux natifs composés, avant le dessin Android.

Les [19 tests du panneau](../../crates/sky-nds/src/world/secondary/party/tests.rs) utilisent une police artificielle et des tuiles synthétiques. Ils couvrent entre autres la permutation de lignes, les doublons, les changements d’identité, une case non découverte, un nom modifié sans changement de chiffres, les soins simultanés, l’interruption de la réécriture et le refus d’un repère de douze pixels décalé.

```powershell
cargo +1.100.1 test --locked --offline -p sky-nds --lib world::secondary::party::tests
cargo +1.100.1 test --locked --offline -p sky-nds --lib
cargo +1.100.1 test --locked --offline -p sky-nds --lib --release
cargo +1.100.1 clippy --locked --offline -p sky-nds --lib --tests -- -D warnings
```

Les 460 tests de la bibliothèque passent en développement et en mode optimisé au moment de ce contrôle. Clippy passe avec les avertissements traités comme erreurs. Les commandes publiques vérifient les cas synthétiques. La reproduction des comparaisons du joueur exige les relevés privés correspondants ou une relecture locale autorisée du même parcours.

**Limites.** Ces essais ne mesurent ni la cadence ni le rendu physique sur Android. Ils ne qualifient pas les autres langues, les gains de PV différents, les changements simultanés, les états inconnus de la carte ou les transferts intervenant après un trou de présentation. Dans ces situations, un accord direct reste possible. Si le lecteur ne peut pas prouver l’association, l’application conserve le panneau natif complet.

---

## TLDR

- L’équipe et la carte sont reconnues pendant les 3 653 pas du trajet continu sur PC.
- Les mises à jour vérifiées conservent les noms et la carte du jeu tout en affichant les compteurs actuels.
- Le lecteur revient au panneau natif dès que l’identité, les chiffres ou la visibilité ne sont plus vérifiables.
