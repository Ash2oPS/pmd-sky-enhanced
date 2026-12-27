# EXP-0047 · Balayage à vitesse normale et accélérée

**TIME-002 · 27 décembre 2026.** Les deux processeurs consignent les mêmes événements sur huit trames synthétiques, à ×1 et ×8, avec ou sans rendu. Le test appelle réellement [`Clock::due`](../../crates/sky-core/src/clock.rs) puis [`Machine::frame`](../../crates/sky-nds/src/machine.rs). La dépendance à `sky-core` se limite aux tests. L’horloge de production, le [planificateur à vitesse nominale](EXP-0036-pacing.md) et le lecteur Android restent inchangés.

## Expérience

[EXP-0030](EXP-0030-bus.md) contrôlait les deux bords du blanc horizontal, les passages de ligne et de trame, le compteur figé et le coût restant après chaque tranche. Son essai sur huit trames regroupait les appels au moteur sans utiliser le multiplicateur. Le [nouveau témoin](../../crates/sky-nds/src/machine/tests/busproof_timing.rs) complète cette vérification sans image de jeu, sauvegarde ni écran physique.

1. Une impulsion fournit successivement 1 puis 16 ms. À 33 513 982 cycles par seconde et 560 190 cycles par trame, huit impulsions normales et une impulsion accélérée demandent chacune huit étapes entières au total. Les durées sont injectées. Le premier fragment de chaque impulsion ne doit déclencher aucune étape.
2. L’horloge peut attribuer au plus trois étapes par appel. À ×1 chaque impulsion en donne une. À ×8 les lots successifs en donnent trois, trois et deux. La dette entière vérifiée après chaque attribution vaut cinq, deux puis zéro. Les deux appels de rattrapage reçoivent une durée nulle. Le reliquat inférieur à une trame reste privé.
3. Deux compteurs [`Presentation`](../../crates/sky-core/src/clock.rs) décrivent des sorties à 120 et 60 Hz. Le témoin calcule soit chaque image, soit la dernière image disponible à la fin de chaque impulsion. Un troisième passage détache les deux sorties. Chaque étape change les fonds rouge et bleu par les ports vidéo. Les 49 152 pixels de chaque tampon doivent porter le marqueur de la dernière étape rendue ou rester blancs avant le premier rendu.
4. Deux programmes ARM synthétiques enregistrent en RAM chaque changement du couple `DISPSTAT/VCOUNT`, les bits de demande d’interruption `IF` et les boutons de `KEYINPUT`. Chaque programme acquitte les demandes lues. L’entrée dans les gestionnaires reste désactivée. Le bouton change à chaque étape invitée, y compris au sein d’un même lot accéléré.
5. Pour chaque triplet, la référence calcule la ligne, le blanc horizontal, le blanc vertical et la comparaison de ligne. Elle place le blanc vertical de 192 à 261 inclus selon [GBATEK, DISPSTAT/VCOUNT](https://mgba-emu.github.io/gbatek/#dispstatvcount). La comparaison a lieu à 260 sur ARM9 et à 192 sur ARM7. Sur ce dernier, les demandes de blanc vertical et de comparaison doivent donc arriver ensemble. Le test vérifie l’ordre, la fin exacte des deux journaux, les demandes résiduelles et le nombre de cycles à chaque trame.
6. Chaque étape est aussi confrontée à la même étape du passage ×1 avec rendu intégral. Les seize registres visibles, l’état CPSR, les instructions terminées et le crédit de chaque processeur doivent coïncider.

## Résultats

**VERIFIED · Windows x86-64.** Les six parcours donnent chacun 4 481 520 cycles de bus, 4 208 triplets par processeur et zéro demande résiduelle en fin de trame. Les compteurs finaux sont de 6 378 124 instructions ARM9 et 3 177 040 instructions ARM7. Les deux crédits finaux sont nuls. Ces compteurs diffèrent de ceux du témoin précédent car la boucle invitée lit aussi les demandes et les boutons.

| Vitesse | Rendu | Durée injectée | Occasions 120 / 60 Hz | Trames calculées / simulées | Médiane PC en ms par étape [min–max] |
|---|---|---:|---:|---:|---:|
| ×1 | Intégral | 136 ms | 16 / 8 | 8 / 8 | 4,823 [4,789–5,276] |
| ×1 | Dernière disponible | 136 ms | 16 / 8 | 8 / 8 | 4,826 [4,774–4,939] |
| ×1 | Sorties détachées | 136 ms | 0 / 0 | 0 / 8 | 4,602 [4,578–4,641] |
| ×8 | Intégral | 17 ms | 2 / 1 | 8 / 8 | 4,777 [4,777–4,827] |
| ×8 | Dernière disponible | 17 ms | 2 / 1 | 1 / 8 | 4,634 [4,623–4,651] |
| ×8 | Sorties détachées | 17 ms | 0 / 0 | 0 / 8 | 4,622 [4,604–5,191] |

**VERIFIED.** À ×8 avec rendu réduit, les huit appels prennent environ 37,1 ms à la médiane PC pour une impulsion injectée de 17 ms. Cette boucle de scrutation continue ne tient donc pas le débit demandé. La dette entière nulle en fin de lot signifie que le test a exécuté toutes les étapes attribuées. Elle ne comptabilise aucun nouveau temps pendant ce travail.

## Reproduction

Depuis la racine du dépôt, sur Windows avec Rust 1.100.1 et le verrou courant.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline busproof_timing -- --test-threads=1 --nocapture
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release busproof_timing -- --test-threads=1 --nocapture
cargo +1.100.1 clippy -p sky-nds --lib --tests --offline --locked -- -D warnings
```

Les cinq essais du filtre passent en debug et release, ainsi que Clippy strict. Après le premier passage release, remplacer `busproof_timing` par `clock_speed_and_render_reduction_preserve_guest_events` et répéter cinq fois la commande release pour les mesures. Le chronomètre additionne uniquement les appels à `Machine::frame`. Il exclut les contrôles de RAM et de pixels et inclut les interruptions de l’hôte. La charge concurrente est libre. Les huit étapes comptent même avec les sorties détachées.

## Limites

**UNKNOWN.** La durée réelle des instructions et des accès, l’ordre matériel des événements simultanés et les écritures de synchronisation de VCOUNT restent ouverts. La [machine](../../crates/sky-nds/src/machine.rs) conserve ses tranches d’au plus 32 cycles et les écarts de minuteries et de FIFO reproduits dans [EXP-0030](EXP-0030-bus.md). L’égalité entre vitesses porte sur ce calendrier. La capture vidéo invitée, les échanges de liaison, les gestionnaires d’interruption, les scènes réelles, les commandes physiques et le débit soutenu à ×8 demandent des essais séparés.

Le 27 décembre 2026, `tools/android/probes.ps1 -Mode Test` a aussi exécuté le test de cadence sur la Thor ARM64. Les 263 tests du binaire de cette série passent sans exclusion en 2,05 s. Les durées Windows et Android ne sont pas interchangeables.

---

## TLDR

- À travail invité égal, les six passages conservent les lignes, les demandes d’interruption et les boutons lus.
- À ×8, une seule image peut être calculée pour huit étapes sur ce témoin. La cadence physique et le débit en jeu restent à mesurer.
