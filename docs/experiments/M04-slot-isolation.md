# SAVE-004 et SLOT-001 · Deux profils, un même nom de slot

**Contrôle préalable vérifié sur Windows x64, 28 décembre 2026.** Après un échec d’écriture dans le premier profil, une nouvelle session y retrouve la génération 1. Le second profil conserve sa propre génération 2. Après une nouvelle tentative réussie, un troisième processus indépendant relit les quatre images attendues, chacune de 131 072 octets. Aucun fichier de joueur, sauvegarde existante ou programme commercial n’est utilisé.

## Ce que l’essai ajoute

[EXP-0003](EXP-0003-saves.md) coupe la publication à ses étapes internes, notamment juste avant le renommage. [EXP-0048](EXP-0048-save-cuts.md) teste les transactions SPI et redémarre la machine dans le même processus. Le [contrôle Windows](../../crates/sky-nds/src/storage/tests/slot_process.rs) vérifie que le refus du stockage remonte au rédacteur asynchrone, puis qu’un autre processus lit la bonne progression. Les deux profils utilisent la même cartouche synthétique, la même identité de compatibilité et le même nom de slot. Seule leur progression initiale diffère.

1. Le parent crée deux générations initiales valides dans un répertoire temporaire neuf et ouvre le premier emplacement par [NativeStore::selected](../../crates/sky-nds/src/storage.rs). Le premier enfant essuie un refus de verrouillage sur ce même emplacement et peut néanmoins faire avancer l’autre profil. Le [programme ARM7 synthétique](../../crates/sky-nds/src/storage/cut_tests.rs) envoie la page de contrôle complète par le bus de cartouche. La première synchronisation publie une génération. Une deuxième synchronisation identique n’en ajoute aucune.
2. Le parent termine la même transaction dans le premier profil, puis conserve un descripteur de lecture sans partage sur les métadonnées de sa génération initiale. Lors de la relecture de la tête par [Slot::commit](../../crates/sky-saves/src/store.rs), juste avant l’appel de publication, Windows renvoie [ERROR_SHARING_VIOLATION, code 32](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-). Ce [refus de partage](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew) ne requiert aucune modification de fichier. La synchronisation restitue cette erreur, conserve la génération 1 et signale les données non confirmées. La session en échec ne tente pas de publier une seconde fois.
3. Le deuxième enfant vérifie que le premier historique vaut `[1]` et le second `[2, 1]`. Une cartouche différente est refusée avant chargement de la mémoire de sauvegarde. Avec le bon contexte, le second profil peut rester ouvert pendant que le premier refait la transaction et publie sa génération 2.
4. Le troisième enfant tente chaque profil sous un contexte incompatible puis rouvre les deux avec le bon contexte. Il contrôle les deux historiques `[2, 1]`, les sommes, les octets intégraux et les états des machines neuves. Les deux images finales restent distinctes. Le parent ferme et supprime le répertoire temporaire.

## Reproduction et mesures

Windows 11 x64, Rust 1.100.1 MSVC. Les 13 tests ciblés passent dans les deux profils. Clippy strict passe.

```powershell
cargo test --locked --offline -p sky-nds --lib storage:: -- --test-threads=1
cargo test --locked --offline --release -p sky-nds --lib storage:: -- --test-threads=1
cargo clippy --locked --offline -p sky-nds --lib --tests -- -D warnings
cargo test --locked --offline --release -p sky-nds --lib -- --exact storage::tests::slot_process::profile_isolation --test-threads=1 --nocapture
```

Cinq exécutions consécutives du même binaire release, un seul fil de test, sous charge variable. Le chronomètre mesure le premier appel réussi à `flush` de chaque enfant écrivain. Il exclut le lancement du processus, la simulation et les contrôles de relecture.

| Écriture | Médiane | Min–max |
|---|---:|---:|
| Second profil pendant que le premier est ouvert | 18,049 ms | 16,697–20,667 ms |
| Premier profil après réouverture | 18,136 ms | 16,727–23,069 ms |

Le choix du second profil reste interne au test. Le lecteur public conserve le profil local. L’erreur survient avant la création de la génération provisoire. Les coupures physiques, Android et les deux sauvegardes normales séparées par une action réelle depuis l’invite du jeu restent hors de cette preuve. Les deux fiches conservent leurs critères de parcours.
