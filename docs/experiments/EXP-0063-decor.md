# EXP-0063 · Bordure aux couleurs du donjon

**VERIFIED sur C2SP, Windows x64, 27 décembre 2026.** La pièce décorative reproduit les deux fonds de la maquette Java. La comparaison directe avec `StyleOptions.trim` ne trouve aucun écart sur les 331 776 pixels testés.

## Construire une pièce sans consulter l’étage

Le [lecteur Rust](../../crates/sky-nds/src/world/dungeon/decor.rs) exige une vue de donjon et un [terrain qualifiés](EXP-0034-dungeon.md). Il utilise uniquement le profil de sol, les tables de motifs génériques, les caractères du plan vidéo A3 et ses palettes ordinaires. Il ne consulte ni cases réelles, ni coordonnées, ni acteurs, ni carte de découverte. Remplacer toutes les cases et leurs pointeurs dans le test laisse la grille, les motifs et la clé inchangés.

Le rectangle virtuel mesure 18 × 16 cases de 24 pixels de côté. La rangée extérieure constitue le mur. Le voisinage des huit directions et la variante déterministe de la maquette sont calculés à la compilation. Les quatre coins et les bords intérieurs produisent **25 voisinages distincts**. Le lecteur ne prend que les variantes nécessaires, puis regroupe les références identiques.

Les descriptions techniques [DMA](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dma/README.rst#L26-L66), [DPC](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dpc/README.rst#L25-L57) et [DPCI](https://github.com/SkyTemple/skytemple-files/blob/6b5a243c9c68a9d4487e853b238e813a92bd927a/skytemple_files/graphics/dpci/README.rst#L18-L23) précisent respectivement le choix entre trois variantes, les neuf descripteurs avec retournements, puis les pixels indexés sur quatre bits. Références consultées le 27 décembre 2026. Le calcul du rectangle reprend le dessin local validé. Aucune ressource externe n’est embarquée.

## Contrat de transfert

- `Dungeon::decor_key(io)` fournit une clé du profil et des descripteurs choisis. Oublier la clé à la perte de la scène. Ne retenir une nouvelle clé qu’après une lecture réussie.
- `Dungeon::decor(io, row, color, output)` reçoit une fonction de lecture d’une ligne de huit pixels à une adresse en octets du fond A et une fonction de lecture d’une couleur RGB5 par indice. Les 27 blocs au plus demandent 1 944 lectures de ligne et 45 de couleur au maximum. Le lecteur vérifie les données avant toute publication.
- Le tampon contient exactement 15 840 entiers de 32 bits, soit 63 360 octets. Les 288 premiers donnent les indices de blocs, ligne après ligne. Le bloc de la case `(x, y)` débute à `288 + 576 * output[18 * y + x]`. Chaque bloc contient 24 lignes de 24 pixels ARGB opaques. Les blocs inutilisés sont effacés.
- Le refus laisse le tampon intact. Le consommateur masque alors la bordure thématique. La limite de 27 blocs, les palettes 0, 3 et 6, les caractères de 1 à 511 et l’absence de pixels transparents délimitent les profils éprouvés. Un fondu, une présentation spéciale ou un tampon incomplet n’autorise pas un nouveau décor.

## Comparaisons

Le banc privé lit les observations graphiques filtrées et reconstruit les blocs Rust. Java compare directement chaque pixel à la méthode qui a produit la maquette. Chaque ligne du tableau correspond à 432 × 384 pixels avant l’agrandissement et les voiles dessinés par l’interface.

| Référence | Blocs | Quatre coins | Côtés hors coins | Intérieur | Écarts |
|---|---:|---:|---:|---:|---:|
| Parois claires | 27 | 2 304 | 34 560 | 129 024 | 0 |
| Grotte de cristal | 23 | 2 304 | 34 560 | 129 024 | 0 |

Sur 476 vues reconnues comme donjons, 466 donnent un décor. Trois présentent une luminosité non neutre et sept un profil spécial. Les trois clés acceptées correspondent à 341, 114 et 11 vues. À clé égale, les 15 840 entiers sont toujours identiques. La clé ne surveille pas directement les écritures vidéo. Une animation de palette à descripteurs constants demanderait une invalidation supplémentaire.

Rust 1.100.1 optimisé sur PC, 101 lots de 32 appels par référence, premier lot écarté. La médiane de la vérification de clé se situe entre 0,39 et 0,44 µs. Celle de la fabrication complète va de 6,35 à 7,31 µs, sans allocation dynamique. Ces temps utilisent des tableaux déjà décodés. Le transfert Android, la composition de la bordure et le coût sur Thor restent à vérifier séparément.

Les [cinq tests synthétiques](../../crates/sky-nds/src/world/dungeon/decor/tests.rs) couvrent les masques, la stabilité face aux changements de carte, les deux retournements, les couleurs, la capacité et les refus. Après déclaration du module, les exécuter avec `cargo test -p sky-nds --lib --release --locked --offline world::dungeon::decor`. Les comparaisons de maquette restent privées.

---

## TLDR

- Les deux fonds reproduisent exactement la maquette avant mise à l’échelle. Le décor ne révèle aucune case du donjon.
- Le même tampon peut être réutilisé à clé égale sur les trois profils vérifiés. Les autres présentations demandent un repli.
