# SAVE-005 · Contrôle préalable de deux copies natives

**Partiel · Windows x64, 28 décembre 2026.** Les deux générations privées produites par Sky Player passent le contrôle sans modification. **WatermelonDS reste à vérifier.** Aucune copie issue de cette application n’a été fournie ou utilisée. L’origine est une déclaration explicite, jamais une déduction tirée de l’extension ou des sommes.

## Protocole

Le [nouvel exemple](../../crates/sky-saves/examples/native-copy.rs) est indépendant de [save-probe](../../crates/sky-saves/src/bin/save-probe.rs), qui reste synthétique et sans argument. Il n’ouvre aucun slot existant. Il exige l’origine, la version, la méthode de copie, la déclaration du profil européen sans modification, le chemin relatif du seul fichier choisi et un nom de sortie neuf. L’identité de contexte de 32 octets est fournie localement par `SKY_COPY_CONTEXT`. La valeur nulle et les représentations mal formées sont refusées.

1. Pour une génération du lecteur, la source doit être sous `target`. Lire les métadonnées adjacentes dans une limite de 2 048 octets. Vérifier schéma, profil, slot, génération, contexte, format et SHA-256. Aucun verrou du slot source n’est créé. Windows maintient le descripteur du fichier en [partage de lecture seul](https://doc.rust-lang.org/std/os/windows/fs/trait.OpenOptionsExt.html#tymethod.share_mode). Les chemins traversant une redirection sont refusés.
2. Le premier lecteur borne l’entrée à 262 266 octets, la taille maximale couverte par [SaveImage](../../crates/sky-saves/src/lib.rs). Il reconnaît les enveloppes DSV v0 mais refuse leur conversion dans ce contrôle de copie brute. Le second descripteur exige exactement 131 072 octets et une fin immédiate après 32 lectures de 4 Kio. Les deux contenus sont comparés intégralement, y compris les espaces hors sommes.
3. Le [calcul de référence](EXP-0009-integrity.md) additionne des mots de 32 bits. Le second calcul accumule séparément quatre colonnes d’octets en 64 bits, puis pondère et réduit le total. Les deux rapports doivent être identiques. Les copies normales doivent être égales et leurs sommes correctes. La zone rapide peut être vide ou cohérente. La [page de contrôle](EXP-0048-save-cuts.md) doit aussi satisfaire les deux calculs. Une divergence entraîne un refus, sans réparation.
4. Créer un slot temporaire privé neuf, y déposer la copie, fermer et rouvrir le slot. Exiger l’historique `[1]`, puis comparer le conteneur et la vue native à leurs témoins. Fermer et retirer ce slot avant la réexportation. Synchroniser et relire le fichier de sortie temporaire. [Publier sans écrasement](https://docs.rs/tempfile/3.27.0/tempfile/struct.NamedTempFile.html#method.persist_noclobber) puis relire intégralement la destination et la source. Vérifier la date de dernière modification initiale sur le chemin et le descripteur conservé.

## Essais

Rust 1.100.1 MSVC. Les [cinq contrôles synthétiques](../../crates/sky-saves/examples/native-copy/tests.rs) et les 21 tests de la bibliothèque passent en debug et release. Ils couvrent notamment les dates et octets divergents, les derniers mots de chaque intervalle, une page de contrôle altérée, deux copies valides différentes, une destination occupée, un contexte étranger et des tailles ou enveloppes incompatibles.

```powershell
cargo test --locked --offline -p sky-saves --all-targets
cargo test --locked --offline --release -p sky-saves --all-targets
cargo clippy --locked --offline -p sky-saves --all-targets -- -D warnings
# Fournir en privé le contexte et la génération précise à examiner.
$env:SKY_COPY_CONTEXT = $contextHex
cargo run --locked --offline --release -p sky-saves --example native-copy -- sky-player 0.1.0 generation C2SP-0-unmodified $source $nouveauNom
```

Le nom final est `target/save-copy-check/copy-<nom>.sav`. Choisir de 1 à 48 lettres minuscules ASCII, chiffres ou traits d’union. Le fichier réexporté reste privé. Les erreurs ne contiennent ni chemin, ni empreinte, ni contenu de sauvegarde.

| Génération 1 choisie explicitement | Zone rapide | Historique d’essai | Dépôt médian en ms (min–max) | Export médian en ms (min–max) |
|---|---|---|---:|---:|
| Sauvegarde normale locale | Vide | [1] | 10,814 (9,678–15,578) | 10,472 (10,010–12,187) |
| Interruption locale | Somme conforme | [1] | 12,292 (11,606–15,299) | 9,871 (8,925–10,212) |

Cinq répétitions par entrée, puis un dernier contrôle après précision du motif de refus. Les douze exports concordent octet par octet. La date de modification et l’empreinte des deux originaux restent identiques. Le dépôt inclut l’ouverture et la publication dans le slot neuf. L’export inclut synchronisation et relectures. Une seule image brute de 128 Kio est publiée par essai, hors métadonnées et espace physique du système de fichiers. Pas de mesure de contention, d’interface ou d’appareil.

## Condition de reprise

Appliquer le [protocole externe](../research/SAVE_FORMATS.md#protocole-dacceptation-watermelonds) à une copie autorisée du fichier réellement actif, isolée dans `private`. Consigner version, canal, méthode, langue et contexte de cartouche. La sonde accepte la déclaration `watermelonds` avec `github-sav`, `github-srm`, `play-sav` ou `play-srm`. Une image externe n’apporte pas les métadonnées du lecteur. Son contexte doit être établi indépendamment. Il restera à confronter le résultat à une reprise et à un réimport dans un emplacement de test de l’application concernée. Aucune compatibilité externe n’est déduite des essais locaux.
