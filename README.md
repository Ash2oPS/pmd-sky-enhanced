# Explorers of Sky — Enhanced Edition

Fondations indépendantes en Rust pour l’édition européenne personnelle, sur Windows et Android ARM64. La cible prioritaire est l’AYN Thor Base.

**État du 27 décembre 2026 · Laboratoire technique.** Le programme européen atteint sa première lecture de contrôle ARM9 dans une sonde sur PC. Les deux écrans de la Thor ont présenté une mire et son stockage privé a été testé. Aucun menu ni donjon ne se lance encore. L’APK ne contient ni ROM ni ressources de jeu.

[Rapport de fondation](docs/FOUNDATION_REPORT.md) · [État actuel](docs/PROJECT_STATUS.md) · [Feuille de route](ROADMAP.md) · [Prochaines tâches](TODO.md)

## Essayer sur un poste préparé

Depuis la racine dans PowerShell 7, après installation des [prérequis](docs/BUILD.md).

```powershell
cargo xtask setup
cargo xtask doctor
cargo xtask run
cargo xtask validate
cargo xtask next
```

Le premier parcours exécutable rejoue sept simulations synthétiques. Aucun fichier de jeu n’est nécessaire. `cargo xtask build-desktop` produit les outils Windows. Avec les [outils Android](docs/BUILD.md#laboratoire-arm64), `cargo xtask build-android` produit `target/android/sky-lab.apk`. Le laboratoire sans icône se pilote uniquement par [commandes de diagnostic](docs/TESTING.md#thor-physique).

## Repères

| Question | Où regarder |
|---|---|
| Quelle partie du jeu veut-on préserver ? | [Vision](docs/PROJECT_VISION.md), [exigences](docs/REQUIREMENTS.md), [exclusions](docs/NON_GOALS.md) |
| Quels choix sont acquis ou encore ouverts ? | [Architecture](docs/ARCHITECTURE.md), [matrice et décisions](docs/TECHNICAL_DECISIONS.md), [risques](docs/RISKS.md) |
| Qu’a-t-on vérifié ailleurs et ici ? | [Écosystème](docs/research/ECOSYSTEM.md), [sources](docs/research/REFERENCES.md), [21 expériences](docs/performance/BENCHMARKS.md), [limites](docs/KNOWN_LIMITATIONS.md) |
| Comment tester et mesurer ? | [Tests](docs/TESTING.md), [performance](docs/PERFORMANCE.md), [commandes de développement](docs/DEVELOPMENT.md) |
| Comment reprendre ? | [AGENTS](AGENTS.md), [registre des tâches](docs/planning/BACKLOG.md), [journal](CHANGELOG.md), [glossaire](docs/GLOSSARY.md) |

## Confidentialité et provenance

Les données personnelles et sorties dérivées restent locales. Les expériences s’appuient sur des données synthétiques, sauf lectures choisies sur PC. Ne pas ajouter d’image de jeu, sauvegarde, clé, trace brute ou capture au dépôt. Le projet est local et non publié. Voir [provenance et licences](docs/research/LICENSES.md).

---

## TLDR

- Pour exécuter le témoin sur PC, lancer `cargo xtask run`. Pour la suite du travail, lancer `cargo xtask next`.
- Le premier parcours jouable sur Thor est l’objectif de M06. Le paquet actuel sert aux mesures.
