# Explorers of Sky — Enhanced Edition

Lecteur expérimental indépendant pour **Windows x64** et **Android ARM64**, conçu en priorité pour l’AYN Thor. Il utilise votre propre exemplaire européen de Pokémon Donjon Mystère – Explorateurs du Ciel. **Aucune ROM ni ressource du jeu n’est fournie.** Ce projet non officiel n’est affilié ni à Nintendo ni à The Pokémon Company.

Le début de l’aventure et les premiers donjons ont été testés sur PC. La campagne entière et le comportement sur console restent à vérifier. Conservez une copie de vos sauvegardes.

**[Téléchargements et nouveautés](https://github.com/Ash2oPS/pmd-sky-enhanced/releases)** · [Compilation](docs/BUILD.md) · [Contribuer](CONTRIBUTING.md) · [Signaler une faille](SECURITY.md)

## Installation et mises à jour

Les fichiers de téléchargement apparaîtront à la première publication. En attendant, voir la compilation depuis les sources.

- **Windows** — placer `sky-desktop.exe` dans un dossier accessible en écriture. À côté, créer `private` avec votre `game.nds` et `game.sha256` contenant uniquement son empreinte SHA-256 vérifiée de 64 caractères.
- **Android** — installer `sky-player.apk` puis sélectionner la cartouche européenne décompressée à la première ouverture. Conserver l’application existante lors des mises à jour.

Sur l’écran des sauvegardes, **START → Options → Mise à jour** affiche les nouveautés. Le lecteur consulte GitHub en arrière-plan. Le jeu reste accessible hors ligne. [Fonctionnement et confidentialité](docs/RELEASES.md).

[Rapport de fondation](docs/FOUNDATION_REPORT.md) · [État actuel](docs/PROJECT_STATUS.md) · [Feuille de route](ROADMAP.md) · [Prochaines tâches](TODO.md)

## Jouer sur Windows

Avec la source locale autorisée et son empreinte dans le dossier privé, ouvrir `target/release/sky-desktop.exe` dans le dépôt. La fenêtre regroupe les deux écrans. Les sauvegardes du lecteur restent dans `private/desktop`. Pour reconstruire le programme, voir [la préparation](docs/BUILD.md).

## Installer des visuels en jeu

Ouvrir **Options Enhanced** avec **L3 + R3** ou **F1** sur Windows, puis **Visuels Pokémon**. **Ouvrir PMD Collab** affiche le dépôt dans le navigateur. Après téléchargement, **Installer le ZIP** permet de choisir l’archive complète sur l’appareil. Le jeu convertit et active les catégories compatibles. **B** laisse l’installation continuer en arrière-plan. Le [guide de l’import ZIP](docs/experiments/GFX-028-zip.md) décrit les limites et les cas de refus. **X → Autre pack** conserve l’accès aux fichiers `.skypack` et `.skysource`.

- **Portraits** propose **Origine**, **Compléter** pour ajouter uniquement les expressions manquantes et **Pack** pour privilégier les dessins installés.
- **Sprites** propose **Origine** ou **Pack**, indépendamment des portraits.
- **Crédits des artistes** affiche les noms publics des auteurs des portraits et des animations installés. Utiliser les flèches pour changer de page et **B** pour revenir. La [préparation des crédits](docs/experiments/GFX-027-credits.md) utilise l’annuaire fourni avec les dessins.
- Confirmer avec **A** ou **Entrée**. Les deux réglages restent indépendants des sauvegardes. Remettre les deux sur **Origine** pour désactiver le pack sans le supprimer.

Le [guide du pack](docs/experiments/GFX-026-visuels.md) décrit les sources, la préparation hors ligne, les mises à jour et les limites du rendu.

## Choisir le rythme des donjons

Cliquer sur les deux sticks **L3 + R3**. Sous Windows, **F1** ou un clic sur **Options** ouvre aussi le panneau. Sélectionner **Rythme en donjon**, choisir **Temps réel** avec gauche ou droite et valider avec **A** ou **Entrée**. **B** ou **Échap** annule. Le lecteur mémorise le choix indépendamment des parties. Revenir au même réglage pour retrouver **Tour par tour**, le mode par défaut.

- Les alliés et les ennemis peuvent agir même si le meneur reste immobile. Les déplacements suivent les huit directions de la grille. **A** attaque. Attendre la récupération avant de frapper à nouveau.
- Une lueur orange annonce certaines attaques puissantes. Pour une frappe en ligne, quitter la trajectoire avant l’impact. Une attaque de salle peut encore toucher après un pas de côté.
- Maintenir **R2** sur Thor, **RT** ou **Maj** sous Windows, pour choisir une capacité en pause. Utiliser **A, B, X, Y** ou les touches **1 à 4**. Relâcher sans choisir annule. La direction reste celle du meneur.
- Le sac, la carte détaillée et les décisions suspendent les délais. Une action engagée termine son animation. L’attente immobile ne soigne pas le meneur. **B + A** permet encore de se reposer et vide progressivement l’Estomac.

Le [contrôle en jeu](docs/experiments/QOL-005-temps-reel.md) détaille les essais sur PC et les limites sur Thor.

## Sauvegardes sur Windows et Android

Au lancement, la dernière partie jouée est sélectionnée. Haut et bas changent de ligne. Gauche et droite changent de page. Au toucher, choisir une ligne puis valider en bas de l’écran. Les portraits montrent jusqu’à quatre membres de l’équipe au moment de la sauvegarde. Après une demi-seconde, ceux qui disposent d’un sourire changent d’expression.

Chaque partie garde sa propre [sauvegarde automatique](docs/experiments/SLOT-006-auto.md). Elle se fait à l’arrivée sur un étage ou une carte jouable, une fois les scènes terminées. Attendre **Sauvegardé** avant de quitter. Une auto peut être rechargée plusieurs fois. Sauvegarder manuellement dans le jeu écrit toujours dans la partie ouverte.

| Dans le sélecteur | Effet |
|---|---|
| A ou Entrée | Reprendre directement la dernière manuelle ou l’unique sauvegarde. Quand l’auto est plus récente, choisir **Automatique** ou **Manuelle** puis valider |
| Y | Commencer une nouvelle partie indépendante. Elle apparaît dans la liste à la première sauvegarde |
| X | Renommer la fiche, dupliquer une partie, consulter la version précédente ou accéder aux archives |
| R sur un seul écran | Consulter la fiche, puis le profil |
| B ou Échap | Revenir ou quitter le sélecteur |

Une commande pendant le démarrage rend la main au menu d’origine. Pour revenir à la liste, attendre le menu principal du jeu puis utiliser Retour sur Android ou Échap sur Windows. La commande volontaire **Repos → Interrompre** reste à usage unique. L’[historique](docs/architecture/SAVE_SLOTS.md) permet de retrouver une sauvegarde normale dans une autre partie. L’archivage se défait sous **X → Archives**.

## Commandes Windows en jeu

| Action | Commande |
|---|---|
| Valider, revenir | Entrée, Échap |
| Se déplacer | Flèches ou manette XInput |
| Toucher l’écran inférieur | Clic gauche ou glisser |
| Régler les visuels et le rythme des donjons | L3 + R3, F1 ou clic sur Options |
| Choisir une capacité | RT et un bouton de façade ou Maj et une touche de 1 à 4 |
| Alterner paysage, vertical et deux fenêtres | F2 |
| Inverser les vues | F3 |
| Fermer le jeu | Fermer la fenêtre principale après la fin des écritures |

## Essai Android sur la Thor

[Sky Player](docs/experiments/M06-preview.md) conserve les parties de la précédente Preview. Pour une première installation, sélectionner le fichier européen `.nds` décompressé de 128 Mio. La copie et sa vérification ont lieu sur l’appareil. B annule avant publication. Au démarrage suivant, la cartouche privée est vérifiée sans redemander le fichier.

## Vérifier le laboratoire sur un poste préparé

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

Les données personnelles et sorties dérivées restent locales. Les expériences s’appuient sur des données synthétiques, sauf lectures choisies sur PC. Ne pas ajouter d’image de jeu, sauvegarde, clé, trace brute ou capture au dépôt. Le dépôt public contient les sources du lecteur. Voir [provenance et licences](docs/research/LICENSES.md).

---

## TLDR

- Pour exécuter le témoin sur PC, lancer `cargo xtask run`. Pour la suite du travail, lancer `cargo xtask next`.
- Le lecteur Windows utilise la ROM locale et un slot séparé du laboratoire Android.
