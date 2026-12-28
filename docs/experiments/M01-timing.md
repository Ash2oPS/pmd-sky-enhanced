# M01 · Comparaison du démarrage, de l’ordre et du temps

**VERIFIED · Windows x64, 28 décembre 2026, Rust 1.100.1 MSVC.** Les trois sondes restent isolées du lecteur. Les résultats décrivent les modèles testés. Les durées locales ci-dessous incluent les interruptions de l’hôte sous charge et ne mesurent pas la cadence du jeu.

## EXEC-004 · Trace commune v1

Reprendre les [commandes de comparaison](EXP-0029-trace.md) en utilisant le dossier cible Cargo actif. Les quatre mutations du témoin de six observations sont distinguées aux indices 2, 2, 1 et 4 sur les deux lecteurs. La sonde de frontières détecte aussi ses deux injections. Sur le fichier européen C2SP révision 0, l’empreinte indépendante avant et après lecture correspond à la valeur privée attendue.

| Campagne de 789 cas | Instructions terminées | Lectures | Écritures | Médiane sans / avec collecte en ms |
|---|---:|---:|---:|---:|
| Frontières | 17 361 | 5 526 | 5 523 | 0,157 / 0,202 |
| Entrée synthétique | 1 555 908 | 517 584 | 789 | 3,530 / 7,352 |
| Entrée européenne | 1 555 119 | 517 584 | 789 | 3,760 / 7,966 |

Aucun écart. La première ligne couvre 8 679 instructions ARM et 8 682 Thumb en 26 832 unités synthétiques. Chacune des deux autres cumule 517 584 attentes, 2 367 projections et 789 arrêts avant effet. Aucune conversion de ces comptes en cycles physiques.

## SIM-002 · Deux producteurs

Le [test d’ordre](../../crates/sky-nds/src/machine/tests/busproof_order.rs) reproduit les 134 opérations d’[EXP-0030](EXP-0030-bus.md) avec les deux ordres d’arrivée et des lots de 1, 2, 6 et 64. La double écriture et la collision par miroir bloquent le premier groupe ambigu à 8 demi-cycles après deux effets publiés. Le test de dette retrouve les crédits −2 et −1 au cycle 1 013. Les décalages de minuterie et de FIFO décrits dans EXP-0030 demeurent observables.

Une régression supplémentaire plaçait une écriture au dernier instant représentable. Le banc confondait la fin des deux sources avec une échéance à `u64::MAX` et gardait cette écriture en attente. L’échec initial sur `pending.is_empty()` disparaît en conservant l’absence d’échéance dans une option. Les deux ordres publient la dernière écriture isolée et refusent deux écritures concurrentes à cet instant. Aucun changement de priorité dans le moteur.

## TIME-002 · Balayage

Les 2 369 échantillons couvrent les 263 lignes. Au cycle 560 189 la ligne vaut 262. Aux cycles 560 190 et 560 191 elle vaut zéro. Une ligne figée durant 6 390 cycles reste détectable. La [campagne à six configurations](EXP-0047-display-time.md) donne 4 481 520 cycles et 4 208 événements par processeur dans chaque cas. Les crédits finaux sont nuls. À ×8 les lots de 3, 3 et 2 conservent les mêmes états qu’à ×1, y compris sans sortie. Les temps observés vont de 7,05 à 8,96 ms par trame simulée sur ce passage. Les coûts d’instruction restent hypothétiques.

## Reproduction et portée

```powershell
cargo test --locked -p sky-nds --lib busproof -- --test-threads=1
cargo test --locked -p sky-nds --lib --release busproof -- --test-threads=1 --nocapture
```

Le filtre couvre désormais 21 tests. Pour la comparaison ARM64, les campagnes sur Thor du 27 décembre donnent les mêmes comptes de trace synthétique dans EXP-0029, les mêmes critères d’ordre dans EXP-0030 et les mêmes états à ×1 et ×8 dans EXP-0047. Le nouveau cas à la limite du compteur a été compilé pour Android ARM64, API 26, NDK r27c. Exécution physique non renouvelée faute de Thor connectée. Le parcours J01 reste partiel sur ces sondes.
