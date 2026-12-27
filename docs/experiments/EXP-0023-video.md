# EXP-0023 · Rendu 2D natif sur deux écrans

**VERIFIED · Windows x86-64, 27 décembre 2026.** Les 17 tests du [module vidéo](../../crates/sky-nds/src/video.rs) passent en mode local et dans le paquet Rust optimisé. Sur ce PC, la médiane des trois médianes de rendu des deux écrans passe de 3,968 à 2,803 ms après lecture groupée des lignes de tuiles. Cette mesure exclut les processeurs invités, les transferts vers Android et la présentation. Aucune conclusion de jouabilité ne peut en être tirée.

## Contrat et références

Le module reçoit les transactions du bus, une vue des registres du processeur principal et le numéro de ligne. Il calcule uniquement des pixels à partir de la mémoire vidéo courante. Il ne consulte ni fichier, ni horloge hôte. Aucun contenu de cartouche ni logiciel de rendu tiers ne participe à cette expérience.

| Élément | Implémentation testée | Base technique |
|---|---|---|
| [Banques et palettes](../../crates/sky-nds/src/video/memory.rs) | 656 Kio répartis en neuf banques. Chaque page visible de 16 Kio désigne un ensemble de pages physiques. Plusieurs lecteurs produisent un OU bit à bit. Une écriture atteint toutes les banques sélectionnées. Un changement de destination ne copie aucun octet. | [Affectation de la VRAM](https://mgba-emu.github.io/gbatek/#dsmemorycontrolvram), [palettes étendues](https://mgba-emu.github.io/gbatek/#dsvideoextendedpalettes) et [constantes publiques de libnds](https://blocksds.skylyrac.net/libnds/video_8h.html). |
| [Plans de fond](../../crates/sky-nds/src/video/background.rs) | Modes 0 à 5 sur A et B, grand bitmap du mode 6 sur A. Tuiles 4 ou 8 bits, cartes de 8 ou 16 bits, retournements, mosaïque, translation, transformation affine à huit bits de fraction, bitmaps indexés et directs. | [Modes DS](https://mgba-emu.github.io/gbatek/#dsvideobgmodescontrol), [origines et matrices](https://mgba-emu.github.io/gbatek/#lcdiobgrotationscaling). |
| [Objets](../../crates/sky-nds/src/video/objects.rs) | Parcours des 128 entrées par moteur, priorité puis indice. Coordonnées circulaires, matrices et double taille, adressage linéaire et 2D, palette étendue, couverture bitmap, fenêtre et semi-transparence. | [Objets DS](https://mgba-emu.github.io/gbatek/#dsvideoobjs), [attributs OAM](https://mgba-emu.github.io/gbatek/#lcdobjoamattributes), [formats déclarés par libnds](https://blocksds.skylyrac.net/libnds/sprite_8h.html). |
| [Composition](../../crates/sky-nds/src/video/compositor.rs) | Une seule couleur objet admise par pixel. Les deux premiers plans visibles alimentent les effets de mélange et de luminosité. Les fenêtres contrôlent les plans et les effets séparément. La luminosité générale intervient en sortie. | [Fenêtres](https://mgba-emu.github.io/gbatek/#lcdiowindowfeature), [effets](https://mgba-emu.github.io/gbatek/#lcdiocolorspecialeffects), [organisation des sorties](https://mgba-emu.github.io/gbatek/#dsvideodisplaysystemblockdiagram). |
| [Sortie et capture](../../crates/sky-nds/src/video.rs) | Sortie normale, blanc forcé, mode mémoire vidéo directe, file de pixels et capture dans les banques A à D accessibles en mode LCDC. La capture précède la luminosité générale. Les lectures de la ligne précèdent les écritures. | [Capture et file de pixels](https://mgba-emu.github.io/gbatek/#dsvideocaptureandmainmemorydisplaymode), [alimentation](https://mgba-emu.github.io/gbatek/#dspowercontrol). |

Le bus filtre les tailles de transaction et notifie `set_bank` pour les banques A à I. Sur une réécriture de référence affine, `notify_io_write` réarme le compteur même si la valeur est inchangée. `fifo_write` reçoit deux pixels par mot. Le bus appelle `render_line` une fois par ligne visible à produire, de 0 à 191. Au début du retour vertical, `end_visible` libère la file et le verrou de capture, y compris si l’hôte a omis une image. Le bus efface le bit de commande uniquement si cette méthode renvoie vrai. Les deux sorties de `screens` donnent l’ordre physique haut puis bas après le bit 15 de `POWCNT1`. Chaque sortie mesure 256 × 192 pixels au format `0xFFRRGGBB`.

## Ce que les tests établissent

Les [tests](../../crates/sky-nds/src/video/tests.rs) écrivent les octets et registres par l’interface publique. Leurs seules données proviennent de constantes et de suites arithmétiques.

- Les deux défilements d’une carte 512 × 512 comparent **98 304 pixels** à un calcul indépendant, y compris les quatre blocs de carte, les basculements de tuiles, la transparence et une mosaïque 3 × 7. Le calcul de référence part des coordonnées globales.
- Des points de contrôle isolent les palettes étendues des deux moteurs, le rechargement affine à valeur égale, les indices négatifs, les pixels directs sans bit de couverture, les bordures d’un objet tourné et les lignes de tuiles d’un objet en adressage 2D.
- Les fenêtres superposées, les priorités en cas d’égalité, les objets semi-transparents, les coefficients de luminosité, la capture dans sa propre source, le débordement circulaire d’une banque, l’ordre des pixels en file et la permutation physique ont des valeurs attendues explicites.
- Une suite déterministe fait varier les 256 valeurs de commande de chaque banque, les objets et les registres. Le test exige des sorties opaques et l’absence de dépassement. Il ne certifie pas la sémantique des valeurs réservées.
- La scène de charge vérifie la même sortie sur les deux moteurs, sa répétabilité et une somme de contrôle conservée avant optimisation. Cette somme détecte une régression locale. Elle ne constitue pas un relevé de console d’origine.

## Mesure reproductible

Dans PowerShell à la racine, avec la chaîne Rust du projet.

```powershell
$env:CARGO_TARGET_DIR = "target/worker-video"
New-Item -ItemType Directory -Force $env:CARGO_TARGET_DIR | Out-Null
cargo test --locked --offline --release -p sky-nds video::
rustc -O --edition=2024 --test -D warnings crates/sky-nds/src/video.rs -o target/worker-video/video-test.exe
$env:SKY_VIDEO_BENCH = "1"
1..3 | ForEach-Object {
    & ./target/worker-video/video-test.exe --exact tests::two_engine_frames_reproduce_identically --nocapture
}
Remove-Item Env:SKY_VIDEO_BENCH
```

Ryzen 7 7745HX, Windows x86-64 MSVC, rustc 1.100.1, LLVM 23.1.5. Chaque processus exécute deux scènes successives avec 12 paires d’écrans de chauffe puis 120 mesures chacune. Le chronomètre couvre les 192 appels de ligne et l’exposition des deux sorties à `black_box`. Les centiles sont pris au rang supérieur dans chaque série. Aucune synchronisation verticale ni attente volontaire. Les deux écrans utilisent les mêmes motifs. La scène chargée active quatre plans texte à 4 bits, 128 objets de 32 × 32 par moteur, dont certains semi-transparents, et le mélange des couleurs. La scène témoin ne garde que le fond uni.

| Configuration | Médianes des trois séries en µs | P95 en µs | Maximum observé en µs |
|---|---|---|---:|
| Chargée avant regroupement | 3 943 / 3 968 / 3 968 | 3 972 / 4 042 / 4 036 | 4 648 |
| Chargée avec lecture par ligne de tuile | 2 804 / 2 800 / 2 803 | 2 832 / 2 854 / 2 907 | 3 533 |
| Fond uni après optimisation | 163 / 162 / 164 | 166 / 165 / 168 | 256 |

Le gain médian observé est de 29,4 % sur cette charge. Sans mosaïque, la ligne de tuile fournit d’un coup quatre ou huit octets alignés. Elle ne franchit pas de page physique. Avec mosaïque, un échantillon est répété pour chaque groupe. Aucun cache interligne à invalider lorsqu’une écriture modifie la mémoire. L’ordre avant/après reste fixe et la fréquence du processeur hôte n’est pas verrouillée. Répéter en ordre alterné et sur ARM64 avant de généraliser.

## Limites et critères de reprise

**INFERRED.** Les miroirs secondaires des petites banques, les arrondis couleur, les cas de début de fenêtre pendant le retour vertical et le pas de lecture d’une capture étroite restent à confronter à des relevés indépendants. L’implémentation actuelle mélange les couleurs sur cinq bits par canal et applique la luminosité générale sur six bits. La sortie ne simule pas la courbe colorimétrique de la dalle.

**UNKNOWN.** Le rendu par ligne échantillonne les registres une fois. Les écritures en cours de ligne, la contention mémoire, les seuils matériels de la file et le plafond temporel de traitement des objets ne sont pas modélisés au cycle près. Une file incomplète reçoit des zéros. Les modes réservés ne constituent pas une cible de fidélité.

Lors de cette première expérience, la source 3D dédiée était transparente. [EXP-0027](EXP-0027-geometry.md) documente son raccordement ultérieur à BG0 et à la capture directe, les contrôles en donjon et les écarts encore possibles.

Une validation de fidélité exige des contrôles sur matériel ou une référence autorisée avec les mêmes écritures horodatées. Mesurer séparément le coût des processeurs, du son et de la remise de chaque écran à Android selon les [budgets](../performance/BUDGETS.md). Le [rendu de présentation](../architecture/RENDERER.md) reste distinct du calcul des pixels invités.

---

## TLDR

- Le module Rust produit deux écrans sans dépendance graphique externe. Les 17 tests synthétiques passent sur PC.
- Sur la scène chargée, les deux écrans coûtent ensemble environ 2,8 ms en médiane sur ce PC.
- Le calcul de la couche 3D a fait l’objet d’un essai séparé. La précision matérielle et la cadence de la chaîne complète sur Thor restent à vérifier.
