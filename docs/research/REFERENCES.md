# Index des références et méthode d’audit

Consultation le **27 décembre 2026**. L’index oriente vers les fiches par domaine. Celles-ci conservent les liens aux fichiers, révisions et publications inspectés, ainsi que l’étude de pertinence. Les liens externes documentent les observations. Aucune commande de build ordinaire ne les télécharge.

## Lire les qualificatifs

| Mention | Exigence de preuve |
|---|---|
| **VERIFIED** | Lecture d’une structure, du code ou d’une notice à la révision indiquée, ou exécution de l’expérience indiquée. La portée est donnée avec l’observation. |
| **DOCUMENTED** | Documentation d’un constructeur, d’un outil ou annonce de ses auteurs. À confirmer sur les versions locales. |
| **INFERRED** | Conclusion tirée de plusieurs observations explicites, par exemple la variante commerciale du matériel. |
| **HYPOTHESIS** | Proposition accompagnée d’un essai qui peut la réfuter. |
| **UNKNOWN** | L’accès, la couverture ou les données disponibles ne tranchent pas. Une absence dans l’échantillon ne vaut pas preuve d’absence. |

## Chaîne de vérification

Vérifier la révision, les sous-modules et les références réellement choisies par le build. Inspecter le manifeste et les scripts, suivre le chemin d’exécution, puis examiner tests, CI, issues, correctifs et publications qui modifient la conclusion. Croiser avec une seconde source ou une sonde originale. Séparer compatibilité déclarée par l’auteur, accessible dans le code, compilée et exécutée. Les vérifications locales de version se font sans envoyer les données privées.

