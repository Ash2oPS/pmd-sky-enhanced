# EXP-0061 · Lire le portrait demandé dans une fenêtre active

**VERIFIED, C2SP révision 0, Windows x86-64, 27 décembre 2026.** Les 353 fenêtres reconnues sur deux parcours donnent 353 demandes cohérentes. Elles couvrent 27 couples de fiche et d’expression. Les 105 autres observations restent sans résultat. La conservation d’une expression absente après repli sur le visage neutre est vérifiée sur des données synthétiques uniquement.

## Identifier la demande

La [table des fenêtres](EXP-0038-windows.md) fournit le numéro, la position, les tuiles et le retournement matériel. Les [structures publiées par pmdsky-debug](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L454-L503) décrivent deux jeux de paramètres dans un contexte de 896 octets. La [routine européenne de soumission](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L7875-L7903) place la demande dans le second. Le [chargement](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L10374-L10408) peut modifier les indicateurs de retournement et autoriser une image neutre en cas d’absence.

**DOCUMENTED et recoupé localement.** Le contexte est au pointeur de la fiche en `+0x0C`. Les décalages du tableau suivant partent de ce contexte.

| Champ | Demande | Rendu | Contrôle |
|---|---|---|---|
| Fiche de l’espèce, entier 16 bits | `+0x18` | `+0x08` | Identique, entre 1 et 1 154, sauf 600. Conserver la forme et la fiche secondaire. |
| Expression, octet | `+0x1A` | `+0x0A` | [Indices 0 à 19](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L712-L738). Valeur neutre 0. Le marqueur d’absence −2 est refusé. |
| Disposition et origine en tuiles | `+0x1B, +0x1C, +0x20` | `+0x0B, +0x0C, +0x10` | Même disposition, inférieure à 32. Les deux origines doivent retrouver le contenu de 40 × 40 pixels. |
| Orientation demandée | `+0x24` | `+0x14` | La variante inversée en `+0x15` et le miroir matériel en `+0x16` s’excluent. Ce dernier doit retrouver les 25 cases de la carte. |
| Autorisation de repli | `+0x27` | `+0x17` | Drapeaux identiques. Ne prouve pas qu’un repli a eu lieu. |

Le [lecteur Rust](../../crates/sky-nds/src/world/dialogue_faces.rs) reçoit une fenêtre validée par `Windows::iter()` et la mémoire du même instant. Il borne le numéro à 20 emplacements, retrouve la routine `0x0202FA00`, contrôle la géométrie, les deux plages de mémoire et leur séparation. Il consulte les 48 premiers octets du contexte. Il exige le numéro de fenêtre en `+0`, [l’état stable 3](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L4065-L4071) en `+4`, les indicateurs `0, 0, 1` en `+0x28` et la palette 3 en `+0x2C`.

La fonction `dialogue_faces::request(ram, window)` renvoie une valeur autonome. `kind` désigne la fiche native. `expression` conserve le choix demandé. `mirrored` indique l’orientation voulue, à appliquer une seule fois si l’image choisie n’est pas déjà inversée. `allow_default` rapporte la permission de repli native. Le lecteur ne lit aucun texte, ne conserve rien entre les images et ne modifie aucun pixel.

## Comparaison des parcours

Les témoins filtrés associent la table, le groupe actif, les en-têtes de contexte et les cartes vidéo du même pas. Un numéro de pas peut correspondre à des scènes différentes selon le trajet. Chaque série a été vérifiée séparément avant agrégation.

| Parcours | Contextes observés | Fenêtres et demandes validées | Retournées | Couples distincts | Refus |
|---|---:|---:|---:|---:|---:|
| Début de partie et dialogues | 181 | 123 | 73 | 18 | 58 |
| Village | 277 | 230 | 81 | 15 | 47 |
| Ensemble | 458 | 353 | 154 | 27 | 105 |

