# SIM-003 · Du premier cycle au premier fondu

**VERIFIED, Windows x64, 28 décembre 2026.** Trois machines neuves exécutent 66 trames sans slot, horloge extérieure, touche ou contact. Le [banc](../../crates/sky-nds/src/machine/tests/boot_parity.rs) compare à chaque trame le journal ordonné du bus et des interruptions, la RAM, les registres de contrôle, les compteurs, les entrées-sorties, les échantillons et la mémoire de sauvegarde. Les deux configurations avec affichage comparent aussi chaque pixel des deux écrans. La première différence produit une trame et un indice, sans divulguer les octets.

## Deux niveaux de preuve

1. Sur les [cinq premières trames](M02-loop.md), les effets sont confrontés à un modèle de bus et à un calendrier indépendants, avec des tranches d’un cycle. La progression se vérifie dans les deux processeurs, les accès et les mémoires. L’affichage est encore désactivé.
2. Sur les 66 trames, la comparaison différentielle utilise le regroupement courant de 32 cycles au maximum. La voie sans rendu interprète les instructions. Les deux autres utilisent le cache. Ces voies partagent les mêmes périphériques. La trame 38 est la première non uniforme. Les [prédictions indépendantes de six images](M02-scanout.md) commencent à cette trame. Le [contrôle entre architectures](M02-arm64-boot.md) compare séparément les résultats du lecteur Windows à ceux d’une machine virtuelle Linux ARM64.

**UNKNOWN.** À la sixième trame, 42 accès sortent des plages couvertes par le modèle strict. Deux accès de l’ARM9 à zéro, 39 lectures de la zone haute du BIOS et une lecture ARM7 dans la zone basse. Le test exige leurs formes et leur ordre exacts et refuse tout accès supplémentaire de cette catégorie. Les données de micrologiciel n’ont pas été fournies. L’accord après cette frontière établit la reproductibilité du lecteur actuel, sans certifier les valeurs matérielles ni tous les services ultérieurs. Le nombre 42 mesure les accès hors plages, sans prétendre inventorier toutes les imprécisions des registres modélisés.

## Résultats

Chaque passage donne 7 187 643 événements, avec un maximum de 355 875 par trame. La limite du journal de test est de 2 000 000, avec échec explicite au dépassement. Un échange de deux événements et une troncature sont repérés aux indices 1 et 7. Les 3 229 demandes d’interruption donnent 255 entrées ARM9 et 643 ARM7. Les 88 748 lectures de mots sur cartouche et les deux compteurs d’instructions concordent. Les deux crédits processeur et la dette de trames entières sont nuls au dernier point.

| Sorties simulées | Occasions haut / bas | Temps moteur en ms |
|---|---:|---:|
| Aucune | 0 / 0 | 387,815 |
| 60 / 60 | 67 / 67 | 473,780 |
| 120 / 60 | 133 / 66 | 476,717 |

Un passage release sous charge, chronométrage autour de chaque appel à `frame` avec collecte. Chaque cadence reçoit des durées entières calculées depuis l’origine et s’arrête à la même étape invitée. Ces chiffres ne mesurent ni un gain de traduction ni une tenue à 120 Hz.

## Reproduction

```powershell
$env:SKY_CONTROL_IMAGE = $image
$env:SKY_CONTROL_SHA = $sha256
$env:SKY_SCAN_IMAGE = $image
$env:SKY_SCAN_SHA = $sha256
cargo test --release --locked --offline -p sky-nds --lib -- boot_loop boot_parity scanout_checks --test-threads=1 --include-ignored --nocapture
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Boot check failed' }
```

Huit tests passent en debug et release, dont trois privés. SHA-256 inchangé. Sans image, retirer `--include-ignored`. Les fichiers du jeu et les traces détaillées restent privés. Essais Android, Thor et J01 complet hors de cette campagne.
