# Provenance, licences et vérification des paquets

## Visuels fournis, 30 décembre 2026

Le [lecteur du pack](../experiments/GFX-026-visuels.md) accepte un fichier local ou une adresse fournie explicitement. Les crédits intégraux restent dans les deux rapports privés avec leurs empreintes. L’index visible ne remplace pas ces rapports. Aucun contenu graphique du dépôt distant n’est embarqué dans les exécutables.

Le client [ureq 3.6.1](https://docs.rs/ureq/3.6.1/ureq/) utilise [rustls](https://docs.rs/rustls/0.23.49/rustls/) avec le fournisseur AWS-LC. Les objets NASM précompilés proviennent du même paquet vérifié pour [MSVC x64](https://aws.github.io/aws-lc-rs/requirements/windows). Le certificat éphémère des essais HTTPS est produit par [rcgen](https://docs.rs/rcgen/0.14.12/rcgen/), uniquement en test.

Après lecture des notices des versions verrouillées, [le contrôle](../../tools/deny.toml) autorise spécifiquement BSD-3-Clause pour [aws-lc-sys 0.48.0](https://docs.rs/crate/aws-lc-sys/0.48.0/source/LICENSE) et [subtle 2.6.1](https://docs.rs/crate/subtle/2.6.1/source/LICENSE). Conserver les avis et les conditions correspondantes lors d’une distribution. Pour [webpki-roots 1.0.12](https://docs.rs/crate/webpki-roots/1.0.12/source/LICENSE), fournir la [CDLA-Permissive-2.0](https://cdla.dev/permissive-2-0/) avec les données partagées. Ces décisions sont limitées aux trois versions et ne valent pas autorisation de diffuser un jeu.

Le contrôle local OSV examine 3 388 avis et 206 paquets externes sans correspondance. Cargo-deny 0.22.3 passe les licences et les sources. Sept avertissements signalent des dépendances présentes en plusieurs versions. La couverture des outils reste celle du relevé ci-dessous.

## Relevé initial

**Revue du 27 décembre 2026.** Le dépôt est un développement indépendant non publié. Aucun choix de licence publique pour ses propres sources n’a été effectué. Les champs `publish = false` empêchent la publication ordinaire de ces paquets Cargo. Ils ne constituent pas une licence. Les [conseils GitHub](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository) et les [identifiants SPDX](https://spdx.org/licenses/) permettent de repérer les notices à étudier avant toute redistribution. Ce registre décrit les vérifications techniques réalisées. Une diffusion demanderait une analyse spécifique des droits et des conditions effectives.

## PMD Sprite Repository

Le 29 décembre 2026, le responsable du projet a déclaré disposer des autorisations nécessaires pour récupérer sur [PMD Sprite Repository](https://sprites.pmdcollab.org/) et intégrer au jeu les sprites, portraits et animations des [quinze formes](../features/FAMILLES.md) des familles de Brindibou, Feunnec, Grenousse, Rocabot et Zorua.

Cette déclaration concerne leur utilisation dans ce projet. Aucun justificatif n'a été examiné et les conditions de redistribution restent à préciser. Lors de [l'import local](../experiments/GFX-020-equipe.md), conserver les crédits par forme et par ressource avec les fichiers privés correspondants.

## Frontières de provenance

| Origine | Observation vérifiée ou documentée | Traitement dans ce dépôt |
|---|---|---|
| Code original | Modules, scénarios arithmétiques, générateurs de témoins et scripts locaux écrits pour ce projet. Aucun sous-module ni dépôt de base importé. | Versionner les sources et tests. Réviser chaque nouvelle dépendance. Préserver la provenance des contributions futures. |
| Cartouche EU fournie | Contrôlée en lecture seule sur le PC. Données de jeu, langue, sons et graphismes non apportés par les outils publics. | Garder l’original, les extraits, l’empreinte privée, les sorties de génération dépendantes du jeu, traces et références visuelles hors Git, hors paquet générique et hors service externe. |
| Sauvegardes, mods et profils réels | Aucune sauvegarde de joueur ni image modifiée n’a été nécessaire aux expériences. | Travailler sur copies autorisées, isoler les profils. Aucun droit de redistribution présumé. |
| Documentation publique, projets et émulateurs | Lecture ciblée des sources, configurations, scripts, historiques et notices aux révisions indiquées dans [l’audit](EXISTING_PROJECTS.md). | Garder les références et conclusions. Aucune reprise de code, traduction mécanique, ressource ou exécution d’un runtime spécialisé. |
| Bibliothèques généralistes | Les dépendances résolues viennent de crates.io ou des dix paquets locaux. Le SDK, le NDK, le JDK, les outils de build et les pilotes relèvent d’un inventaire distinct. | Garder [Cargo.lock](../../Cargo.lock), inspecter les licences par version et conserver les notices nécessaires hors du code de jeu. |
| Génération synthétique | [build.rs](../../experiments/exec-probe/build.rs) génère des cas originaux dans `OUT_DIR`. La chaîne de construction de l’application ne lance pas cette expérience. | Sources de test suivies, produits ignorés. Toute future génération locale depuis une image sera séparée du graphe de build ordinaire. |

## Risques qui changent une décision

**VERIFIED, déclarations des projets.** Les périmètres varient à l’intérieur d’une même chaîne.

- [SkyRecompiled](https://github.com/DarthMDev/pmd-sky-recomp/tree/df34307b31fff0e6552ece32b0e395a1ff7460e7) présente la GPLv3 et des notices de provenance. Son [script](https://github.com/DarthMDev/pmd-sky-recomp/blob/df34307b31fff0e6552ece32b0e395a1ff7460e7/scripts/setup_third_party.sh) fixe une révision précise des composants. Les dépendances requises par le code produit doivent être étudiées avec le générateur. Aucune de ces sorties ne se trouve dans le projet.
- La [notice de ndsrecomp à la révision utilisée](https://github.com/RetroPortingToolKit/ndsrecomp/blob/88113ded044a0c2858d579ec89c73bac5aa20d65/THIRD_PARTY_ATTRIBUTION.md#L45-L53) inclut les banques générées dans le périmètre que le projet rattache à PolyForm Noncommercial. La [racine ultérieure](https://github.com/RetroPortingToolKit/ndsrecomp/blob/cc687bb75d53fe9979312de49d58bd73c5887d84/LICENSE#L7-L34) distingue aussi des sources MIT et la liaison à des éléments issus de melonDS sous GPL. La [notice MIT du cœur ARM](https://github.com/mstan/arm-recomp-core/blob/dfce4f946f2e6e07151eab24920b3f789a46ae3b/LICENSE-SCOPE.md) concerne son propre périmètre. Une licence globale inférée du nom du projet ne suffit pas.
- Les symboles de [pmdsky-debug](https://github.com/UsernameFodder/pmdsky-debug/tree/bc253325e1803e543df1049ff6c0f08d24cc901e) et les données de décompilation servent à vérifier des hypothèses. La licence générale de pret/pmd-sky reste **UNKNOWN** dans l’inspection. Aucune base de symboles tierce n’est incorporée. Voir la [comparaison régionale](DECOMPILATION.md).
- Les notices de [SkyTemple et de ses composants](SKYTEMPLE.md) et des [émulateurs](SAVE_FORMATS.md) sont examinées séparément. Un fichier distribué par un tiers, un paquet Python exécutable et une description de format n’ont pas la même provenance. L’outil de profils ne lance aucun installateur ou patch exécutable.

## Graphe effectivement audité

**VERIFIED.** `cargo metadata --offline --locked --format-version 1` dénombre 157 paquets dont 147 versions externes. Le graphe normal de `android-lab` pour ARM64 comporte 103 couples nom/version distincts, paquets locaux inclus, après ajout du test de stockage. Ce nombre inclut les dépendances transitives de compilation figurant sur ce parcours. L’édition de liens et l’élimination de code mort peuvent modifier le contenu final. L’outil d’audit des licences n’inventorie ni les objets fournis par le système ni toutes les notices de code natif lié.

| Vérification | Résultat et interprétation |
|---|---|
| [cargo-deny](https://embarkstudios.github.io/cargo-deny/) 0.22.3 avec [politique locale](../../tools/deny.toml) | Aucun échec de licence, source ou interdiction. Alternatives acceptées MIT, Apache-2.0, ISC, Unicode-3.0 et Zlib. Les modules privés locaux sont exclus du choix de licence. Relire les combinaisons `AND` et les choix `OR` dans le verrou et les notices de licence de chaque paquet. |
| Doublons | Six avertissements pour hashbrown, syn, thiserror, thiserror-impl, windows-link et windows-sys. Le graphe complet révèle aussi jni-sys 0.3.1 et 0.4.1 via l’adaptateur de compatibilité. Ne pas imposer une version unique au prix d’une interface binaire incompatible. |
| [OSV](https://google.github.io/osv.dev/data/) et [RustSec](https://rustsec.org/) | Archive publique crates.io récupérée à 10 h 24 UTC, 3 366 enregistrements, 101 entrées affectées à des noms du graphe, aucune correspondance de version détectée sur les 147 versions externes. SHA-256 de la **base publique** `29c7227de3a137f46ff7c30c778e337ee50fa648abc3b7a6952ee7f1b9f7d831`. |
| Portée | La comparaison locale cherche des versions exactes ou des intervalles SEMVER et échoue sur un intervalle applicable non compris. Aucun envoi de la liste des paquets. Ni audit de sécurité complet, ni garantie contre un défaut inconnu, une base périmée ou un avis concernant un outil externe. |

## Reproduire sur le poste

PowerShell 7.3 ou ultérieur. Les deux premières commandes sont à lancer une fois ou pour rafraîchir les outils et les données. Le téléchargement de la base porte sur une archive publique. Conserver en privé les rapports bruts dont les chemins absolus dépendent du poste.

```powershell
cargo install cargo-deny --version 0.22.3 --locked --root ./target/local-tools
./tools/advisories.ps1 -Refresh
./tools/advisories.ps1 -SelfTest
./tools/advisories.ps1
./target/local-tools/bin/cargo-deny.exe --frozen --config tools/deny.toml check -s --hide-inclusion-graph licenses sources bans
cargo tree --locked --workspace --target all --duplicates
cargo tree --locked -p android-lab --target aarch64-linux-android -e normal
cargo tree --locked --workspace --target all -e build
cargo xtask docs
```

Pour une nouvelle version, contrôler le diff des manifestes et du verrou, le dépôt et l’activité de chaque ajout, les scripts de compilation, dépendances conditionnelles, fonctionnalités par défaut et notices embarquées. Refaire les essais de non-régression. Avant livraison, établir l’inventaire par paquet et objet effectivement distribué, les obligations de notice et les éventuelles conditions sur le code produit. Soumettre séparément le choix de licence du dépôt et toute diffusion externe.

---

## TLDR

- Le dépôt et ses témoins sont indépendants des ports existants. La cartouche reste locale.
- Les contrôles du verrou n’ont donné aucune erreur et ont signalé six familles en double.
- Le périmètre d’une future diffusion reste à examiner sur le paquet réellement distribué.