Les témoins couvrent sept fiches, treize expressions, onze positions et trois numéros de fenêtre. La comparaison indépendante des 1 600 indices de chaque contenu valide donne 27 tableaux distincts. Chaque couple conserve exactement son tableau, quelle que soit l’orientation. Au village, 21 occurrences d’une expression ont un pixel transparent d’indice 0 et 1 599 indices entre 49 et 63. Les 332 autres contenus ont exclusivement des indices de 49 à 63. Une exigence d’opacité complète aurait rejeté des portraits légitimes.

Au début de partie, les pas 5 522 et 5 553 réunissent dialogue, liste avancée et portrait. La même fiche passe de l’expression 0 à 1 à position constante. Le changement de contenu est confirmé. Aux pas 24 889, 25 062, 25 151 et 25 601, la nouvelle demande existe déjà, mais les tuiles portent encore un autre contenu. Le contrôle préalable des fenêtres écarte ces quatre cas. Deux relevés sur les 105 refus ont une première tuile concordante. La première case seule ne suffit donc pas.

Un ancien lot, distinct des totaux ci-dessus, conserve neuf en-têtes exploitables. Deux proviennent de dialogues de donjon, aux pas 3 055 et 38 400 de leurs trajets respectifs. Les deux autorisent un repli et demandent déjà l’expression 0. Les zones de mémoire masquées des autres relevés ne sont jamais complétées à partir d’un autre trajet.

## Expression absente et limites

**Vérification synthétique.** Lorsque la demande reste à 11 et le rendu revient à 0, la lecture conserve 11 si les deux états autorisent le repli. Elle refuse le désaccord sans cette permission, une autre expression de rendu ou une autre espèce. L’existence de la ressource et le choix final reviennent au résolveur. Une fenêtre cachée, absente, périmée ou en cours de chargement ne livre aucune identité.

**À mesurer.** Aucun cas réel d’expression manquante n’est établi sur ces trajets. Il reste à comparer les paramètres avant et après le chargement dans un tel cas, y compris si le jeu masque complètement la fenêtre. La variante inversée dédiée est couverte par un test synthétique. Les essais réels portent sur le miroir matériel du moteur A. Ni le chargement d’une image de remplacement ni le résultat physique Android ne sont vérifiés ici.

## Vérification publique

Les [cinq tests dédiés](../../crates/sky-nds/src/world/dialogue_faces/tests.rs) utilisent des données synthétiques. Ils couvrent les 256 valeurs possibles de l’octet d’expression sur quatre fiches limites, les 25 positions de tuile, les bornes de mémoire, les états transitoires, l’orientation et le repli. Les 28 tests combinés des fenêtres et du lecteur passent en compilation normale et optimisée. Le contrôle autonome Clippy passe avec les avertissements en erreur sauf le code inutilisé par le banc isolé. Le formatage passe.

Pour reproduire le contrôle isolé depuis la racine du dépôt, le banc suivant ne demande aucune donnée privée.

```powershell
$modules = '#[path="crates/sky-nds/src/world/windows.rs"] mod windows; #[path="crates/sky-nds/src/world/dialogue_faces.rs"] mod dialogue_faces;'
New-Item -ItemType Directory -Force target/evidence/face-study | Out-Null
$modules | rustc +1.100.1 --edition 2024 -A dead_code -D warnings --test - -o target/evidence/face-study/windows-test.exe
if ($LASTEXITCODE -eq 0) { ./target/evidence/face-study/windows-test.exe }
```

Une fois le module déclaré dans `world.rs`, les commandes du paquet ciblent les cinq tests dédiés.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline world::dialogue_faces
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release world::dialogue_faces
```

Le banc optimisé local mesure neuf séries de 500 000 appels avec entrées et sorties opaques pour l’optimiseur. À mémoire chaude sur l’hôte, les médianes sont 10,55 ns pour le portrait et 2,43 ns pour un dialogue sans portrait. Ce coût exclut la validation des fenêtres, l’accès aux ressources et le rendu.

---

## TLDR

- Le lecteur retrouve l’espèce, l’expression et l’orientation des 353 fenêtres reconnues. Il écarte les transitions douteuses.
- Le choix demandé survit à un repli simulé sur le visage neutre. Un exemple réel d’expression absente reste à confirmer.
