# QOL-006 · Course libre en donjon

**30 décembre 2026 · C2SP européen révision 0, français.** Sur le lecteur, ouvrir L3 + R3 ou F1 et choisir **Rythme en donjon**, puis **Temps réel**. Le mode tour par tour garde ses contrôles. Cette fiche remplace les réglages de marche et de récupération de [QOL-005](QOL-005-temps-reel.md).

## Geste et rythme

| Action | Commande | Effet à vitesse normale |
|---|---|---|
| Courir | Stick gauche, croix ou flèches | Jusqu’à 2 pixels par pas, demi-tour et arrêt entre deux centres |
| Accélérer | B avec une direction | Jusqu’à 2,5 pixels par pas |
| Frapper | A | Une attaque par pression, vitesse de déplacement réduite pendant la frappe, récupération de 36 pas |
| Faire une ruée | Direction et L2, LT ou C | Jusqu’à 40 pixels en 8 pas, nouvelle impulsion après 48 pas |
| Choisir une capacité | R2, RT ou Maj | Pause tactique et quatre emplacements habituels |

Une charge annoncée conserve sa direction. Une attaque de salle n’est pas évitable par une simple ruée. Les pas sont ceux de la simulation active. Un écran à 120 Hz ne double pas la vitesse.

## Intégration

