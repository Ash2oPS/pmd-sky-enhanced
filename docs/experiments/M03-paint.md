# Préparation du rendu Windows et barre de raccourcis

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les trois dispositions du [lecteur](../../apps/desktop-player/src/painter.rs) concordent avec les maquettes validées sur toute la surface du jeu. La comparaison porte sur les tampons clients, avant copie vers la fenêtre.

## Géométrie et coût

Le calcul des [zones de commande](../../crates/sky-core/src/input.rs) et la copie des images emploient la même disposition. La zone utile exclut les 28 pixels de la barre inférieure. Le facteur entier évite l'interpolation. La première vue du moteur correspond au panneau haut. L'inversion permute les deux destinations et préserve les images sources. Les marges sont effacées à chaque changement de disposition.

Le [banc Windows](../../apps/desktop-player/src/painter/tests.rs) a repris les captures natives privées de [GFX-004](M03-video.md). Comparaison côte à côte, maquette à gauche et rendu du tampon à droite, dimensions identiques sans rééchantillonnage. Les temps moyens d'un passage release de 120 copies par cas excluent la création du tampon, GDI, la simulation et la présentation.

| Disposition | Trame | Client | Pixels de jeu différents | Copie moyenne |
|---|---:|---|---:|---:|
| Paysage | 1 180 | 1 024 × 412 | 0 sur 393 216 | 103 µs |
| Verticale | 1 302 | 256 × 412 | 0 sur 98 304 | 9 µs |
| Inversée | 1 268 | 512 × 220 | 0 sur 98 304 | 8 µs |

Les écarts se limitent aux glyphes de la barre. L'anticrénelage et les espacements de GDI diffèrent de ceux du navigateur. Les bords visibles de chaque groupe de texte diffèrent d'au plus un pixel. Au total, 1 594 pixels de barre diffèrent en paysage et en vue inversée, 614 en vue verticale. Les raccourcis sont complets à partir de 400 pixels de largeur. La version v0.1.0, issue du paquet compilé, est alignée à droite dans les trois cas.

## Frontière Windows

Le [dessin GDI](../../apps/desktop-player/src/painter/footer.rs) crée la barre à la construction du tampon. Le contexte mémoire, les deux polices Segoe UI et la section bitmap vivent sur le fil appelant. La section de 32 bits par point est initialisée avant sélection. [GdiFlush avant lecture](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-createdibsection) synchronise les écritures. La copie rejoint le tampon Rust en alpha opaque. Le contexte est libéré avant les objets sélectionnés, y compris en sortie anticipée.

Le tampon réutilisable est borné à 128 Mio. Aucun appel GDI ni allocation dans la copie ordinaire d'une trame. Les contrôles synthétiques parcourent chaque point client utile dans plusieurs tailles, avec marges impaires, ordre inversé et vue simple. Les entrées invalides préservent la dernière image et la barre. Un changement de disposition ne réalloue pas le tampon.

## Rejouer

Deux tests synthétiques et un test privé passent en debug et release. Préparer les variables locales du dossier des trois BMP et d'un dossier privé vide pour les résultats. Le test privé refuse d'écraser une sortie existante.

```powershell
cargo test --locked --offline -p sky-desktop --lib painter::
$env:SKY_PAINT_FRAMES = $frames
$env:SKY_PAINT_DIR = $output
cargo test --release --locked --offline -p sky-desktop --lib painter:: -- --include-ignored --nocapture --test-threads=1
```

Le banc ne crée aucune fenêtre visible. La netteté après mise à l'échelle système, la réactivité des commandes réelles, les transitions et la cadence présentée restent des contrôles de l'hôte. Android est hors du périmètre de cet adaptateur.

---

## TLDR

- Les 589 824 pixels de jeu comparés sont identiques aux maquettes.
- Les légers écarts typographiques de la barre sont limités au rendu des glyphes.
