# ADR-0001 · Écrire le cœur et les outils en Rust stable

**Accepted · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Le même état doit se comporter de façon observable sur x64 Windows et ARM64 Android. La propriété de la mémoire, les erreurs, le débogage et le temps de construction comptent sur plusieurs années de sessions indépendantes. Cette décision porte sur le code maîtrisé par le projet. Le système Android et le pilote graphique conservent leurs propres langages.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Rust stable pour le cœur et les outils | États et erreurs typés, emprunts vérifiés, tests communs | Temps de compilation et adaptation des bibliothèques natives |
| Services ou sortie générée en C | Écosystème NDK et ABI éprouvés | Un second modèle de propriété exige des tests de disposition et des contrôles de pointeurs |
| Tout l’hôte en Rust, y compris les écrans Android | Moins de langages dans les sources applicatives | Le cycle de vie, les objets Java et les fenêtres nécessitent encore un pont |

## Décision et justification

Retenir Rust stable et Cargo. Lier uniquement les adaptateurs nécessaires. Autoriser Java pour les écrans et le cycle Android. Maintenir le C synthétique dans les essais comparatifs. Les objets des deux générateurs ont la même taille de code sur le corpus ARM64, leur débit par lot est proche. Ces observations suffisent pour choisir le point de départ.

## Conséquences et risques

Refuser `unsafe` dans le cœur et les outils ordinaires. Dans les deux adaptateurs actuels, expliquer chaque invariant de représentation, de durée, d’exclusivité, d’erreur et de fil. Aucune panique au travers d’une ABI. Erreurs récupérables par valeurs typées. Édition 2024, chaîne et verrou suivis, aucune chaîne nocturne requise.

Des dépendances transitives et le pilote contiennent du code natif. Interdire les pointeurs invités comme adresses hôtes, vérifier l’édition de liens et les changements de dépendances. Une compilation réussie ne valide aucune règle du jeu.

## Réévaluation

Si une charge représentative sort du budget après profilage ou si les temps de construction empêchent les itérations, comparer le découpage, les objets et le C avec les mêmes traces. Soumettre toute extension de la frontière native à une revue de ses tests d’échec.

## Sources et expériences

[Rust sur Android](https://doc.rust-lang.org/rustc/platform-support/android.html), [analyse des quatre voies](../research/RUST_FEASIBILITY.md), [contrats FFI](../architecture/FFI.md).

[EXP-0002](../experiments/EXP-0002-execution.md) · [EXP-0004](../experiments/EXP-0004-thor.md) · [EXP-0008](../experiments/EXP-0008-scale.md) · [EXP-0012](../experiments/EXP-0012-profiles.md)
