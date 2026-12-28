# ROM-004 · Lire les ressources de base sans extraction

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les 18 tests de la bibliothèque passent en debug et release, dont les 15 contrôles antérieurs de [ROM-003](M01-mutations.md). Sur la source européenne vérifiée, toutes les premières et dernières plages demandées concordent avec la lecture indépendante.

## Contrat

Le [lecteur](../../tools/sky-inspect/src/resources.rs) emprunte une image immuable. `Resources::open(image, expected_sha256)` contrôle l'empreinte et construit l'index en suivant le [parcours validé](../../tools/sky-inspect/src/lib.rs) des répertoires. Le catalogue reste privé jusqu'à la fin des vérifications. Le nouveau contrôle de chevauchement compare les sections de programmes, l'en-tête, les tables de noms, d'allocation et de modules et les plages non vides de tous les fichiers.

- `id(path)` suit les composants natifs de la table des noms FNT, depuis la racine, avec séparateur `/` et casse exacte. Chaque nom reste une suite d'octets. Les composants sont mémorisés une seule fois par répertoire. Le lecteur ne construit aucun chemin hôte.
- `len_of(id)` et `read(id, offset, length)` ne résolvent que les fichiers nommés. La lecture est relative au fichier et retourne une vue des octets de l'image. Une demande vide en fin de fichier est valide. L'absence, un dépassement ou un identifiant réservé donnent `None`. Aucune allocation à la lecture.
- `inventory()` donne accès à l'inventaire associé. Le numéro conserve sa signification dans cette source uniquement. Voir le [rôle des identifiants natifs](https://ndspy.readthedocs.io/en/latest/api/fnt.html). Les couches du [VFS](../architecture/VIRTUAL_FILESYSTEM.md) et les [modules exécutables](M01-memory.md) restent séparés de cette vue.

Les limites de l'inventaire s'appliquent avant d'indexer les noms, notamment 8 Mio pour la FNT, 4 096 répertoires et 65 536 allocations. Chaque demande de chemin est bornée à 128 octets par niveau disponible. Le diagnostic local impose en plus une source de 128 Mio et des chemins d'au plus 512 octets.

## Vérification indépendante

Les [tests synthétiques](../../tools/sky-inspect/src/tests/reads.rs) intercalent deux fichiers de même nom dans deux répertoires dont les listes physiques sont inversées. L'ordre des demandes est 3, 1, 3. Les six lectures de bord concordent avec un curseur sur les positions du jeu d'essai et les vues empruntent bien les octets d'origine. Sont aussi contrôlés le fichier vide, les traversées et chemins incomplets, la casse, les numéros anonymes, les modules, le chevauchement physique, le débordement arithmétique et la mutation à taille constante.

Le [diagnostic EU](../../tools/sky-inspect/examples/resource-check.rs) relit la FNT sur le descripteur en lecture seule et parcourt les répertoires en largeur. Il recalcule les identifiants puis lit directement sur disque chaque ligne de la table d'allocation FAT. Pour chaque fichier, il compare immédiatement le début puis la fin sur au plus 64 octets chacun. Les petites plages peuvent donc se recouvrir. Le premier désaccord de contenu ou d'identité interrompt la campagne à l'indice de la requête.

| Mesure | Debug et release |
|---|---:|
| Répertoires visités | 346 |
| Fichiers nommés vérifiés une fois chacun | 8 728 |
| Identifiants de modules exclus | 36 |
| Plages concordantes | 17 456 |
| Octets comparés, répétitions comprises | 1 070 210 |
| Lectures d'un octet à la fin exclusive refusées | 8 728 |

L'empreinte indépendante concorde avant et après lecture. Une fausse empreinte échoue sans rapport. Trois passages release prennent entre 290 et 361 ms, compilation exclue, inventaire et relectures inclus. Maximum observé de 140 369 920 octets de mémoire résidente du processus, image comprise, par lecture de `PeakWorkingSet64` toutes les 5 ms. Aucun contenu extrait ou chemin interne n'est écrit.

## Rejouer

Utiliser le chemin autorisé et l'empreinte privée connue.

```powershell
cargo test --locked --offline -p sky-inspect --lib
cargo test --locked --offline --release -p sky-inspect --lib
cargo clippy --locked --offline -p sky-inspect --all-targets -- -D warnings
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo run --locked --offline --release -p sky-inspect --example resource-check -- $image $sha256
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Resource check failed' }
```

Cette preuve porte sur la base physique et les plages demandées. Elle ne qualifie ni le sens des contenus ni leur substitution. Le lecteur est disponible aux consommateurs Rust. Le moteur existant conserve ses accès spécialisés. Android et Thor non exécutés pour ce contrôle du lecteur sur PC.

---

## TLDR

- Les 17 456 plages demandées concordent sans extraction.
- Les fichiers anonymes et les modules restent hors de l'index de ressources.
