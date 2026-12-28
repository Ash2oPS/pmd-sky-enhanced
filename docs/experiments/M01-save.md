# SAVE-003 · Reprise après coupure de la mémoire de cartouche

**VERIFIED · 28 décembre 2026.** Les [42 scénarios](../../crates/sky-nds/src/storage/cut_tests.rs) d’[EXP-0048](EXP-0048-save-cuts.md) passent sur Windows x64 build 26200, Ryzen 7 5800X, Rust 1.100.1 MSVC. Chaque scénario construit sa propre cartouche synthétique et son propre slot temporaire. Aucune sauvegarde de joueur n’intervient.

## Contrôle

La [puce SPI](../../crates/sky-nds/src/spi/backup.rs) et la [publication durable](../../crates/sky-nds/src/storage.rs) ont des conditions de réussite distinctes. Par exemple, huit octets de données suffisent ici pour obtenir une somme valide. Sans fin de commande de contrôle de 256 octets, la nouvelle machine doit encore charger la génération 1.

| État après réouverture | Cas par série | Vérification |
|---|---:|---|
| Génération 1 seule | 38 | Trames ouvertes, commande tronquée, adresse invalide, rebouclage à la fin de page ou d’image, fin non reconnue ou publication interrompue. |
| Générations 2 puis 1 | 4 | Fin normale, contrôle explicite, contrôle après interruption, soumission automatique après huit trames calmes. |

Chaque reprise compare les 131 072 octets de la génération 1 et de la dernière image, contrôle les sommes, puis relit la puce entière dans une machine neuve. Aucun écart. La seconde ouverture simultanée du slot est refusée dans les 42 cas.

## Reproduction et mesures

```powershell
cargo test -p sky-nds --lib --locked --offline -- --test-threads=1 --nocapture storage:: spi::tests::
cargo test -p sky-nds --lib --locked --offline --release -- --test-threads=1 --nocapture storage:: spi::tests::
cargo test -p sky-saves --release --locked
cargo test -p sky-nds --lib --locked --offline --release storage::cut_tests -- --test-threads=1 --nocapture
```

Les deux premiers contrôles passent chacun 26 tests ciblés. Les 21 tests de stockage passent également. Pour les mesures, relancer cinq fois le même binaire du dernier contrôle avec les arguments `storage::cut_tests --test-threads=1 --nocapture`. Les cinq tests passent à chaque exécution. Le premier appel de synchronisation réussi donne les durées suivantes, sous charge variable du poste.

| Suite de commandes | Médiane (ms) | Min–max (ms) |
|---|---:|---:|
| Fin normale, 125 mots | 26,731 | 16,658–28,521 |
| Contrôle explicite, 261 mots | 19,698 | 14,702–24,724 |
| Après interruption, 373 mots | 23,720 | 14,912–37,246 |
| Après soumission automatique, 261 mots | 21,465 | 16,305–25,572 |

La soumission automatique peut déjà avoir commencé avant la mesure. Deux générations brutes représentent 256 Kio utiles. Le pic physique, les délais de l’interface et la résistance aux coupures électriques ne sont pas mesurés. La page de 256 octets et le délai simulé restent des paramètres du [modèle expérimental](EXP-0024-spi.md). Le composant réel demeure inconnu. Android et Thor non rejoués dans cette série PC. Le parcours J01 complet reste hors de cet essai de protocole.
