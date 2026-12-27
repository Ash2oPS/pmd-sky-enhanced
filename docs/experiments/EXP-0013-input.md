# EXP-0013 · Deux vues et routage tactile sans fenêtre

**VERIFIED · Windows x64 et Thor ARM64, 27 décembre 2026.** Les huit tests du [module Rust](../../crates/sky-core/src/input.rs) passent en mode débogage et en mode optimisé sur PC, puis en mode optimisé sur la console. Les deux images logiques peuvent être affectées à deux sorties indépendantes ou réunies dans un seul rectangle. Dans les scénarios testés, un événement de l’ancienne disposition ne peut pas valider une action sur la nouvelle.

Il s’agit d’une simulation de géométrie et d’événements. Les deux exécutables de test fonctionnent en ligne de commande. Ils ne créent aucune fenêtre, ne sollicitent aucun écran tactile et ne lisent aucune ROM. Le [relevé de la Thor](EXP-0004-thor.md) fournit les dimensions à injecter. Le protocole est indépendant des [horloges des sorties](EXP-0005-time.md) et du [rendu GPU](EXP-0007-gpu.md).

## Hypothèse et critères

Une seule transformation entière par vue, partagée entre placement et détection du toucher, doit retrouver chaque pixel logique, y compris après inversion. Les marges doivent toujours rester inactives. Un geste commencé sur une vue ne doit jamais finir sur l’autre. Changer une sortie ne doit ni effacer le contact de l’autre sortie indépendante, ni autoriser un événement tardif à prendre sa place.

Le test échoue si une coordonnée, un rôle, un ordre d’annulation ou un statut de validité diffère du résultat attendu. Le cœur n’ouvre aucun fichier et n’importe ni Android ni bibliothèque de rendu. L’état d’un routeur tient dans deux emplacements fixes. Chaque rôle a au plus un contact actif.

## Parcours géométrique

`Layout::fit` reçoit les dimensions utiles en pixels physiques, l’agencement et le premier rôle. Il centre la composition entière de vues de 256 × 192 sans espace intermédiaire. Pour chaque agencement, exécuter les deux ordres, `Main` puis `Info` et l’inverse. Les dimensions portrait sont les dimensions paysage transposées pour l’essai sur PC.

| Surface utile | Agencement | Échelle | Origine de la première vue | Origine de la seconde |
|---|---|---:|---|---|
| 1 920 × 1 080 | Vue unique | 5 | (320, 60) | — |
| 1 240 × 1 080 | Vue unique | 4 | (108, 156) | — |
| 1 920 × 1 080 | Côte à côte | 3 | (192, 252) | (960, 252) |
| 1 240 × 1 080 | Côte à côte | 2 | (108, 348) | (620, 348) |
| 1 080 × 1 920 | L’une sous l’autre | 4 | (28, 192) | (28, 960) |
| 1 080 × 1 240 | L’une sous l’autre | 3 | (156, 44) | (156, 620) |

1. Considérer le centre discret de chaque bloc de `k × k` pixels, à `origine + indice × k + floor(k/2)`. Vérifier le retour par `Layout::hit` vers le bon rôle et le même indice. Les 20 vues du tableau, en comptant les deux ordres, donnent **983 040 centres** correctement retrouvés.
2. Contrôler les bords inclus à gauche et en haut, exclus à droite et en bas. La jointure appartient exactement à la deuxième vue. Un pixel excédentaire sur une dimension impaire reste dans la marge droite ou basse. Vérifier les coordonnées négatives et extrêmes, les dimensions nulles et les dimensions maximales de `u16`. Une surface trop petite pour l’échelle 1 donne `None`. Le choix d’un autre cadrage appartient à l’hôte.
3. En complément des tests enregistrés, une vérification indépendante sur PC a parcouru les **20 476 800 positions physiques simulées** des douze configurations. Elle retrouve 11 501 568 points actifs et 8 975 232 points de marge, sans écart. Pour reproduire ce contrôle exhaustif, rechercher par essais successifs le plus grand facteur entier qui contient toute la grille. Hors de son rectangle centré, attendre `None`. À l’intérieur, calculer les indices par proportion sur la largeur et la hauteur de la grille entière, puis choisir le rôle selon le dépassement de 255 en X ou 191 en Y. Prendre le reste de chaque indice par 256 ou 192. Comparer à `hit` pour chaque point. Ce contrôle supplémentaire a été compilé depuis l’entrée standard de `rustc`. La suite ordinaire parcourt les centres et les cas limites.

## Routage et cycle de vie

