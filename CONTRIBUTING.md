# Contribuer

Consulter les [prérequis](docs/BUILD.md) et le [guide de développement](docs/DEVELOPMENT.md). Les tests de base se lancent sans cartouche, appareil ni sauvegarde personnelle.

## Signaler un problème

Indiquer la version affichée, Windows ou Android, l’écran et les commandes utilisées, le résultat attendu et le résultat obtenu. Pour une perte de sauvegarde suspectée, cesser les écritures et conserver les fichiers localement. Pour une faille, suivre le [canal privé](SECURITY.md).

## Proposer une modification

Décrire l’effet pour le joueur et les essais effectués. Utiliser des données synthétiques, du code indépendant et des sources dont la provenance est claire. Ne jamais joindre de ROM, extrait, ressource du jeu, sauvegarde, secret, capture de jeu ou trace brute, y compris dans une issue.

```powershell
cargo xtask docs
cargo xtask plan
cargo xtask test --release
```

Laisser le numéro du lecteur inchangé. La [publication](docs/RELEASES.md) est une opération distincte.
