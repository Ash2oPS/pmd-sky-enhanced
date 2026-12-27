# EXP-0049 · Séparer les fenêtres du décor sans modifier le balayage

**VERIFIED · Windows x86-64, 27 décembre 2026.** Les dix [tests synthétiques](../../crates/sky-nds/src/video/presentation/layers/tests.rs) passent en debug et en release. Les deux plans reproduisent chaque pixel de l’écran inférieur aux coordonnées natives dans les cas acceptés. Une modification entièrement cachée pendant le balayage peut rester invisible à ce contrôle. Un essai reproduit cette limite.

## Contrat

La [présentation](../../crates/sky-nds/src/video/presentation.rs) active la lecture par `observe_windows(true)`. Cette option est désactivée par défaut. La [séparation](../../crates/sky-nds/src/video/presentation/layers.rs) peut fonctionner à 256 × 192 sans extension du décor. La [carte du second écran](EXP-0046-secondary.md) est une observation distincte.

1. **Avant le balayage.** Exiger un ensemble de [fenêtres](EXP-0038-windows.md) complet sur A et au moins une liste dont la sélection est connue, sur l’écran inférieur. Vérifier le profil des registres, les priorités, le mélange, l’absence de capture et la luminosité neutre. Réunir les cadres reconnus de A dans un seul masque. La reconnaissance des [glyphes](EXP-0042-transcript.md) est indépendante. Le banc n’invente aucun caractère quand la police manque.
2. **Calcul du fond.** Le [compositeur](../../crates/sky-nds/src/video/compositor.rs) garde les priorités numériques 2 et 3. Le [sélecteur d’objets](../../crates/sky-nds/src/video/objects.rs) écarte les priorités 0 et 1 avant de chercher l’objet visible à chaque pixel. Cette étape permet de retrouver un acteur derrière un curseur. L’ordre relatif des objets et l’indice dans la table OAM interviennent tous deux sur DS selon [GBATEK, DS OBJ Priority](https://mgba-emu.github.io/gbatek/#ds-obj-priority).
3. **Balayage normal.** Le [rendu de référence](../../crates/sky-nds/src/video.rs) garde la maîtrise des deux écrans. Une étiquette identifie la source visible de chaque pixel de A avant les effets de couleur. BG0 porte les éléments 3D, BG1 le texte. Les objets de priorité 0 ou 1 appartiennent au premier plan sur le profil reconnu.
4. **Après le balayage.** Exiger des étiquettes présentes pour les deux calculs. Toute source de premier plan doit se trouver dans un cadre. Ailleurs, la source et la couleur finales doivent correspondre à celles du fond. Un seul écart, un masque entièrement opaque ou entièrement vide refuse la paire entière.
5. **Lecture.** `native_layers()` rend deux tranches empruntées de 49 152 pixels chacune, fond opaque puis fenêtres, ou `None`. Un pixel de fenêtre vaut zéro quand le fond est visible. Sinon il contient le pixel opaque final, effets déjà appliqués. La recomposition choisit le fond si le second pixel vaut zéro, le second pixel dans les autres cas. La paire expire à la préparation suivante, à l’annulation ou à la désactivation.

Les tampons de `Layers` représentent 384 Kio de pixels et 48 Kio d’étiquettes de fond, hors table des priorités, descripteurs et frais d’allocation. L’enregistrement du balayage emploie 48 Kio d’étiquettes supplémentaires, alloués à la première demande et partagés avec la présentation étendue. Un test contrôle la réutilisation des trois adresses après annulation. Aucun compteur global d’allocations n’a été utilisé.

## Dix témoins indépendants des données du jeu

La scène construit en mémoire les registres, la table de fenêtres, les sélections et les banques vidéo. Elle passe par `DisplayList::prepare`, les 192 lignes normales puis `finish`. Le fond alterne des colonnes bleues et vertes. Deux petites tuiles en damier suffisent à distinguer les fenêtres, les zones transparentes et les couleurs identiques. Les comparaisons portent sur les pixels et les sources, sans diffusion des empreintes.

| Témoin | Vérification |
|---|---|
| Liste retenue et liste active | Les deux sélections subsistent. Les trous laissent le fond intact. Les écrans sont identiques à un second balayage sans observation. L’empreinte de la RAM synthétique, des registres, des banques de fond et d’objets utilisées, des palettes et de l’OAM reste inchangée. |
| Noir et couleur égale au fond | Une encre noire ou bleue sur un fond bleu conserve un alpha de 255. Seul le trou voisin vaut zéro. |
| Curseur et acteur | L’objet 127, de priorité 0 ou 1, masque l’objet 0 de priorité 2. Le fond récupère l’acteur magenta. À priorité 2 égale, l’indice 0 gagne. À priorité 3, le curseur reste derrière. Le mélange semi-transparent vérifie la couleur finale et un autre acteur hors cadre reste dans le fond. |
| Quatre bords du cadre | Le plan 3D GX peut atteindre les deux coins inclus. BG1 le recouvre à priorité supérieure. Un unique pixel au-delà de chacun des quatre bords provoque le repli. |
| Liste absente ou incohérente | Destruction, transition, parent isolé, ancre erronée, sélection absente et tuile périmée ne donnent aucune paire. |
| Registres et durée de vie | Treize mutations du profil et un tampon trop court sont refusés. Une annulation et une désactivation invalident les sorties. La réactivation d’un calcul valide réutilise les tampons. |
| Étiquettes manquantes et pixel final | Table absente, source inconnue sous l’encre, couleur ou source du dernier pixel altérée. Chaque refus conserve le balayage et permet le calcul valide suivant. |
| Changement de propriétaire à couleur égale | Un objet vert remplace uniquement le dernier pixel vert du fond. L’écran reste identique, la source change et la séparation échoue. |
| Masques extrêmes | Une liste sans encre et un cadre couvrant la totalité de l’écran sans aucun trou sont refusés. |
| Changement entièrement occulté | Un acteur perd une marque sous un curseur opaque après la préparation. La recomposition reste exacte. En supprimant ensuite le curseur et en recalculant la ligne, le pixel est bleu alors que le fond mémorisé le donne encore magenta. |

## Vérifications d’intégration sur PC

**VERIFIED par le banc d’intégration, résultats agrégés.** Le [programme de contrôle](../../crates/sky-nds/src/bin/sky-run/presentation.rs) compte les listes par fenêtre avec sélection. Une liste exacte a le statut textuel `Exact`. Le compteur de séparations compte les instants où la paire est disponible. Plusieurs listes peuvent donc contribuer à une seule séparation. Les données privées n’entrent pas dans les tests synthétiques.

| Trajet | Listes exactes / listes lues | Instants séparés | Autres contrôles |
|---|---:|---:|---|
| Reprise sur 1 800 pas | 641 / 641 | 641 | 955 instants avec carte reconnue. Les 30 contrôles visuels concordent. Les comparaisons audio, d’état et de sauvegarde concordent aussi. |
| Sol et sac jusqu’au pas 10 730 | 529 / 529 | 514 | Calcul graphique à partir du pas 10 120 et aux pas témoins. Plusieurs listes sont parfois visibles ensemble. |

Aux pas 10 168, 10 203, 10 240, 10 259, 10 336 et 10 471 du second trajet, le programme a reçu un masque alpha séparé et vérifié la recomposition des 49 152 pixels. Ces six comparaisons intégrales sont distinctes du comptage des 514 instants. Les totaux ne mesurent pas la couverture de toutes les scènes ou de tous les menus.

## Reproduction synthétique

Windows x86-64, Rust 1.100.1, verrou du dépôt. Dix tests ciblés sur dix dans chaque profil, 273 sur 273 pour la bibliothèque complète en release et Clippy strict sans avertissement lors de ce contrôle.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline video::presentation::layers:: -- --test-threads=1
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release video::presentation::layers:: -- --test-threads=1
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release -- --test-threads=1
cargo +1.100.1 clippy -p sky-nds --lib --tests --offline --locked -- -D warnings
```

**Limite.** Une position différente pourrait révéler une zone masquée ayant changé depuis la préparation. Une couleur déjà mélangée dépend aussi du fond à sa position initiale. La paire fournit un masque binaire commun à toutes les fenêtres, sans alpha intermédiaire récupérable ni découpage garanti par fenêtre. Ces essais ne qualifient aucun déplacement, changement de taille ou nouvel écran interactif. La Thor était débranchée. Aucun essai Android ni relevé de coût sur appareil dans cette campagne.

---

## TLDR

- Les fenêtres se recomposent à leurs coordonnées d’origine dans les cas validés. Une divergence visible entraîne le retour au rendu d’origine.
- Un pixel entièrement masqué peut avoir changé. Avant de déplacer une fenêtre, il reste à vérifier le fond qu’elle dévoile et les couleurs déjà mélangées.
