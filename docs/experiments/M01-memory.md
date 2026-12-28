# M01 · Catalogue de chargement, bus et pages physiques

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les 12 tests ciblés du moteur et les deux tests du catalogue passent en debug et release, sans exclusion dans ces filtres. Les mesures portent sur les sondes seules. Android et Thor non rejoués pour cette vérification PC. Le [relevé antérieur sur ARM64](EXP-0030-bus.md) concerne le moteur. Le nouveau lecteur est un exemple hôte.

## ROM-002 · Deux lectures des mêmes tables

Le [lecteur indépendant](../../crates/sky-nds/examples/load-map.rs) contrôle les deux programmes, les tables et les 8 764 allocations. Il borne le fichier à 128 Mio, la table d'allocation à 65 536 entrées et le catalogue à 36 lignes avant de suivre les offsets. Il compare ensuite les plages et les états avec le [chargeur](../../crates/sky-nds/src/boot.rs) qui appelle [sky-inspect](../../tools/sky-inspect/src/lib.rs) sur les mêmes octets. Il ne publie le manifeste local qu'après accord et vérification de l'empreinte. Voir les [champs du format](https://ndspy.readthedocs.io/en/latest/api/code.html) et le [premier inventaire](EXP-0001-cartridge.md).

La source EU révision 0 donne 38 lignes. Les deux programmes ont des entrées alignées dans leurs plages respectives. Les 36 modules ARM9 couvrent six bases alternatives. Les longueurs stockées et initialisées coïncident et totalisent 1 895 808 octets. La BSS, zone réservée après les données initialisées, totalise 742 784 octets sur 16 entrées. Ces sommes ne représentent pas une occupation simultanée. Quatre emplacements de 32 octets nuls, numéros 12, 32, 33 et 35, restent vacants. Les 32 autres restent non chargés. Aucun droit d'exécuter n'est déduit des adresses, des tables de constructeurs ou des zones inconnues. L'analyse ne couvre ni les modules modifiés ni leur installation en cours de jeu.

La comparaison SHA-256 indépendante avant et après lecture concorde. Une fausse empreinte échoue sans manifeste. Le cas synthétique accepte les destinations alternatives et refuse notamment le recouvrement sur disque, le dépassement arithmétique, la confusion d'identifiants, la BSS débordante, l'entrée désalignée ou hors programme et la modification d'un emplacement vide. Sur trois processus release, 215 à 229 ms, compilation exclue. Maximum observé de 139 509 760 octets de mémoire résidente du processus Windows, par lecture de `PeakWorkingSet64` toutes les 5 ms.

## MEM-002 et MEM-003 · Reproduction des frontières

Les témoins de [RAM](../../crates/sky-nds/src/memory/busproof.rs) et de [cache](../../crates/sky-nds/src/machine/tests/busproof_cache.rs) reproduisent [EXP-0030](EXP-0030-bus.md). Le contrôle strict concerne le banc. Il laisse les rotations, les périphériques et les ambiguïtés matérielles du bus invité hors de sa garantie.

- **MEM-002.** La comparaison à l'octet pour 8, 16 et 32 bits couvre 2 176 254 opérations, dont 812 038 refus et 316 668 écritures refusées. Première divergence inexistante sur les valeurs, adresses physiques et générations attendues. Un passage release par million d'opérations donne 2,419 ms en lecture instruction, 4,419 ms en lecture de données, 1,855 ms en écriture et 4,684 ms en écriture avec contrôle et renouvellement. Les deux sommes lues valent 18 926 402 912. Aucune conclusion de régression sur ce passage isolé.
- **MEM-003.** Les quatre miroirs modifient seulement la page haute du programme scindé. Deux blocs sont invalidés à chaque fois, le préfixe reste valide, 11 compilations, 8 invalidations, zéro éviction et registre final à 15. À saturation, le moteur rend la main avant l'instruction et le repli lit la valeur fraîche. Sur 1 060 pages physiques, 1 056 sont accessibles aux instructions et 544 références restent valides après 512 mutations. Les générations coûtent 8 480 octets. Le plus grand cache essayé occupe 459 776 octets pour deux processeurs. La séparation par session ne qualifie aucun partage entre profils.

## Rejouer

Les trois variables désignent le chemin de la source autorisée, son empreinte connue et un fichier de sortie neuf du dossier privé ignoré par Git. Conserver le manifeste sur place. Répéter les tests sans `--release` pour le profil debug.

```powershell
cargo test --locked --offline --release -p sky-nds --lib -- memory::busproof machine::tests::busproof_cache boot::tests --test-threads=1 --nocapture
cargo test --locked --offline --release -p sky-nds --example load-map
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo run --locked --offline --release -p sky-nds --example load-map -- $image $sha256 > $manifest
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Inventory failed' }
```

---

## TLDR

- Les deux lectures concordent sur 36 modules, dont quatre emplacements vides.
- Les refus préservent les octets et les générations. La modification par miroir invalide les deux blocs de la page touchée.