| Dossier | Entrées et repères | Question à réexaminer |
|---|---|---|
| [Projets comparables](EXISTING_PROJECTS.md) | [pret](https://github.com/pret/pmd-sky/tree/0952645cc9ef21b19945f9c1fd36499704dabd81), [symboles](https://github.com/UsernameFodder/pmdsky-debug/tree/bc253325e1803e543df1049ff6c0f08d24cc901e), [SkyRecompiled](https://github.com/DarthMDev/pmd-sky-recomp/tree/df34307b31fff0e6552ece32b0e395a1ff7460e7), [pmd-space](https://github.com/Asphaltian/pmd-space/tree/b9ba6169e5597e90f33b33b59473a33fdbd63ea3) | Quelle région et quels services sont réellement appelés par la construction examinée ? |
| [Décompilation et modules](DECOMPILATION.md) | Déclarations régionales, pmdsky-debug, Ghidra, unarm, ds-decomp, ds-rom | Existe-t-il une correspondance démontrée par symbole et zone chargée ? |
| [Recompilation](RECOMPILATION.md) | [ndsrecomp](https://github.com/RetroPortingToolKit/ndsrecomp/tree/cc687bb75d53fe9979312de49d58bd73c5887d84), arm-recomp-core, la proposition Android, DSRecomp, MKDSrust et NDSModernRuntime | Que doit fournir l’hôte après la traduction et à quelle sortie s’appliquent les notices ? |
| [Processeurs et mémoire](../architecture/MEMORY.md) | [ARM946E-S](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82), [ARM7TDMI](https://documentation-service.arm.com/static/5f4786a179ff4c392c0ff819), [GBATEK](https://problemkaputt.de/gbatek.htm), [QEMU et échéances](https://www.qemu.org/docs/master/devel/tcg-icount.html) | Distinguer comportement de l’architecture, contexte du micrologiciel et choix propres à un émulateur. |
| [SkyTemple](SKYTEMPLE.md) et [matrice](MOD_COMPATIBILITY.md) | [éditeur](https://skytemple.org/), [sources](https://github.com/SkyTemple), [wiki](https://wiki.skytemple.org/), Files, Rust, ExplorerScript, émulateur SSB, randomizer et patchs | Un changement touche-t-il données, identifiants, scripts, structure, exécution ou persistance ? |
| [Sauvegardes](SAVE_FORMATS.md) | WatermelonDS 5545a758, son composant Android 5462f4ec, melonDS 068ef390, RetroArch 9038970b, melonDS DS f394adba, DeSmuME b549f71b et SkyEditor | Retrouver la source des octets, le conteneur et les conditions du cycle de retour. |
| [Android](ANDROID.md) et [Thor](AYN_THOR.md) | [DisplayManager](https://developer.android.com/reference/android/hardware/display/DisplayManager), [Presentation](https://developer.android.com/reference/android/app/Presentation), NDK, AYN, WatermelonDS, melonDS Android 909647ba et Eden DS dbe6b5c6 | Que se passe-t-il au changement de surface, de route ou de tâche ? |
| [Rendu](RENDERING.md) | wgpu 30.0.2 et 31.0.1, Naga, [Vulkan](https://docs.vulkan.org/), ash, SDL3, winit, egui, Slint | Qui possède la fenêtre, quelles opérations peuvent bloquer les deux sorties et quelle est la référence de pixel ? |
| [Accélération](FAST_FORWARD.md) et [rejeux](../architecture/REPLAYS.md) | Vidéo DS, choix de régulation des émulateurs, exemples de rejeu et d’audio | Quelle étape est effectivement accélérée et comment vérifier le retour à vitesse normale ? |
| [Succès hors ligne](../architecture/ACHIEVEMENTS.md) | rcheevos 5af87f64, RetroArch, WatermelonDS, melonDS DS et SuperTuxKart edc2278e | Quel événement déclenche l’attribution et comment prouver le dénominateur sans service ? |
| [Rust](RUST_FEASIBILITY.md), [outillage](RUST_TOOLCHAIN.md) et [46 candidats](DEPENDENCIES.md) | [Rust](https://doc.rust-lang.org/), [crates.io](https://crates.io/), [docs.rs](https://docs.rs/), [rust-mobile](https://github.com/rust-mobile), [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) | La version liée correspond-elle à celle étudiée et quels coûts restent à isoler ? |
| [Profilage](OPTIMIZATION.md) | [Perfetto](https://perfetto.dev/), Simpleperf, AGI, APA, [RenderDoc](https://renderdoc.org/), [Tracy](https://github.com/wolfpld/tracy), Criterion, flamegraph, dhat, ADPF et Frame Pacing | Les mesures portent-elles sur l’encodage CPU, le travail GPU, le compositeur, la dalle ou l’énergie ? |
| [Provenance](LICENSES.md) | Notices par composant, licences déclarées, [OSV](https://google.github.io/osv.dev/data/) et [RustSec](https://rustsec.org/) | Quelles obligations, versions, alertes et notices concernent le paquet réellement assemblé ? |

## Limites d’accès

L’inspection a utilisé les pages, les arbres et fichiers publics ciblés ainsi que les références Git distantes, sans copie de travail, fork ou sous-module de projet tiers. Les branches, le contenu de certains sites et les documentations non versionnées peuvent changer. Le lecteur web n’a pas toujours servi les révisions brutes. Quand elles étaient accessibles par un autre chemin public, la lecture a utilisé le fichier de la révision exacte via HTTP, notamment [le suivi des trames AOSP](../experiments/EXP-0004-thor.md). Les notices de révision ont priorité sur les généralités du dépôt.

Aucun test distant, workflow d’intégration tiers ou jeu tiers n’a été exécuté pour valider son comportement. Aucune campagne sur une DS de référence, un second Android, une sauvegarde externe ou un hack non fourni. L’inspection des sources et les expériences locales ont des portées différentes. Refaire la lecture des dépendances critiques avant changement de version ou de distribution.

---

## TLDR

- Chaque famille a une fiche de sources et une question de vérification.
- Une révision consultée établit ce qui est présent dans le code, sans garantir le fonctionnement d’un parcours.
- Les contrôles physiques et leurs limites se trouvent dans [les expériences locales](../experiments/).