Les essais suivent les contrats d’[affichage](../architecture/DISPLAYS.md) et d’[entrée](../architecture/INPUT.md). L’hôte attache chaque événement au jeton courant **au moment de la capture**. L’identifiant de connexion doit être renouvelé après débranchement. L’[identifiant de pointeur Android](https://developer.android.com/develop/ui/views/touch-and-input/gestures/multi) reste stable pendant un contact, tandis que sa position dans la liste des doigts peut changer.

| Cas injecté | Résultat observé |
|---|---|
| Même périphérique et même numéro de doigt sur les deux sorties | Chaque jeton conserve sa propre capture. Retirer la seconde annule son contact une fois. Le premier peut encore se terminer normalement. |
| Remplacement à dimensions identiques | Le nouveau jeton diffère. Un enfoncement, un relâchement, une annulation ou un retrait tardif portant l’ancien jeton rend `Stale`. Les nouveaux contacts restent intacts. |
| Passage de deux sorties à une seule puis retour inversé | Détacher les sorties à remplacer, consommer les annulations, installer la composition puis rouvrir dans l’ordre inverse. Le centre (960, 540) prend le rôle d’information sur le grand écran et correspond à (128, 96) dans sa grille. Un ancien relâchement ne peut confirmer cette vue. |
| Maintien et déplacement | Un enfoncement répété du même pointeur est ignoré. Le passage de la jointure ou la sortie des bornes annule le geste initial. Un contact commencé en marge n’entre pas en cours de route. |
| Deux doigts du même périphérique | Deux rôles différents peuvent être actifs ensemble. Sur un même rôle, le second doigt annule la sélection provisoire du premier. Les deux relâchements suivants restent sans effet. |
| Annulation collective et focus | `Router::cancel(token, Some(device))` libère les contacts du périphérique sur cette sortie. `None` libère ceux de toute la sortie. Une deuxième annulation ne reproduit aucun événement. À la suppression, traiter aussi les annulations renvoyées par `detach`. |
| Affectation incohérente ou compteur épuisé | Un emplacement occupé ou un rôle déjà affecté donne `Occupied`. Au plafond du compteur, `GenerationExhausted` évite de réutiliser un ancien jeton. |

**Régression reproduite puis corrigée.** Un clic de souris alors qu’un doigt était actif sur la même vue annulait à tort ce doigt. Le test `another_device_cannot_steal_a_capture_and_cancel_is_idempotent` a échoué sur ce cas. Le routeur vérifie désormais la connexion avant de conclure à un deuxième doigt. L’autre périphérique doit attendre la fin de la capture. Le test isolé et les deux suites complètes passent après correction.

## Reproduction

Rust 1.100.1, cible hôte `x86_64-pc-windows-msvc`. Les commandes suivantes isolent le module et ses tests dans PowerShell depuis la racine. Les deux dernières nécessitent la cible Rust Android ARM64.

```powershell
$src = 'crates/sky-core/src/input.rs'
$out = 'target/worker-input'
$null = New-Item -ItemType Directory -Force -Path $out
$flags = @('--edition=2024', '--crate-name', 'input', '-Dwarnings', '-Funsafe_code', $src)
rustfmt --edition 2024 --check $src
rustc @flags --test -o "$out/check.exe"
& "$out/check.exe"
rustc @flags --test -O -o "$out/check-release.exe"
& "$out/check-release.exe"
rustc @flags --crate-type=lib -O --target aarch64-linux-android --emit=obj -o "$out/input.o"
rustc @flags --test -O --target aarch64-linux-android --emit=obj -o "$out/tests.o"
```

Le formatage et l’analyse Clippy directe du module et de ses tests passent sans avertissement. Les objets Android sont des ELF64 petit-boutistes de machine AArch64. Cette première vérification couvre la génération de code.

**Exécution ARM64 après intégration.** La commande `./tools/android/probes.ps1 -Serial $serial -Mode Test` utilise le [pilote du projet](../../tools/android/probes.ps1). Elle construit les exécutables de test en release pour `aarch64-linux-android`, puis les exécute sur la Thor. Les huit noms de tests du module ont été comparés un à un aux lignes réussies `input::tests::` du relevé local `target/evidence/arm-tests-2.txt`. Ils concordent tous. La suite `sky-core` complète donne 16 réussites, zéro échec et zéro test ignoré en 0,03 s. Cette durée inclut les autres modules du cœur. Elle ne mesure pas un délai tactile. Sur PC, `cargo test --locked -p sky-core input::tests` cible le même sous-ensemble après intégration.

## Décision et limites

**INFERRED.** Conserver la séparation entre rôle logique, sortie et jeton de génération. Le routeur doit survivre aux vues pendant toute la session. À un changement de session, fermer les producteurs de l’ancienne et vider leurs files avant de réutiliser un autre routeur. Les jetons sont locaux à une instance. Une simple annulation libère les gestes sans renouveler le jeton. Détruire l’attachement si de vieux événements non traités risquent de traverser une interruption.

L’hôte conserve la responsabilité des transformations physiques, de la rotation, des marges système et de la conversion de coordonnées flottantes vers des pixels entiers. Rejeter les valeurs non finies et arrondir vers le bas avant conversion pour ne pas transformer une position négative en clic au bord. L’ordre des événements d’une même connexion reste une précondition. La gestion des gestes complexes, la mesure de latence, les touches de manette, les transformations haute définition et le redimensionnement fractionnaire restent à éprouver séparément.

---

## TLDR

- Les huit tests passent sur Windows et sur la Thor en ligne de commande. Les deux dispositions composées et l’inversion retrouvent les bonnes coordonnées.
- Un écran remplacé rejette ses événements tardifs. Un autre périphérique ne peut plus annuler un contact en cours sur la même vue.
- La validation porte sur les calculs et les séquences synthétiques. Le routage tactile physique reste à confirmer sur la Thor.
