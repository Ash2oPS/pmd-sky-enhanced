# ROM-003 · Mutations des tables et des langues

**VERIFIED · Windows x64, 28 décembre 2026, Rust 1.100.1 MSVC.** Les 15 tests de [sky-inspect](../../tools/sky-inspect/src/lib.rs) passent en développement et en release. Le [corpus fixe](../../tools/sky-inspect/src/tests.rs) est complété par une [cartouche construite en mémoire](../../tools/sky-inspect/src/tests/mutations.rs). Elle possède deux répertoires, une entrée de module et un script synthétique de deux chaînes par langue. Aucune entrée fournie par le joueur ne sert de graine.

## Défauts reproduits

Trois tests ont d’abord échoué sur la version précédente. Ils restent intégrés à la suite ordinaire.

- Le second fichier suivant le numéro `0xEFFF` recevait un identifiant réservé aux répertoires. La vérification s’applique désormais au premier numéro et à chaque fichier. Voir [GBATEK, FNT](https://mgba-emu.github.io/gbatek/#fnt-directory-main-table-basefnt0-sizefnt06h8).
- Deux répertoires pouvaient consommer le même octet de fin. Le lecteur trie les positions physiques des listes et borne chacune au prochain début, quel que soit l’ordre des identifiants.
- La table d’allocation de 65 537 lignes était lue avant rejet. Il en allait de même de trois modules pour deux emplacements. Le lecteur borne le nombre de lignes avant allocation et recherche dans la source. Il déduit des emplacements disponibles ceux utilisés par l’autre processeur. Le test vérifie la position du flux après refus.

## Campagne

Le corpus parcourt les longueurs inférieures aux limites FNT, FAT, table des modules et section SSB, puis altère séparément les pointeurs et terminateurs des cinq langues. La campagne utilise xorshift32 (13, 17, 5), graine `0x0C253001`, une à quatre inversions de bit par cas. Le CRC est recalculé avant lecture. Le test contrôle les bornes, les totaux de l’inventaire et les trois compteurs finaux.

| Verdict sur les 8 192 variantes | Debug | Release |
|---|---:|---:|
| Structure refusée | 6 481 | 6 481 |
| Inventaire avec script incohérent | 825 | 825 |
| Inventaire sans incohérence signalée | 886 | 886 |

Une variante acceptée peut avoir changé un texte ou une extension. Le lecteur structurel ne déduit aucune compatibilité de jeu. Aucun plantage. Sur un passage à un fil, les 15 tests prennent 1,08 s et 0,07 s, compilation exclue. Les maxima résidents observés par `PeakWorkingSet64` interrogé toutes les 2 ms sont de 6 320 128 et 6 103 040 octets pour le processus complet. Ces mesures n’imposent pas de plafond aux allocations d’un autre jeu de données.

```powershell
cargo test --locked --offline -p sky-inspect --lib -- --test-threads=1 --nocapture
cargo test --locked --offline --release -p sky-inspect --lib -- --test-threads=1 --nocapture
cargo clippy --locked --offline -p sky-inspect --all-targets -- -D warnings
```

Le [contrôle privé](../TESTING.md) sur C2SP révision 0 retrouve les 3 760 scripts cohérents, 92 436 chaînes par langue et zéro incohérence après correction. SHA-256 inchangé. Pas de corpus de mods externes. Le contrôle PC ne requiert ni partie, ni appareil, ni affichage.