Le [contrôleur](../../crates/sky-nds/src/machine/realtime/motion.rs) travaille en unités de 1/256 de pixel. La poursuite du mouvement au contact d’un mur reprend le principe de [déplacement avec glissement](https://rapier.rs/docs/user_guides/rust/character_controller/), avec un balayage entier d’au plus un pixel par axe, sans bibliothèque supplémentaire. Le meneur, le partenaire et l’adversaire possèdent chacun un centre lié au numéro d’apparition. Le partenaire avance vers sa destination et peut se déporter sur du sol libre en salle pour éviter une ligne de frappe visible. L’adversaire conserve sa tactique, sa vitesse et sa décision de cible. À vitesse normale, les marches du partenaire et de l’adversaire sont espacées d’au moins 15 et 21 pas.

Le [programme](../../crates/sky-nds/src/machine/realtime/dispatch.rs) résout toujours les interactions de terrain. Le contrôleur regroupe jusqu’à trois attentes de la boucle de marche et cinq de la fin d’une frappe ordinaire sur les sites vérifiés du module 29. Il ne fait pas avancer d’autres pas du lecteur. L’orientation de la frappe en course privilégie un adversaire adjacent visible. Une décision de frappe peut attendre au plus 14 pas actifs. Le [contrôle de trajectoire](../../crates/sky-nds/src/machine/realtime/impact.rs) intervient après les deux jets de précision, avant les dégâts. Il peut transformer un succès en échec. Il ne change ni la cible, ni les PP, ni le résultat d’un échec. Les [champs de position](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L701-L720) et [MoveHitCheck](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml#L8462-L8475) ont orienté les observations.

Le [rendu](../../crates/sky-nds/src/video/motion.rs) décale les objets identifiés et leur ombre pour le balayage et la présentation adaptative. Il conserve les données graphiques natives et la caméra de l’étage. Une association ambiguë conserve le dessin natif. Le contrôleur libère sa trajectoire à la sortie du mode. Les sauvegardes gardent la case reconnue et ne mémorisent ni l’écart au centre, ni une entrée, ni le temps de récupération.

## Vérifications sur PC

Sur Windows x64, Rust 1.100.1, profil release. Les essais privés relancent chaque machine depuis le démarrage ou la génération de laboratoire vérifiée, sans modifier la source ni la partie du joueur.

- **Déplacement.** Le [test de trajectoire](../../crates/sky-nds/src/machine/tests/realtime/movement.rs) parcourt deux segments obliques au stick avec une inversion de X, puis s’arrête huit pixels plus bas sans changer de case. Il enchaîne une ruée de quarante pixels et refuse une seconde impulsion avant récupération. Les contrôles synthétiques vérifient les angles, le glissement sur un mur, un retrait au contact et l’identité des corps.
- **Combat.** Sur le [cas préparé](../../crates/sky-nds/src/machine/tests/realtime/combat.rs), le coup frontal fait passer le meneur de 27 à 17 PV. En se décalant de dix pixels dans sa case, il garde ses 27 PV. Un seul PP est dépensé dans les deux cas, y compris après 260 pas de réflexion sous R2. Pour l’attaque en mouvement, le meneur démarre de profil, avance de huit pixels pendant la frappe et retire cinq PV à l’adversaire.
- **Approche.** Le premier parcours de la seconde mission a révélé un duel sans fin. Le meneur était décalé de onze pixels à droite et de quatre vers le haut. Son adversaire restait trop loin pour le contact. L’ennemi adjacent peut maintenant réduire l’écart de six pixels par axe avant de préparer son coup. La préparation fige cette approche. Le [pilote](../../crates/sky-nds/src/machine/tests/realtime/pilot.rs) a ensuite traversé les six étages, avec 165 changements d’occupation et neuf capacités. Les six sauvegardes automatiques ont été rouvertes à froid. Le parcours de reprise a aussi traversé trois étages et gagné le combat de la plage.
- **Rendu.** Contrôle sur les panneaux DS et sur la sortie adaptative 640 × 360. La comparaison porte sur la position du corps à l’écran, indépendamment de la case en mémoire. Sur la reprise à 900 × 480, le corps et son ombre ont été identifiés sur 151 trames, dont 24 d’attaque. Une première version perdait la liaison à la première trame de frappe. Le rendu peut maintenant reprendre la paire précédente si les attributs correspondent toujours.
- **Commandes et sauvegardes.** Le banc Android sur hôte API 35 vérifie les axes et gâchettes. Les tests Windows utilisent XInput simulé. Le contrôle d’interruption vérifie la reprise, les PV et les PP. Les mêmes échantillons avant la première échéance sans entrée conservent les deux processeurs, la mémoire, les écrans et le son du mode classique.

## Résultats et portée

Sur le parcours complet depuis le prologue, le pilote a traversé quatre étages, utilisé les huit orientations et remporté le combat de la plage. L’annonce a été visible pendant les 33 trames attendues. Ce parcours a nécessité 20 950 trames après l’entrée et 19 capacités. Les décisions et les combats diffèrent du [parcours antérieur](QOL-005-temps-reel.md). Sa durée ne permet pas de déduire une amélioration du rythme en partie.

Sur les deux sorties, 221 des 304 pixels de la zone centrale correspondent après un déplacement de dix pixels, contre 115 et 79 sans translation. Sur 90 trames du test de rendu adaptatif 640 × 360, exécuté en série, le calcul avec dessin logiciel mesure 13,172 ms à la médiane et 17,496 ms au 95e centile. Ce dernier dépasse la cible de 16,67 ms. Sur les 48 trames natives identiques au repos, les médianes classique et temps réel sont de 4,537 et 4,554 ms. Les 680 trames suivantes concordent entre les deux moteurs. Ces échantillons ne mesurent ni la cadence de la console, ni la latence du stick.

Les contrôles généraux de développement et release passent sur le poste, ainsi que les sept relectures synthétiques et le banc CPU et Vulkan. L’essai des sauvegardes utilise des liens physiques dans un répertoire temporaire, hors du bac à sable Windows qui les refuse. Les 32 contrôles de manette Android passent sur le banc API 35. Les deux lecteurs sont compilés, Windows x64 et APK ARM64 local. Ni installation ni essai sur Thor. La fiche reste en revue pour le ressenti physique et le budget de rendu.

## Reproduction

Utiliser les variables locales et les générations de la [procédure QOL-005](QOL-005-temps-reel.md#reproduire). Les essais privés nécessitent les entrées de reprise, du prologue et de la seconde mission. La construction du lecteur Android est distincte du diagnostic.

```powershell
cargo test --locked --offline --release -p sky-nds --lib -- machine::realtime:: continuous_motion_projects
cargo test --locked --offline --release -p sky-nds --lib -- machine::tests::realtime:: machine::tests::warnings::live_beach_warning --ignored --nocapture --test-threads=2
./tools/android/tests/controller-host.ps1
cargo xtask validate --android
cargo xtask test --release
cargo xtask build-desktop
cargo xtask run
./tools/android/build.ps1 -BuildPlayer
```

## Limites

La position continue peut devancer l’occupation native d’une case voisine pendant une animation. Au-delà, la trajectoire doit attendre la prochaine interaction autorisée. La vitesse d’une ruée dépend donc aussi des obstacles. Les attaques spéciales, les statuts imposant un mouvement et les terrains inhabituels restent soumis aux règles du programme. L’IA et la sélection initiale des cibles utilisent toujours les cases. Les menus et les décisions de scénario gardent la priorité.
