# Registre de travail

<!-- Generated from docs/planning/backlog.json by cargo xtask plan --write. -->

Ce document est produit à partir de [backlog.json](backlog.json), source de vérité modifiable. Utiliser `cargo xtask next` pour la sélection et `cargo xtask next ID` pour la fiche complète. Les totaux reflètent un nombre de tâches de tailles différentes. Ils ne mesurent pas la fraction du jeu achevée.

## Répartition

| Priorité | BACKLOG | READY | IN_PROGRESS | BLOCKED | REVIEW | DONE | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| P0 | 24 | 0 | 0 | 1 | 0 | 43 | 68 |
| P1 | 40 | 0 | 0 | 6 | 4 | 34 | 84 |
| P2 | 17 | 0 | 0 | 1 | 0 | 10 | 28 |
| P3 | 1 | 0 | 0 | 0 | 0 | 0 | 1 |
| Total | 82 | 0 | 0 | 8 | 4 | 87 | 181 |

## Progression

| Jalon | Terminées | Prêtes | Bloquées explicitement | Total | Sortie attendue |
|---|---:|---:|---:|---:|---|
| M00 · Fondation vérifiable | 46 | 0 | 3 | 50 | L’audit, les expériences bornées, les outils et la reprise autonome sont vérifiés dans le dépôt. |
| M01 · Référence et bus européen | 16 | 0 | 1 | 17 | Les deux processeurs, les accès et les échéances ont un contrat testable avec première divergence localisée. |
| M02 · Démarrage reproductible | 8 | 0 | 0 | 8 | Le démarrage local EU rejoint une boucle vidéo sans attente factice, avec trace comparable sur PC. |
| M03 · Menu d’origine sur PC | 6 | 0 | 1 | 7 | Le menu répond en français, les deux images et les commandes concordent avec la référence. |
| M04 · Nouvelle partie et sauvegarde native | 1 | 0 | 0 | 6 | Une nouvelle partie atteint la première sauvegarde normale et la recharge sur PC. |
| M05 · Premier donjon fidèle | 3 | 0 | 0 | 10 | Un étage, un combat, un changement d’étage et une sortie réussissent depuis la même origine privée. |
| M06 · Version jouable de test sur Thor | 0 | 0 | 1 | 8 | Un APK hors ligne réalise le même parcours jouable sur Thor, avec commandes, deux sorties, suspension et reprise. |
| M07 · Transport, historique et slots | 5 | 0 | 1 | 12 | Le cycle réel WatermelonDS est démontré sur copies, avec profil valide et restauration après panne. |
| M08 · Fidélité étendue et accélération | 0 | 0 | 0 | 8 | La voie d’exécution choisie atteint les parcours étendus. Les vitesses qualifiées retrouvent les mêmes états. |
| M09 · Profils SkyTemple et contenu | 0 | 0 | 0 | 8 | Chaque classe de modification testée possède un verdict par version et un repli explicite. |
| M10 · Présentation et interfaces | 0 | 0 | 1 | 15 | La composition fidèle reste disponible, les vues approuvées et les effets activables tiennent les budgets. |
| M11 · Confort, suivi et règles | 2 | 0 | 0 | 15 | Les aides, la progression hors ligne et les règles qualifiées sont isolées par slot et désactivables. |
| M12 · Campagne complète et endurance | 0 | 0 | 0 | 9 | Histoire, contenu secondaire, fin de jeu, reprise, incidents et consommation sont qualifiés sur les configurations annoncées. |
| M13 · APK stable local | 0 | 0 | 0 | 5 | Le paquet hors ligne signé, ses migrations, les preuves et les notices passent une réinstallation et une mise à jour sur appareils de test. |
| M14 · Maintenance et versions suivantes | 0 | 0 | 0 | 3 | Chaque cycle réexamine les risques, versions, compatibilités et coûts, avec un retour sûr à la version retenue. |

## Traçabilité du cahier des charges

Les exigences sont détaillées dans [REQUIREMENTS](../REQUIREMENTS.md). Les liens couvrent les travaux antérieurs et futurs.

| Section | Tâches |
|---|---|
| §1 | [RES-001](#res-001), [DOC-001](#doc-001), [DOC-002](#doc-002) |
| §2 | [RES-001](#res-001), [ROM-001](#rom-001), [MEM-001](#mem-001), [EXEC-002](#exec-002), [THOR-001](#thor-001), [EXEC-004](#exec-004), [MEM-002](#mem-002), [ROM-002](#rom-002), [EXEC-005](#exec-005), [EXEC-006](#exec-006), [CORE-002](#core-002), [MEM-005](#mem-005), [CORE-003](#core-003), [MEM-006](#mem-006), [ROM-004](#rom-004), [SIM-003](#sim-003), [ROM-005](#rom-005), [GAME-001](#game-001) |
| §3 | [RES-001](#res-001), [DOC-001](#doc-001), [ROM-004](#rom-004), [SIM-003](#sim-003), [GFX-004](#gfx-004), [ROM-005](#rom-005), [AUDIO-003](#audio-003), [GAME-001](#game-001), [TEST-004](#test-004), [GAME-002](#game-002), [GAME-003](#game-003), [SAVE-004](#save-004), [GAME-004](#game-004), [GAME-005](#game-005), [GAME-006](#game-006), [GAME-007](#game-007), [TEST-005](#test-005), [THOR-003](#thor-003), [GAME-008](#game-008), [GAME-009](#game-009), [SKY-001](#sky-001), [SKY-002](#sky-002), [GFX-006](#gfx-006), [UI-003](#ui-003), [QOL-002](#qol-002), [QOL-003](#qol-003), [GAME-010](#game-010), [GAME-011](#game-011), [QA-001](#qa-001), [QA-002](#qa-002), [REL-003](#rel-003), [BAL-005](#bal-005), [BAL-006](#bal-006), [BAL-007](#bal-007), [BAL-008](#bal-008), [SLOT-007](#slot-007), [ANDROID-005](#android-005) |
| §4 | [RES-001](#res-001), [BUILD-001](#build-001), [DOC-001](#doc-001) |
| §5 | [BUILD-001](#build-001), [LIC-001](#lic-001), [RUST-001](#rust-001), [EXEC-001](#exec-001), [FFI-001](#ffi-001), [MEM-001](#mem-001), [EXEC-003](#exec-003), [ANDROID-001](#android-001), [PERF-001](#perf-001), [EXEC-004](#exec-004), [CORE-001](#core-001), [EXEC-005](#exec-005), [MEM-004](#mem-004), [EXEC-007](#exec-007), [CORE-002](#core-002), [PERF-003](#perf-003), [EXEC-008](#exec-008), [ANDROID-003](#android-003), [PERF-004](#perf-004), [SKY-004](#sky-004), [REL-001](#rel-001), [REL-004](#rel-004) |
| §6 | [EXEC-003](#exec-003), [THOR-001](#thor-001), [GFX-001](#gfx-001), [GFX-002](#gfx-002), [GFX-012](#gfx-012), [GFX-013](#gfx-013), [GFX-024](#gfx-024), [GFX-025](#gfx-025), [GFX-026](#gfx-026), [GFX-014](#gfx-014), [GFX-015](#gfx-015), [GFX-016](#gfx-016), [GFX-017](#gfx-017), [GFX-018](#gfx-018), [GFX-019](#gfx-019), [PERF-001](#perf-001), [EXEC-007](#exec-007), [PERF-002](#perf-002), [TEST-004](#test-004), [PERF-009](#perf-009), [PERF-003](#perf-003), [EXEC-008](#exec-008), [TEST-005](#test-005), [THOR-002](#thor-002), [PERF-004](#perf-004), [THOR-003](#thor-003), [GAME-009](#game-009), [FF-003](#ff-003), [PERF-005](#perf-005), [GFX-005](#gfx-005), [GFX-007](#gfx-007), [GFX-008](#gfx-008), [GFX-009](#gfx-009), [GFX-010](#gfx-010), [GFX-011](#gfx-011), [DISPLAY-004](#display-004), [PERF-006](#perf-006), [PERF-007](#perf-007), [TEST-006](#test-006), [QA-002](#qa-002), [PERF-008](#perf-008), [TEST-007](#test-007), [REL-003](#rel-003), [REL-004](#rel-004), [QA-003](#qa-003), [BAL-001](#bal-001), [BAL-002](#bal-002), [BAL-003](#bal-003), [BAL-004](#bal-004), [GFX-020](#gfx-020), [GFX-027](#gfx-027), [GFX-021](#gfx-021), [GFX-022](#gfx-022), [GFX-023](#gfx-023), [BAL-005](#bal-005), [BAL-006](#bal-006), [BAL-007](#bal-007), [BAL-008](#bal-008), [SLOT-007](#slot-007), [ANDROID-005](#android-005), [GFX-028](#gfx-028) |
| §7 | [BUILD-001](#build-001), [ANDROID-001](#android-001), [THOR-001](#thor-001), [DISPLAY-001](#display-001), [GFX-001](#gfx-001), [SAVE-002](#save-002), [GFX-003](#gfx-003), [AUDIO-002](#audio-002), [DISPLAY-002](#display-002), [GAME-001](#game-001), [GAME-004](#game-004), [ANDROID-002](#android-002), [ANDROID-003](#android-003), [DISPLAY-003](#display-003), [INPUT-003](#input-003), [AUDIO-004](#audio-004), [THOR-002](#thor-002), [PERF-004](#perf-004), [THOR-003](#thor-003), [ANDROID-004](#android-004), [DISPLAY-004](#display-004), [INPUT-004](#input-004), [PERF-006](#perf-006), [PERF-008](#perf-008), [REL-001](#rel-001), [REL-002](#rel-002), [REL-005](#rel-005), [REL-003](#rel-003) |
| §8 | [DISPLAY-001](#display-001), [INPUT-001](#input-001), [GFX-003](#gfx-003), [GFX-004](#gfx-004), [DISPLAY-002](#display-002), [INPUT-002](#input-002), [GAME-001](#game-001), [DISPLAY-003](#display-003), [INPUT-003](#input-003), [THOR-002](#thor-002), [THOR-003](#thor-003), [GFX-005](#gfx-005), [GFX-006](#gfx-006), [DISPLAY-004](#display-004), [UI-001](#ui-001), [UI-002](#ui-002), [UI-003](#ui-003), [INV-001](#inv-001), [MAP-001](#map-001), [GAME-011](#game-011), [QA-001](#qa-001), [QA-002](#qa-002) |
| §9 | [GFX-001](#gfx-001), [GFX-002](#gfx-002), [GFX-012](#gfx-012), [GFX-013](#gfx-013), [GFX-024](#gfx-024), [GFX-025](#gfx-025), [GFX-026](#gfx-026), [GFX-014](#gfx-014), [GFX-015](#gfx-015), [GFX-016](#gfx-016), [GFX-017](#gfx-017), [GFX-018](#gfx-018), [GFX-019](#gfx-019), [GFX-003](#gfx-003), [GFX-004](#gfx-004), [DISPLAY-003](#display-003), [GFX-005](#gfx-005), [GFX-006](#gfx-006), [GFX-007](#gfx-007), [GFX-008](#gfx-008), [GFX-009](#gfx-009), [GFX-010](#gfx-010), [GFX-011](#gfx-011), [DISPLAY-004](#display-004), [QA-002](#qa-002), [PERF-008](#perf-008), [GFX-020](#gfx-020), [GFX-027](#gfx-027), [GFX-021](#gfx-021), [GFX-022](#gfx-022), [GFX-023](#gfx-023), [GFX-028](#gfx-028) |
| §10 | [DISPLAY-002](#display-002), [ROM-005](#rom-005), [GAME-002](#game-002), [SLOT-005](#slot-005), [SLOT-006](#slot-006), [SLOT-002](#slot-002), [GAME-008](#game-008), [MOD-001](#mod-001), [UI-001](#ui-001), [UI-002](#ui-002), [UI-003](#ui-003), [MOD-003](#mod-003), [CONFIG-002](#config-002), [INV-001](#inv-001), [MAP-001](#map-001), [ACH-004](#ach-004), [PERF-007](#perf-007), [QA-001](#qa-001), [QA-002](#qa-002) |
| §11 | [GFX-026](#gfx-026), [GAME-002](#game-002), [GAME-003](#game-003), [GAME-006](#game-006), [GAME-007](#game-007), [GAME-008](#game-008), [FF-002](#ff-002), [SKY-002](#sky-002), [UI-002](#ui-002), [QOL-004](#qol-004), [QOL-005](#qol-005), [QOL-006](#qol-006), [QOL-001](#qol-001), [QOL-002](#qol-002), [QOL-003](#qol-003), [INV-001](#inv-001), [MAP-001](#map-001), [RULE-001](#rule-001), [QA-001](#qa-001), [GFX-027](#gfx-027), [GFX-028](#gfx-028) |
| §12 | [TIME-001](#time-001), [SIM-001](#sim-001), [AUDIO-001](#audio-001), [TIME-002](#time-002), [SIM-002](#sim-002), [AUDIO-002](#audio-002), [MEM-004](#mem-004), [SIM-003](#sim-003), [REPLAY-001](#replay-001), [AUDIO-003](#audio-003), [REPLAY-002](#replay-002), [GAME-005](#game-005), [AUDIO-004](#audio-004), [REPLAY-003](#replay-003), [FF-001](#ff-001), [FF-002](#ff-002), [AUDIO-005](#audio-005), [FF-003](#ff-003), [PERF-005](#perf-005), [GFX-007](#gfx-007), [QOL-002](#qol-002), [STATS-001](#stats-001), [PERF-006](#perf-006), [PERF-008](#perf-008) |
| §13 | [SAVE-001](#save-001), [SAVE-002](#save-002), [SAVE-003](#save-003), [SAVE-004](#save-004), [SLOT-001](#slot-001), [GAME-004](#game-004), [GAME-007](#game-007), [ANDROID-002](#android-002), [ANDROID-003](#android-003), [THOR-002](#thor-002), [THOR-003](#thor-003), [SAVE-005](#save-005), [SAVE-006](#save-006), [SAVE-007](#save-007), [SLOT-005](#slot-005), [SLOT-006](#slot-006), [SLOT-002](#slot-002), [SLOT-003](#slot-003), [ANDROID-004](#android-004), [SLOT-004](#slot-004), [GAME-009](#game-009), [SKY-003](#sky-003), [SKY-004](#sky-004), [SAVE-008](#save-008), [ACH-002](#ach-002), [GAME-010](#game-010), [GAME-011](#game-011), [QA-001](#qa-001), [TEST-007](#test-007), [REL-002](#rel-002), [REL-003](#rel-003), [QA-003](#qa-003) |
| §14 | [ACH-001](#ach-001), [SKY-003](#sky-003), [SAVE-008](#save-008), [ACH-002](#ach-002), [ACH-003](#ach-003), [STATS-001](#stats-001), [ACH-004](#ach-004), [RULE-001](#rule-001), [RAND-001](#rand-001), [RULE-002](#rule-002), [QA-001](#qa-001) |
| §15 | [ROM-001](#rom-001), [VFS-001](#vfs-001), [ROM-002](#rom-002), [MEM-003](#mem-003), [ROM-003](#rom-003), [MEM-005](#mem-005), [ROM-004](#rom-004), [ROM-005](#rom-005), [GAME-002](#game-002), [SAVE-007](#save-007), [GAME-008](#game-008), [VFS-002](#vfs-002), [SKY-001](#sky-001), [SKY-002](#sky-002), [SKY-003](#sky-003), [SKY-004](#sky-004), [MOD-001](#mod-001), [MOD-002](#mod-002), [SAVE-008](#save-008), [GFX-006](#gfx-006), [UI-001](#ui-001), [QOL-003](#qol-003), [ACH-003](#ach-003), [RAND-001](#rand-001), [QA-001](#qa-001), [TEST-007](#test-007), [QA-003](#qa-003) |
| §16 | [VFS-001](#vfs-001), [VFS-002](#vfs-002), [SKY-001](#sky-001), [SKY-002](#sky-002), [SKY-003](#sky-003), [MOD-001](#mod-001), [MOD-002](#mod-002), [SAVE-008](#save-008), [GFX-008](#gfx-008), [GFX-009](#gfx-009), [GFX-010](#gfx-010), [GFX-011](#gfx-011), [MOD-003](#mod-003), [CONFIG-003](#config-003), [ACH-003](#ach-003), [RULE-001](#rule-001), [RAND-001](#rand-001), [RULE-002](#rule-002), [QA-001](#qa-001), [QA-003](#qa-003) |
| §17 | [AUDIO-001](#audio-001), [AUDIO-006](#audio-006), [UI-004](#ui-004), [AUDIO-002](#audio-002), [AUDIO-003](#audio-003), [GAME-003](#game-003), [AUDIO-004](#audio-004), [THOR-002](#thor-002), [AUDIO-005](#audio-005), [PERF-005](#perf-005), [PERF-008](#perf-008) |
| §18 | [DISPLAY-001](#display-001), [INPUT-001](#input-001), [INPUT-002](#input-002), [GAME-001](#game-001), [GAME-006](#game-006), [INPUT-003](#input-003), [THOR-002](#thor-002), [FF-002](#ff-002), [UI-001](#ui-001), [UI-002](#ui-002), [UI-003](#ui-003), [CONFIG-003](#config-003), [INPUT-004](#input-004), [QOL-004](#qol-004), [QOL-005](#qol-005), [QOL-006](#qol-006), [QOL-001](#qol-001), [INV-001](#inv-001), [MAP-001](#map-001), [QA-001](#qa-001) |
| §19 | [SIM-001](#sim-001), [CONFIG-001](#config-001), [ACH-001](#ach-001), [REPLAY-001](#replay-001), [TEST-004](#test-004), [REPLAY-002](#replay-002), [SLOT-003](#slot-003), [ANDROID-004](#android-004), [SLOT-004](#slot-004), [REPLAY-003](#replay-003), [FF-001](#ff-001), [FF-003](#ff-003), [GFX-008](#gfx-008), [GFX-011](#gfx-011), [DISPLAY-004](#display-004), [CONFIG-002](#config-002), [CONFIG-003](#config-003), [INPUT-004](#input-004), [ACH-002](#ach-002), [STATS-001](#stats-001), [PERF-006](#perf-006), [PERF-007](#perf-007), [TEST-006](#test-006), [PERF-008](#perf-008), [TEST-007](#test-007), [REL-001](#rel-001), [REL-002](#rel-002), [QA-003](#qa-003) |
| §20 | [UI-004](#ui-004), [CONFIG-001](#config-001), [ACH-001](#ach-001), [SLOT-001](#slot-001), [INPUT-003](#input-003), [SLOT-005](#slot-005), [SLOT-006](#slot-006), [SLOT-002](#slot-002), [SLOT-004](#slot-004), [FF-001](#ff-001), [FF-002](#ff-002), [AUDIO-005](#audio-005), [MOD-001](#mod-001), [GFX-005](#gfx-005), [UI-003](#ui-003), [MOD-003](#mod-003), [CONFIG-002](#config-002), [CONFIG-003](#config-003), [INPUT-004](#input-004), [QOL-004](#qol-004), [QOL-005](#qol-005), [QOL-006](#qol-006), [QOL-001](#qol-001), [QOL-002](#qol-002), [QOL-003](#qol-003), [ACH-002](#ach-002), [ACH-003](#ach-003), [STATS-001](#stats-001), [ACH-004](#ach-004), [RULE-001](#rule-001), [RAND-001](#rand-001), [RULE-002](#rule-002), [PERF-006](#perf-006), [QA-001](#qa-001), [REL-002](#rel-002) |
| §21 | [RES-001](#res-001), [LIC-001](#lic-001), [THOR-001](#thor-001), [TEST-002](#test-002), [LIC-002](#lic-002), [REL-004](#rel-004), [DOC-002](#doc-002) |
| §22 | [RES-001](#res-001), [BUILD-001](#build-001), [LIC-001](#lic-001), [TEST-001](#test-001), [TEST-002](#test-002), [ANDROID-002](#android-002), [VFS-002](#vfs-002), [SKY-004](#sky-004), [MOD-002](#mod-002), [TEST-006](#test-006), [LIC-002](#lic-002), [REL-001](#rel-001), [REL-004](#rel-004) |
| §23 | [ROM-001](#rom-001), [EXEC-002](#exec-002), [EXEC-004](#exec-004), [MEM-002](#mem-002), [ROM-002](#rom-002), [TEST-002](#test-002), [EXEC-005](#exec-005), [ROM-003](#rom-003), [EXEC-006](#exec-006), [MEM-005](#mem-005), [ROM-004](#rom-004), [ANDROID-002](#android-002), [MOD-002](#mod-002), [LIC-002](#lic-002) |
| §24 | [RES-001](#res-001), [RUST-001](#rust-001), [EXEC-001](#exec-001), [MEM-001](#mem-001), [EXEC-002](#exec-002), [EXEC-003](#exec-003), [DOC-001](#doc-001), [EXEC-004](#exec-004), [CORE-001](#core-001), [EXEC-005](#exec-005), [MEM-003](#mem-003), [EXEC-006](#exec-006), [EXEC-007](#exec-007), [TEST-003](#test-003), [CORE-002](#core-002), [CORE-003](#core-003), [SIM-003](#sim-003), [PERF-002](#perf-002), [PERF-003](#perf-003), [EXEC-008](#exec-008), [PERF-004](#perf-004), [SKY-004](#sky-004) |
| §25 | [RUST-001](#rust-001), [FFI-001](#ffi-001), [TIME-001](#time-001), [VFS-001](#vfs-001), [DOC-001](#doc-001), [EXEC-004](#exec-004), [MEM-002](#mem-002), [TIME-002](#time-002), [CORE-001](#core-001), [ROM-002](#rom-002), [SIM-002](#sim-002), [MEM-003](#mem-003), [SAVE-003](#save-003), [EXEC-006](#exec-006), [MEM-004](#mem-004), [EXEC-007](#exec-007), [TEST-003](#test-003), [CORE-002](#core-002), [MEM-005](#mem-005), [CORE-003](#core-003), [MEM-006](#mem-006), [SIM-003](#sim-003), [REPLAY-001](#replay-001), [GFX-004](#gfx-004), [INPUT-002](#input-002), [AUDIO-003](#audio-003), [SAVE-004](#save-004), [EXEC-008](#exec-008), [ANDROID-003](#android-003) |
| §26 | [BUILD-001](#build-001), [LIC-001](#lic-001), [ANDROID-001](#android-001), [TEST-001](#test-001), [REL-001](#rel-001) |
| §27 | [ROM-001](#rom-001), [RUST-001](#rust-001), [EXEC-001](#exec-001), [FFI-001](#ffi-001), [MEM-001](#mem-001), [EXEC-002](#exec-002), [EXEC-003](#exec-003), [TIME-001](#time-001), [SIM-001](#sim-001), [ANDROID-001](#android-001), [DISPLAY-001](#display-001), [INPUT-001](#input-001), [GFX-001](#gfx-001), [GFX-002](#gfx-002), [AUDIO-001](#audio-001), [SAVE-001](#save-001), [SAVE-002](#save-002), [VFS-001](#vfs-001), [CONFIG-001](#config-001), [ACH-001](#ach-001), [PERF-001](#perf-001), [TIME-002](#time-002), [SIM-002](#sim-002) |
| §28 | [TEST-001](#test-001), [DOC-001](#doc-001), [REL-003](#rel-003), [DOC-002](#doc-002) |
| §29 | [DOC-001](#doc-001), [DOC-002](#doc-002) |
| §30 | [DOC-001](#doc-001), [DOC-002](#doc-002) |
| §31 | [DOC-001](#doc-001), [REL-004](#rel-004), [DOC-002](#doc-002) |
| §32 | [EXEC-001](#exec-001), [SIM-001](#sim-001), [SAVE-001](#save-001), [PERF-001](#perf-001), [TEST-001](#test-001), [TEST-002](#test-002), [SIM-002](#sim-002), [SAVE-003](#save-003), [GFX-003](#gfx-003), [ROM-003](#rom-003), [TEST-003](#test-003), [MEM-006](#mem-006), [PERF-002](#perf-002), [REPLAY-001](#replay-001), [GAME-001](#game-001), [TEST-004](#test-004), [GAME-004](#game-004), [REPLAY-002](#replay-002), [GAME-005](#game-005), [PERF-009](#perf-009), [PERF-003](#perf-003), [TEST-005](#test-005), [THOR-003](#thor-003), [SAVE-005](#save-005), [SAVE-006](#save-006), [SLOT-003](#slot-003), [GAME-009](#game-009), [REPLAY-003](#replay-003), [PERF-005](#perf-005), [GAME-010](#game-010), [GAME-011](#game-011), [TEST-006](#test-006), [QA-001](#qa-001), [QA-002](#qa-002), [PERF-008](#perf-008), [TEST-007](#test-007), [QA-003](#qa-003) |
| §33 | [TEST-001](#test-001), [DOC-001](#doc-001), [TEST-003](#test-003), [TEST-004](#test-004), [TEST-005](#test-005), [THOR-003](#thor-003), [SAVE-006](#save-006), [PERF-008](#perf-008), [TEST-007](#test-007), [LIC-002](#lic-002), [REL-001](#rel-001), [REL-002](#rel-002), [REL-005](#rel-005), [REL-003](#rel-003), [REL-004](#rel-004), [DOC-002](#doc-002) |
| §34 | [RES-001](#res-001), [BUILD-001](#build-001), [DOC-001](#doc-001) |
| §35 | [RES-001](#res-001), [DOC-001](#doc-001) |
| §36 | [RES-001](#res-001), [BUILD-001](#build-001), [LIC-001](#lic-001), [TEST-001](#test-001), [DOC-001](#doc-001) |
| §37 | [ROM-001](#rom-001), [DOC-001](#doc-001) |
| §38 | [DOC-001](#doc-001), [DOC-002](#doc-002) |

## Options à raccorder et à vérifier

[Définitions et profils](../architecture/FEATURE_FLAGS.md). La présence d’un réglage dans le moteur de configuration ne clôture pas l’intégration de la fonction.

| Identifiant | Tâches |
|---|---|
| `displays.dual` | [DISPLAY-002](#display-002), [DISPLAY-003](#display-003) |
| `displays.swap` | [DISPLAY-002](#display-002), [DISPLAY-003](#display-003) |
| `displays.original` | [GFX-003](#gfx-003), [DISPLAY-002](#display-002), [DISPLAY-003](#display-003) |
| `displays.120hz` | [DISPLAY-004](#display-004) |
| `displays.adaptive` | [DISPLAY-004](#display-004) |
| `graphics.native_size` | [GFX-003](#gfx-003), [GFX-004](#gfx-004), [GFX-005](#gfx-005) |
| `graphics.widescreen` | [GFX-006](#gfx-006) |
| `graphics.pixel_perfect` | [GFX-005](#gfx-005) |
| `graphics.camera` | [GFX-007](#gfx-007) |
| `graphics.smooth_motion` | [GFX-007](#gfx-007) |
| `graphics.smooth_animation` | [GFX-007](#gfx-007) |
| `graphics.transitions` | [GFX-007](#gfx-007) |
| `graphics.lights` | [GFX-014](#gfx-014), [GFX-009](#gfx-009) |
| `graphics.shadows` | [GFX-009](#gfx-009) |
| `graphics.contact_shadows` | [GFX-009](#gfx-009) |
| `graphics.weather` | [GFX-010](#gfx-010) |
| `graphics.particles` | [GFX-014](#gfx-014), [GFX-010](#gfx-010) |
| `graphics.parallax` | [GFX-010](#gfx-010) |
| `graphics.depth` | [GFX-010](#gfx-010) |
| `graphics.post` | [GFX-011](#gfx-011) |
| `graphics.packs` | [GFX-008](#gfx-008) |
| `ui.font` | [UI-003](#ui-003) |
| `ui.modern` | [UI-003](#ui-003) |
| `ui.inventory` | [INV-001](#inv-001) |
| `ui.map` | [MAP-001](#map-001) |
| `controls.moves` | [QOL-004](#qol-004), [QOL-001](#qol-001) |
| `controls.rumble` | [INPUT-004](#input-004) |
| `controls.remap` | [INPUT-003](#input-003) |
| `qol.text_speed` | [QOL-002](#qol-002) |
| `qol.skip` | [QOL-003](#qol-003) |
| `time.fast_forward` | [FF-001](#ff-001), [FF-002](#ff-002), [FF-003](#ff-003) |
| `audio.preserve_pitch` | [AUDIO-005](#audio-005) |
| `audio.mute_fast` | [AUDIO-005](#audio-005) |
| `progress.achievements` | [ACH-002](#ach-002) |
| `progress.notifications` | [ACH-004](#ach-004) |
| `progress.completion` | [ACH-003](#ach-003) |
| `progress.statistics` | [STATS-001](#stats-001) |
| `progress.challenges` | [STATS-001](#stats-001) |
| `progress.replay` | [REPLAY-001](#replay-001), [REPLAY-002](#replay-002), [REPLAY-003](#replay-003) |
| `storage.smart_resume` | [SLOT-004](#slot-004) |
| `cache.preload` | [GFX-008](#gfx-008) |
| `cache.warm_shaders` | [GFX-011](#gfx-011) |
| `debug.metrics` | [PERF-007](#perf-007) |
| `debug.inspector` | [TEST-006](#test-006) |
| `mods.profiles` | [MOD-001](#mod-001) |
| `mods.themes` | [MOD-003](#mod-003) |
| `mods.shaders` | [GFX-011](#gfx-011) |
| `rules.balance` | [RULE-001](#rule-001) |
| `rules.difficulty` | [RULE-001](#rule-001) |
| `rules.experience` | [RULE-001](#rule-001) |
| `rules.randomizer` | [RAND-001](#rand-001) |
| `rules.nuzlocke` | [RULE-002](#rule-002) |
| `rules.custom` | [RULE-002](#rule-002) |
| `dungeon.realtime` | [QOL-005](#qol-005), [QOL-006](#qol-006) |
| `graphics.portraits` | [GFX-026](#gfx-026), [GFX-028](#gfx-028) |
| `graphics.fill_portraits` | [GFX-026](#gfx-026), [GFX-028](#gfx-028) |
| `graphics.sprites` | [GFX-026](#gfx-026), [GFX-028](#gfx-028) |

## M00 · Fondation vérifiable

### RES-001

**P0 · DONE · Recherche et provenance** — Auditer les voies de portage et l’indépendance

Comparer les projets de jeu, émulateurs et outils sur des révisions fixes.

- **But.** Décider d’une voie réversible pour la base européenne.
- **Dépendances.** Aucune
- **Prérequis.** Identifier la révision, le périmètre et les notices de chaque composant.
- **Approche.** Lire code, sous-modules, builds, correctifs et licences, puis confronter aux contraintes du projet.
- **Fichiers connus.** [Cargo.lock](../../Cargo.lock), [tools/deny.toml](../../tools/deny.toml), [tools/advisories.ps1](../../tools/advisories.ps1)
- **Complexité L et incertitude moyenne.** Une annonce ou la licence de la racine peut masquer un composant imposé.
- **Performance.** Distinguer outils hôtes et code embarqué, mesurer le poids réellement lié.
- **Critère.** La matrice motive les exclusions et les inconnues, avec références datées et méthode reproductible.
- **Contrôle.** Suivre les liens de code de chaque famille, recalculer la pondération et vérifier l’absence de sous-module.
- **Preuve attendue.** Révisions, observations datées, limites d’accès et verdict par usage.
- **Résultats disponibles.** [docs/research/EXISTING_PROJECTS.md](../../docs/research/EXISTING_PROJECTS.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md), [docs/TECHNICAL_DECISIONS.md](../../docs/TECHNICAL_DECISIONS.md)
- **Documentation à tenir à jour.** [docs/research/ECOSYSTEM.md](../../docs/research/ECOSYSTEM.md), [docs/research/REFERENCES.md](../../docs/research/REFERENCES.md), [docs/research/LICENSES.md](../../docs/research/LICENSES.md)

### ROM-001

**P0 · DONE · Image et ressources EU** — Identifier et borner l’image personnelle

Lire l’en-tête, les deux programmes, les tables de modules et de fichiers et les cinq tables de langues des scripts.

- **But.** Établir la base exacte sans extraction.
- **Dépendances.** Aucune
- **Prérequis.** Employer des échantillons synthétiques puis, en option, une image locale vérifiée en lecture seule.
- **Approche.** Contrôler les bornes, la version, les doublons et deux empreintes locales indépendantes.
- **Fichiers connus.** [tools/sky-inspect](../../tools/sky-inspect), [experiments/entry-probe](../../experiments/entry-probe)
- **Complexité M et incertitude faible.** Une table valide peut rediriger vers un contenu ou une région erronée.
- **Performance.** Borner lectures et allocations avant de suivre les offsets, relever le pic mémoire.
- **Critère.** L’image EU reste intacte, les fichiers tronqués sont refusés et aucun contenu n’est publié.
- **Contrôle.** Relancer le protocole EXP-0001 et cargo test --locked -p sky-inspect.
- **Preuve attendue.** Inventaire agrégé, refus attendus et vérification locale de l’original.
- **Résultats disponibles.** [docs/experiments/EXP-0001-cartridge.md](../../docs/experiments/EXP-0001-cartridge.md)
- **Documentation à tenir à jour.** [docs/architecture/RESOURCES.md](../../docs/architecture/RESOURCES.md), [docs/research/DECOMPILATION.md](../../docs/research/DECOMPILATION.md)

### BUILD-001

**P0 · DONE · Build et paquet** — Épingler le workspace Rust et les commandes de développement

Installer le minimum et fournir des commandes verrouillées pour hôte et cible.

- **But.** Obtenir une chaîne exploitable dès la reprise.
- **Dépendances.** Aucune
- **Prérequis.** Utiliser la version épinglée, un cache renseigné et les outils de la cible testée.
- **Approche.** Fixer le compilateur, isoler les sorties, contrôler les dépendances des modules et l’édition de liens.
- **Fichiers connus.** [Cargo.toml](../../Cargo.toml), [Cargo.lock](../../Cargo.lock), [tools/xtask](../../tools/xtask), [tools/android](../../tools/android)
- **Complexité M et incertitude faible.** Un artefact obsolète ou une variable héritée peut fausser un succès.
- **Performance.** Mesurer durée à froid et à chaud, taille et empreinte des sorties locales.
- **Critère.** Le build sans image et les commandes de diagnostic fonctionnent sous Windows.
- **Contrôle.** Exécuter cargo xtask doctor --android, cargo xtask build-desktop et cargo xtask run.
- **Preuve attendue.** Versions, commandes, codes de sortie et contenu du paquet anonymisé.
- **Résultats disponibles.** [docs/BUILD.md](../../docs/BUILD.md), [docs/research/RUST_TOOLCHAIN.md](../../docs/research/RUST_TOOLCHAIN.md)
- **Documentation à tenir à jour.** [docs/BUILD.md](../../docs/BUILD.md), [docs/research/RUST_TOOLCHAIN.md](../../docs/research/RUST_TOOLCHAIN.md), [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md)

### LIC-001

**P1 · DONE · Recherche et provenance** — Auditer les sources et les dépendances du verrou

Comparer publications, graphe Cargo et alertes de versions.

- **But.** Séparer les outils de recherche du produit livrable.
- **Dépendances.** [BUILD-001](#build-001), [RES-001](#res-001)
- **Prérequis.** Identifier la révision, le périmètre et les notices de chaque composant.
- **Approche.** Contrôler licences déclarées, sources, doublons et catalogue OSV local.
- **Fichiers connus.** [Cargo.lock](../../Cargo.lock), [tools/deny.toml](../../tools/deny.toml), [tools/advisories.ps1](../../tools/advisories.ps1)
- **Complexité M et incertitude faible.** Une annonce ou la licence de la racine peut masquer un composant imposé.
- **Performance.** Distinguer outils hôtes et code embarqué, mesurer le poids réellement lié.
- **Critère.** Les résultats, exclusions et contrôles complémentaires sont datés et reproductibles.
- **Contrôle.** Suivre la recette de LICENSES, puis comparer cargo tree --locked --duplicates et les graphes de cible.
- **Preuve attendue.** Révisions, observations datées, limites d’accès et verdict par usage.
- **Résultats disponibles.** [docs/research/LICENSES.md](../../docs/research/LICENSES.md), [docs/research/DEPENDENCIES.md](../../docs/research/DEPENDENCIES.md)
- **Documentation à tenir à jour.** [docs/research/ECOSYSTEM.md](../../docs/research/ECOSYSTEM.md), [docs/research/REFERENCES.md](../../docs/research/REFERENCES.md), [docs/research/LICENSES.md](../../docs/research/LICENSES.md)

### RUST-001

**P0 · DONE · Langage et génération** — Distinguer langage de génération et runtime

Comparer Rust, C, représentation intermédiaire et stratégie progressive.

- **But.** Identifier les vrais besoins de code natif.
- **Dépendances.** [BUILD-001](#build-001), [RES-001](#res-001)
- **Prérequis.** Comparer le même corpus sur x64 et ARM64, avec les mêmes conventions de mémoire.
- **Approche.** Construire des objets de tailles croissantes et inspecter les sections, y compris les informations de déroulement.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [tools/xtask](../../tools/xtask), [Cargo.toml](../../Cargo.toml)
- **Complexité M et incertitude moyenne.** Les optimisations du compilateur et les coûts de transfert se confondent facilement.
- **Performance.** Comparer temps par bloc, taille liée, construction froide et incrémentale.
- **Critère.** Le comparatif isole objets, exécutables et qualité des résultats sur chaque plateforme.
- **Contrôle.** Rejouer les tailles 32, 256 et 1 024 du protocole EXP-0008 avec vérification des réponses x64.
- **Preuve attendue.** Rapport de compilation, tailles et traces différentielles par variante.
- **Résultats disponibles.** [docs/experiments/EXP-0008-scale.md](../../docs/experiments/EXP-0008-scale.md), [docs/research/RUST_FEASIBILITY.md](../../docs/research/RUST_FEASIBILITY.md)
- **Documentation à tenir à jour.** [docs/research/RUST_FEASIBILITY.md](../../docs/research/RUST_FEASIBILITY.md), [docs/architecture/FFI.md](../../docs/architecture/FFI.md)

### EXEC-001

**P0 · DONE · Exécution invitée** — Comparer les blocs synthétiques ARM et Thumb

Exercer une référence et deux sorties effectivement générées.

- **But.** Mesurer le coût de transfert à comportement égal.
- **Dépendances.** [RUST-001](#rust-001)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Comparer chaque état puis varier la taille du lot et un témoin sans accès mémoire.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core)
- **Complexité M et incertitude moyenne.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Les trois chemins concordent pour 8 192 comparaisons par passage et rapportent les échecs.
- **Contrôle.** Exécuter exec-probe en release sur PC et le mode Exec sur la Thor, avec trois répétitions.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0002-execution.md](../../docs/experiments/EXP-0002-execution.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md)

### FFI-001

**P0 · DONE · Langage et génération** — Vérifier la frontière binaire et les durées de vie

Fixer la représentation, les alias, les erreurs et la durée des emprunts du témoin C.

- **But.** Écarter une divergence issue du passage entre langages.
- **Dépendances.** [EXEC-001](#exec-001)
- **Prérequis.** Comparer le même corpus sur x64 et ARM64, avec les mêmes conventions de mémoire.
- **Approche.** Comparer tailles et offsets en C et Rust puis injecter un accès invité invalide.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [tools/xtask](../../tools/xtask), [Cargo.toml](../../Cargo.toml)
- **Complexité M et incertitude moyenne.** Les optimisations du compilateur et les coûts de transfert se confondent facilement.
- **Performance.** Comparer temps par bloc, taille liée, construction froide et incrémentale.
- **Critère.** Le témoin renvoie un statut, conserve ses bornes et ne garde aucun pointeur après l’appel.
- **Contrôle.** Relire les invariants de backends et lancer cargo test --locked -p exec-probe.
- **Preuve attendue.** Rapport de compilation, tailles et traces différentielles par variante.
- **Résultats disponibles.** [docs/experiments/EXP-0002-execution.md](../../docs/experiments/EXP-0002-execution.md), [docs/architecture/FFI.md](../../docs/architecture/FFI.md)
- **Documentation à tenir à jour.** [docs/research/RUST_FEASIBILITY.md](../../docs/research/RUST_FEASIBILITY.md), [docs/architecture/FFI.md](../../docs/architecture/FFI.md)

### MEM-001

**P0 · DONE · Bus, mémoire et modules** — Éprouver les interruptions en milieu de bloc

Changer le module actif à adresse constante, varier les sauts et les interruptions.

- **But.** Tester le repli sans effet répété.
- **Dépendances.** [EXEC-001](#exec-001), [ROM-001](#rom-001)
- **Prérequis.** Établir la carte d’adressage par processeur, le mode et la génération de chaque zone.
- **Approche.** Confronter un avancement unitaire à des blocs prédécodés, puis injecter cinq fautes.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect](../../tools/sky-inspect)
- **Complexité L et incertitude moyenne.** Un miroir, une page modifiée ou une largeur erronée peut atteindre du code périmé.
- **Performance.** Suivre coût par lecture et invalidation, taille des tables et maximum de pages vivantes.
- **Critère.** Les 376 704 situations synthétiques concordent et les cinq fautes sont reconnues.
- **Contrôle.** Lancer boundary-probe sans option trois fois par machine selon EXP-0011.
- **Preuve attendue.** Trace ordonnée des accès, largeurs, générations, erreurs et pression mémoire.
- **Résultats disponibles.** [docs/experiments/EXP-0011-boundaries.md](../../docs/experiments/EXP-0011-boundaries.md)
- **Documentation à tenir à jour.** [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md), [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md)

### EXEC-002

**P0 · DONE · Exécution invitée** — Localiser l’attente vidéo du démarrage européen

Interpréter une fenêtre strictement limitée de l’entrée ARM9 et étudier la première dépendance au contrôleur.

- **But.** Identifier une exigence matérielle réelle.
- **Dépendances.** [MEM-001](#mem-001)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Balayer le compteur vidéo puis projeter symboliquement les opérations connues sans écrire de registre de contrôle.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core)
- **Complexité M et incertitude moyenne.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Les 789 situations concordent, la ligne bloquée atteint la limite et les inconnues restent visibles.
- **Contrôle.** Répéter les protocoles EXP-0015 et EXP-0017 en lecture seule et comparer les empreintes locales.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/EXP-0017-control.md](../../docs/experiments/EXP-0017-control.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md)

### EXEC-003

**P0 · DONE · Exécution invitée** — Raccorder des blocs générés à une échéance synthétique

Soumettre la génération Rust au changement d’instruction déjà chargée et à une interruption.

- **But.** Vérifier le mécanisme de sortie réellement généré.
- **Dépendances.** [MEM-001](#mem-001)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Exercer une tranche compilée localement, contrôler les écritures et les générations avant chaque reprise.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core)
- **Complexité M et incertitude moyenne.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** La référence et le candidat s’accordent sur les cas définis et un bloc périmé est détecté.
- **Contrôle.** Comparer boundary-probe --generated en release sous Windows et le mode Generated sur ARM64.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0020-generated.md](../../docs/experiments/EXP-0020-generated.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md)

### TIME-001

**P0 · DONE · Simulation et échéances** — Conserver le crédit de temps entre bascules

Séparer vitesse simulée, présentation et durée suspendue.

- **But.** Rendre les transitions de vitesse testables hors écran.
- **Dépendances.** [BUILD-001](#build-001)
- **Prérequis.** Utiliser un temps entier et une origine connue, indépendants du nombre de fenêtres.
- **Approche.** Utiliser une fraction entière, borner la consommation et préserver la dette.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/exec-probe](../../experiments/exec-probe)
- **Complexité M et incertitude faible.** Un ordre stable peut rester incorrect face à deux événements simultanés.
- **Performance.** Mesurer dette, tranches, cadence réelle et temps CPU hors présentation.
- **Critère.** Les fractions survivent aux changements de vitesse et la pause ne crédite aucune progression.
- **Contrôle.** Exécuter cargo test -p sky-core --locked clock:: puis les séquences du protocole EXP-0005.
- **Preuve attendue.** Séquence d’événements, compteurs, reliquats et comparaison explicite des deux hôtes.
- **Résultats disponibles.** [docs/experiments/EXP-0005-time.md](../../docs/experiments/EXP-0005-time.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md)
- **Documentation à tenir à jour.** [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md)

### SIM-001

**P0 · DONE · Simulation et échéances** — Vérifier sept trajectoires déterministes

Soumettre le même scénario à plusieurs cadences de présentation et vitesses de calcul.

- **But.** Détecter une dérive avant l’intégration du jeu.
- **Dépendances.** [TIME-001](#time-001)
- **Prérequis.** Utiliser un temps entier et une origine connue, indépendants du nombre de fenêtres.
- **Approche.** Comparer 60 000 états par scénario, horodatage et état pseudo-aléatoire compris.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/exec-probe](../../experiments/exec-probe)
- **Complexité M et incertitude moyenne.** Un ordre stable peut rester incorrect face à deux événements simultanés.
- **Performance.** Mesurer dette, tranches, cadence réelle et temps CPU hors présentation.
- **Critère.** Les états correspondent à chaque étape sur PC et sur la Thor.
- **Contrôle.** Lancer cargo xtask run et le mode Trace sur ARM64 puis comparer les compteurs.
- **Preuve attendue.** Séquence d’événements, compteurs, reliquats et comparaison explicite des deux hôtes.
- **Résultats disponibles.** [docs/experiments/EXP-0005-time.md](../../docs/experiments/EXP-0005-time.md)
- **Documentation à tenir à jour.** [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md)

### ANDROID-001

**P0 · DONE · Hôte Android et Thor** — Assembler le laboratoire Android hors ligne

Construire un APK de diagnostic ARM64 dépourvu de données commerciales.

- **But.** Valider le chemin Windows vers l’appareil cible.
- **Dépendances.** [BUILD-001](#build-001)
- **Prérequis.** Choisir explicitement l’appareil autorisé. Attendre la disponibilité avant d’ouvrir une activité.
- **Approche.** Vérifier binaire, manifeste, signature de développement et alignements ELF et ZIP.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude moyenne.** Une version d’Android, un pilote ou une fermeture d’écran peuvent invalider le cycle observé.
- **Performance.** Consigner démarrage, PSS, événements de cycle, réveils et pression thermique.
- **Critère.** Le paquet se construit et se lance sur Android 13 avec les seules entrées prévues.
- **Contrôle.** Comparer deux builds successifs avec la même clé, contrôler la signature et l’installation via le script.
- **Preuve attendue.** Version du paquet, état de chaque fenêtre et résultats sans identifiant matériel.
- **Résultats disponibles.** [docs/experiments/EXP-0004-thor.md](../../docs/experiments/EXP-0004-thor.md), [docs/BUILD.md](../../docs/BUILD.md)
- **Documentation à tenir à jour.** [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)

### THOR-001

**P0 · DONE · Hôte Android et Thor** — Identifier la console de mesure

Relever propriétés CPU, mémoire, stockage, pilote, modes d’écran et sources d’entrée.

- **But.** Distinguer matériel constaté et modèle commercial présumé.
- **Dépendances.** [ANDROID-001](#android-001)
- **Prérequis.** Choisir explicitement l’appareil autorisé. Attendre la disponibilité avant d’ouvrir une activité.
- **Approche.** Croiser les annonces constructeur et les diagnostics agrégés de la cible explicitement choisie.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité M et incertitude faible.** Une version d’Android, un pilote ou une fermeture d’écran peuvent invalider le cycle observé.
- **Performance.** Consigner démarrage, PSS, événements de cycle, réveils et pression thermique.
- **Critère.** Les mesures physiques, spécifications et informations indisponibles sont distinguées.
- **Contrôle.** Répéter les requêtes ADB en lecture seule de la première table EXP-0004.
- **Preuve attendue.** Version du paquet, état de chaque fenêtre et résultats sans identifiant matériel.
- **Résultats disponibles.** [docs/experiments/EXP-0004-thor.md](../../docs/experiments/EXP-0004-thor.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)
- **Documentation à tenir à jour.** [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)

### DISPLAY-001

**P0 · DONE · Fenêtres et présentation** — Valider la présentation courte sur deux sorties

Afficher la mire, retirer une fenêtre, recréer l’activité et distinguer soumission et présentation.

- **But.** Vérifier l’option Presentation sur l’appareil cible.
- **Dépendances.** [THOR-001](#thor-001), [TIME-001](#time-001)
- **Prérequis.** Identifier les sorties disponibles et séparer les horloges de soumission et de couche.
- **Approche.** Tester les cas 60/60, 120/60, vue unique et reconstruction, avec une seule horloge.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android/display.ps1](../../tools/android/display.ps1), [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs)
- **Complexité L et incertitude moyenne.** Une demande de fréquence peut être refusée, et une vue ancienne recevoir une entrée.
- **Performance.** Mesurer médiane et queues de période, lacunes, échéances manquées et temps d’attente.
- **Critère.** Les deux couches sont identifiables, les lacunes sont refusées et la reconstruction courte aboutit.
- **Contrôle.** Rejouer les commandes display.ps1 et le contrôle synthétique du collecteur de EXP-0004.
- **Preuve attendue.** Tableau par génération de fenêtre, résolution, cadence et comportement après perte.
- **Résultats disponibles.** [docs/experiments/EXP-0004-thor.md](../../docs/experiments/EXP-0004-thor.md)
- **Documentation à tenir à jour.** [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md), [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md)

### INPUT-001

**P1 · DONE · Contrôles** — Tester la géométrie des entrées

Transformer des coordonnées à travers deux vues, une composition et des bords exclus.

- **But.** Refuser les événements périmés et les zones inutilisables.
- **Dépendances.** [BUILD-001](#build-001)
- **Prérequis.** Conserver l’identité de vue et la chronologie des entrées jusqu’à l’action logique.
- **Approche.** Tester centres de pixels, limites, inversion et générations de vue.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [apps/android-lab](../../apps/android-lab)
- **Complexité M et incertitude faible.** Un changement de focus peut laisser une action appuyée ou la déclencher deux fois.
- **Performance.** Suivre délai événement-action, allocations et répétitions manquées.
- **Critère.** Les coordonnées incluses se projettent sans sortie de domaine et les cas caducs échouent.
- **Contrôle.** Répéter les cas de EXP-0013 puis le mode Test sur la console.
- **Preuve attendue.** Table des actions, sources et contextes testés, avec annulations et cas limites.
- **Résultats disponibles.** [docs/experiments/EXP-0013-input.md](../../docs/experiments/EXP-0013-input.md)
- **Documentation à tenir à jour.** [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md)

### GFX-001

**P1 · DONE · Rendu et composition** — Comparer les appels de dessin hors écran

Mesurer les lots opaques aux résolutions physiques.

- **But.** Repérer une limite du pilote mobile.
- **Dépendances.** [THOR-001](#thor-001)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Faire varier le nombre d’appels en gardant les tuiles et les deux cibles identiques.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité M et incertitude faible.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Les points témoins sont égaux à chaque passage et les distributions CPU et GPU sont séparées.
- **Contrôle.** Alterner trois exécutions du mode Gpu et des commandes PC de EXP-0007.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Résultats disponibles.** [docs/experiments/EXP-0007-gpu.md](../../docs/experiments/EXP-0007-gpu.md)
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-002

**P1 · DONE · Rendu et composition** — Mesurer les couches transparentes et les atlas

Distinguer transfert, réutilisation, groupement, mélange et surdessin.

- **But.** Sélectionner les optimisations qui conservent les pixels.
- **Dépendances.** [GFX-001](#gfx-001)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Exercer sept cas, deux phases, vues intégrales et contrôles ponctuels indépendants.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité M et incertitude moyenne.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Les cinq variantes équivalentes conservent leur image et les témoins non équivalents restent distincts.
- **Contrôle.** Lancer gpu-probe --atlas avec et sans --reverse et le mode Atlas sur l’appareil.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Résultats disponibles.** [docs/experiments/EXP-0018-atlas.md](../../docs/experiments/EXP-0018-atlas.md)
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-012

**P2 · DONE · Rendu et composition** — Intégrer le relief facultatif et éprouver les combats hors écran

Confronter les tuiles publiées à un relief facultatif avec des personnages redressés.

- **But.** Repérer les familles de décors compatibles et protéger la visibilité des passages.
- **Dépendances.** [GFX-002](#gfx-002)
- **Prérequis.** Scène de référence approuvée, tuiles et rôles visibles identifiés. Utiliser uniquement des relevés locaux.
- **Approche.** Séparer parois et dépressions de la collision. Reprendre les contours, les palettes animées et les positions de pied. Conserver un témoin 2D et écarter les fonds ambigus.
- **Fichiers connus.** [crates/sky-relief](../../crates/sky-relief), [crates/sky-nds/src/video/presentation/relief.rs](../../crates/sky-nds/src/video/presentation/relief.rs), [apps/android-player](../../apps/android-player), [tools/android/tests/PlayerReliefCheck.java](../../tools/android/tests/PlayerReliefCheck.java)
- **Complexité L et incertitude forte.** Un mur au premier plan peut cacher les personnages. Le vide et les fluides peuvent partager leurs motifs.
- **Performance.** Mesurer la préparation et le coût de dessin hors écran à cadrage comparable sur PC.
- **Critère.** Le banc sépare les hauteurs signées, vérifie les replis et quantifie la part masquée sur les scènes identifiées. Chaque famille indique son niveau de preuve.
- **Contrôle.** Tester couloirs, angles, creux, eau, lave, brouillard et fonds fixes. Comparer les pixels du témoin et les masques de visibilité.
- **Preuve attendue.** Relevé de couverture, différences, coûts et décision sur la suite. Conserver les rendus en privé.
- **Résultats disponibles.** [docs/experiments/EXP-0086-relief.md](../../docs/experiments/EXP-0086-relief.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-013

**P2 · DONE · Rendu et composition** — Donner du relief aux lieux hors donjon à partir du décor actif

Appliquer la perspective légère validée aux scènes de terrain du lecteur.

- **But.** Conserver le dessin, les palettes, les personnages et les commandes pendant les déplacements et les dialogues.
- **Dépendances.** [GFX-012](#gfx-012)
- **Prérequis.** Maquettes des quatre lieux approuvées avec la façade de la guilde corrigée. Plans EU identifiés.
- **Approche.** Reconstruire les surfaces en volume à partir des plans actifs, ancrer les silhouettes et composer les fenêtres en dernier. Conserver un témoin 2D.
- **Fichiers connus.** [crates/sky-relief](../../crates/sky-relief), [crates/sky-nds/src/world/ground.rs](../../crates/sky-nds/src/world/ground.rs), [crates/sky-nds/src/video/presentation/relief.rs](../../crates/sky-nds/src/video/presentation/relief.rs), [apps/android-player](../../apps/android-player), [tools/android/tests/PlayerReliefCheck.java](../../tools/android/tests/PlayerReliefCheck.java)
- **Complexité L et incertitude forte.** Les illustrations et les lieux partagent un format. Les variantes et les palettes animées doivent conserver leur identité.
- **Performance.** Mesurer la préparation et le coût de dessin hors écran sur PC. Garder les tampons bornés.
- **Critère.** Le chemin commun fonctionne sans liste fermée de lieux et conserve l’image témoin. La couverture du catalogue et les parcours rejoués sont distingués.
- **Contrôle.** Comparer la plage, le bourg, la guilde et les autres cartes, les bords, le changement de lieu, les fenêtres, le toucher et la désactivation.
- **Preuve attendue.** Relevé de couverture, limites par plateforme et contrôles privés de la projection et des plans.
- **Résultats disponibles.** [docs/experiments/EXP-0098-places.md](../../docs/experiments/EXP-0098-places.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-024

**P1 · DONE · Rendu et composition** — Séparer les volumes des décors hors donjon

Détacher les montants, barreaux et accessoires de la guilde et distinguer les appuis des objets voisins dans les autres lieux.

- **But.** Gagner en lisibilité et en profondeur sans perdre les contours, les couleurs ni la perspective du jeu.
- **Dépendances.** [GFX-013](#gfx-013)
- **Prérequis.** Plans locaux vérifiés et projection des décors existante.
- **Approche.** Construire les pièces et leurs ombres au chargement du lieu, conserver les textures actives et réduire les subdivisions inutiles.
- **Fichiers connus.** [crates/sky-relief/src/ground](../../crates/sky-relief/src/ground), [apps/android-player/src/PlayerSceneryShaders.java](../../apps/android-player/src/PlayerSceneryShaders.java)
- **Complexité L et incertitude moyenne.** Découpe visible, motif répété, occultation, ombre flottante ou discontinuité de caméra.
- **Performance.** Comparer les nombres de faces, la préparation et le dessin hors écran à cadrage égal.
- **Critère.** Les échelles sont ajourées, les appuis distincts et les décors restent stables aux bords, sans perte du témoin ni dépassement de capacité.
- **Contrôle.** Examiner les variantes de la guilde, le bourg et les plans courants, rejouer des scènes sur PC et contrôler la compilation ARM64.
- **Preuve attendue.** Rendus comparés en privé, tests géométriques, coûts et limites par plateforme.
- **Résultats disponibles.** [docs/experiments/GFX-024-volumes.md](../../docs/experiments/GFX-024-volumes.md), [docs/experiments/GFX-024-appuis.md](../../docs/experiments/GFX-024-appuis.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-025

**P1 · DONE · Rendu et composition** — Diriger la caméra en relief avec le stick droit

Permettre de regarder un peu plus loin dans les décors 3D, y compris les donjons, puis revenir doucement au centre.

- **But.** Garder le nord en haut, les commandes indépendantes et les informations de jeu à leur position.
- **Dépendances.** [GFX-013](#gfx-013)
- **Prérequis.** Projection des décors, cartes de personnages et contrôles du lecteur Android.
- **Approche.** Séparer les axes droits de l’entrée DS, amortir selon le temps de présentation et partager la projection avec le toucher.
- **Fichiers connus.** [apps/android-player/src](../../apps/android-player/src), [tools/android/tests](../../tools/android/tests)
- **Complexité M et incertitude moyenne.** Dérive du stick, déplacement des menus, rupture de cadrage ou information révélée hors du champ autorisé.
- **Performance.** Réutiliser les données de l’image entre deux pas, sans allocation par rafraîchissement.
- **Critère.** Tous les modes en relief répondent avec une amplitude bornée et un retour doux. La vue neutre, le toucher et les commandes de jeu restent cohérents.
- **Contrôle.** Tester le contrôleur Android sur hôte, les transitions, les angles extrêmes, le toucher et le rendu GLES hors écran.
- **Preuve attendue.** Réponse mesurée selon la cadence, essais des familles de décors et limites physiques.
- **Résultats disponibles.** [docs/experiments/GFX-025-camera.md](../../docs/experiments/GFX-025-camera.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-026

**P1 · DONE · Rendu et composition** — Installer et activer un pack de visuels depuis la pause

Télécharger ou ouvrir un pack fourni, compléter ou changer les portraits et choisir les sprites séparément.

- **But.** Garder la cartouche et les parties intactes, rendre les changements réversibles hors ligne.
- **Dépendances.** [GFX-020](#gfx-020)
- **Prérequis.** Maquette des options approuvée le 30 décembre. Un pack de contrôle synthétique et la cartouche locale.
- **Approche.** Séparer transfert, validation et activation. Partager les lecteurs des animations et des portraits entre Windows et Android.
- **Fichiers connus.** [crates/sky-art](../../crates/sky-art), [crates/sky-core](../../crates/sky-core), [apps/android-player](../../apps/android-player), [apps/desktop-player](../../apps/desktop-player), [tools/art](../../tools/art)
- **Complexité XL et incertitude forte.** Transfert interrompu, mauvais rattachement à une forme, altération des choix du joueur et blocage de la simulation.
- **Performance.** Télécharger et vérifier sur un fil distinct. Ne lire aucun fichier par image.
- **Critère.** Installer et mettre à jour depuis les options, reprendre, annuler, consulter les crédits et retrouver les dessins natifs sur les deux lecteurs. Vérifier séparément le matériel.
- **Contrôle.** Comparer les quatre écrans approuvés, rejouer les commandes et le rendu avec motifs de contrôle, vérifier le retour à l’origine et les échecs de transfert.
- **Preuve attendue.** Relevé des tests, comparaisons des écrans sur hôte, compilation du lecteur Windows et du lecteur ARM64.
- **Résultats disponibles.** [docs/experiments/GFX-026-visuels.md](../../docs/experiments/GFX-026-visuels.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md), [docs/architecture/CONFIGURATION.md](../../docs/architecture/CONFIGURATION.md), [docs/architecture/UI.md](../../docs/architecture/UI.md)

### GFX-014

**P2 · DONE · Rendu et composition** — Éclairer les donjons selon le lieu et l’étage

Donner à chaque secteur une ambiance et des particules assorties aux matériaux visibles.

- **But.** Différencier les lieux qui partagent les mêmes tuiles en préservant la lisibilité et le secret de la carte.
- **Dépendances.** [GFX-012](#gfx-012)
- **Prérequis.** Rendu de terrain, corps et contacts vérifiés. Utiliser uniquement le support européen fourni pour les contrôles.
- **Approche.** Associer les secteurs à des profils, borner les sources dans le monde visible et régler les ombres sur les appuis vérifiés. Garder la cadence logique et le mode classique.
- **Fichiers connus.** [crates/sky-nds/src/video/presentation](../../crates/sky-nds/src/video/presentation), [crates/sky-nds/src/world/dungeon](../../crates/sky-nds/src/world/dungeon), [apps/android-player](../../apps/android-player)
- **Complexité L et incertitude forte.** Un halo, une ombre ou un point animé peut dévoiler une salle, masquer une action ou suivre la caméra.
- **Performance.** Borner les calculs par zone visible et réutiliser les champs aux phases intermédiaires. Comparer les coûts en désactivant les effets.
- **Critère.** Le catalogue couvre les donjons identifiés et distingue les variantes. Le terrain tient compte des obstacles et de la visibilité. Le mode natif et la logique restent intacts.
- **Contrôle.** Vérifier la table complète des sections, des images par famille, les angles, la marche, les menus, les transitions et la désactivation. Séparer les essais sur PC et la Thor.
- **Preuve attendue.** Inventaire privé, couverture par famille, comparatifs de scènes et mesures hors écran.
- **Résultats disponibles.** [docs/experiments/EXP-0099-ambience.md](../../docs/experiments/EXP-0099-ambience.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-015

**P2 · DONE · Rendu et composition** — Modeler les parois, les arbres et les arènes de donjon

Distinguer le feuillage du Bois aux Pommes, le bâti, les formations naturelles et les salles peintes dont le Pinacle du Temps.

- **But.** Rendre le volume fidèle aux encres de la carte, stable au déplacement, sans masquer les personnages ni ajouter de matière sur les creux.
- **Dépendances.** [GFX-012](#gfx-012)
- **Prérequis.** Relief des donjons. Vérifier les thèmes et les variantes dans les tables européennes, y compris les fonds fixes.
- **Approche.** Employer les surfaces déjà reconnues et les raccords des tuiles. Moduler la forme sans altérer la texture source. Partager les volumes vérifiés entre le scénario et le combat.
- **Fichiers connus.** [crates/sky-relief](../../crates/sky-relief), [crates/sky-nds/src/video/presentation/relief](../../crates/sky-nds/src/video/presentation/relief), [apps/android-player](../../apps/android-player)
- **Complexité L et incertitude forte.** Confondre une fosse et un mur. Déformer une silhouette. Perdre la cohérence entre deux vues, une carte et une arène, ou dépasser le budget mobile.
- **Performance.** Mesurer les chemins fréquents, les transferts et le dessin. Conserver des bornes indépendantes du nombre de thèmes.
- **Critère.** Raccords et variations contrôlés sur le catalogue. Volume du Bois aux Pommes et de la Tour du Temps vérifié. Conserver les fenêtres, les mouvements, les masques de visibilité et le secours 2D.
- **Contrôle.** Tests de géométrie, relectures de combats et mesures hors écran. Distinguer les essais de catalogue, les observations en jeu et les mesures sur console.
- **Preuve attendue.** Comparaisons des familles et des vues spéciales, couverture du catalogue et coûts mesurés.
- **Résultats disponibles.** [docs/experiments/EXP-0102-scenery.md](../../docs/experiments/EXP-0102-scenery.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-016

**P2 · DONE · Rendu et composition** — Donner du volume aux escaliers visibles dans les deux sens

Distinguer la volée montante et la cage descendante des étages.

- **But.** Conserver le dessin et la direction du motif, le déplacement de l’équipe et les marches sous les pieds.
- **Dépendances.** [GFX-012](#gfx-012)
- **Prérequis.** Un escalier réellement affiché et les neuf tuiles de son dessin public.
- **Approche.** Lire le motif que la présentation a validé. Séparer marches, contremarches et flancs. Découper uniquement une ouverture descendante vérifiée.
- **Fichiers connus.** [crates/sky-nds/src/world/dungeon](../../crates/sky-nds/src/world/dungeon), [crates/sky-relief/src/batch](../../crates/sky-relief/src/batch), [apps/android-player](../../apps/android-player)
- **Complexité M et incertitude moyenne.** Révéler une sortie cachée, inverser le sens dans un même thème, laisser un trou dans le sol ou éloigner les pieds de leur ombre.
- **Performance.** Insérer les marches dans le même lot que le sol. Aucune allocation par marche.
- **Critère.** Les deux directions ont un relief distinct, cadré sur les tuiles originales. Aucune sortie cachée révélée. Les personnages et fenêtres restent lisibles.
- **Contrôle.** Tests des deux volées, d’une sortie masquée, de la caméra et du passage sur la case.
- **Preuve attendue.** Relectures avec et sans personnage et vérification de la couverture des pixels.
- **Résultats disponibles.** [docs/experiments/EXP-0101-flights.md](../../docs/experiments/EXP-0101-flights.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-017

**P1 · DONE · Rendu et composition** — Stabiliser les donjons et éclairer le contour réel des parois

Corriger les ruptures de cadrage, les disparitions de personnages et les halos découpés par cases.

- **But.** Conserver les silhouettes visibles et la continuité des lumières en 2D et en relief.
- **Dépendances.** [GFX-014](#gfx-014), [GFX-015](#gfx-015), [GFX-016](#gfx-016)
- **Prérequis.** Scènes de couloir, entrée de salle et escalier sur le parcours européen.
- **Approche.** Séparer la visibilité du lieu des contours du terrain, puis contrôler la composition des deux vues.
- **Fichiers connus.** [crates/sky-nds/src/video/presentation](../../crates/sky-nds/src/video/presentation), [crates/sky-nds/src/world/dungeon](../../crates/sky-nds/src/world/dungeon), [crates/sky-relief](../../crates/sky-relief), [apps/android-player](../../apps/android-player)
- **Complexité L et incertitude moyenne.** Éclairer une zone cachée ou modifier le dessin des fenêtres et la progression.
- **Performance.** Borner le masque aux lumières proches et mesurer le rejeu hors écran.
- **Critère.** Le halo atteint le bord du mur et respecte le voile. Les deux vues conservent les corps visibles, les appuis et le cadrage sur le parcours signalé.
- **Contrôle.** Comparer les masques par pixel, les passages entre salle et couloir, les marches, les impacts et les panneaux natifs.
- **Preuve attendue.** Rejeu PC hors écran et contrôles synthétiques des contours et des transitions.
- **Résultats disponibles.** [docs/experiments/EXP-0104-contours.md](../../docs/experiments/EXP-0104-contours.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-018

**P1 · DONE · Rendu et composition** — Supprimer le damier sur les hauteurs rocheuses

Conserver les aplats du dessin sur les hauts plateaux de roche.

- **But.** Éliminer le quadrillage sans aplatir les bords de paroi.
- **Dépendances.** [GFX-017](#gfx-017)
- **Prérequis.** Paquets de relief du deuxième donjon et zone unie du fond vert.
- **Approche.** Réduire le contraste des facettes au sommet de la roche en fonction de la hauteur.
- **Fichiers connus.** [apps/android-player/src/PlayerReliefShaders.java](../../apps/android-player/src/PlayerReliefShaders.java)
- **Complexité S et incertitude faible.** Effacer les motifs de pierre ou modifier la lumière au sol.
- **Performance.** Garder les mêmes lectures de texture et la même géométrie.
- **Critère.** L’aplat ne montre plus la grille et les bords conservent leur relief.
- **Contrôle.** Comparer les mêmes paquets à 960 × 540 et contrôler les variantes du programme.
- **Preuve attendue.** Captures locales et mesure de dispersion sur le fond vert.
- **Résultats disponibles.** [docs/experiments/EXP-0104-contours.md](../../docs/experiments/EXP-0104-contours.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-019

**P1 · DONE · Rendu et composition** — Animer les bassins et les gouffres en relief

Reprendre les berges, les veines de lave et la brume validées sur la maquette.

- **But.** Rendre les profondeurs lisibles en conservant les contours et les commandes de chaque donjon.
- **Dépendances.** [GFX-018](#gfx-018)
- **Prérequis.** Maquette des trois matières validée et paquets témoins du deuxième donjon.
- **Approche.** Calculer les distances depuis les contours publiés. Partager les matières entre les tuiles et les salles peintes en conservant leurs appuis propres.
- **Fichiers connus.** [crates/sky-relief](../../crates/sky-relief), [crates/sky-nds/src/video/presentation/relief](../../crates/sky-nds/src/video/presentation/relief), [apps/android-player/src](../../apps/android-player/src)
- **Complexité L et incertitude moyenne.** Création de trous aux raccords, perte de lisibilité, changement de couleur sous le voile ou corruption de la carte.
- **Performance.** Borner le calcul aux pixels logiques et mesurer la préparation et le dessin hors écran.
- **Critère.** L’eau, la lave et le vide reprennent la maquette sur la scène témoin. Les autres surfaces, les plans natifs et les cartes restent distincts.
- **Contrôle.** Comparer les trois matières à cadrage identique, la variation dans le temps, les bordures, les salles fixes et les programmes du lecteur.
- **Preuve attendue.** Rejeu PC hors écran, tests de géométrie et contrôles des programmes graphiques.
- **Résultats disponibles.** [docs/experiments/EXP-0105-bassins.md](../../docs/experiments/EXP-0105-bassins.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### AUDIO-001

**P1 · DONE · Sortie sonore** — Tester les retours à la vitesse normale sans sortie sonore

Comparer des politiques de file à l’aide de marqueurs synthétiques.

- **But.** Encadrer le risque de retard au retour à ×1.
- **Dépendances.** [TIME-001](#time-001)
- **Prérequis.** Utiliser des marqueurs ou une sortie silencieuse de test avant les données personnelles.
- **Approche.** Changer de génération, borner la file et mesurer le premier rappel frais.
- **Fichiers connus.** [experiments/audio-probe](../../experiments/audio-probe), [crates/sky-core](../../crates/sky-core)
- **Complexité M et incertitude faible.** La route ou le focus peut changer pendant un rappel.
- **Performance.** Mesurer temps de rappel, sous-alimentations, profondeur de file et délai au retour.
- **Critère.** Les 20 retours mesurent explicitement latence virtuelle et données manquantes.
- **Contrôle.** Relancer audio-probe en release puis le mode Audio Android avec les mêmes paramètres.
- **Preuve attendue.** Compteurs de rappels et transitions, sans enregistrement sonore du joueur.
- **Résultats disponibles.** [docs/experiments/EXP-0010-audio.md](../../docs/experiments/EXP-0010-audio.md)
- **Documentation à tenir à jour.** [docs/architecture/AUDIO.md](../../docs/architecture/AUDIO.md), [docs/research/ANDROID.md](../../docs/research/ANDROID.md)

### AUDIO-006

**P1 · DONE · Sortie sonore** — Proposer trois profils de rendu sonore

Conserver Original et activer Enhanced par défaut avec Enhanced+ en option.

- **But.** Séparer la qualité sonore des horloges invitées.
- **Dépendances.** [AUDIO-001](#audio-001)
- **Prérequis.** Rejouer les vecteurs du mélangeur initial.
- **Approche.** Interpoler les voix échantillonnées et préserver la précision avant la sortie stéréo.
- **Fichiers connus.** [crates/sky-nds](../../crates/sky-nds), [apps/android-player](../../apps/android-player)
- **Complexité M et incertitude moyenne.** Des fréquences différentes entre le moteur et Android changeraient la vitesse.
- **Performance.** Comparer les trois profils sur une charge synthétique de seize canaux.
- **Critère.** Original conserve les vecteurs initiaux. Les deux autres produisent 48 000 paires par seconde et respectent les registres et la taille des blocs.
- **Contrôle.** Tester les phases, les boucles et la sélection au démarrage. Compiler pour ARM64.
- **Preuve attendue.** Tests synthétiques et mesures PC. Écoute sur appareil à qualifier séparément.
- **Résultats disponibles.** [docs/experiments/EXP-0076-audio.md](../../docs/experiments/EXP-0076-audio.md), [docs/experiments/M00-profiles.md](../../docs/experiments/M00-profiles.md)
- **Documentation à tenir à jour.** [docs/architecture/AUDIO.md](../../docs/architecture/AUDIO.md)

### UI-004

**P1 · BLOCKED · Ergonomie et commandes** — Régler les options Enhanced en pause sur Thor

Reproduire la maquette approuvée sur le second écran et conserver la session.

- **But.** Changer le profil sonore, le rendu, les visuels et le rythme des donjons depuis la manette ou le tactile.
- **Dépendances.** [AUDIO-001](#audio-001)
- **Blocage.** Sur la Thor à 1 240 × 1 080, vérifier les six lignes, le sélecteur de pack, le transfert et la bascule des visuels. Éprouver le rythme, R2 en mode DS et adaptatif, le retrait de la manette et la reprise en jeu.
- **Prérequis.** Maquette validée avec six lignes, aide, gestion des visuels et actions A et B.
- **Approche.** Suspendre le moteur à la frontière des images et changer la sortie avant la reprise.
- **Fichiers connus.** [apps/android-player](../../apps/android-player), [crates/sky-nds](../../crates/sky-nds), [tools/android/tests/options-host.ps1](../../tools/android/tests/options-host.ps1), [tools/android/tests/OptionsActivityCheck.java](../../tools/android/tests/OptionsActivityCheck.java), [tools/android/tests/options-paint.ps1](../../tools/android/tests/options-paint.ps1), [tools/android/tests/OptionsPaintCheck.java](../../tools/android/tests/OptionsPaintCheck.java)
- **Complexité M et incertitude moyenne.** Une entrée peut traverser le menu ou la piste peut reprendre au mauvais débit.
- **Performance.** Dessiner uniquement sur changement et ne pas avancer pendant la pause.
- **Critère.** Les choix sont réversibles avant validation. Les raccourcis isolés restent disponibles. Le son change sans recharger la machine.
- **Contrôle.** Tester la combinaison, les limites tactiles, les profils et les rendus. Vérifier le paquet installé.
- **Preuve attendue.** Comparaison locale à taille égale et contrôles sans données personnelles.
- **Résultats disponibles.** [docs/experiments/EXP-0081-options.md](../../docs/experiments/EXP-0081-options.md), [docs/experiments/M00-profiles.md](../../docs/experiments/M00-profiles.md), [docs/experiments/M00-options-host.md](../../docs/experiments/M00-options-host.md), [docs/experiments/M00-options-paint.md](../../docs/experiments/M00-options-paint.md), [docs/experiments/QOL-005-temps-reel.md](../../docs/experiments/QOL-005-temps-reel.md), [docs/experiments/GFX-026-visuels.md](../../docs/experiments/GFX-026-visuels.md)
- **Documentation à tenir à jour.** [docs/architecture/AUDIO.md](../../docs/architecture/AUDIO.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md)

### SAVE-001

**P0 · DONE · Sauvegardes et slots** — Préserver les enveloppes et les générations synthétiques

Tester les images brutes et DSV, verrous, sauvegardes, interruptions et restaurations.

- **But.** Protéger l’image native et l’historique avant toute vraie partie.
- **Dépendances.** [BUILD-001](#build-001)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Exercer arrêts de processus, espace saturé injecté, identité étrangère et métadonnées endommagées.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude moyenne.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** La dernière version validée reste récupérable et les schémas inconnus ne sont jamais masqués.
- **Contrôle.** Lancer cargo test --locked -p sky-saves et probes.ps1 -Mode Test sur Thor pour les 28 arrêts, 14 erreurs et tests des sommes. Le mode Saves mesure les durées sur le chemin de succès.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Résultats disponibles.** [docs/experiments/EXP-0003-saves.md](../../docs/experiments/EXP-0003-saves.md), [docs/experiments/EXP-0009-integrity.md](../../docs/experiments/EXP-0009-integrity.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### SAVE-002

**P0 · DONE · Sauvegardes et slots** — Vérifier les slots dans le stockage privé de l’application

Distinguer les droits et écritures applicatives de ceux du shell Android.

- **But.** Valider le chemin de publication sous l’identité du paquet.
- **Dépendances.** [ANDROID-001](#android-001), [SAVE-001](#save-001)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Créer un dossier temporaire hors sauvegarde système et deux profils, restaurer, rouvrir et nettoyer.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité M et incertitude moyenne.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Les générations, octets et refus concordent, aucun fichier de l’essai ne reste après succès.
- **Contrôle.** Lancer display.ps1 avec -Storage -Repeat 9, vérifier chaque résultat 2101 et les délais.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Résultats disponibles.** [docs/experiments/EXP-0021-sandbox.md](../../docs/experiments/EXP-0021-sandbox.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### VFS-001

**P1 · DONE · Ressources et compatibilité** — Tester la substitution de données par profil

Monter des couches synthétiques ordonnées sur une base en lecture seule.

- **But.** Refuser ordre invalide, collisions et changements de rôle.
- **Dépendances.** [ROM-001](#rom-001), [BUILD-001](#build-001)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Comparer les vues avant et après publication puis mesurer les cas limites de taille.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité M et incertitude moyenne.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Le montage échoue avant allocation excessive et la base reste utilisable.
- **Contrôle.** Lancer cargo test --locked -p sky-core vfs:: et les modes Vfs et VfsMemory.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Résultats disponibles.** [docs/experiments/EXP-0006-vfs.md](../../docs/experiments/EXP-0006-vfs.md), [docs/experiments/EXP-0014-vfs-scale.md](../../docs/experiments/EXP-0014-vfs-scale.md)
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### CONFIG-001

**P1 · DONE · Configuration et profils** — Centraliser les réglages versionnés

Construire les trois profils et enregistrer les frontières de changement.

- **But.** Bloquer une combinaison dangereuse avant publication.
- **Dépendances.** [BUILD-001](#build-001)
- **Prérequis.** Connaître portée, valeurs par défaut, dépendances et moment d’application de chaque option.
- **Approche.** Valider les dépendances et explorer tous les couples ordonnés du registre initial.
- **Fichiers connus.** [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs), [crates/sky-core/src/config](../../crates/sky-core/src/config), [tools/xtask/src/features.rs](../../tools/xtask/src/features.rs)
- **Complexité M et incertitude faible.** Un choix accepté isolément peut invalider un slot ou une combinaison en cours.
- **Performance.** Mesurer préparation, publication et surcoût résiduel désactivé.
- **Critère.** Les 53 identifiants sont uniques et les 2 809 couples ont un résultat cohérent.
- **Contrôle.** Exécuter cargo xtask flags et les tests config:: sur les deux plateformes.
- **Preuve attendue.** Document synthétique versionné, décision de transition et comparaison des profils.
- **Résultats disponibles.** [docs/experiments/EXP-0016-options.md](../../docs/experiments/EXP-0016-options.md)
- **Documentation à tenir à jour.** [docs/architecture/CONFIGURATION.md](../../docs/architecture/CONFIGURATION.md), [docs/architecture/FEATURE_FLAGS.md](../../docs/architecture/FEATURE_FLAGS.md), [docs/features/PROFILES.md](../../docs/features/PROFILES.md)

### ACH-001

**P1 · DONE · Succès et statistiques** — Éprouver le suivi événementiel facultatif

Comparer une observation indexée au balayage intégral hors moteur.

- **But.** Identifier les doublons et les dénominateurs inconnus.
- **Dépendances.** [CONFIG-001](#config-001), [SIM-001](#sim-001)
- **Prérequis.** Utiliser des événements ordonnés et l’identité de tentative, de slot et de contenu.
- **Approche.** Exécuter les quatre modes d’observation avec deux profils et plusieurs tailles de lots.
- **Fichiers connus.** [crates/sky-core/src/achievements.rs](../../crates/sky-core/src/achievements.rs), [experiments/trace-probe/src/bin/events-probe.rs](../../experiments/trace-probe/src/bin/events-probe.rs)
- **Complexité M et incertitude moyenne.** Un rejeu ou une restauration peut compter deux fois une victoire ou révéler un secret.
- **Performance.** Compter conditions visitées, mémoire de déduplication et coût du mode éteint.
- **Critère.** Les 32 scénarios correspondent à la référence et les conflits échouent sans mutation partielle.
- **Contrôle.** Exécuter events-probe et le mode Events en release et contrôler les onze tests dédiés.
- **Preuve attendue.** Historique attendu et observé par profil, population connue ou explicitement inconnue.
- **Résultats disponibles.** [docs/experiments/EXP-0019-events.md](../../docs/experiments/EXP-0019-events.md)
- **Documentation à tenir à jour.** [docs/architecture/ACHIEVEMENTS.md](../../docs/architecture/ACHIEVEMENTS.md), [docs/features/ACHIEVEMENTS.md](../../docs/features/ACHIEVEMENTS.md)

### PERF-001

**P1 · DONE · Performance et énergie** — Comparer les profils et détecter une régression

Établir un protocole local reproductible avant de choisir LTO ou PGO.

- **But.** Identifier les résultats qui dépendent du corpus ou de la machine.
- **Dépendances.** [BUILD-001](#build-001), [EXEC-001](#exec-001), [GFX-001](#gfx-001)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Comparer compilation, tailles et mesures par processus en variant une option à la fois.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments)
- **Complexité L et incertitude moyenne.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Le rapport accepte sa propre copie et rejette la dégradation artificielle et les configurations étrangères.
- **Contrôle.** Exécuter cargo xtask profile --pgo, benchmark --gpu et compare selon EXP-0012.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Résultats disponibles.** [docs/experiments/EXP-0012-profiles.md](../../docs/experiments/EXP-0012-profiles.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md)
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md)

### TEST-001

**P0 · DONE · Vérification et reprise** — Contrôler le contenu Git et les documents obligatoires

Détecter pages absentes, liens brisés, données privées et blobs indexés différents.

- **But.** Rendre le contrôle local répétable avant chaque livraison.
- **Dépendances.** [BUILD-001](#build-001)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Traiter séparément les blobs de l’index et le contenu local, masquer les valeurs dans les erreurs.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates)
- **Complexité M et incertitude faible.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Les cas de confidentialité, de liens et de corpus incomplet échouent explicitement.
- **Contrôle.** Lancer cargo test --locked -p xtask audit:: et vérifier le corpus réel par cargo xtask docs.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Résultats disponibles.** [docs/TESTING.md](../../docs/TESTING.md), [docs/FOUNDATION_REPORT.md](../../docs/FOUNDATION_REPORT.md)
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

### DOC-001

**P0 · DONE · Continuité** — Qualifier la reprise autonome de la fondation

Fournir critères, décisions, commandes, état des preuves et tâches jusqu’à la maintenance.

- **But.** Permettre une reprise indépendante de la conversation.
- **Dépendances.** [RES-001](#res-001), [RUST-001](#rust-001), [TEST-001](#test-001), [EXEC-002](#exec-002)
- **Prérequis.** Partir de l’état Git réel et relire le registre et les décisions concernées.
- **Approche.** Rapprocher registre JSON, options et sections, puis tester une reprise depuis un processus neuf.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [docs](../../docs)
- **Complexité M et incertitude moyenne.** Une commande périmée peut transformer une validation partielle en promesse de compatibilité.
- **Performance.** Mesurer le coût des contrôles et les conserver hors du produit.
- **Critère.** Les 38 sections et toutes les options sont reliées et les commandes de reprise permettent de choisir une tâche réelle.
- **Contrôle.** Suivre AGENTS.md sans historique, contrôler les vues générées et exécuter la validation finale.
- **Preuve attendue.** Chemins et commandes réellement rejoués, écarts et points de reprise.
- **Résultats disponibles.** [docs/FOUNDATION_REPORT.md](../../docs/FOUNDATION_REPORT.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/DEVELOPMENT.md](../../docs/DEVELOPMENT.md), [docs/planning/DEPENDENCIES.md](../../docs/planning/DEPENDENCIES.md)

### BAL-001

**P2 · DONE · Expériences** — Éprouver les profils de combat sur un tour natif

Mesurer une capacité existante avec des paramètres de combat privés.

- **But.** Comparer cinq familles dans le même combat sans écrire dans une partie.
- **Dépendances.** Aucune
- **Prérequis.** Une image C2SP vérifiée et une séquence de laboratoire reproductible.
- **Approche.** Remplacer temporairement les paramètres du meneur dans un test isolé et mesurer les changements de PV et de PP.
- **Fichiers connus.** [crates/sky-nds/src/machine/tests](../../crates/sky-nds/src/machine/tests)
- **Complexité M et incertitude moyenne.** Mauvais acteur, attaque ordinaire ou blessure attribuée au partenaire.
- **Performance.** Aucun accès ajouté au lecteur distribué.
- **Critère.** Observer une dépense de PP pour chaque famille et la comparer à un témoin natif. Refuser les entrées incohérentes.
- **Contrôle.** Rejouer le même tour depuis le démarrage et vérifier que les sources restent intactes.
- **Preuve attendue.** Contrôles sur données synthétiques et mesure locale hors écran.
- **Résultats disponibles.** [docs/experiments/EXP-0100-balance.md](../../docs/experiments/EXP-0100-balance.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md)

### BAL-002

**P2 · DONE · Expériences** — Vérifier le débit des PP après un K.O.

Distinguer une action suspendue et une dépense absente.

- **But.** Terminer le tour sans forcer le débit.
- **Dépendances.** [BAL-001](#bal-001)
- **Prérequis.** Une image C2SP vérifiée et une séquence de laboratoire reproductible.
- **Approche.** Comparer le même tour avec et sans réponse après la défaite.
- **Fichiers connus.** [crates/sky-nds/src/machine/tests](../../crates/sky-nds/src/machine/tests)
- **Complexité M et incertitude moyenne.** Mauvais acteur, attaque ordinaire ou blessure attribuée au partenaire.
- **Performance.** Aucun accès ajouté au lecteur distribué.
- **Critère.** Isoler les quatre cas, contrôler le témoin et mesurer le débit après reprise.
- **Contrôle.** Rejouer les quatre profils et observer le premier changement des PP.
- **Preuve attendue.** Contrôles sur données synthétiques et mesure locale hors écran.
- **Résultats disponibles.** [docs/experiments/EXP-0103-combat.md](../../docs/experiments/EXP-0103-combat.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md)

### BAL-003

**P2 · DONE · Expériences** — Comparer les profils sur plusieurs cibles et niveaux

Croiser niveaux, types, résistances et portée pendant une action.

- **But.** Comparer cinq familles sur plusieurs adversaires.
- **Dépendances.** [BAL-002](#bal-002)
- **Prérequis.** Une image C2SP vérifiée et une séquence de laboratoire reproductible.
- **Approche.** Charger les caractéristiques adverses vérifiées et contrôler la position dans le donjon.
- **Fichiers connus.** [crates/sky-nds/src/machine/tests](../../crates/sky-nds/src/machine/tests)
- **Complexité M et incertitude moyenne.** Mauvais acteur, attaque ordinaire ou blessure attribuée au partenaire.
- **Performance.** Aucun accès ajouté au lecteur distribué.
- **Critère.** Mesurer les cinq profils à plusieurs niveaux contre plusieurs défenses en distinguant les configurations.
- **Contrôle.** Croiser les pertes de PV et les dépenses de PP avec les témoins.
- **Preuve attendue.** Contrôles sur données synthétiques et mesure locale hors écran.
- **Résultats disponibles.** [docs/experiments/EXP-0103-combat.md](../../docs/experiments/EXP-0103-combat.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md)

### BAL-004

**P2 · DONE · Expériences** — Concevoir cinq familles de recrues pour les donjons

Reconstituer une proposition de quinze formes à partir des indices des essais privés.

- **But.** Comparer les styles de jeu et reproduire les progressions sans modifier une partie.
- **Dépendances.** [BAL-003](#bal-003)
- **Prérequis.** Contrat des trois tables du banc et support C2SP vérifié pour les PP.
- **Approche.** Séparer les choix de conception des mesures, comparer les profils de départ et les évolutions tardives.
- **Fichiers connus.** [crates/sky-nds/src/machine/tests/balance.rs](../../crates/sky-nds/src/machine/tests/balance.rs), [tools/balance/families.json](../../tools/balance/families.json), [tools/balance/export.ps1](../../tools/balance/export.ps1)
- **Complexité M et incertitude moyenne.** Confondre une reconstruction avec les fiches perdues ou cumuler deux fois les bonus.
- **Performance.** Aucun traitement en jeu.
- **Critère.** Décrire quinze formes, leurs rôles, talents, évolutions et capacités. Produire les trois tables privées et vérifier les niveaux 1 à 100.
- **Contrôle.** Contrôler les clés, seuils, PP, bonus, limites du banc et au moins un refus.
- **Preuve attendue.** Fiches de conception et vérification locale des exports.
- **Résultats disponibles.** [docs/features/FAMILLES.md](../../docs/features/FAMILLES.md), [docs/experiments/BAL-004-familles.md](../../docs/experiments/BAL-004-familles.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md)

### GFX-020

**P2 · DONE · Rendu et composition** — Charger les portraits et mouvements des formes supplémentaires en donjon

Associer les deux ressources locales à une forme exacte et éprouver leur rendu sur un membre de l’équipe.

- **But.** Vérifier le rendu en situation avant toute modification des rencontres ou de la sauvegarde.
- **Dépendances.** [BAL-004](#bal-004)
- **Prérequis.** Importateurs hors ligne des portraits et mouvements, trajet du premier donjon.
- **Approche.** Accepter une fiche explicite par forme et isoler la sélection visuelle des membres de toute identité de combat.
- **Fichiers connus.** [tools/art](../../tools/art), [apps/android-player/src](../../apps/android-player/src), [crates/sky-nds/src/video/presentation/sprites/lighting.rs](../../crates/sky-nds/src/video/presentation/sprites/lighting.rs)
- **Complexité M et incertitude moyenne.** Confusion de branches, substitution sur un ennemi ou mélange avec le portrait natif.
- **Performance.** Charger une fois avant le premier pas. Aucun accès disque par image.
- **Critère.** Vérifier un portrait et des poses dans le lecteur avec des ressources de test. Conserver le rendu natif en leur absence.
- **Contrôle.** Contrôler les bornes, les branches, les refus et un rejeu hors écran du donjon.
- **Preuve attendue.** Packs synthétiques, tests Java et Rust et relevé des remplacements.
- **Résultats disponibles.** [docs/experiments/GFX-020-equipe.md](../../docs/experiments/GFX-020-equipe.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md)

### GFX-027

**P1 · DONE · Rendu et composition** — Nommer les artistes des portraits et des animations installés

Associer les crédits des éléments retenus à leurs pseudonymes publics pour le menu des visuels.

- **But.** Retrouver les contributions de chaque artiste dans les packs du lecteur sans publier d’identifiant de compte ni de coordonnées.
- **Dépendances.** [GFX-026](#gfx-026)
- **Prérequis.** Convertisseurs locaux, catalogue des noms et écran des crédits des options graphiques.
- **Approche.** Lire l’annuaire local et les contributions actives, conserver les sources intactes, produire un index par catégorie et contrôler son rendu.
- **Fichiers connus.** [tools/art](../../tools/art), [apps/desktop-player](../../apps/desktop-player), [crates/sky-nds/src/selection](../../crates/sky-nds/src/selection), [tools/android/tests/OptionsPaintCheck.java](../../tools/android/tests/OptionsPaintCheck.java)
- **Complexité M et incertitude moyenne.** Homonymes, contributions remplacées, alias, nom absent ou non représentable par la police de la cartouche.
- **Performance.** Résoudre les noms à la conversion. Rendre les textes à chaque changement de page, hors simulation.
- **Critère.** Noms des contributions retenues sur les deux types de fichiers. Provenance et binaires conservés. Accès par les options graphiques et variantes historiques testées.
- **Contrôle.** Contrôler les entrées retenues et exclues, les alias, le nom sans équivalent latin, les contacts, les absences et la pagination.
- **Preuve attendue.** Conversion de test puis navigation dans un pack installé en laboratoire, sans téléchargement ni installation sur appareil.
- **Résultats disponibles.** [docs/experiments/GFX-027-credits.md](../../docs/experiments/GFX-027-credits.md)
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/experiments/GFX-020-equipe.md](../../docs/experiments/GFX-020-equipe.md)

### GFX-021

**P2 · BLOCKED · Rendu et composition** — Vérifier les visuels fournis des quinze nouvelles formes

Contrôler les silhouettes, expressions et mouvements de chaque forme en donjon.

- **But.** Valider les dessins de chaque branche avant de les associer à des recrues persistantes.
- **Dépendances.** [GFX-020](#gfx-020)
- **Blocage.** Fournir les sources locales des portraits et animations des nouvelles formes. Les motifs synthétiques ne valident pas leur apparence.
- **Prérequis.** Dossiers locaux des portraits et sprites avec crédits, durées et ancres.
- **Approche.** Importer les dessins fournis, comparer les directions et les expressions puis les tester sur le parcours privé.
- **Fichiers connus.** [tools/art/recruits.ps1](../../tools/art/recruits.ps1), [apps/android-player/src/recruits.rs](../../apps/android-player/src/recruits.rs)
- **Complexité M et incertitude moyenne.** Forme ambiguë, animation absente ou pied décalé à l’impact.
- **Performance.** Mesurer la mémoire et le rendu avec les planches finales.
- **Critère.** Vérifier chaque branche et les quatre animations obligatoires à huit directions sur les dessins fournis.
- **Contrôle.** Contrôler les ancres, la position des alliés et le repli sans lot.
- **Preuve attendue.** Captures privées et couverture par forme.
- **Documentation à tenir à jour.** [docs/experiments/GFX-020-equipe.md](../../docs/experiments/GFX-020-equipe.md)

### GFX-022

**P1 · REVIEW · Rendu et composition** — Stabiliser la présentation adaptative pendant les scènes et les combats

Rejouer les transitions avec champ large, relief, éclairage, équipe et menus sur hôte.

- **But.** Éviter les retours intempestifs au cadrage natif et conserver les personnages et les commandes.
- **Dépendances.** [GFX-013](#gfx-013), [GFX-020](#gfx-020)
- **Prérequis.** Scènes européennes, trajet de test privé et références des menus existants.
- **Approche.** Identifier les ruptures par trame, vérifier les plans de la scène courante et les cas de refus.
- **Fichiers connus.** [crates/sky-nds/src/video/presentation.rs](../../crates/sky-nds/src/video/presentation.rs), [crates/sky-nds/src/video/presentation](../../crates/sky-nds/src/video/presentation), [apps/android-player/src](../../apps/android-player/src), [tools/android/tests](../../tools/android/tests)
- **Complexité L et incertitude forte.** Décor périmé, rupture de cadrage, silhouette mal attribuée ou touche transmise au jeu.
- **Performance.** Réutiliser les tampons et mesurer le rejeu hors écran.
- **Critère.** Supprimer les ruptures reproduites des scènes qualifiées et vérifier les limites des contours, du relief et des menus sans altérer la simulation.
- **Contrôle.** Rejouer le prologue sur PC, contrôler les bascules et les bords, tester les refus et compiler pour ARM64.
- **Preuve attendue.** Relevés du parcours, captures locales, tests de régression et limites par plateforme.
- **Résultats disponibles.** [docs/experiments/GFX-022-stabilite.md](../../docs/experiments/GFX-022-stabilite.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/KNOWN_LIMITATIONS.md](../../docs/KNOWN_LIMITATIONS.md)

### GFX-023

**P1 · DONE · Rendu et composition** — Donner à chaque donjon son éclairage en relief

Intégrer les ambiances approuvées, leurs variations par étage et leur réponse à la météo.

- **But.** Distinguer les lieux partageant un décor tout en gardant la scène et les commandes lisibles.
- **Dépendances.** [GFX-019](#gfx-019)
- **Prérequis.** Études visuelles approuvées et témoin des matières du lecteur en relief.
- **Approche.** Sélectionner le profil à partir de la section, du décor et de la salle observés. Calculer les effets sur la carte et les réutiliser entre deux pas.
- **Fichiers connus.** [crates/sky-nds/src/video/presentation](../../crates/sky-nds/src/video/presentation), [crates/sky-nds/src/world](../../crates/sky-nds/src/world), [apps/android-player/src](../../apps/android-player/src), [tools/android/tests](../../tools/android/tests)
- **Complexité XL et incertitude forte.** Voile éclairci, perte de contraste, répétition hors champ, compilation en cours de jeu ou coût GPU excessif.
- **Performance.** Borner les traitements à la résolution utile, mesurer les options, le chargement, le cache et le déplacement.
- **Critère.** Couvrir les 228 profils hors démo. Respecter les zones cachées, la lecture des corps et du HUD, le temps figé et le repli sans effet.
- **Contrôle.** Contrôler le catalogue européen, les shaders, le rendu des scènes témoins et un trajet hors écran sur PC. Compiler le lecteur ARM64 sans installation.
- **Preuve attendue.** Relevés du banc graphique, tests du lecteur et comparaison visuelle aux études approuvées.
- **Résultats disponibles.** [docs/experiments/GFX-023-ambiances.md](../../docs/experiments/GFX-023-ambiances.md)
- **Documentation à tenir à jour.** [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-028

**P1 · BLOCKED · Rendu et composition** — Installer les visuels depuis un ZIP local sur Windows et Thor

Ouvrir la page du dépôt puis sélectionner une archive déjà téléchargée dans le menu des visuels.

- **But.** Installer et activer les portraits et animations du fichier choisi sans conversion manuelle ni perte de l’installation précédente.
- **Dépendances.** [GFX-026](#gfx-026), [GFX-027](#gfx-027)
- **Blocage.** Le lecteur PC et l’APK signé sont prêts. Brancher la Thor autorisée, à l’accueil et jeu fermé, pour mettre à jour le paquet et vérifier les sauvegardes. Laisser au joueur le premier import des visuels.
- **Prérequis.** Maquette du parcours ZIP approuvée le 30 décembre. Gestionnaire local avec crédits et générations.
- **Approche.** Partager le chargeur hors ligne Rust. N’ouvrir le navigateur qu’à la demande, convertir dans un espace temporaire et publier une génération contrôlée.
- **Fichiers connus.** [crates/sky-art/src/archive.rs](../../crates/sky-art/src/archive.rs), [crates/sky-art/src/archive](../../crates/sky-art/src/archive), [crates/sky-art/src/store.rs](../../crates/sky-art/src/store.rs), [crates/sky-nds/src/selection/options.rs](../../crates/sky-nds/src/selection/options.rs), [apps/desktop-player/src/session/options/visuals.rs](../../apps/desktop-player/src/session/options/visuals.rs), [apps/desktop-player/src/win/visuals.rs](../../apps/desktop-player/src/win/visuals.rs), [apps/android-player/src/PlayerVisuals.java](../../apps/android-player/src/PlayerVisuals.java), [apps/android-player/src/PlayerPackSource.java](../../apps/android-player/src/PlayerPackSource.java), [tools/android/tests/ZipVisualsPaintCheck.java](../../tools/android/tests/ZipVisualsPaintCheck.java)
- **Complexité XL et incertitude forte.** Fichier partiel, volume, chemins ambigus, perte des crédits ou activation avant validation.
- **Performance.** Lire par blocs et préparer les visuels hors des boucles d’affichage.
- **Critère.** Faire fonctionner les deux commandes, la progression, l’annulation, les crédits et l’activation après redémarrage. Vérifier les deux rendus et la mise à jour sur la console.
- **Contrôle.** Comparer les maquettes aux rendus. Utiliser uniquement des archives de test pour exercer les succès et les refus. Ne pas importer de visuels sur la Thor du joueur.
- **Preuve attendue.** Quatre écrans identiques sur les deux lecteurs, banc Android, conversion synthétique et reprise de l’installation vérifiées. Mise à jour physique distincte du premier essai personnel.
- **Résultats disponibles.** [docs/experiments/GFX-028-zip.md](../../docs/experiments/GFX-028-zip.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/KNOWN_LIMITATIONS.md](../../docs/KNOWN_LIMITATIONS.md), [docs/TECHNICAL_DECISIONS.md](../../docs/TECHNICAL_DECISIONS.md), [docs/experiments/GFX-026-visuels.md](../../docs/experiments/GFX-026-visuels.md), [docs/features/FAMILLES.md](../../docs/features/FAMILLES.md)

## M01 · Référence et bus européen

### EXEC-004

**P0 · DONE · Exécution invitée** — Définir la trace commune de démarrage

Remplacer les diagnostics distincts des deux sondes par un format de comparaison versionné.

- **But.** Localiser le premier désaccord de processeur, d’accès ou d’échéance.
- **Dépendances.** [EXEC-002](#exec-002), [MEM-001](#mem-001)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Partir du modèle de boundary-probe et du rapport de entry-probe. Séparer exécution terminée, attente, projection et refus. Compter les effets sans exporter les octets invités.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-core/src/trace.rs](../../crates/sky-core/src/trace.rs)
- **Complexité M et incertitude moyenne.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Un doublon, une inversion, une instruction non terminée et une génération périmée sont distingués au bon indice, même à état final égal.
- **Contrôle.** Ajouter quatre mutations à un témoin de six étapes, les passer aux deux lecteurs, puis rejouer les 789 cas avec et sans collecte.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0011-boundaries.md](../../docs/experiments/EXP-0011-boundaries.md), [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/EXP-0017-control.md](../../docs/experiments/EXP-0017-control.md), [docs/experiments/EXP-0029-trace.md](../../docs/experiments/EXP-0029-trace.md), [docs/experiments/M01-timing.md](../../docs/experiments/M01-timing.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md), [docs/architecture/REPLAYS.md](../../docs/architecture/REPLAYS.md)

### MEM-002

**P0 · DONE · Bus, mémoire et modules** — Créer la carte du bus ARM9 à accès contrôlés

Remplacer la seule fenêtre de lecture expérimentale par des zones identifiées avec droits et miroirs modélisés.

- **But.** Éviter une traduction directe des adresses invitées en pointeurs hôtes.
- **Dépendances.** [MEM-001](#mem-001), [ROM-001](#rom-001)
- **Prérequis.** Établir la carte d’adressage par processeur, le mode et la génération de chaque zone.
- **Approche.** Dériver les intervalles des tables déjà contrôlées. Fournir lecture instruction, lecture données et écriture de 8, 16 et 32 bits. Retourner une erreur pour chaque intervalle absent ou ambigu.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/memory/busproof.rs](../../crates/sky-nds/src/memory/busproof.rs)
- **Complexité L et incertitude forte.** Un miroir, une page modifiée ou une largeur erronée peut atteindre du code périmé.
- **Performance.** Suivre coût par lecture et invalidation, taille des tables et maximum de pages vivantes.
- **Critère.** Les bornes, débordements, alignements et accès chevauchants sont testés. Aucun accès refusé ne modifie la mémoire.
- **Contrôle.** Générer pour chaque largeur les adresses avant, dans et après chaque frontière. Comparer à un tableau synthétique indépendant, puis mesurer un million d’accès.
- **Preuve attendue.** Trace ordonnée des accès, largeurs, générations, erreurs et pression mémoire.
- **Résultats disponibles.** [docs/experiments/EXP-0001-cartridge.md](../../docs/experiments/EXP-0001-cartridge.md), [docs/experiments/EXP-0011-boundaries.md](../../docs/experiments/EXP-0011-boundaries.md), [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/EXP-0030-bus.md](../../docs/experiments/EXP-0030-bus.md), [docs/experiments/M01-memory.md](../../docs/experiments/M01-memory.md)
- **Documentation à tenir à jour.** [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md), [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md)

### TIME-002

**P0 · DONE · Simulation et échéances** — Faire avancer VCOUNT sans affichage

Remplacer le maintien artificiel d’une ligne pendant un nombre de lectures par des échéances vidéo.

- **But.** Sortir d’une attente selon le temps invité et détecter tout blocage.
- **Dépendances.** [TIME-001](#time-001), [EXEC-002](#exec-002)
- **Prérequis.** Utiliser un temps entier et une origine connue, indépendants du nombre de fenêtres.
- **Approche.** Étendre la comptabilité entière par instants de ligne et de blanc. Ne fixer les durées que depuis les sources vérifiées. Garder les 263 positions et l’arrêt borné.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-nds/src/machine/tests/busproof_timing.rs](../../crates/sky-nds/src/machine/tests/busproof_timing.rs)
- **Complexité M et incertitude moyenne.** Un ordre stable peut rester incorrect face à deux événements simultanés.
- **Performance.** Mesurer dette, tranches, cadence réelle et temps CPU hors présentation.
- **Critère.** Une lecture avant, à et après le retour de ligne est expliquée. Aucun écran ou multiplicateur ne change l’ordre des événements.
- **Contrôle.** Balayer les 263 départs, une transition de trame et un compteur figé. Comparer ×1 et ×8 aux mêmes cycles et signaler tout coût d’instruction encore hypothétique.
- **Preuve attendue.** Séquence d’événements, compteurs, reliquats et comparaison explicite des deux hôtes.
- **Résultats disponibles.** [docs/experiments/EXP-0005-time.md](../../docs/experiments/EXP-0005-time.md), [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/EXP-0030-bus.md](../../docs/experiments/EXP-0030-bus.md), [docs/experiments/EXP-0047-display-time.md](../../docs/experiments/EXP-0047-display-time.md), [docs/experiments/M01-timing.md](../../docs/experiments/M01-timing.md)
- **Documentation à tenir à jour.** [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md), [docs/research/FAST_FORWARD.md](../../docs/research/FAST_FORWARD.md)

### CORE-001

**P0 · DONE · Exécution invitée** — Constituer les vecteurs ARM et Thumb indépendants

Élargir les opérations arithmétiques, conditions, drapeaux et changements de mode utiles au démarrage.

- **But.** Empêcher un défaut partagé par les trois variantes actuelles.
- **Dépendances.** [EXEC-001](#exec-001), [FFI-001](#ffi-001)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Dériver les résultats attendus des manuels et d’un calcul large séparé. Faire décoder par LLVM un corpus assemblé localement à partir de cas originaux.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-nds/src/cpu/vectors.rs](../../crates/sky-nds/src/cpu/vectors.rs)
- **Complexité L et incertitude forte.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Les cas de retenue, signe, zéro, décalages limites et changement de mode ont des résultats attendus indépendants. Les formes non connues sont refusées.
- **Contrôle.** Tester zéro, unité, limites signées et tous les bits à un. Comparer les états complets en debug, release et ARM64, puis inverser un drapeau.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0002-execution.md](../../docs/experiments/EXP-0002-execution.md), [docs/experiments/EXP-0011-boundaries.md](../../docs/experiments/EXP-0011-boundaries.md), [docs/experiments/EXP-0022-cpu.md](../../docs/experiments/EXP-0022-cpu.md), [docs/experiments/M01-cpu.md](../../docs/experiments/M01-cpu.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md), [docs/research/DECOMPILATION.md](../../docs/research/DECOMPILATION.md)

### ROM-002

**P0 · DONE · Image et ressources EU** — Relier les programmes EU à leurs plages de chargement

Établir un manifeste local des sections et des zones effectivement utilisables pour l’analyse.

- **But.** Séparer les constantes, modules chargés et trous avant élargissement de la vue ARM9.
- **Dépendances.** [ROM-001](#rom-001), [EXEC-002](#exec-002)
- **Prérequis.** Employer des échantillons synthétiques puis, en option, une image locale vérifiée en lecture seule.
- **Approche.** Croiser l’inventaire sky-inspect avec une seconde lecture bornée. Distinguer tailles sur disque, zones initialisées, BSS et quatre entrées vides. Garder les empreintes localement.
- **Fichiers connus.** [tools/sky-inspect](../../tools/sky-inspect), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-nds/examples/load-map.rs](../../crates/sky-nds/examples/load-map.rs)
- **Complexité M et incertitude moyenne.** Une table valide peut rediriger vers un contenu ou une région erronée.
- **Performance.** Borner lectures et allocations avant de suivre les offsets, relever le pic mémoire.
- **Critère.** Les 36 entrées ARM9 sont classées sans convertir une entrée vide en routine. Les plages inconnues restent non exécutables.
- **Contrôle.** Tester recouvrement, débordement et entrée hors zone sur synthétique, puis comparer les comptes aux agrégats de EXP-0001 et contrôler le SHA-256 local.
- **Preuve attendue.** Inventaire agrégé, refus attendus et vérification locale de l’original.
- **Résultats disponibles.** [docs/experiments/EXP-0001-cartridge.md](../../docs/experiments/EXP-0001-cartridge.md), [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/M01-memory.md](../../docs/experiments/M01-memory.md)
- **Documentation à tenir à jour.** [docs/architecture/RESOURCES.md](../../docs/architecture/RESOURCES.md), [docs/research/DECOMPILATION.md](../../docs/research/DECOMPILATION.md), [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md)

### TEST-002

**P0 · DONE · Vérification et reprise** — Définir un témoin indépendant du premier démarrage

Déterminer les observations nécessaires à l’entrée ARM9 et à la remise en main par le micrologiciel.

- **But.** Séparer valeur documentée, observation privée et valeur encore inconnue de CP15.
- **Dépendances.** [EXEC-002](#exec-002), [RES-001](#res-001)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Confronter les manuels et deux démarrages documentés. Concevoir un import privé de trace ordonnée avec origine et version, sans emprunter le code des émulateurs ni demander un micrologiciel tiers.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates), [crates/sky-core/src/trace/witness.rs](../../crates/sky-core/src/trace/witness.rs)
- **Complexité M et incertitude forte.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Le témoin synthétique refuse un enregistrement tronqué, une phase de démarrage différente ou une valeur manquante. Les inconnues CP15 sont listées champ par champ.
- **Contrôle.** Exécuter deux traces de cinq événements dont une volontairement fausse. Contrôler le premier désaccord et l’absence de valeur de remplacement silencieuse.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Résultats disponibles.** [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/EXP-0017-control.md](../../docs/experiments/EXP-0017-control.md), [docs/experiments/EXP-0029-trace.md](../../docs/experiments/EXP-0029-trace.md), [docs/experiments/M01-cpu.md](../../docs/experiments/M01-cpu.md)
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md), [docs/research/EXISTING_PROJECTS.md](../../docs/research/EXISTING_PROJECTS.md)

### EXEC-005

**P0 · DONE · Exécution invitée** — Caractériser l’entrée ARM7 séparément

Étudier le second programme sans supposer la sémantique du processeur principal.

- **But.** Identifier l’origine du premier échange entre processeurs.
- **Dépendances.** [ROM-001](#rom-001), [EXEC-001](#exec-001)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Ajouter une lecture facultative plafonnée à une fenêtre validée par l’inspecteur. Identifier le mode, la première attente, le premier transfert ou le premier accès inconnu. S’arrêter avant tout service absent.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [experiments/entry-probe/src/bin/arm7-entry.rs](../../experiments/entry-probe/src/bin/arm7-entry.rs)
- **Complexité M et incertitude forte.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Le protocole sépare ARM7 et ARM9 et reproduit le même premier point d’arrêt. Le cas d’entrée mal alignée ou hors programme est rejeté.
- **Contrôle.** Construire une entrée ARM7 synthétique avec branchement et attente. Comparer à une lecture indépendante du désassemblage et vérifier ensuite localement la seule image autorisée.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0001-cartridge.md](../../docs/experiments/EXP-0001-cartridge.md), [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/M01-cpu.md](../../docs/experiments/M01-cpu.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md), [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md)

### SIM-002

**P0 · DONE · Simulation et échéances** — Ordonner deux processeurs et leurs événements

Faire progresser deux producteurs de travail sur une chronologie commune en demi-cycles de bus.

- **But.** Détecter toute priorité implicite issue de l’ordre des fils hôtes.
- **Dépendances.** [SIM-001](#sim-001), [MEM-001](#mem-001)
- **Prérequis.** Utiliser un temps entier et une origine connue, indépendants du nombre de fenêtres.
- **Approche.** Commencer par deux programmes synthétiques. Distinguer ordonnanceur, temps consommé et calendrier externe. Introduire interruption, minuterie et écriture concurrente au même instant.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/exec-probe](../../experiments/exec-probe), [crates/sky-nds/src/machine/tests/busproof_order.rs](../../crates/sky-nds/src/machine/tests/busproof_order.rs)
- **Complexité L et incertitude forte.** Un ordre stable peut rester incorrect face à deux événements simultanés.
- **Performance.** Mesurer dette, tranches, cadence réelle et temps CPU hors présentation.
- **Critère.** Le premier ordre indéterminé est signalé, les ordres établis reproduisent la référence à chaque tranche et aucune dette ne disparaît.
- **Contrôle.** Comparer 1, 2, 6 et 64 opérations par tranche, inverser les producteurs et injecter une écriture en double. Rejouer le même lot sur PC et Thor.
- **Preuve attendue.** Séquence d’événements, compteurs, reliquats et comparaison explicite des deux hôtes.
- **Résultats disponibles.** [docs/experiments/EXP-0005-time.md](../../docs/experiments/EXP-0005-time.md), [docs/experiments/EXP-0011-boundaries.md](../../docs/experiments/EXP-0011-boundaries.md), [docs/experiments/EXP-0030-bus.md](../../docs/experiments/EXP-0030-bus.md), [docs/experiments/M01-timing.md](../../docs/experiments/M01-timing.md)
- **Documentation à tenir à jour.** [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md), [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md)

### MEM-003

**P0 · DONE · Bus, mémoire et modules** — Indexer les pages modifiables et invalider les blocs

Couvrir deux blocs sur une même page, un bloc sur deux pages et deux variantes au même emplacement.

- **But.** Empêcher un saut vers une traduction devenue obsolète.
- **Dépendances.** [MEM-001](#mem-001), [VFS-001](#vfs-001)
- **Prérequis.** Établir la carte d’adressage par processeur, le mode et la génération de chaque zone.
- **Approche.** Créer des identités par processeur, mode, zone, génération et profil. Propager un changement par alias sans invalider toutes les pages inchangées.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/busproof_cache.rs](../../crates/sky-nds/src/machine/tests/busproof_cache.rs)
- **Complexité M et incertitude moyenne.** Un miroir, une page modifiée ou une largeur erronée peut atteindre du code périmé.
- **Performance.** Suivre coût par lecture et invalidation, taille des tables et maximum de pages vivantes.
- **Critère.** La prochaine instruction après mutation utilise la bonne génération ou rend la main. Aucun effet de l’ancienne génération ne survit.
- **Contrôle.** Générer deux contenus de même adresse dont seule la seconde page diffère. Écrire par chaque miroir, traverser la frontière et tester une génération saturée.
- **Preuve attendue.** Trace ordonnée des accès, largeurs, générations, erreurs et pression mémoire.
- **Résultats disponibles.** [docs/experiments/EXP-0006-vfs.md](../../docs/experiments/EXP-0006-vfs.md), [docs/experiments/EXP-0011-boundaries.md](../../docs/experiments/EXP-0011-boundaries.md), [docs/experiments/EXP-0030-bus.md](../../docs/experiments/EXP-0030-bus.md), [docs/experiments/M01-memory.md](../../docs/experiments/M01-memory.md)
- **Documentation à tenir à jour.** [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md), [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md)

### SAVE-003

**P0 · DONE · Sauvegardes et slots** — Éprouver le protocole de mémoire de sauvegarde

Définir un périphérique synthétique entre bus invité et image de 128 Kio.

- **But.** Distinguer une suite de commandes partielle d’une sauvegarde normale terminée.
- **Dépendances.** [SAVE-001](#save-001)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Modéliser les opérations observables documentées du support identifié. Laisser le type précis et les délais non confirmés explicites. Détacher transport natif et publication du slot.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android), [crates/sky-nds/src/storage/cut_tests.rs](../../crates/sky-nds/src/storage/cut_tests.rs)
- **Complexité M et incertitude moyenne.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Une commande tronquée ou hors plage préserve la version publiée. Une séquence valide est relue à l’octet près sans toucher un fichier personnel.
- **Contrôle.** Créer des vecteurs de bord de page et de fin d’image. Interrompre chaque phase puis comparer l’image de référence dans un nouveau slot temporaire.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Résultats disponibles.** [docs/experiments/EXP-0003-saves.md](../../docs/experiments/EXP-0003-saves.md), [docs/experiments/EXP-0009-integrity.md](../../docs/experiments/EXP-0009-integrity.md), [docs/experiments/EXP-0024-spi.md](../../docs/experiments/EXP-0024-spi.md), [docs/experiments/EXP-0048-save-cuts.md](../../docs/experiments/EXP-0048-save-cuts.md), [docs/experiments/M01-save.md](../../docs/experiments/M01-save.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md), [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md)

### GFX-003

**P1 · DONE · Rendu et composition** — Calculer deux images de référence DS sur PC

Établir une composition logicielle exacte avant l’extension du rendu.

- **But.** Distinguer erreurs d’ordre de couches, de palette, d’arrondi et de mise à l’échelle.
- **Dépendances.** [GFX-002](#gfx-002), [INPUT-001](#input-001)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Construire deux tampons de 256 × 192 avec données mathématiques originales. Tester transparence, priorité, recadrage et composition inversée sans interface utilisateur.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab), [experiments/gpu-probe/src/native_video.rs](../../experiments/gpu-probe/src/native_video.rs)
- **Complexité M et incertitude moyenne.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Les deux images complètes sont identiques au témoin scalaire sur toutes les configurations annoncées. Les variantes non prises en charge échouent explicitement.
- **Contrôle.** Générer des cas de chevauchement aux quatre bords, comparer tous les pixels sur CPU et Vulkan et relever le coût de copie.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Résultats disponibles.** [docs/experiments/EXP-0007-gpu.md](../../docs/experiments/EXP-0007-gpu.md), [docs/experiments/EXP-0013-input.md](../../docs/experiments/EXP-0013-input.md), [docs/experiments/EXP-0018-atlas.md](../../docs/experiments/EXP-0018-atlas.md), [docs/experiments/EXP-0031-native-video.md](../../docs/experiments/EXP-0031-native-video.md), [docs/experiments/M01-graphics.md](../../docs/experiments/M01-graphics.md)
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### AUDIO-002

**P1 · BLOCKED · Sortie sonore** — Éprouver une sortie silencieuse native

Tester taille des rafales et comportement de rappel Android avec un flux silencieux.

- **But.** Choisir un adaptateur à faible latence sans toucher au volume système.
- **Dépendances.** [AUDIO-001](#audio-001), [THOR-001](#thor-001)
- **Blocage.** Exécuter le test silencieux pendant 60 secondes puis vingt réouvertures sur la Thor autorisée à l’accueil éveillé. Aucun autre appareil n’est autorisé.
- **Prérequis.** Utiliser des marqueurs ou une sortie silencieuse de test avant les données personnelles.
- **Approche.** Comparer les versions candidates de cpal et Oboe au même format. Limiter le travail du rappel aux données déjà préparées, sans verrou de la simulation.
- **Fichiers connus.** [experiments/audio-probe](../../experiments/audio-probe), [crates/sky-core](../../crates/sky-core), [experiments/audio-probe/native/silent.cpp](../../experiments/audio-probe/native/silent.cpp), [tools/android/silent-audio.ps1](../../tools/android/silent-audio.ps1)
- **Complexité M et incertitude forte.** La route ou le focus peut changer pendant un rappel.
- **Performance.** Mesurer temps de rappel, sous-alimentations, profondeur de file et délai au retour.
- **Critère.** Déconnexion, perte de focus et redémarrage ne laissent pas de file ancienne. Les fonctionnalités refusées par le pilote sont signalées.
- **Contrôle.** Sur appareil disponible, comparer un flux silencieux de 60 s puis vingt transitions avec le modèle de EXP-0010. Relever les erreurs du pilote et le temps de rappel.
- **Preuve attendue.** Compteurs de rappels et transitions, sans enregistrement sonore du joueur.
- **Résultats disponibles.** [docs/experiments/EXP-0010-audio.md](../../docs/experiments/EXP-0010-audio.md), [docs/experiments/M01-native-audio.md](../../docs/experiments/M01-native-audio.md)
- **Documentation à tenir à jour.** [docs/architecture/AUDIO.md](../../docs/architecture/AUDIO.md), [docs/research/ANDROID.md](../../docs/research/ANDROID.md)

### ROM-003

**P1 · DONE · Image et ressources EU** — Muter systématiquement les parseurs

Automatiser les altérations autour des noms, tailles, sections et pointeurs de langues.

- **But.** Équiper les lecteurs avant l’arrivée de données modifiées.
- **Dépendances.** [ROM-001](#rom-001)
- **Prérequis.** Employer des échantillons synthétiques puis, en option, une image locale vérifiée en lecture seule.
- **Approche.** Générer de petits conteneurs synthétiques, tronquer à chaque frontière et réduire les échecs au plus petit cas reproductible sans donnée de joueur.
- **Fichiers connus.** [tools/sky-inspect](../../tools/sky-inspect), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect/src/tests/mutations.rs](../../tools/sky-inspect/src/tests/mutations.rs)
- **Complexité M et incertitude moyenne.** Une table valide peut rediriger vers un contenu ou une région erronée.
- **Performance.** Borner lectures et allocations avant de suivre les offsets, relever le pic mémoire.
- **Critère.** Aucun plantage ni allocation proportionnelle à une taille non vérifiée. Chaque erreur reproductible a un test minimal.
- **Contrôle.** Lancer le corpus fixe puis une campagne bornée avec graine connue et profils debug et release. Conserver seuls les contre-exemples synthétiques.
- **Preuve attendue.** Inventaire agrégé, refus attendus et vérification locale de l’original.
- **Résultats disponibles.** [docs/experiments/EXP-0001-cartridge.md](../../docs/experiments/EXP-0001-cartridge.md), [docs/experiments/M01-mutations.md](../../docs/experiments/M01-mutations.md)
- **Documentation à tenir à jour.** [docs/architecture/RESOURCES.md](../../docs/architecture/RESOURCES.md), [docs/research/DECOMPILATION.md](../../docs/research/DECOMPILATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### EXEC-006

**P0 · DONE · Exécution invitée** — Établir le contexte de contrôle ARM9

Documenter l’état au transfert et qualifier les seules opérations de contrôle justifiées.

- **But.** Ne franchir le premier accès CP15 qu’avec une preuve indépendante.
- **Dépendances.** [EXEC-004](#exec-004), [MEM-002](#mem-002), [CORE-001](#core-001), [TEST-002](#test-002), [ROM-002](#rom-002)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Comparer les valeurs connues du témoin au modèle de démarrage, aux régions locales et aux opérations en attente. Conserver explicitement les champs inconnus.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-nds/src/machine/tests/busproof_control.rs](../../crates/sky-nds/src/machine/tests/busproof_control.rs)
- **Complexité L et incertitude forte.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Les préconditions de chaque effet simulé accepté sont établies et un état non documenté s’arrête sans effet. Toute incertitude sur le parcours EU bloque la promotion.
- **Contrôle.** Rejouer les cas de EXP-0017 et la trace autorisée, inverser un champ connu et localiser la divergence. Comparer avant et après chaque effet accepté.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0017-control.md](../../docs/experiments/EXP-0017-control.md), [docs/experiments/EXP-0029-trace.md](../../docs/experiments/EXP-0029-trace.md), [docs/experiments/M01-control.md](../../docs/experiments/M01-control.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md), [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md)

### MEM-004

**P0 · DONE · Bus, mémoire et modules** — Modéliser les premiers registres matériels

Relier VCOUNT, interruptions et minuteries au bus, avec lectures de largeur explicite.

- **But.** Éliminer les attentes actives liées à une fenêtre Android.
- **Dépendances.** [MEM-002](#mem-002), [TIME-002](#time-002), [SIM-002](#sim-002)
- **Prérequis.** Établir la carte d’adressage par processeur, le mode et la génération de chaque zone.
- **Approche.** Séparer état de registre, écriture déclenchante et échéance de visibilité.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/busproof_registers.rs](../../crates/sky-nds/src/machine/tests/busproof_registers.rs), [crates/sky-nds/src/hardware/ports.rs](../../crates/sky-nds/src/hardware/ports.rs)
- **Complexité L et incertitude forte.** Un miroir, une page modifiée ou une largeur erronée peut atteindre du code périmé.
- **Performance.** Suivre coût par lecture et invalidation, taille des tables et maximum de pages vivantes.
- **Critère.** Les événements interviennent au bon instant invité et la boucle ne dépend d’aucun affichage.
- **Contrôle.** Balayer les accès aux limites de ligne et de trame et reproduire les 263 départs avec des traces horodatées.
- **Preuve attendue.** Trace ordonnée des accès, largeurs, générations, erreurs et pression mémoire.
- **Résultats disponibles.** [docs/experiments/EXP-0015-entry.md](../../docs/experiments/EXP-0015-entry.md), [docs/experiments/EXP-0030-bus.md](../../docs/experiments/EXP-0030-bus.md), [docs/experiments/M01-registers.md](../../docs/experiments/M01-registers.md)
- **Documentation à tenir à jour.** [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md), [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md)

### EXEC-007

**P1 · DONE · Exécution invitée** — Qualifier une représentation intermédiaire minimale

Relier une opération décodée et ses effets vérifiables aux sorties interprétées et générées.

- **But.** Limiter la duplication sans masquer les erreurs communes.
- **Dépendances.** [EXEC-003](#exec-003), [EXEC-004](#exec-004), [MEM-003](#mem-003), [SIM-002](#sim-002), [CORE-001](#core-001)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Versionner les entrées, barrières, coûts, effets de bus et motifs de repli. Conserver un témoin à décodage indépendant.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [experiments/exec-probe/src/bin/boundary/ir.rs](../../experiments/exec-probe/src/bin/boundary/ir.rs)
- **Complexité L et incertitude forte.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Les interruptions, changements de mode et écritures de page invalident les traductions concernées sans répéter d’effet.
- **Contrôle.** Comparer les mutations de EXP-0011 et EXP-0020 puis calculer la variation de taille et de durée de compilation.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/EXP-0002-execution.md](../../docs/experiments/EXP-0002-execution.md), [docs/experiments/EXP-0008-scale.md](../../docs/experiments/EXP-0008-scale.md), [docs/experiments/EXP-0011-boundaries.md](../../docs/experiments/EXP-0011-boundaries.md), [docs/experiments/EXP-0020-generated.md](../../docs/experiments/EXP-0020-generated.md), [docs/experiments/EXP-0025-recomp.md](../../docs/experiments/EXP-0025-recomp.md), [docs/experiments/M01-ir.md](../../docs/experiments/M01-ir.md), [docs/experiments/M01-arm64.md](../../docs/experiments/M01-arm64.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md)

### TEST-003

**P0 · DONE · Vérification et reprise** — Vérifier le contrat des deux processeurs

Fermer les points de validation du premier jalon avec états vérifiables.

- **But.** Autoriser l’intégration du démarrage sur des effets connus.
- **Dépendances.** [EXEC-006](#exec-006), [EXEC-005](#exec-005), [MEM-004](#mem-004), [MEM-003](#mem-003)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Accorder le journal de bus et les deux compteurs, vérifier toutes les conditions de renvoi.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates), [crates/sky-nds/src/machine/tests/busproof_contract.rs](../../crates/sky-nds/src/machine/tests/busproof_contract.rs), [tools/arm64-lab/run.ps1](../../tools/arm64-lab/run.ps1)
- **Complexité M et incertitude moyenne.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Les traces synthétiques concordent et les préconditions nécessaires aux premiers effets EU sont explicites, sans valeur fictive.
- **Contrôle.** Exécuter les vecteurs de bus en debug et release puis les tests ARM64, inspecter un écart de chaque type par injection.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Résultats disponibles.** [docs/experiments/M01-contract.md](../../docs/experiments/M01-contract.md), [docs/experiments/M01-arm64.md](../../docs/experiments/M01-arm64.md)
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

## M02 · Démarrage reproductible

### CORE-002

**P0 · DONE · Exécution invitée** — Enchaîner les premiers blocs ARM9

Étendre l’interpréteur sur les opcodes réellement atteints, par famille documentée.

- **But.** Quitter la première attente sans valeur forcée.
- **Dépendances.** [TEST-003](#test-003)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Réutiliser le bus et la trace commune. S’arrêter à chaque effet inconnu et construire un cas minimal avant extension.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-nds/src/machine/tests/boot_blocks.rs](../../crates/sky-nds/src/machine/tests/boot_blocks.rs)
- **Complexité L et incertitude forte.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Le bloc initial débouche sur la première initialisation mémoire vérifiée, à événements vidéo identiques.
- **Contrôle.** Comparer les registres et accès jusqu’au prochain arrêt, puis reproduire l’arrêt sur un témoin synthétique.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/M02-blocks.md](../../docs/experiments/M02-blocks.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md)

### MEM-005

**P0 · DONE · Bus, mémoire et modules** — Charger les modules et les données de démarrage

Modéliser la copie, les zones nulles, les éventuelles transformations locales et les références partagées.

- **But.** Éviter de confondre octets de fichier et instructions réellement visibles.
- **Dépendances.** [CORE-002](#core-002), [ROM-002](#rom-002)
- **Prérequis.** Établir la carte d’adressage par processeur, le mode et la génération de chaque zone.
- **Approche.** Vérifier format, limites et destination avant chaque chargement, suivre génération et effacement.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/boot.rs](../../crates/sky-nds/src/boot.rs), [crates/sky-nds/src/machine/tests/boot_modules.rs](../../crates/sky-nds/src/machine/tests/boot_modules.rs)
- **Complexité L et incertitude forte.** Un miroir, une page modifiée ou une largeur erronée peut atteindre du code périmé.
- **Performance.** Suivre coût par lecture et invalidation, taille des tables et maximum de pages vivantes.
- **Critère.** Les fenêtres réutilisées sont invalidées, les entrées vides restent sans effet et une transformation inconnue s’arrête proprement.
- **Contrôle.** Comparer deux chargements, un retrait, un rechargement et une entrée tronquée. Contrôler les adresses de départ EU par la trace privée.
- **Preuve attendue.** Trace ordonnée des accès, largeurs, générations, erreurs et pression mémoire.
- **Résultats disponibles.** [docs/experiments/M02-modules.md](../../docs/experiments/M02-modules.md)
- **Documentation à tenir à jour.** [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md), [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md)

### CORE-003

**P0 · DONE · Exécution invitée** — Synchroniser ARM7 et ARM9 au démarrage

Identifier les commandes de démarrage, échanges IPC, files, minuteurs et interruptions nécessaires.

- **But.** Distinguer une attente légitime d’un interblocage.
- **Dépendances.** [TEST-003](#test-003)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Éprouver les échanges sur messages synthétiques avant intégration au bus. Refuser les services inconnus avec identifiant précis.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-nds/src/machine/tests/boot_ipc.rs](../../crates/sky-nds/src/machine/tests/boot_ipc.rs)
- **Complexité L et incertitude forte.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Les acquittements sont ordonnés et l’attente expire avec un diagnostic en cas d’absence de réponse.
- **Contrôle.** Répéter les échanges avec un producteur retardé, un mot manquant et une interruption simultanée, puis comparer le dialogue EU.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/M02-ipc.md](../../docs/experiments/M02-ipc.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md)

### MEM-006

**P0 · DONE · Bus, mémoire et modules** — Décrire transferts directs et accès cartouche

Établir largeurs, alignements, délais de transfert et registres de fin nécessaires à la boucle.

- **But.** Alimenter la mémoire et notifier les processeurs sans copier arbitrairement l’image entière.
- **Dépendances.** [MEM-004](#mem-004), [CORE-002](#core-002)
- **Prérequis.** Établir la carte d’adressage par processeur, le mode et la génération de chaque zone.
- **Approche.** Modéliser les transferts visibles via le bus commun, distinguer début, disponibilité, fin et requête d’interruption.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/hardware/transfer.rs](../../crates/sky-nds/src/hardware/transfer.rs), [crates/sky-nds/src/machine/tests/boot_transfers.rs](../../crates/sky-nds/src/machine/tests/boot_transfers.rs)
- **Complexité L et incertitude forte.** Un miroir, une page modifiée ou une largeur erronée peut atteindre du code périmé.
- **Performance.** Suivre coût par lecture et invalidation, taille des tables et maximum de pages vivantes.
- **Critère.** Une écriture concurrente et un transfert partiel suivent le contrat vérifié et ne débordent aucune fenêtre.
- **Contrôle.** Croiser les durées courtes et longues avec passage de ligne et arrêt anticipé, puis vérifier les compteurs d’accès sur le parcours privé.
- **Preuve attendue.** Trace ordonnée des accès, largeurs, générations, erreurs et pression mémoire.
- **Résultats disponibles.** [docs/experiments/M02-transfers.md](../../docs/experiments/M02-transfers.md)
- **Documentation à tenir à jour.** [docs/architecture/MEMORY.md](../../docs/architecture/MEMORY.md), [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md)

### ROM-004

**P0 · DONE · Image et ressources EU** — Ouvrir les ressources utiles à la boucle initiale

Résoudre numéros, chemins et tranches du système de fichiers de la base EU.

- **But.** Rendre les mêmes données disponibles aux services invités et au diagnostic local.
- **Dépendances.** [ROM-002](#rom-002), [ROM-003](#rom-003), [VFS-001](#vfs-001)
- **Prérequis.** Employer des échantillons synthétiques puis, en option, une image locale vérifiée en lecture seule.
- **Approche.** Raccorder l’inventaire validé à une lecture par plages immuables et séparer la base des surcharges.
- **Fichiers connus.** [tools/sky-inspect](../../tools/sky-inspect), [experiments/entry-probe](../../experiments/entry-probe), [tools/sky-inspect/src/resources.rs](../../tools/sky-inspect/src/resources.rs)
- **Complexité M et incertitude moyenne.** Une table valide peut rediriger vers un contenu ou une région erronée.
- **Performance.** Borner lectures et allocations avant de suivre les offsets, relever le pic mémoire.
- **Critère.** L’ordre des requêtes et les octets lus concordent avec la source fournie, sans fichier extrait durable.
- **Contrôle.** Comparer chaque première et dernière plage demandée au lecteur indépendant, sur synthétique puis sur l’image locale seule.
- **Preuve attendue.** Inventaire agrégé, refus attendus et vérification locale de l’original.
- **Résultats disponibles.** [docs/experiments/M02-resource-reader.md](../../docs/experiments/M02-resource-reader.md)
- **Documentation à tenir à jour.** [docs/architecture/RESOURCES.md](../../docs/architecture/RESOURCES.md), [docs/research/DECOMPILATION.md](../../docs/research/DECOMPILATION.md)

### SIM-003

**P0 · DONE · Simulation et échéances** — Atteindre une boucle vidéo reproductible

Piloter les deux processeurs et les services observés pendant le démarrage headless.

- **But.** Établir la première progression mesurable du programme européen.
- **Dépendances.** [MEM-005](#mem-005), [CORE-003](#core-003), [MEM-006](#mem-006), [ROM-004](#rom-004)
- **Prérequis.** Utiliser un temps entier et une origine connue, indépendants du nombre de fenêtres.
- **Approche.** Tracer interruptions, lectures de ressources et présentation des premières images sur une durée virtuelle plafonnée.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/exec-probe](../../experiments/exec-probe), [crates/sky-nds/src/machine/tests/boot_loop.rs](../../crates/sky-nds/src/machine/tests/boot_loop.rs), [crates/sky-nds/src/machine/tests/boot_parity.rs](../../crates/sky-nds/src/machine/tests/boot_parity.rs), [tools/arm64-lab/boot-check.ps1](../../tools/arm64-lab/boot-check.ps1)
- **Complexité XL et incertitude forte.** Un ordre stable peut rester incorrect face à deux événements simultanés.
- **Performance.** Mesurer dette, tranches, cadence réelle et temps CPU hors présentation.
- **Critère.** La boucle produit au moins deux trames successives reconnues par comparaison indépendante, sans réponse fictive ni opération inconnue ignorée.
- **Contrôle.** Rejouer depuis une origine neuve, sans sortie puis avec deux cadences, comparer chaque effet et compter les chemins non couverts.
- **Preuve attendue.** Séquence d’événements, compteurs, reliquats et comparaison explicite des deux hôtes.
- **Résultats disponibles.** [docs/experiments/M02-loop.md](../../docs/experiments/M02-loop.md), [docs/experiments/M02-parity.md](../../docs/experiments/M02-parity.md), [docs/experiments/M02-scanout.md](../../docs/experiments/M02-scanout.md), [docs/experiments/M02-arm64-boot.md](../../docs/experiments/M02-arm64-boot.md)
- **Documentation à tenir à jour.** [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md)

### PERF-002

**P1 · DONE · Performance et énergie** — Mesurer le démarrage et le coût de référence

Relever répartition CPU, lectures, mémoire et coût des traces sur le premier parcours réel.

- **But.** Décider si un générateur apporte un bénéfice avant le menu.
- **Dépendances.** [SIM-003](#sim-003)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Séparer construction, préparation du profil et exécution. Classer les blocs par temps cumulé.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments), [crates/sky-nds/examples/startup-cost.rs](../../crates/sky-nds/examples/startup-cost.rs), [tools/performance/startup.ps1](../../tools/performance/startup.ps1)
- **Complexité M et incertitude moyenne.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Chaque limite du budget est rattachée à une source de coût et à un essai susceptible de l’infirmer.
- **Contrôle.** Chronométrer la fraction de J01 allant du processus à la première boucle vidéo, sans rendu ni slot, à froid et à chaud. Comparer les profils de compilation.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Résultats disponibles.** [docs/experiments/M02-startup-cost.md](../../docs/experiments/M02-startup-cost.md)
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md)

### REPLAY-001

**P1 · DONE · Rejeux** — Versionner les événements nécessaires au rejeu

Définir l’enveloppe locale des actions, éléments externes et origines natives.

- **But.** Rejouer les divergences sans instantané mémoire.
- **Dépendances.** [EXEC-004](#exec-004), [SIM-002](#sim-002)
- **Prérequis.** Partir d’une partie neuve ou d’une sauvegarde normale isolée avec profil identifié.
- **Approche.** Joindre les versions, l’identité de contexte, les instants invités et les sources d’aléa nécessaires, avec tailles bornées.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-core/src/replay.rs](../../crates/sky-core/src/replay.rs)
- **Complexité M et incertitude moyenne.** Un événement externe oublié invalide la reproductibilité.
- **Performance.** Séparer le coût d’enregistrement de celui de la vérification hors ligne.
- **Critère.** Une séquence synthétique reproduit ses effets et une signature étrangère est rejetée avant démarrage.
- **Contrôle.** Injecter un changement d’ordre, de profil et de version séparément, retrouver la première différence ou le refus sans ouvrir le slot du joueur.
- **Preuve attendue.** Versions, instant logique de première différence et tailles, sans état mémoire complet.
- **Résultats disponibles.** [docs/experiments/M02-replay.md](../../docs/experiments/M02-replay.md)
- **Documentation à tenir à jour.** [docs/architecture/REPLAYS.md](../../docs/architecture/REPLAYS.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md)

## M03 · Menu d’origine sur PC

### GFX-004

**P0 · DONE · Rendu et composition** — Composer les premiers écrans du jeu

Relier état vidéo, palettes, plans et sprites observés au compositeur de référence.

- **But.** Rendre visibles le démarrage et le menu sans substitution artistique.
- **Dépendances.** [GFX-003](#gfx-003), [SIM-003](#sim-003)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Comparer les couches intermédiaires localement et étendre les modes seulement selon les besoins du parcours.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab), [crates/sky-nds/src/machine/tests/menu_video.rs](../../crates/sky-nds/src/machine/tests/menu_video.rs)
- **Complexité XL et incertitude forte.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Les deux vues d’origine correspondent aux captures privées aux points de contrôle, avec erreurs explicites pour les modes manquants.
- **Contrôle.** Comparer image complète, priorité, pixels transparents et ordre de présentation à trois points temporels.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Résultats disponibles.** [docs/experiments/M03-video.md](../../docs/experiments/M03-video.md), [docs/experiments/M02-scanout.md](../../docs/experiments/M02-scanout.md)
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### DISPLAY-002

**P0 · DONE · Fenêtres et présentation** — Simuler les deux sorties sur le bureau

Présenter les vues originales sur Windows avec un seul domaine de commandes.

- **But.** Déboguer les deux écrans sans bloquer la console.
- **Dépendances.** [GFX-004](#gfx-004), [INPUT-001](#input-001)
- **Prérequis.** Identifier les sorties disponibles et séparer les horloges de soumission et de couche.
- **Approche.** Valider préalablement tout habillage visible. Adapter inversion, taille, vue combinée et retrait d’une fenêtre sans changer la simulation.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android/display.ps1](../../tools/android/display.ps1), [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [apps/desktop-player/src/session.rs](../../apps/desktop-player/src/session.rs), [apps/desktop-player/src/win.rs](../../apps/desktop-player/src/win.rs)
- **Complexité M et incertitude moyenne.** Une demande de fréquence peut être refusée, et une vue ancienne recevoir une entrée.
- **Performance.** Mesurer médiane et queues de période, lacunes, échéances manquées et temps d’attente.
- **Critère.** Les transitions conservent les deux rôles et les entrées vont uniquement à la vue courante.
- **Contrôle.** Exécuter les combinaisons paysage, fenêtre réduite, inversion, perte de focus et retour aux dimensions natives.
- **Preuve attendue.** Tableau par génération de fenêtre, résolution, cadence et comportement après perte.
- **Résultats disponibles.** [docs/experiments/M03-displays.md](../../docs/experiments/M03-displays.md), [docs/experiments/M03-paint.md](../../docs/experiments/M03-paint.md), [docs/experiments/M03-windows-audio.md](../../docs/experiments/M03-windows-audio.md)
- **Documentation à tenir à jour.** [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md), [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md)

### INPUT-002

**P0 · DONE · Contrôles** — Piloter le menu via commandes logiques

Relier clavier, manette de bureau et pointeur aux registres et actions documentés.

- **But.** Garder un chemin de navigation et d’annulation fiable.
- **Dépendances.** [INPUT-001](#input-001), [SIM-003](#sim-003)
- **Prérequis.** Conserver l’identité de vue et la chronologie des entrées jusqu’à l’action logique.
- **Approche.** Séparer fronts et maintien, répéter uniquement dans les contextes autorisés et purger les actions à la perte de focus.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [apps/android-lab](../../apps/android-lab), [apps/desktop-player/src/controls.rs](../../apps/desktop-player/src/controls.rs)
- **Complexité M et incertitude moyenne.** Un changement de focus peut laisser une action appuyée ou la déclencher deux fois.
- **Performance.** Suivre délai événement-action, allocations et répétitions manquées.
- **Critère.** Une action physique ne produit qu’une activation attendue. La déconnexion ne laisse aucun bouton enfoncé.
- **Contrôle.** Rejouer directions simultanées, maintien, confirmation, annulation et perte de focus entre appui et relâchement.
- **Preuve attendue.** Table des actions, sources et contextes testés, avec annulations et cas limites.
- **Résultats disponibles.** [docs/experiments/M03-input.md](../../docs/experiments/M03-input.md)
- **Documentation à tenir à jour.** [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md)

### ROM-005

**P0 · DONE · Image et ressources EU** — Valider la langue française de l’édition EU

Vérifier la sélection de langue, les pointeurs de texte et l’interprétation du formatage du menu.

- **But.** Garantir la progression dans les dialogues français.
- **Dépendances.** [ROM-004](#rom-004), [SIM-003](#sim-003)
- **Prérequis.** Employer des échantillons synthétiques puis, en option, une image locale vérifiée en lecture seule.
- **Approche.** Relier tables EU aux lecteurs nécessaires et vérifier les références de police. Utiliser uniquement le contenu fourni, localement.
- **Fichiers connus.** [tools/sky-inspect](../../tools/sky-inspect), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-nds/src/machine/tests/menu_language.rs](../../crates/sky-nds/src/machine/tests/menu_language.rs)
- **Complexité L et incertitude forte.** Une table valide peut rediriger vers un contenu ou une région erronée.
- **Performance.** Borner lectures et allocations avant de suivre les offsets, relever le pic mémoire.
- **Critère.** Les cinq langues sont distinguées et les caractères accentués, contrôles et retours du français correspondent à la référence.
- **Contrôle.** Comparer à l’écran trois séquences locales, puis modifier uniquement le choix de langue dans le contexte de test et vérifier la table lue.
- **Preuve attendue.** Inventaire agrégé, refus attendus et vérification locale de l’original.
- **Résultats disponibles.** [docs/experiments/M03-language.md](../../docs/experiments/M03-language.md)
- **Documentation à tenir à jour.** [docs/architecture/RESOURCES.md](../../docs/architecture/RESOURCES.md), [docs/research/DECOMPILATION.md](../../docs/research/DECOMPILATION.md)

### AUDIO-003

**P1 · BLOCKED · Sortie sonore** — Synchroniser les événements sonores invités

Raccorder les commandes et leur chronologie à la file de sortie.

- **But.** Préserver le comportement moteur sans coupler la simulation à un périphérique.
- **Dépendances.** [AUDIO-002](#audio-002), [CORE-003](#core-003)
- **Blocage.** La comparaison PC sous perte de sortie passe. Terminer l’essai de rappel natif Android AUDIO-002 avant la qualification du chemin mobile.
- **Prérequis.** Utiliser des marqueurs ou une sortie silencieuse de test avant les données personnelles.
- **Approche.** Comparer les commandes, les durées et la progression des canaux sur données synthétiques, puis vérifier les repères autorisés de la base locale.
- **Fichiers connus.** [experiments/audio-probe](../../experiments/audio-probe), [crates/sky-core](../../crates/sky-core), [apps/desktop-player/src/audio/route.rs](../../apps/desktop-player/src/audio/route.rs)
- **Complexité L et incertitude forte.** La route ou le focus peut changer pendant un rappel.
- **Performance.** Mesurer temps de rappel, sous-alimentations, profondeur de file et délai au retour.
- **Critère.** Le silence ou la perte de route ne change aucun état invité et les marqueurs gardent leur ordre.
- **Contrôle.** Désactiver puis rétablir la route avec la même trace de menu et relever retards, ruptures et décalage. Ne conserver aucun enregistrement.
- **Preuve attendue.** Compteurs de rappels et transitions, sans enregistrement sonore du joueur.
- **Résultats disponibles.** [docs/experiments/M03-route.md](../../docs/experiments/M03-route.md)
- **Documentation à tenir à jour.** [docs/architecture/AUDIO.md](../../docs/architecture/AUDIO.md), [docs/research/ANDROID.md](../../docs/research/ANDROID.md)

### GAME-001

**P0 · DONE · Parcours et fidélité** — Atteindre le menu français interactif sur PC

Assembler l’exécution initiale et les services requis par le menu d’origine.

- **But.** Obtenir le premier point utilisable et répétable.
- **Dépendances.** [DISPLAY-002](#display-002), [INPUT-002](#input-002), [ROM-005](#rom-005), [PERF-002](#perf-002)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Limiter le premier jalon aux commandes du menu d’origine et tracer les opérations encore manquantes.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect), [apps/desktop-player/src/session/tests/menu.rs](../../apps/desktop-player/src/session/tests/menu.rs)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Le menu apparaît, répond aux deux types de commande, accepte un choix et permet un retour sans divergence connue du chemin testé.
- **Contrôle.** Répéter le démarrage sans slot de J01 puis la navigation d’origine J02 trois fois. Comparer images, transitions et ordre d’effets avec la référence privée.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Résultats disponibles.** [docs/experiments/M03-game.md](../../docs/experiments/M03-game.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### TEST-004

**P1 · DONE · Vérification et reprise** — Enregistrer la référence de menu reproductible

Capturer localement les différences de logique, de texte et d’image du parcours du menu.

- **But.** Protéger l’intégration des changements graphiques ultérieurs.
- **Dépendances.** [GAME-001](#game-001), [REPLAY-001](#replay-001)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Garder les références privées et dériver un diagnostic agrégé sans ressource de jeu.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates), [apps/desktop-player/src/session/tests/menu/regression.rs](../../apps/desktop-player/src/session/tests/menu/regression.rs)
- **Complexité M et incertitude moyenne.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Une modification volontaire d’ordre et un pixel altéré sont détectés séparément. Le coût J02 est documenté.
- **Contrôle.** Rejouer le parcours avec zéro, une et deux sorties puis contrôler les dégradations injectées.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Résultats disponibles.** [docs/experiments/M03-regression.md](../../docs/experiments/M03-regression.md)
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

## M04 · Nouvelle partie et sauvegarde native

### GAME-002

**P0 · DONE · Parcours et fidélité** — Démarrer une partie en français

Traiter les entrées, questions, décisions et enchaînements du prologue d’origine.

- **But.** Créer une origine de partie légitime utilisable par les essais suivants.
- **Dépendances.** [GAME-001](#game-001), [TEST-004](#test-004)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Comparer progression et événements aux choix de la référence et isoler la première instruction ou ressource absente.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/french_start.rs](../../crates/sky-nds/src/machine/tests/french_start.rs)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** La création atteint la première séquence de jeu avec les mêmes choix, propriétés et point de reprise.
- **Contrôle.** Rejouer au moins deux branches différentes avec leurs entrées et vérifier personnages, drapeaux et position sans publier de texte.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Résultats disponibles.** [docs/experiments/M04-start.md](../../docs/experiments/M04-start.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### GAME-003

**P0 · BACKLOG · Parcours et fidélité** — Valider dialogues, scènes et transitions initiales

Suivre le prologue depuis une nouvelle partie jusqu’à la première invite normale constatée, y compris le passage du premier donjon si nécessaire.

- **But.** Préserver choix, pauses, récompenses et sortie sans assistance.
- **Dépendances.** [GAME-002](#game-002), [AUDIO-003](#audio-003)
- **Prérequis.** Documenter l’ordre des scènes et de la première sauvegarde sur une référence européenne indépendante. Partir d’une partie neuve.
- **Approche.** Vérifier l’ordre des événements de script, chargement de carte, caméra, animation et son, en conservant la vitesse native.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/story.rs](../../crates/sky-nds/src/machine/tests/story.rs)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Les premières scènes se terminent aux points de contrôle attendus et les choix ne sont jamais résolus automatiquement.
- **Contrôle.** Rejouer les transitions J07 sans saut avec confirmation immédiate puis tardive aux pauses admises. Vérifier choix et effets sans forcer une invite.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Résultats disponibles.** [docs/experiments/M04-story.md](../../docs/experiments/M04-story.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### SAVE-004

**P0 · BACKLOG · Sauvegardes et slots** — Capturer une sauvegarde normale du programme

Brancher le périphérique de sauvegarde sur une partie isolée du jeu.

- **But.** Conserver l’image native sans enregistrer l’état global du moteur.
- **Dépendances.** [SAVE-003](#save-003), [MEM-006](#mem-006), [GAME-003](#game-003)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Reconnaître la fin de transaction, figer les seuls octets natifs et remettre le travail durable au stockage privé.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android), [tools/tests/normal-save.ps1](../../tools/tests/normal-save.ps1), [crates/sky-nds/src/storage/tests/slot_process.rs](../../crates/sky-nds/src/storage/tests/slot_process.rs)
- **Complexité L et incertitude forte.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Un enregistrement complet se publie et une interruption avant engagement garde la génération précédente.
- **Contrôle.** Rejoindre une invite native. Produire deux sauvegardes normales séparées par une action aux moments autorisés. Recharger depuis un processus neuf et injecter une erreur de publication.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Résultats disponibles.** [docs/experiments/M04-normal.md](../../docs/experiments/M04-normal.md), [docs/experiments/M04-slot-isolation.md](../../docs/experiments/M04-slot-isolation.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### SLOT-001

**P0 · BACKLOG · Sauvegardes et slots** — Relier la partie à une identité de slot

Réserver un emplacement, valider son contexte et le rouvrir dans une session indépendante.

- **But.** Écarter la réutilisation de la mauvaise génération ou du mauvais contenu.
- **Dépendances.** [SAVE-004](#save-004), [SAVE-002](#save-002)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Inscrire version de format, profil, moteur et contexte de contenu dans les annexes. Faire tourner un seul rédacteur par slot.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android), [tools/tests/normal-save.ps1](../../tools/tests/normal-save.ps1), [crates/sky-nds/src/storage/tests/slot_process.rs](../../crates/sky-nds/src/storage/tests/slot_process.rs)
- **Complexité L et incertitude moyenne.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Un slot lié ne peut être repris sous des règles incompatibles. Les autres emplacements restent utilisables.
- **Contrôle.** Alterner deux profils puis deux slots homonymes, interrompre une écriture et recharger depuis le processus suivant.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Résultats disponibles.** [docs/experiments/M04-normal.md](../../docs/experiments/M04-normal.md), [docs/experiments/M04-slot-isolation.md](../../docs/experiments/M04-slot-isolation.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### GAME-004

**P0 · BACKLOG · Parcours et fidélité** — Comparer une partie reprise à une partie continue

Vérifier la première sauvegarde et le retour en jeu sans assistance manuelle du moteur.

- **But.** Établir un point de départ fiable pour les essais de donjon.
- **Dépendances.** [GAME-003](#game-003), [SLOT-001](#slot-001)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Comparer les données contractuellement persistées et documenter les valeurs volatiles qui changent au redémarrage.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/resume_story.rs](../../crates/sky-nds/src/machine/tests/resume_story.rs)
- **Complexité L et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Même progression, équipe, lieu et inventaire aux points de reprise prévus, sans création d’état instantané.
- **Contrôle.** Rejouer la reprise J01 depuis la première sauvegarde normale et comparer à la progression continue. Sur un autre slot, vérifier la consommation de la sauvegarde rapide native à la reprise. Mesurer ouverture et écriture au P95.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Résultats disponibles.** [docs/experiments/M04-resume.md](../../docs/experiments/M04-resume.md), [docs/experiments/M04-isolated-replay.md](../../docs/experiments/M04-isolated-replay.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### REPLAY-002

**P1 · BACKLOG · Rejeux** — Rejouer une origine native en lecture isolée

Versionner les événements externes et l’aléa nécessaires à un parcours réel.

- **But.** Reproduire une divergence sans modifier le slot source.
- **Dépendances.** [REPLAY-001](#replay-001), [GAME-004](#game-004)
- **Prérequis.** Partir d’une partie neuve ou d’une sauvegarde normale isolée avec profil identifié.
- **Approche.** Charger une génération normale immuable, rediriger toutes les écritures vers un espace d’essai neuf et vérifier l’identité à l’ouverture.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-nds/src/machine/tests/isolated_replay.rs](../../crates/sky-nds/src/machine/tests/isolated_replay.rs)
- **Complexité L et incertitude forte.** Un événement externe oublié invalide la reproductibilité.
- **Performance.** Séparer le coût d’enregistrement de celui de la vérification hors ligne.
- **Critère.** Le rejeu reproduit les effets attendus. Une trace altérée échoue au premier point d’écart et le dossier source est inchangé.
- **Contrôle.** Rejouer deux fois le parcours, altérer une seule entrée logique, puis comparer les générations et les droits des fichiers.
- **Preuve attendue.** Versions, instant logique de première différence et tailles, sans état mémoire complet.
- **Résultats disponibles.** [docs/experiments/M04-isolated-replay.md](../../docs/experiments/M04-isolated-replay.md)
- **Documentation à tenir à jour.** [docs/architecture/REPLAYS.md](../../docs/architecture/REPLAYS.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md)

## M05 · Premier donjon fidèle

### GAME-005

**P0 · BACKLOG · Parcours et fidélité** — Reproduire la génération du premier étage

Comparer plan, placements, objets et état des générateurs de hasard à conditions initiales fixées.

- **But.** Détecter une dérive avant le premier déplacement.
- **Dépendances.** [GAME-004](#game-004), [REPLAY-002](#replay-002)
- **Prérequis.** Rejouer le prologue depuis une origine neuve ou une origine native valide sans supposer de sauvegarde normale antérieure au premier étage.
- **Approche.** Observer les appels aléatoires et les choix de placement sans imposer de nouvelles valeurs dans une partie normale.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/floor_origin.rs](../../crates/sky-nds/src/machine/tests/floor_origin.rs)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** La même origine et les mêmes entrées produisent un étage équivalent, y compris les informations que la vue ne doit pas révéler.
- **Contrôle.** Rejouer au moins deux origines et consigner la première différence de séquence pseudo-aléatoire et de topologie si elle existe.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Résultats disponibles.** [docs/experiments/M05-floor.md](../../docs/experiments/M05-floor.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### GAME-006

**P0 · BACKLOG · Parcours et fidélité** — Vérifier déplacements, IA et combats

Valider ordre des tours, collisions, cibles, visibilité, dégâts et effets des capacités.

- **But.** Atteindre une première boucle de jeu fiable.
- **Dépendances.** [GAME-005](#game-005)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Comparer chaque décision du joueur et des alliés ou ennemis aux transitions natives. Garder les actions d’origine comme témoin.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/dungeon_turns.rs](../../crates/sky-nds/src/machine/tests/dungeon_turns.rs)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Un déplacement, une attaque, un échec, un coût et un changement d’état produisent les mêmes effets, sans tour supplémentaire.
- **Contrôle.** Exécuter J04 et un combat à plusieurs acteurs, comparer PV, PP, positions, état aléatoire et décisions après chaque tour.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Résultats disponibles.** [docs/experiments/M05-turns.md](../../docs/experiments/M05-turns.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### GAME-007

**P0 · BACKLOG · Parcours et fidélité** — Valider objets, progression et transitions d’étage

Exercer une collecte, une utilisation, un changement d’étage et une sortie de donjon.

- **But.** Survivre à un renouvellement de carte et de modules chargés.
- **Dépendances.** [GAME-006](#game-006)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Tracer inventaire, consommation de tour, génération suivante et état des missions, y compris les chemins d’échec.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect), [crates/sky-nds/src/machine/tests/dungeon_progress.rs](../../crates/sky-nds/src/machine/tests/dungeon_progress.rs)
- **Complexité L et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Les inventaires, drapeaux et récompenses concordent à la sortie et après sauvegarde normale.
- **Contrôle.** Répéter une progression réussie puis une défaite sur copies séparées, recharger et vérifier historiques et effets persistants.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Résultats disponibles.** [docs/experiments/M05-progress.md](../../docs/experiments/M05-progress.md), [docs/experiments/M04-normal.md](../../docs/experiments/M04-normal.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### PERF-009

**P1 · REVIEW · Performance et énergie** — Réduire le coût du cœur commun sur le premier donjon

Accélérer le calcul des deux écrans et le traitement des périodes de repos.

- **But.** Réduire le temps par trame sans perdre de pixel, de son ou de pas logique.
- **Dépendances.** [PERF-002](#perf-002)
- **Prérequis.** Banc du donjon sur Windows, source locale vérifiée et commandes de référence.
- **Approche.** Comparer les effets cumulés à chaque étape avant de comparer les durées des mêmes parcours.
- **Fichiers connus.** [crates/sky-nds/src/video](../../crates/sky-nds/src/video), [crates/sky-nds/src/machine.rs](../../crates/sky-nds/src/machine.rs), [crates/sky-nds/src/machine/tests/dungeon_cost.rs](../../crates/sky-nds/src/machine/tests/dungeon_cost.rs)
- **Complexité L et incertitude moyenne.** Priorité ou transparence incorrecte, interruption retardée, comparaison sous charge.
- **Performance.** Mesurer la boucle du jeu et les deux écrans hors fenêtre sur le même poste.
- **Critère.** Réduire le temps du parcours mesuré sur PC avec les mêmes observations à chaque étape.
- **Contrôle.** Confronter les cas limites à la référence, rejouer les commandes du donjon et compiler le cœur pour Android ARM64. Recontrôler le P95 de sortie sans compilation concurrente et relancer la validation globale.
- **Preuve attendue.** Temps avant et après, égalité des effets et limites de la mesure.
- **Résultats disponibles.** [docs/experiments/M05-core-cost.md](../../docs/experiments/M05-core-cost.md)
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md)

### PERF-003

**P0 · BACKLOG · Performance et énergie** — Mesurer les chemins coûteux du premier donjon

Classer CPU invité, bus, IA, rendu, audio et chargement par contribution réelle.

- **But.** Choisir où une optimisation vaut le coût de vérification.
- **Dépendances.** [GAME-007](#game-007)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Mesurer état identique avec et sans trace détaillée, puis trier les blocs réellement coûteux et les attentes.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments)
- **Complexité L et incertitude forte.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Un rapport attribue les écarts aux sous-systèmes et isole l’impact de l’instrumentation.
- **Contrôle.** Répéter les fractions accessibles de J04, J05 et J07 dans le premier donjon en mode original. Comparer médianes, queues et pic de mémoire. Reporter le cas de forte densité absent.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md)

### EXEC-008

**P1 · BACKLOG · Exécution invitée** — Statuer sur les premiers blocs compilés du jeu

Essayer sur le chemin privé uniquement les blocs dont le coût le justifie.

- **But.** Retenir le chemin le plus simple qui tient le budget et conserve les effets.
- **Dépendances.** [PERF-003](#perf-003), [EXEC-007](#exec-007)
- **Prérequis.** Figer le jeu d’instructions considéré, ses effets observables et une référence indépendante.
- **Approche.** Générer localement à partir des entrées reconnues, invalider par identité et comparer au chemin de référence. Isoler les sorties privées du build générique.
- **Fichiers connus.** [experiments/exec-probe](../../experiments/exec-probe), [experiments/entry-probe](../../experiments/entry-probe), [crates/sky-core](../../crates/sky-core), [crates/sky-nds/src/machine/tests/block_dispatch.rs](../../crates/sky-nds/src/machine/tests/block_dispatch.rs), [tools/performance/block-dispatch.ps1](../../tools/performance/block-dispatch.ps1)
- **Complexité L et incertitude forte.** Une faute de décodage commune ou un effet répété peut être invisible dans l’état final.
- **Performance.** Mesurer instructions, sorties anticipées, cycles simulés et coût par tranche sur les deux hôtes.
- **Critère.** Chaque bloc retenu passe toutes les comparaisons et réduit un coût mesuré. Les autres restent interprétés avec motif explicite.
- **Contrôle.** Comparer trois processus par chemin, répéter avec une interruption en milieu de bloc et une génération périmée. Mesurer aussi la taille liée.
- **Preuve attendue.** Vecteurs synthétiques, couverture par mode et première différence ou attestation d’égalité.
- **Résultats disponibles.** [docs/experiments/M05-dispatch.md](../../docs/experiments/M05-dispatch.md)
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/research/RECOMPILATION.md](../../docs/research/RECOMPILATION.md)

### TEST-005

**P0 · BACKLOG · Vérification et reprise** — Qualifier le premier donjon sur PC

Conserver un ensemble de passages positifs et négatifs du prologue à la reprise.

- **But.** Disposer d’un critère clair de jouabilité limitée sur le bureau.
- **Dépendances.** [GAME-007](#game-007), [PERF-003](#perf-003)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Comparer les sessions et classer les différences tolérées à partir d’observations originales, avec explication de toute limite.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates), [apps/desktop-player/src/session/tests/desktop.rs](../../apps/desktop-player/src/session/tests/desktop.rs)
- **Complexité M et incertitude forte.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Le parcours complet réussit sans code absent masqué, blocage ou écriture perdue.
- **Contrôle.** Repartir du menu, entrer en donjon, effectuer un combat et un changement d’étage, sortir, sauvegarder et reprendre deux fois.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Résultats disponibles.** [docs/experiments/M05-desktop.md](../../docs/experiments/M05-desktop.md), [docs/experiments/M04-normal.md](../../docs/experiments/M04-normal.md), [docs/experiments/M05-progress.md](../../docs/experiments/M05-progress.md)
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

### BAL-005

**P1 · DONE · Simulation et progression** — Rendre les quinze formes jouables dans les donjons et les équipes

Associer les fiches, courbes, apprentissages, évolutions et rencontres aux tables natives.

- **But.** Rencontrer et recruter les cinq familles dont les quinze formes dans la Forêt Trompeuse, en conservant la Guilde et la Source.
- **Dépendances.** [BAL-004](#bal-004), [GFX-020](#gfx-020)
- **Prérequis.** Version C2SP vérifiée et profils de conception.
- **Approche.** Préparer les données sur le support vérifié avant le démarrage. La livraison courante et les anciennes parties sont suivies par BAL-008.
- **Fichiers connus.** [tools/balance/families.json](../../tools/balance/families.json), [crates/sky-nds/src/families.rs](../../crates/sky-nds/src/families.rs), [crates/sky-nds/src/families](../../crates/sky-nds/src/families), [crates/sky-nds/src/machine/tests/families.rs](../../crates/sky-nds/src/machine/tests/families.rs), [crates/sky-nds/src/selection](../../crates/sky-nds/src/selection), [crates/sky-nds/src/storage.rs](../../crates/sky-nds/src/storage.rs), [crates/sky-art/src](../../crates/sky-art/src), [apps/desktop-player/src/session.rs](../../apps/desktop-player/src/session.rs), [tools/android/player.ps1](../../tools/android/player.ps1), [tools/art/pack.ps1](../../tools/art/pack.ps1), [apps/android-player/src/lib.rs](../../apps/android-player/src/lib.rs)
- **Complexité XL et incertitude forte.** Écrasement de données, échec d’une évolution tardive ou mélange des profils.
- **Performance.** Préparer les ressources une fois hors des boucles d'affichage.
- **Critère.** Rendre les quinze fiches cohérentes aux niveaux 1 à 100, vérifier les rencontres, les règles de recrutement et d’évolution et une reprise sans altérer la source.
- **Contrôle.** Relire les tables, vérifier les identités sur les deux genres, les étages protégés et les données de partie sur PC.
- **Preuve attendue.** Quinze formes, 3 000 cas de niveau, 38 étages, offre acceptée et refusée, recrue conservée à la reprise, contrôles de la Source et des portraits sur PC.
- **Résultats disponibles.** [docs/experiments/BAL-005-familles.md](../../docs/experiments/BAL-005-familles.md)
- **Documentation à tenir à jour.** [docs/features/FAMILLES.md](../../docs/features/FAMILLES.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/KNOWN_LIMITATIONS.md](../../docs/KNOWN_LIMITATIONS.md)

### BAL-006

**P1 · DONE · Combats** — Jouer les capacités signatures et les talents des nouvelles familles

Ajouter les cinq coups et les deux talents manquants de la conception.

- **But.** Conserver les choix de tour, les cibles et les coûts natifs du combat.
- **Dépendances.** [BAL-004](#bal-004)
- **Prérequis.** Contrat des nouvelles formes et relevé des capacités libres.
- **Approche.** Limiter les effets aux actions confirmées du profil supplémentaire.
- **Fichiers connus.** [crates/sky-nds/src/families/abilities.rs](../../crates/sky-nds/src/families/abilities.rs), [crates/sky-nds/src/families/signatures.rs](../../crates/sky-nds/src/families/signatures.rs), [crates/sky-nds/src/families/signatures/battle.rs](../../crates/sky-nds/src/families/signatures/battle.rs), [crates/sky-nds/src/machine/realtime/room.rs](../../crates/sky-nds/src/machine/realtime/room.rs), [crates/sky-nds/src/summary/details.rs](../../crates/sky-nds/src/summary/details.rs)
- **Complexité L et incertitude forte.** Double consommation de PP, mauvais bénéficiaire ou effet répété à chaque image.
- **Performance.** Traiter les actions aux seules frontières utiles.
- **Critère.** Contrôler chaque capacité, chaque talent et les règles de non-cumul avec les valeurs de la conception.
- **Contrôle.** Comparer les effets, les PP et les exclusions aux règles prévues, dans le lecteur et sur la référence du laboratoire.
- **Preuve attendue.** 23 actions en donjon, trois morsures, refus et reprises des effets d’étage sur PC.
- **Résultats disponibles.** [docs/experiments/BAL-005-familles.md](../../docs/experiments/BAL-005-familles.md)
- **Documentation à tenir à jour.** [docs/features/FAMILLES.md](../../docs/features/FAMILLES.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/KNOWN_LIMITATIONS.md](../../docs/KNOWN_LIMITATIONS.md)

### BAL-007

**P1 · DONE · Scénario et équipes** — Proposer les cinq nouvelles bases comme héros et partenaires

Enrichir le questionnaire français et les duos sans supprimer les choix actuels.

- **But.** Relier les réponses au tempérament de chaque héros et proposer chaque famille comme partenaire compatible.
- **Dépendances.** [BAL-004](#bal-004)
- **Prérequis.** Tables et parcours français du prologue sur C2SP.
- **Approche.** Conserver les écrans et commandes d’origine et tester plusieurs parcours avec les deux genres.
- **Fichiers connus.** [crates/sky-nds/src/families/quiz.rs](../../crates/sky-nds/src/families/quiz.rs), [crates/sky-nds/src/families/quiz/questions.rs](../../crates/sky-nds/src/families/quiz/questions.rs), [crates/sky-nds/src/families/quiz/tests.rs](../../crates/sky-nds/src/families/quiz/tests.rs), [crates/sky-nds/src/machine/tests/families/story.rs](../../crates/sky-nds/src/machine/tests/families/story.rs), [apps/desktop-player/src/session/tests/families.rs](../../apps/desktop-player/src/session/tests/families.rs)
- **Complexité XL et incertitude forte.** Choix inatteignable, portrait décalé, dépassement de liste ou blocage du prologue.
- **Performance.** Préparer les questions avant la partie et garder les contrôles instantanés.
- **Critère.** Garder tous les résultats d’origine accessibles et vérifier la présence des cinq familles à chaque rôle.
- **Contrôle.** Vérifier le calcul, le texte affiché, la navigation et la reprise du scénario après le choix du duo.
- **Preuve attendue.** 100 000 simulations, 882 listes de partenaires, cinq duos dans le premier donjon et reprise au chapitre 2 sur PC.
- **Résultats disponibles.** [docs/experiments/BAL-005-familles.md](../../docs/experiments/BAL-005-familles.md)
- **Documentation à tenir à jour.** [docs/features/FAMILLES.md](../../docs/features/FAMILLES.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/KNOWN_LIMITATIONS.md](../../docs/KNOWN_LIMITATIONS.md)

## M06 · Version jouable de test sur Thor

### ANDROID-002

**P0 · BLOCKED · Hôte Android et Thor** — Créer l’hôte joueur hors ligne

Produire un paquet de test distinct du laboratoire avec entrée explicite du matériel privé.

- **But.** Démarrer la version EU sur ARM64 sans incorporer de ressource dans Git ou l’APK générique.
- **Dépendances.** [ANDROID-001](#android-001), [SAVE-002](#save-002), [GAME-001](#game-001)
- **Blocage.** Sky Player code 17 est installé et contient la partie du joueur. Le test d’import sur installation vierge reste à faire sur un emplacement de test distinct, sans rétrograder le lecteur ni effacer de données.
- **Prérequis.** Choisir explicitement l’appareil autorisé. Attendre la disponibilité avant d’ouvrir une activité.
- **Approche.** Valider la maquette d’import avant l’interface. Utiliser le sélecteur système, vérifier l’image dans le stockage privé et isoler tout produit local généré.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android), [apps/android-player/src/CartridgeImport.java](../../apps/android-player/src/CartridgeImport.java), [apps/android-player/src/cartridge.rs](../../apps/android-player/src/cartridge.rs), [apps/android-player/src/ImportActivity.java](../../apps/android-player/src/ImportActivity.java), [apps/android-player/src/ImportView.java](../../apps/android-player/src/ImportView.java)
- **Complexité L et incertitude forte.** Une version d’Android, un pilote ou une fermeture d’écran peuvent invalider le cycle observé.
- **Performance.** Consigner démarrage, PSS, événements de cycle, réveils et pression thermique.
- **Critère.** Le paquet ne démarre qu’après contrôle de la base fournie. Refus et annulation laissent l’installation utilisable hors réseau.
- **Contrôle.** Sur appareil de test autorisé, essayer refus, annulation et copie privée approuvée. Contrôler le contenu du paquet, le démarrage hors ligne et le retour au menu.
- **Preuve attendue.** Version du paquet, état de chaque fenêtre et résultats sans identifiant matériel.
- **Résultats disponibles.** [docs/experiments/M06-import.md](../../docs/experiments/M06-import.md), [docs/experiments/EXP-0032-play.md](../../docs/experiments/EXP-0032-play.md), [docs/experiments/M06-flow.md](../../docs/experiments/M06-flow.md), [docs/experiments/M06-paint.md](../../docs/experiments/M06-paint.md), [docs/experiments/M06-preview.md](../../docs/experiments/M06-preview.md)
- **Documentation à tenir à jour.** [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)

### ANDROID-003

**P0 · BACKLOG · Hôte Android et Thor** — Exécuter le parcours PC en ARM64

Porter les mêmes composants et origines sur l’appareil cible.

- **But.** Vérifier l’exécution croisée avant les options mobiles.
- **Dépendances.** [ANDROID-002](#android-002), [TEST-005](#test-005)
- **Prérequis.** Choisir explicitement l’appareil autorisé. Attendre la disponibilité avant d’ouvrir une activité.
- **Approche.** Séparer les ressources privées des tests synthétiques et valider ABI, gestion des erreurs et reprise de slot.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android), [tools/android/tests/EngineResumeCheck.java](../../tools/android/tests/EngineResumeCheck.java), [tools/android/tests/engine-resume.ps1](../../tools/android/tests/engine-resume.ps1)
- **Complexité L et incertitude forte.** Une version d’Android, un pilote ou une fermeture d’écran peuvent invalider le cycle observé.
- **Performance.** Consigner démarrage, PSS, événements de cycle, réveils et pression thermique.
- **Critère.** Le parcours EU se déroule jusqu’au donjon sous Android et les états comparables concordent avec Windows.
- **Contrôle.** Rejouer le parcours TEST-005 sur les deux hôtes, comparer les états persistants, puis provoquer un redémarrage normal.
- **Preuve attendue.** Version du paquet, état de chaque fenêtre et résultats sans identifiant matériel.
- **Résultats disponibles.** [docs/experiments/M06-jni-resume.md](../../docs/experiments/M06-jni-resume.md)
- **Documentation à tenir à jour.** [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)

### DISPLAY-003

**P0 · BACKLOG · Fenêtres et présentation** — Raccorder les deux vues de jeu à la Thor

Affecter les rôles originaux aux sorties et gérer l’absence, l’inversion et les changements de fréquence.

- **But.** Préserver la navigation en présence d’une seule sortie.
- **Dépendances.** [ANDROID-002](#android-002), [DISPLAY-001](#display-001), [DISPLAY-002](#display-002)
- **Prérequis.** Identifier les sorties disponibles et séparer les horloges de soumission et de couche.
- **Approche.** Réutiliser le contrat de génération par surface, replacer les rôles sur perte et invalider toute ancienne commande tactile.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android/display.ps1](../../tools/android/display.ps1), [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [apps/android-player/src/PlayerInput.java](../../apps/android-player/src/PlayerInput.java), [apps/android-player/src/PlayerSurface.java](../../apps/android-player/src/PlayerSurface.java), [tools/android/tests/displays-host.ps1](../../tools/android/tests/displays-host.ps1)
- **Complexité L et incertitude forte.** Une demande de fréquence peut être refusée, et une vue ancienne recevoir une entrée.
- **Performance.** Mesurer médiane et queues de période, lacunes, échéances manquées et temps d’attente.
- **Critère.** L’état de la partie ne dépend ni de la dalle de lancement, ni de la cadence, ni du retrait de la seconde surface.
- **Contrôle.** Répéter J10 depuis chaque panneau, en mode unique et doublé, avec fermeture de fenêtre pendant un dialogue.
- **Preuve attendue.** Tableau par génération de fenêtre, résolution, cadence et comportement après perte.
- **Résultats disponibles.** [docs/experiments/M06-displays-host.md](../../docs/experiments/M06-displays-host.md)
- **Documentation à tenir à jour.** [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md), [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md)

### INPUT-003

**P0 · BACKLOG · Contrôles** — Qualifier les contrôles physiques et le remapping

Prendre en charge croix, boutons, gâchettes, sticks, entrées supplémentaires, tactile des deux vues et manette externe.

- **But.** Jouer sans commande bloquée et sans conflit involontaire.
- **Dépendances.** [DISPLAY-003](#display-003), [INPUT-002](#input-002)
- **Prérequis.** Conserver l’identité de vue et la chronologie des entrées jusqu’à l’action logique.
- **Approche.** Séparer calibrage, zone morte, événements simultanés et table de commandes réassignables. Faire approuver les écrans de réglage.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [apps/android-lab](../../apps/android-lab), [apps/android-player/src/PlayerActivity.java](../../apps/android-player/src/PlayerActivity.java), [apps/android-player/src/PlayerInput.java](../../apps/android-player/src/PlayerInput.java), [tools/android/tests/ControllerCheck.java](../../tools/android/tests/ControllerCheck.java), [tools/android/tests/controller-host.ps1](../../tools/android/tests/controller-host.ps1)
- **Complexité L et incertitude moyenne.** Un changement de focus peut laisser une action appuyée ou la déclencher deux fois.
- **Performance.** Suivre délai événement-action, allocations et répétitions manquées.
- **Critère.** Le profil original est toujours récupérable et les raccourcis ne rendent ni retour ni confirmation inaccessibles.
- **Contrôle.** Tester chaque source par une interaction humaine consignée, appuis simultanés, déconnexion alors qu’une touche est enfoncée et changement de vue.
- **Preuve attendue.** Table des actions, sources et contextes testés, avec annulations et cas limites.
- **Résultats disponibles.** [docs/experiments/M06-controller.md](../../docs/experiments/M06-controller.md), [docs/experiments/M06-displays-host.md](../../docs/experiments/M06-displays-host.md)
- **Documentation à tenir à jour.** [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md)

### AUDIO-004

**P0 · BACKLOG · Sortie sonore** — Raccorder la sortie audio et le focus Android

Associer le temps invité aux rafales et aux changements de route.

- **But.** Éviter accélération accidentelle, craquement et son persistant en veille.
- **Dépendances.** [ANDROID-003](#android-003), [AUDIO-003](#audio-003)
- **Prérequis.** Utiliser des marqueurs ou une sortie silencieuse de test avant les données personnelles.
- **Approche.** Borner les files et recréer la génération à la réception des signaux du système sans prise de contrôle du volume général.
- **Fichiers connus.** [experiments/audio-probe](../../experiments/audio-probe), [crates/sky-core](../../crates/sky-core), [apps/android-player/src/PlayerAudio.java](../../apps/android-player/src/PlayerAudio.java), [tools/android/tests/AudioFocusCheck.java](../../tools/android/tests/AudioFocusCheck.java), [tools/android/tests/audio-focus.ps1](../../tools/android/tests/audio-focus.ps1)
- **Complexité L et incertitude forte.** La route ou le focus peut changer pendant un rappel.
- **Performance.** Mesurer temps de rappel, sous-alimentations, profondeur de file et délai au retour.
- **Critère.** Les pertes et retours de focus conservent la partie, le volume choisi et les repères sonores attendus.
- **Contrôle.** Comparer casque et sortie disponible sur appareil libre, provoquer une interruption contrôlée et vérifier silence en pause et retour propre.
- **Preuve attendue.** Compteurs de rappels et transitions, sans enregistrement sonore du joueur.
- **Résultats disponibles.** [docs/experiments/M06-focus.md](../../docs/experiments/M06-focus.md)
- **Documentation à tenir à jour.** [docs/architecture/AUDIO.md](../../docs/architecture/AUDIO.md), [docs/research/ANDROID.md](../../docs/research/ANDROID.md)

### THOR-002

**P0 · BACKLOG · Hôte Android et Thor** — Éprouver le cycle de vie en jeu

Enchaîner perte de focus, mise en veille, reprise, recréation de fenêtre et mort du processus de test.

- **But.** Écarter un retour avec ancien pointeur, simulation accélérée ou slot incohérent.
- **Dépendances.** [ANDROID-003](#android-003), [DISPLAY-003](#display-003), [INPUT-003](#input-003), [AUDIO-004](#audio-004)
- **Prérequis.** Choisir explicitement l’appareil autorisé. Attendre la disponibilité avant d’ouvrir une activité.
- **Approche.** Suspendre les producteurs, invalider les générations et distinguer reprise en mémoire et réouverture depuis sauvegarde normale.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude forte.** Une version d’Android, un pilote ou une fermeture d’écran peuvent invalider le cycle observé.
- **Performance.** Consigner démarrage, PSS, événements de cycle, réveils et pression thermique.
- **Critère.** La suspension ne crédite aucun temps invité. Un processus neuf utilise uniquement une sauvegarde valide.
- **Contrôle.** Rejouer J10 depuis dialogue, combat et écriture. Comparer les états avant et après, les ressources vivantes et la cadence au retour.
- **Preuve attendue.** Version du paquet, état de chaque fenêtre et résultats sans identifiant matériel.
- **Documentation à tenir à jour.** [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)

### PERF-004

**P0 · BACKLOG · Performance et énergie** — Fixer la première configuration jouable de la Thor

Évaluer les coûts CPU et GPU sur le premier donjon réel et le bénéfice des blocs compilés.

- **But.** Décider d’un chemin de base sur le matériel cible.
- **Dépendances.** [THOR-002](#thor-002)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Comparer nombre de surfaces et composition à réglages identiques avec l’interpréteur puis, si qualifiés, les blocs compilés.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments)
- **Complexité L et incertitude forte.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Les modes retenus ont des mesures répétables à ×1. Toute limite à 60 Hz est explicitée et associée à un correctif ou à un repli.
- **Contrôle.** Rejouer J01, J02, le premier donjon de J04 et J05 et les interruptions J10 à 60 Hz. Comparer énergie, latence, PSS et queues sur secteur puis en autonomie.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md)

### THOR-003

**P0 · BACKLOG · Hôte Android et Thor** — Qualifier le premier APK jouable sur Thor

Vérifier une installation hors ligne et une session réelle de bout en bout.

- **But.** Pouvoir annoncer un premier parcours jouable avec ses limites exactes.
- **Dépendances.** [PERF-004](#perf-004)
- **Prérequis.** Choisir explicitement l’appareil autorisé. Attendre la disponibilité avant d’ouvrir une activité.
- **Approche.** Contrôler le contenu du paquet, la légitimité des fichiers locaux et les entrées sans assistance ADB pendant la partie.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité M et incertitude forte.** Une version d’Android, un pilote ou une fermeture d’écran peuvent invalider le cycle observé.
- **Performance.** Consigner démarrage, PSS, événements de cycle, réveils et pression thermique.
- **Critère.** Depuis le lanceur, le jeu ouvre le menu français, démarre une partie, termine le premier donjon et recharge normalement sans panne bloquante.
- **Contrôle.** Répéter le chemin sur deux lancements indépendants avec et sans écran secondaire. Conserver un journal privé et publier seulement les résultats agrégés.
- **Preuve attendue.** Version du paquet, état de chaque fenêtre et résultats sans identifiant matériel.
- **Documentation à tenir à jour.** [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)

## M07 · Transport, historique et slots

### SAVE-005

**P1 · BLOCKED · Sauvegardes et slots** — Caractériser une copie WatermelonDS de référence

Confronter un fichier réellement utilisé à la détection par contenu et au profil EU.

- **But.** Repérer les variantes non couvertes avant import en jeu.
- **Dépendances.** [SAVE-001](#save-001)
- **Blocage.** Les deux copies créées par le lecteur passent les contrôles. Il manque une copie réellement utilisée par WatermelonDS, avec version et méthode d’export.
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Identifier version et méthode d’export, obtenir une copie native autorisée, borner la lecture puis comparer aller-retour sans édition.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android), [crates/sky-saves/examples/native-copy.rs](../../crates/sky-saves/examples/native-copy.rs)
- **Complexité M et incertitude forte.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** La copie autorisée est reconnue ou refusée avec un motif vérifiable. L’original conserve ses octets et sa date.
- **Contrôle.** Caractériser taille, enveloppe et sommes par deux lectures, réexporter vers un fichier neuf et comparer localement l’intégralité.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Résultats disponibles.** [docs/experiments/EXP-0003-saves.md](../../docs/experiments/EXP-0003-saves.md), [docs/experiments/EXP-0009-integrity.md](../../docs/experiments/EXP-0009-integrity.md), [docs/experiments/M07-native-copy.md](../../docs/experiments/M07-native-copy.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### SAVE-006

**P0 · BACKLOG · Sauvegardes et slots** — Valider le cycle réel WatermelonDS

Transférer une partie à travers les deux moteurs, en préservant la sauvegarde normale.

- **But.** Prouver l’interopérabilité prioritaire dans les deux sens.
- **Dépendances.** [SAVE-005](#save-005), [THOR-003](#thor-003), [ANDROID-004](#android-004)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Travailler sur copies, importer, jouer une action observable, sauvegarder, exporter, relire et revenir après une nouvelle action.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude forte.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Les deux lecteurs reprennent la progression modifiée au bon point sans altérer la copie initiale, y compris après redémarrage.
- **Contrôle.** Suivre le protocole de SAVE_FORMATS dans les deux sens. Consigner versions, réglages, compatibilité, effets constatés et refus négatifs.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### SAVE-007

**P1 · BACKLOG · Sauvegardes et slots** — Qualifier les autres conteneurs et émulateurs

Séparer melonDS, RetroArch selon le cœur et ses options, DeSmuME et les autres variantes documentées.

- **But.** Éviter une promesse fondée sur une extension seule.
- **Dépendances.** [ANDROID-004](#android-004), [THOR-003](#thor-003)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Contrôler les images .sav, .srm et .dsv de tailles et enveloppes distinctes. Bloquer les formats compressés ou dérivés non qualifiés.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude forte.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Chaque combinaison a un verdict daté et les fichiers inconnus restent intacts.
- **Contrôle.** Rejouer le même aller-retour réel par version, tester faux suffixe, emballage tronqué et copie d’une région différente.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### SLOT-005

**P1 · DONE · Sauvegardes et slots** — Choisir et gérer les sauvegardes du lecteur

Afficher le sélecteur validé au lancement de Windows et Android. Conserver la sauvegarde native de chaque partie.

- **But.** Reconnaître son équipe, reprendre une partie, en créer une autre et revenir à une copie vérifiée sans écraser sa progression.
- **Dépendances.** [SAVE-001](#save-001), [SAVE-002](#save-002)
- **Prérequis.** Maquette approuvée avec le titre Sauvegardes. Contrôles sur copies de laboratoire et sessions isolées.
- **Approche.** Catalogue privé et écran commun aux deux lecteurs. Choisir avant le premier pas. Montrer le duo endormi sur deux paillasses dans la halte du scénario. Archiver de façon réversible et récupérer sur un nouvel emplacement.
- **Fichiers connus.** [crates/sky-nds/src](../../crates/sky-nds/src), [crates/sky-saves/src](../../crates/sky-saves/src), [apps/android-player/src](../../apps/android-player/src), [apps/desktop-player/src](../../apps/desktop-player/src), [tools/android/tests](../../tools/android/tests)
- **Complexité XL et incertitude forte.** Choix périmé, confusion entre copies de même nom, consommation prématurée d’une interruption ou confirmation rejouée.
- **Performance.** Mesurer la lecture du catalogue et le rendu sur poste. Aucune lecture de fichier à chaque trame de jeu.
- **Critère.** Sélecteur et gestion vérifiés sur hôte, deux parties indépendantes, conservation de l’original, apparence conforme à la maquette. La qualification physique reste dans SLOT-002.
- **Contrôle.** Alterner deux parties et rouvrir, provoquer un conflit et une corruption, annuler puis confirmer une archive. Comparer les panneaux à taille réelle, le repli mono et les deux poses de sommeil dans les 44 vues et sur fond neutre.
- **Preuve attendue.** Relevés du stockage, états et comparaisons visuelles sur hôte, compilation du lecteur ARM64 et limites explicites.
- **Résultats disponibles.** [docs/experiments/SLOT-005-selection.md](../../docs/experiments/SLOT-005-selection.md), [docs/experiments/SLOT-005-lecture.md](../../docs/experiments/SLOT-005-lecture.md), [docs/experiments/SLOT-005-haltes.md](../../docs/experiments/SLOT-005-haltes.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/architecture/UI.md](../../docs/architecture/UI.md)

### SLOT-006

**P1 · DONE · Sauvegardes et slots** — Reprendre une sauvegarde automatique propre à chaque partie

Enregistrer l’entrée jouable d’un étage ou d’une carte et conserver la sauvegarde manuelle du même emplacement.

- **But.** Reprendre plusieurs fois une auto. Ouvrir directement la dernière manuelle ou choisir quand l’auto est plus récente. Afficher l’équipe enregistrée et ses sourires.
- **Dépendances.** [SLOT-005](#slot-005)
- **Prérequis.** Maquette interactive validée le 30 décembre. Cartouche européenne contrôlée et profils isolés.
- **Approche.** Faire produire les données par le programme, sans état machine persistant. Publier à part avec l’identité de la génération manuelle. Rendre jusqu’à quatre membres dans le sélecteur commun.
- **Fichiers connus.** [crates/sky-nds/src](../../crates/sky-nds/src), [crates/sky-saves/src](../../crates/sky-saves/src), [apps/android-player/src](../../apps/android-player/src), [apps/desktop-player/src](../../apps/desktop-player/src), [tools/android/tests](../../tools/android/tests)
- **Complexité XL et incertitude forte.** Reprise à un autre endroit, duplication d’une récompense, écrasement de la manuelle, version périmée ou faux succès.
- **Performance.** Mesurer la préparation et la publication sans entrée-sortie bloquante dans le rendu.
- **Critère.** Reprises à froid répétées du même point sur hôte, indépendance de deux slots, manuelle préservée et sélecteur conforme. Qualifier la console séparément.
- **Contrôle.** Comparer la progression et les effets avant et après rechargement, essayer coupure, défilement, changement rapide de choix et panne. Comparer les panneaux à leur résolution réelle.
- **Preuve attendue.** Relevé de reprise, essais de stockage et comparaisons des écrans sur hôte. Limites explicites sur appareil.
- **Résultats disponibles.** [docs/experiments/SLOT-006-auto.md](../../docs/experiments/SLOT-006-auto.md)
- **Documentation à tenir à jour.** [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/UI.md](../../docs/architecture/UI.md)

### SLOT-002

**P1 · BACKLOG · Sauvegardes et slots** — Gérer les emplacements du joueur

Créer, choisir, renommer, dupliquer et supprimer après confirmation, sans quota arbitraire.

- **But.** Isoler chaque partie et rendre l’original identifiable.
- **Dépendances.** [SLOT-001](#slot-001), [THOR-003](#thor-003)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Faire approuver la liste avec états vide, long et endommagé. Distinguer identité, nom affiché, progression attestée, temps, version et mods.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude moyenne.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** La duplication crée une branche indépendante. Suppression annulée, manque de place ou nom invalide préservent les autres parties.
- **Contrôle.** Créer une liste défilante et deux noms identiques, dupliquer, altérer la branche et annuler une suppression. Réouvrir et vérifier temps de jeu, dernière utilisation, versions et mods.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md), [docs/architecture/UI.md](../../docs/architecture/UI.md)

### SLOT-003

**P0 · BACKLOG · Sauvegardes et slots** — Gérer historique, migrations et récupération

Rendre la rétention configurable sans exposer la dernière version valide.

- **But.** Reprendre après une publication ou migration interrompue.
- **Dépendances.** [SLOT-002](#slot-002)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Préparer des générations immuables avec toutes leurs annexes, migrer sur copie, verrouiller le slot et nettoyer uniquement après relecture.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude forte.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Une version plus récente ou un profil inconnu ne sont pas écrasés. Le nettoyage conserve la dernière copie et le nombre choisi de sauvegardes.
- **Contrôle.** Interrompre à chaque étape de publication, migration et purge, simuler espace insuffisant, accès concurrent, corruption et fermeture externe.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### ANDROID-004

**P0 · BACKLOG · Hôte Android et Thor** — Importer et exporter par le sélecteur Android

Gérer le stockage moderne sans droit global ni supposition de renommage atomique externe.

- **But.** Transférer uniquement les données explicitement choisies par le joueur.
- **Dépendances.** [ANDROID-002](#android-002), [SLOT-002](#slot-002)
- **Prérequis.** Choisir explicitement l’appareil autorisé. Attendre la disponibilité avant d’ouvrir une activité.
- **Approche.** Vérifier flux et tailles, écrire localement avant activation, exporter vers un nouveau document et qualifier l’état de relecture.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude forte.** Une version d’Android, un pilote ou une fermeture d’écran peuvent invalider le cycle observé.
- **Performance.** Consigner démarrage, PSS, événements de cycle, réveils et pression thermique.
- **Critère.** Annulation, permission révoquée, lecture courte ou fournisseur défaillant n’affectent aucun slot existant.
- **Contrôle.** Répéter l’import et l’export avec deux fournisseurs autorisés, puis interrompre les flux et contrôler les originaux et la génération locale.
- **Preuve attendue.** Version du paquet, état de chaque fenêtre et résultats sans identifiant matériel.
- **Documentation à tenir à jour.** [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md), [docs/research/AYN_THOR.md](../../docs/research/AYN_THOR.md)

### SLOT-004

**P1 · BACKLOG · Sauvegardes et slots** — Proposer une reprise intelligente

Distinguer arrêt propre, processus tué et anomalie de sauvegarde.

- **But.** Rouvrir le dernier emplacement sûr ou proposer une restauration explicite.
- **Dépendances.** [SLOT-003](#slot-003), [ANDROID-004](#android-004)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Vérifier génération et profil de contenu avant toute action. Faire approuver le parcours d’erreur et d’annulation.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité M et incertitude forte.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Aucune restauration implicite ne remplace la version récente et la reprise utilise une sauvegarde normale valide.
- **Contrôle.** Tester dernière partie valide, version inconnue, profil absent, interruption et restauration annulée, puis désactiver la fonction.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

### BAL-008

**P1 · DONE · Simulation et progression** — Retrouver les quinze formes dans le jeu normal et les parties en cours

Démarrer sur Windows et Android avec les nouvelles espèces et les sauvegardes habituelles.

- **But.** Activer le questionnaire et les rencontres par défaut, sans commande, duplication ou conversion de partie.
- **Dépendances.** [BAL-005](#bal-005), [BAL-006](#bal-006), [BAL-007](#bal-007), [SLOT-006](#slot-006)
- **Prérequis.** Vérification de la cartouche et compatibilité du format de partie existant.
- **Approche.** Utiliser les données de jeu enrichies après contrôle de la cartouche, conserver son identité de sauvegarde et les répertoires habituels.
- **Fichiers connus.** [crates/sky-nds/src/families.rs](../../crates/sky-nds/src/families.rs), [crates/sky-nds/src/machine/tests/families](../../crates/sky-nds/src/machine/tests/families), [apps/desktop-player/src/session.rs](../../apps/desktop-player/src/session.rs), [apps/android-player/src/lib.rs](../../apps/android-player/src/lib.rs), [tools/android/player.ps1](../../tools/android/player.ps1), [tools/art/catalog.ps1](../../tools/art/catalog.ps1)
- **Complexité L et incertitude forte.** Une identité dérivée masque les parties en cours. Un mauvais paquet Android rend la progression inaccessible.
- **Performance.** Une préparation par ouverture. Ne jamais convertir ni réécrire les anciennes générations au démarrage.
- **Critère.** Les deux lecteurs montent automatiquement les quinze formes et conservent le contexte et le catalogue existants. Vérifier la reprise d’une ancienne partie sur PC et la compilation ARM64.
- **Contrôle.** Tester les sauvegardes ordinaires, automatiques et interruptions antérieures. Vérifier les entrées PC et Android, le pack sans option et les limites matérielles séparément.
- **Preuve attendue.** Reprise des générations antérieures, contrôle de l’étage en cours et du nouveau tirage, ouverture Android sur PC, lecteur Windows et APK ARM64 signé.
- **Résultats disponibles.** [docs/experiments/BAL-008-parties.md](../../docs/experiments/BAL-008-parties.md)
- **Documentation à tenir à jour.** [docs/features/FAMILLES.md](../../docs/features/FAMILLES.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/KNOWN_LIMITATIONS.md](../../docs/KNOWN_LIMITATIONS.md)

### SLOT-007

**P1 · DONE · Hôte Android et Thor** — Mettre à jour la Thor en conservant la partie du joueur

Installer le lecteur avec les quinze formes sur la console existante et vérifier les emplacements historiques.

- **But.** Retrouver les nouvelles rencontres sans changer de partie ni remplacer les données existantes.
- **Dépendances.** [BAL-008](#bal-008)
- **Prérequis.** Thor autorisée disponible à l’accueil, paquet et certificat de l’application qui détient la progression vérifiés.
- **Approche.** Contrôler d’abord les emplacements et l’identité de l’application. Utiliser uniquement une mise à jour compatible et vérifier les générations après installation.
- **Fichiers connus.** [tools/android/player.ps1](../../tools/android/player.ps1), [apps/android-player/src/lib.rs](../../apps/android-player/src/lib.rs)
- **Complexité M et incertitude moyenne.** Confondre le lecteur historique et Preview. Interrompre une partie en cours.
- **Performance.** Vérifier la reprise sur la console et distinguer l’installation des essais en jeu.
- **Critère.** La version installée correspond au paquet vérifié et les générations de la partie existante sont conservées.
- **Contrôle.** Contrôler identité, versions, intégrité des sauvegardes et accès au même emplacement sans consommer d’interruption volontaire.
- **Preuve attendue.** Thor ARM64 API 33. Preview code 17 installée, certificat, empreinte du binaire et toutes les générations de la partie principale vérifiés. Lecteur précédent préservé.
- **Résultats disponibles.** [docs/experiments/BAL-008-parties.md](../../docs/experiments/BAL-008-parties.md)
- **Documentation à tenir à jour.** [docs/features/FAMILLES.md](../../docs/features/FAMILLES.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/KNOWN_LIMITATIONS.md](../../docs/KNOWN_LIMITATIONS.md)

### ANDROID-005

**P1 · DONE · Hôte Android et Thor** — Conserver un seul Sky Player sur la Thor

Unifier le nom et le paquet du lecteur sur la console existante et pour les futures installations.

- **But.** Conserver toutes les générations dans le lecteur mis à jour et retirer uniquement l’ancienne application indépendante.
- **Dépendances.** [SLOT-007](#slot-007)
- **Prérequis.** Identifiants, certificats et progression principale vérifiés. Absence de partie en cours.
- **Approche.** Conserver le paquet déjà mis à jour et sa clé, vérifier son nom et ses données, puis désinstaller le paquet historique explicitement demandé.
- **Fichiers connus.** [apps/android-player/AndroidManifest.xml](../../apps/android-player/AndroidManifest.xml), [tools/android/build.ps1](../../tools/android/build.ps1), [tools/android/player.ps1](../../tools/android/player.ps1), [tools/android/tests/player-package.ps1](../../tools/android/tests/player-package.ps1), [tools/release/push.ps1](../../tools/release/push.ps1), [tools/android/release.ps1](../../tools/android/release.ps1), [tools/android/adopt.ps1](../../tools/android/adopt.ps1), [tools/android/tests/PlayerAdoption.java](../../tools/android/tests/PlayerAdoption.java), [apps/android-player/examples/save_promotion.rs](../../apps/android-player/examples/save_promotion.rs)
- **Complexité M et incertitude moyenne.** Confondre les deux noms et supprimer la progression active.
- **Performance.** Aucun changement de la simulation ni traitement supplémentaire dans la boucle.
- **Critère.** Une seule application de jeu, libellé Sky Player et même progression dans le paquet signé compatible.
- **Contrôle.** Vérifier le manifeste, la signature, les données avant et après intervention, puis inventorier les applications installées.
- **Preuve attendue.** Paquet unique signé sur la Thor. Libellé Sky Player et activité vérifiés, toutes les générations de la partie principale conservées après retrait du paquet historique.
- **Résultats disponibles.** [docs/experiments/M06-preview.md](../../docs/experiments/M06-preview.md)
- **Documentation à tenir à jour.** [docs/BUILD.md](../../docs/BUILD.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/RELEASES.md](../../docs/RELEASES.md)

## M08 · Fidélité étendue et accélération

### GAME-008

**P1 · BACKLOG · Parcours et fidélité** — Étendre la progression aux villages et missions

Valider les dialogues à branches, commerces, stockage, équipe, recrutements et missions entre donjons.

- **But.** Détecter les écarts persistants au-delà du premier circuit.
- **Dépendances.** [THOR-003](#thor-003), [GAME-007](#game-007)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Établir des points de contrôle avant et après chaque transaction, choix, recrutement et changement de chapitre.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Les effets sur inventaire, monnaie, équipe, progression et drapeaux concordent aux reprises choisies.
- **Contrôle.** Rejouer J03 et J07 avec refus, acceptation, ressources insuffisantes, entrée et sortie de bâtiment et sauvegarde intermédiaire.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### GAME-009

**P1 · BACKLOG · Parcours et fidélité** — Qualifier les donjons et combats complexes

Étendre météo, affinités, alliés, adversaires nombreux, objectifs spéciaux et changements de règles.

- **But.** Révéler les divergences tardives de simulation et de consommation aléatoire.
- **Dépendances.** [GAME-008](#game-008), [SLOT-003](#slot-003)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Choisir des origines par particularité de donjon et conserver des comparaisons au niveau du tour.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Aucune différence inexpliquée sur les familles qualifiées, les cases non couvertes sont répertoriées.
- **Contrôle.** Exécuter J04 à J07 en variant alliés, objets et conditions de victoire. Comparer les effets durables après sortie et défaite.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### REPLAY-003

**P1 · BACKLOG · Rejeux** — Rejouer des parties entre Windows et Android

Inclure chargements et interruptions dans le contrôle déterministe.

- **But.** Distinguer les divergences de temps hôte et de logique.
- **Dépendances.** [REPLAY-002](#replay-002), [GAME-008](#game-008)
- **Prérequis.** Partir d’une partie neuve ou d’une sauvegarde normale isolée avec profil identifié.
- **Approche.** Journaliser le minimum d’événements non déterministes et fixer la compatibilité des versions. Ignorer présentation et options purement visuelles dans l’état métier.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core)
- **Complexité L et incertitude forte.** Un événement externe oublié invalide la reproductibilité.
- **Performance.** Séparer le coût d’enregistrement de celui de la vérification hors ligne.
- **Critère.** Deux hôtes reproduisent le même parcours et le premier écart localisé sur une entrée altérée.
- **Contrôle.** Rejouer un passage J03–J05 avec variations de cadence et coupure de fenêtre. Contrôler que les slots sources n’ont subi aucune écriture.
- **Preuve attendue.** Versions, instant logique de première différence et tailles, sans état mémoire complet.
- **Documentation à tenir à jour.** [docs/architecture/REPLAYS.md](../../docs/architecture/REPLAYS.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md)

### FF-001

**P1 · BACKLOG · Accélération** — Accélérer la simulation avec un plafond mesuré

Raccorder les vitesses ×1, ×1,5, ×2, ×3, ×4 et ×8 au temps accompli.

- **But.** Réduire l’attente sans supprimer de tour ou d’écriture.
- **Dépendances.** [REPLAY-003](#replay-003), [SIM-001](#sim-001), [PERF-004](#perf-004)
- **Prérequis.** Fixer une origine, un profil et des actions aux mêmes instants simulés.
- **Approche.** Décompter les cycles achevés, conserver le reliquat, rendre la main entre lots bornés et fusionner seulement les présentations devenues inutiles.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/audio-probe](../../experiments/audio-probe)
- **Complexité L et incertitude forte.** Une bascule rapide peut modifier un tour, une confirmation ou un engagement durable.
- **Performance.** Mesurer débit accompli par temps actif, retour à ×1, interruptions et limites thermiques.
- **Critère.** Le débit demandé et réalisé est distinct. Les mêmes entrées produisent les mêmes états, ou la vitesse est désactivée.
- **Contrôle.** Exécuter la portion simulation de J09 pour chaque facteur. Comparer RNG, PV, inventaire, événements, IA, positions et sauvegardes à chaque point d’arrêt. Tester séparément l’audio et les commandes.
- **Preuve attendue.** Comparaison d’états, chronologie des effets et relevés par vitesse.
- **Documentation à tenir à jour.** [docs/features/FAST_FORWARD.md](../../docs/features/FAST_FORWARD.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md)

### FF-002

**P1 · BACKLOG · Accélération** — Contrôler la bascule et la sortie immédiate

Gérer maintien, bascule, raccourci, indicateur de débit réel et plafond par profil.

- **But.** Éviter un choix involontaire ou une accélération persistante.
- **Dépendances.** [FF-001](#ff-001), [INPUT-003](#input-003)
- **Prérequis.** Fixer une origine, un profil et des actions aux mêmes instants simulés.
- **Approche.** Faire valider l’indication et les réglages. Couper la demande sur relâchement, focus perdu ou dialogue protégé. Maintenir les délais de sécurité réels.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/audio-probe](../../experiments/audio-probe)
- **Complexité M et incertitude moyenne.** Une bascule rapide peut modifier un tour, une confirmation ou un engagement durable.
- **Performance.** Mesurer débit accompli par temps actif, retour à ×1, interruptions et limites thermiques.
- **Critère.** Le retour à ×1 se fait à la première frontière sûre et aucun délai de stockage ou confirmation ne se raccourcit.
- **Contrôle.** Tester cent alternances en jeu et en dialogue, débrancher le contrôleur en maintien et vérifier la reprise après veille.
- **Preuve attendue.** Comparaison d’états, chronologie des effets et relevés par vitesse.
- **Documentation à tenir à jour.** [docs/features/FAST_FORWARD.md](../../docs/features/FAST_FORWARD.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md)

### AUDIO-005

**P1 · BACKLOG · Sortie sonore** — Qualifier le son pendant l’accélération

Comparer lecture accélérée, préservation de hauteur, atténuation et silence en fonction des capacités.

- **But.** Préserver un retour net à vitesse normale.
- **Dépendances.** [FF-001](#ff-001), [AUDIO-004](#audio-004)
- **Prérequis.** Utiliser des marqueurs ou une sortie silencieuse de test avant les données personnelles.
- **Approche.** Borner la file, isoler les générations et contrôler la transition sur marqueurs avant écoute locale autorisée.
- **Fichiers connus.** [experiments/audio-probe](../../experiments/audio-probe), [crates/sky-core](../../crates/sky-core)
- **Complexité L et incertitude forte.** La route ou le focus peut changer pendant un rappel.
- **Performance.** Mesurer temps de rappel, sous-alimentations, profondeur de file et délai au retour.
- **Critère.** Chaque politique retenue a un coût, une limite de vitesse et un délai mesurés. Une file ancienne ne peut se rejouer après reprise.
- **Contrôle.** Rejouer J09 et EXP-0010 avec le backend réel, chronométrer la première donnée fraîche, les ruptures et la resynchronisation.
- **Preuve attendue.** Compteurs de rappels et transitions, sans enregistrement sonore du joueur.
- **Documentation à tenir à jour.** [docs/architecture/AUDIO.md](../../docs/architecture/AUDIO.md), [docs/research/ANDROID.md](../../docs/research/ANDROID.md)

### FF-003

**P2 · BACKLOG · Accélération** — Décider du régime sans plafond

Étudier un budget de travail borné sans cible numérique de vitesse.

- **But.** Éviter un blocage de l’interface ou une chauffe excessive.
- **Dépendances.** [FF-002](#ff-002), [AUDIO-005](#audio-005)
- **Prérequis.** Fixer une origine, un profil et des actions aux mêmes instants simulés.
- **Approche.** Rendre le contrôle régulièrement, mesurer le débit accompli et définir un repli thermique. Désactiver le mode si l’essai échoue.
- **Fichiers connus.** [crates/sky-core/src/clock.rs](../../crates/sky-core/src/clock.rs), [experiments/trace-probe](../../experiments/trace-probe), [experiments/audio-probe](../../experiments/audio-probe)
- **Complexité M et incertitude forte.** Une bascule rapide peut modifier un tour, une confirmation ou un engagement durable.
- **Performance.** Mesurer débit accompli par temps actif, retour à ×1, interruptions et limites thermiques.
- **Critère.** Un verdict justifié est établi sur l’entrée, les limites thermiques et le retour à ×1. Le mode dangereux reste indisponible.
- **Contrôle.** Comparer J09 puis J13 à durée réelle égale et progression égale, avec interruptions et pression mémoire.
- **Preuve attendue.** Comparaison d’états, chronologie des effets et relevés par vitesse.
- **Documentation à tenir à jour.** [docs/features/FAST_FORWARD.md](../../docs/features/FAST_FORWARD.md), [docs/architecture/TIME_MANAGEMENT.md](../../docs/architecture/TIME_MANAGEMENT.md)

### PERF-005

**P1 · BACKLOG · Performance et énergie** — Qualifier chaque multiplicateur soutenu

Mesurer les plafonds réellement tenus par scène et état thermique.

- **But.** Éviter l’affichage d’une vitesse garantie fictive.
- **Dépendances.** [FF-002](#ff-002), [AUDIO-005](#audio-005), [GAME-009](#game-009)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Comparer trois répétitions, à froid et à chaud, avec son et double écran, puis mesurer l’énergie à travail égal.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments)
- **Complexité L et incertitude forte.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Une grille de vitesses soutenues identifie le premier facteur limitant et le repli pour chaque scène.
- **Contrôle.** Comparer J04, J05, J09 et J13. Rejeter les vitesses qui modifient une trace ou dépassent les seuils de retour.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md)

## M09 · Profils SkyTemple et contenu

### VFS-002

**P1 · BACKLOG · Ressources et compatibilité** — Monter des paquets déclaratifs locaux

Valider manifestes, dépendances, versions, ordre et budgets avant publication d’une vue.

- **But.** Écarter les ressources manquantes, archives piégées et couches contradictoires.
- **Dépendances.** [VFS-001](#vfs-001), [ROM-004](#rom-004), [SLOT-003](#slot-003)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Préparer les couches en zone privée limitée, lier à des rôles de confiance puis publier ou conserver la dernière vue connue.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité L et incertitude moyenne.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Les chemins invalides, expansions excessives et dépendances cycliques sont refusés sans exécuter de programme tiers.
- **Contrôle.** Tester archive synthétique avec liens, doublons normalisés, ordre inversé, profil désactivé et interruption de montage.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### SKY-001

**P1 · BACKLOG · Ressources et compatibilité** — Qualifier les niveaux 1 et 2 séparément

Éprouver ressources visuelles, tables, statistiques, objets, capacités, donjons, textes et traductions.

- **But.** Connaître les cas qui restent dynamiques et ceux qui modifient la progression.
- **Dépendances.** [VFS-002](#vfs-002), [GAME-009](#game-009)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Valider formats et références avant lecture. Classer portraits, sprites, palettes et décors séparément des données de jeu.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité L et incertitude forte.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Le verdict de chaque famille précise versions, impact sur cache, rendu, état, sauvegardes et suivi, avec refus des usages inconnus.
- **Contrôle.** Rejouer J11 sur base identique, un changement à la fois, puis les combinaisons admises. Retirer les couches et vérifier la base.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### SKY-002

**P1 · BACKLOG · Ressources et compatibilité** — Qualifier les scripts du niveau 3

Contrôler événements, dialogues, cartes, missions, scènes et points d’entrée de scripts personnalisés.

- **But.** Isoler les comportements nouveaux sans importer un moteur de scripts hôte.
- **Dépendances.** [SKY-001](#sky-001), [ROM-005](#rom-005)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Valider index de commande, opérandes, références, portions de texte et conditions de rechargement. Interdire les commandes non couvertes.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité XL et incertitude forte.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Une branche modifiée validée reprend son état attendu et toute instruction inconnue donne une incompatibilité avant engagement.
- **Contrôle.** Comparer une séquence synthétique, une variante locale autorisée et un script tronqué. Vérifier choix, français, déclencheurs et reprise.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### SKY-003

**P1 · BACKLOG · Ressources et compatibilité** — Identifier le niveau 4 et les limites étendues

Traiter les tables agrandies, nouveaux identifiants, ressources ajoutées et variantes de stockage.

- **But.** Ne pas appliquer des limites originales à une extension incompatible.
- **Dépendances.** [SKY-002](#sky-002), [MEM-005](#mem-005)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Établir un schéma versionné par extension avec vérification des références, dénominateurs et identité d’import.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité XL et incertitude forte.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Chaque extension qualifiée possède une limite mesurée et une politique de progression, de migration et de refus.
- **Contrôle.** Exercer une table à sa limite, au-delà, avec un identifiant manquant et une sauvegarde d’un autre schéma. Contrôler le retour à Vanilla.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### SKY-004

**P1 · BACKLOG · Ressources et compatibilité** — Détecter et isoler le niveau 5

Distinguer code ARM, fonctions nouvelles, modifications d’overlays et dépendances de traduction.

- **But.** Éviter le réemploi de blocs compilés pour une image différente.
- **Dépendances.** [SKY-003](#sky-003), [EXEC-008](#exec-008)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Réinventorier les zones touchées. Interpréter le domaine reconnu, régénérer localement si requis ou refuser explicitement. Aucun code natif hôte issu d’un mod.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité XL et incertitude forte.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Une mutation à adresse identique invalide le chemin ancien. Chaque scénario a un verdict limité à la version testée.
- **Contrôle.** Répéter les injections de EXP-0020 puis un profil local autorisé. Vérifier invalidation du code, événements, sauvegardes et retour à la base.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Résultats disponibles.** [docs/experiments/EXP-0020-generated.md](../../docs/experiments/EXP-0020-generated.md)
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### MOD-001

**P1 · BACKLOG · Ressources et compatibilité** — Gérer les profils de contenu

Ajouter, consulter, ordonner, activer, désactiver et retirer les paquets avec leurs versions.

- **But.** Conserver une base sans mods et une association explicite aux parties.
- **Dépendances.** [VFS-002](#vfs-002), [SKY-001](#sky-001), [CONFIG-001](#config-001)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Faire approuver les écrans de liste, de conflit et de récupération. Valider le profil entier avant sa publication.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité L et incertitude moyenne.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Le joueur peut restaurer la configuration précédente, les dépendances cassées sont expliquées et les parties incompatibles restent intactes.
- **Contrôle.** Exercer une liste vide, une liste défilante, conflit, mise à niveau, retour arrière, suppression et reprise de slot.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### MOD-002

**P1 · BACKLOG · Ressources et compatibilité** — Importer une image modifiée ou un correctif fourni

Différencier profil déclaratif, image complète, correctif différentiel et installateur exécutable.

- **But.** Décider du besoin de régénération sans exécution arbitraire sur l’hôte.
- **Dépendances.** [MOD-001](#mod-001), [SKY-004](#sky-004)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Contrôler identité de base, taille de résultat et provenance puis soumettre au même inventaire. Refuser les installateurs et formats inconnus.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité L et incertitude forte.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Une mauvaise base ou un patch incompatible ne modifie aucun fichier d’origine. Un correctif admissible a une identité de résultat propre.
- **Contrôle.** Comparer image de test et résultat d’un correctif synthétique. Tester mauvaise révision, erreur de taille et retour à la base.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md)

### SAVE-008

**P1 · BACKLOG · Sauvegardes et slots** — Vérifier la compatibilité des parties modifiées

Croiser niveaux SkyTemple, schémas natifs et émulateurs qualifiés.

- **But.** Éviter perte de données et attributions erronées lors d’un changement de profil.
- **Dépendances.** [MOD-002](#mod-002), [SAVE-007](#save-007)
- **Prérequis.** Travailler sur des données synthétiques ou copies isolées. Conserver l’original et l’identité du profil.
- **Approche.** Établir une matrice par schéma et version, migrer uniquement des copies avec transformations réversibles documentées.
- **Fichiers connus.** [crates/sky-saves](../../crates/sky-saves), [apps/android-lab](../../apps/android-lab), [tools/android](../../tools/android)
- **Complexité L et incertitude forte.** Une publication incomplète ou une mauvaise région peut compromettre la dernière copie valide.
- **Performance.** Suivre latence de synchronisation, espace maximal, contention et délais d’interface.
- **Critère.** Chaque couple testé indique import, reprise, export et suivi séparément, sans promouvoir le simple succès du parseur.
- **Contrôle.** Rejouer les boucles WatermelonDS sur profils admis, puis tenter une reprise volontairement incompatible. Vérifier le refus et les octets initiaux.
- **Preuve attendue.** Historique des générations, résultats d’intégrité et comparaison des octets sans contenu privé.
- **Documentation à tenir à jour.** [docs/architecture/SAVES.md](../../docs/architecture/SAVES.md), [docs/architecture/SAVE_SLOTS.md](../../docs/architecture/SAVE_SLOTS.md), [docs/research/SAVE_FORMATS.md](../../docs/research/SAVE_FORMATS.md)

## M10 · Présentation et interfaces

### GFX-005

**P1 · BACKLOG · Rendu et composition** — Mettre à l’échelle sans instabilité

Offrir échelle entière, pixels nets, choix de définition et repli aux proportions d’origine.

- **But.** Conserver la lisibilité et la direction artistique sur les deux panneaux.
- **Dépendances.** [GFX-004](#gfx-004), [THOR-003](#thor-003)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Séparer définition des ressources, définition de composition et sortie. Convertir les positions subpixel selon la règle de caméra retenue.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité L et incertitude forte.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Aucun bord déformé ou instable sur déplacement lent et retour exact au mode original.
- **Contrôle.** Comparer J04 et J07 à plusieurs tailles, grille en damier, défilement lent, ratios différents et inversion.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-006

**P1 · BACKLOG · Rendu et composition** — Élargir le champ de vision sans révéler la carte

Distinguer champ réellement rendu et étirement du framebuffer.

- **But.** Adapter le cadrage aux écrans en conservant visibilité et équilibre.
- **Dépendances.** [GFX-005](#gfx-005), [GAME-009](#game-009), [SKY-002](#sky-002)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Identifier plans, limites et données autorisées. Revenir au cadrage original dans les scènes non reconnues et sur les profils incertains.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité XL et incertitude forte.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Aucun ennemi, piège ou détail non découvert n’apparaît plus tôt. Les scripts restent cadrés et le chemin de repli fonctionne.
- **Contrôle.** Comparer bords et angles de carte, brouillard, cinématiques, zoom et J06 sur deux ratios. Comparer aussi les événements et les cibles logiques.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-007

**P2 · BACKLOG · Rendu et composition** — Interpoler caméra, mouvements et transitions

Lisser les éléments dont les états précédents et courants sont compatibles.

- **But.** Découpler animation perçue et fréquence des tours.
- **Dépendances.** [GFX-005](#gfx-005), [REPLAY-003](#replay-003)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Marquer les coupures, changements de carte et téléportations. Régler caméra, déplacements, animation et transitions séparément.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité L et incertitude forte.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** La vue interpolée ne change pas les positions logiques, les durées, les collisions ou les actions disponibles.
- **Contrôle.** Comparer le même rejeu à 60 et 120 Hz avec les quatre options seules et combinées. Contrôler les ruptures et la désactivation.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-008

**P2 · BACKLOG · Rendu et composition** — Gérer les textures haute définition et le préchargement

Charger les remplacements compatibles, atlas, polices et ressources probables de la scène suivante.

- **But.** Réduire les à-coups sans conserver deux générations sans limite.
- **Dépendances.** [GFX-005](#gfx-005), [MOD-001](#mod-001)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Utiliser une clé par source, version, variante et profil. Fixer un budget d’éviction et conserver l’original accessible.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité L et incertitude moyenne.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Un paquet manquant ou une alerte mémoire rend la main sans perte visuelle ni ressource encore référencée libérée.
- **Contrôle.** Comparer J07 et J11 à froid puis à chaud, retirer un paquet en transition et déclencher la pression mémoire.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-009

**P2 · BACKLOG · Rendu et composition** — Qualifier les éclairages et les ombres 2D

Proposer sources configurables, ombres dynamiques et ombres de contact indépendantes.

- **But.** Préserver la lisibilité des personnages et le contraste du pixel art.
- **Dépendances.** [GFX-007](#gfx-007), [GFX-008](#gfx-008)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Faire valider une image directrice et chaque état de qualité. Restreindre les calculs aux zones visibles et aux couches identifiées.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité L et incertitude forte.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** La désactivation reproduit le témoin. Aucune ombre ne signale un acteur masqué. Chaque niveau tient son budget mesuré.
- **Contrôle.** Comparer J06 de jour et de nuit, changement de zone et bord visible. Tester lumière seule, ombre de contact seule, refus des ombres portées sans lumière, puis combinaisons admises.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-010

**P2 · BACKLOG · Rendu et composition** — Séparer météo, particules, profondeur et parallaxe

Découpler effets visuels et météo logique, préserver les plans de scène et l’ordre des sprites.

- **But.** Éviter toute interaction du décor avec les décisions de jeu.
- **Dépendances.** [GFX-007](#gfx-007), [GFX-008](#gfx-008)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Employer des générateurs visuels séparés et des limites de particules par niveau. Désactiver la parallaxe sur les plans incompatibles.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité L et incertitude forte.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Le même rejeu conserve les états et le hasard du jeu à chaque niveau, sans apparition d’éléments dissimulés.
- **Contrôle.** Comparer J06 aux différentes qualités puis à ×4 (ou vitesse qualifiée sur profil identique, écart consigné) avec une transition et un profil de carte inconnu. Mesurer surdessin et charge de transfert.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### GFX-011

**P2 · BACKLOG · Rendu et composition** — Valider shaders et caches de pipelines

Distinguer post-traitement interne et extensions visuelles de confiance.

- **But.** Éviter compilation bloquante et réemploi invalide après mise à jour.
- **Dépendances.** [GFX-008](#gfx-008), [MOD-002](#mod-002)
- **Prérequis.** Fixer la vue de référence, l’ordre des couches et les conditions du pilote.
- **Approche.** Limiter les variantes et l’interface des shaders. Préparer hors trame et associer contenu, version, pilote et disposition aux caches.
- **Fichiers connus.** [experiments/gpu-probe](../../experiments/gpu-probe), [apps/android-lab](../../apps/android-lab)
- **Complexité L et incertitude forte.** Une optimisation peut altérer un seul pixel, la visibilité ou l’ordre de transparence.
- **Performance.** Mesurer CPU de préparation, temps GPU, mémoire de textures et périodes sur les deux surfaces.
- **Critère.** Une variante invalide ou trop coûteuse retrouve le rendu standard. Une modification de pilote ou de contenu invalide le cache.
- **Contrôle.** Tester J01 et J06 à froid, à chaud, cache tronqué et mauvais pilote. Compter compilations inattendues et vérifier le retour sans option.
- **Preuve attendue.** Comparaison locale des pixels, statistiques CPU et GPU, anomalies et repli.
- **Documentation à tenir à jour.** [docs/architecture/RENDERER.md](../../docs/architecture/RENDERER.md), [docs/features/VISUAL_ENHANCEMENTS.md](../../docs/features/VISUAL_ENHANCEMENTS.md)

### DISPLAY-004

**P2 · BACKLOG · Fenêtres et présentation** — Qualifier la cadence adaptative et le 120 Hz

Réduire les rafraîchissements au repos et étudier 120/60 en mouvement.

- **But.** Conserver une interaction rapide sans imposer de coût énergétique permanent.
- **Dépendances.** [DISPLAY-003](#display-003), [PERF-005](#perf-005), [GFX-007](#gfx-007)
- **Prérequis.** Identifier les sorties disponibles et séparer les horloges de soumission et de couche.
- **Approche.** Détecter les changements de vue, mesurer le compositeur, tester les interactions qui réveillent les deux sorties et garder 60 Hz en repli.
- **Fichiers connus.** [apps/android-lab](../../apps/android-lab), [tools/android/display.ps1](../../tools/android/display.ps1), [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs)
- **Complexité L et incertitude forte.** Une demande de fréquence peut être refusée, et une vue ancienne recevoir une entrée.
- **Performance.** Mesurer médiane et queues de période, lacunes, échéances manquées et temps d’attente.
- **Critère.** Les modes non tenus sont écartés. Le réveil d’une vue ne modifie aucun état simulé et la cadence observée est documentée.
- **Contrôle.** Comparer lecture de texte, menu immobile, navigation et J10. Mesurer images tardives, réactivité et énergie de J13.
- **Preuve attendue.** Tableau par génération de fenêtre, résolution, cadence et comportement après perte.
- **Documentation à tenir à jour.** [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md), [docs/architecture/PLATFORM.md](../../docs/architecture/PLATFORM.md)

### UI-001

**P1 · BACKLOG · Ergonomie et commandes** — Exposer un modèle de vue versionné

Regrouper lecture de l’état, commandes permises, localisation et destinations sans adresses mémoire dans les écrans.

- **But.** Conserver la cohérence entre interfaces originales et améliorées.
- **Dépendances.** [GAME-009](#game-009), [DISPLAY-003](#display-003), [SKY-002](#sky-002)
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Définir des vues immuables par scène avec générations et données indisponibles explicites. Valider chaque commande côté simulation.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité L et incertitude forte.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** Une commande obsolète ou un profil inconnu ne déclenche aucun effet. Les vues restent exploitables en français et à un seul écran.
- **Contrôle.** Comparer les faits visibles au témoin à chaque étape de J02, J03 et J04. Injecter une référence expirée.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### UI-002

**P1 · BACKLOG · Ergonomie et commandes** — Préparer les maquettes en contexte

Montrer donjon, village, menu, boutique, dialogue, cinématique, mission et sauvegarde avec chemin d’ouverture et de sortie.

- **But.** Définir les informations essentielles de chaque panneau avant implémentation.
- **Dépendances.** [UI-001](#ui-001)
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Conserver action et informations urgentes en haut. Présenter en bas carte, équipe, PV, inventaire et capacités, avec alternatives inversée et simple.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité M et incertitude moyenne.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** L’utilisateur peut vérifier navigation, textes français longs, liste vide et défilante, indisponibilité et confirmation avant de choisir.
- **Contrôle.** Comparer chaque état à ses écrans voisins et aux commandes existantes. Enregistrer les variantes présentées sans supposer de validation.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### UI-003

**P1 · BLOCKED · Ergonomie et commandes** — Intégrer les vues approuvées et les polices lisibles

Raccorder menus modernes et originaux aux mêmes commandes, avec tactile et manette.

- **But.** Rendre les parcours approuvés utilisables sans casser les scènes anciennes.
- **Dépendances.** [UI-002](#ui-002), [GFX-005](#gfx-005)
- **Blocage.** Validation explicite des maquettes requise après UI-002, avant toute nouvelle interface.
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Adapter les tailles de texte, métriques des polices, accents, focus et retour aux dimensions des deux écrans. Préserver une sortie de secours vers l’interface d’origine.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité L et incertitude forte.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** Les captures de l’application et les maquettes approuvées concordent à échelle égale. Tous les chemins offrent une annulation ou une sortie prévue.
- **Contrôle.** Exécuter J02, J03 et la navigation de J08 sans exiger tri ou zoom. Comparer géométrie, contours, glyphes, défilement et cadrage en français, liste vide puis longue.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### MOD-003

**P2 · BACKLOG · Ressources et compatibilité** — Charger des thèmes d’interface déclaratifs

Accepter un thème validé par rôle sans changer les commandes ni l’état lu.

- **But.** Conserver l’ergonomie même si des éléments visuels manquent.
- **Dépendances.** [MOD-001](#mod-001), [UI-003](#ui-003)
- **Prérequis.** Identifier la base de confiance, les rôles, la version de format et la composition des couches.
- **Approche.** Vérifier variantes, bordures, tailles et contraste. Retrouver le thème livré lors d’une incompatibilité.
- **Fichiers connus.** [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs), [tools/sky-inspect](../../tools/sky-inspect), [experiments/trace-probe](../../experiments/trace-probe)
- **Complexité M et incertitude moyenne.** Une dépendance, une référence ou une modification de code peut se cacher dans des données.
- **Performance.** Mesurer montage, pic transitoire, recherche à chaud et coût d’invalidation.
- **Critère.** Le focus, le texte et les cibles restent utilisables. Le retour au thème d’origine est intégral.
- **Contrôle.** Appliquer un thème partiel puis une mise à niveau et un retrait sur les états longs et courts du menu.
- **Preuve attendue.** Matrice versionnée par profil, cas refusés, effet sur les slots et repli vérifié.
- **Documentation à tenir à jour.** [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/research/MOD_COMPATIBILITY.md](../../docs/research/MOD_COMPATIBILITY.md), [docs/features/MODDING.md](../../docs/features/MODDING.md), [docs/architecture/UI.md](../../docs/architecture/UI.md)

### CONFIG-002

**P1 · BACKLOG · Configuration et profils** — Gérer réglages globaux et réglages par partie

Raccorder prévisualisation, validation, migration, réinitialisation et activation différée.

- **But.** Laisser choisir Vanilla, Enhanced ou Custom sans transition dangereuse.
- **Dépendances.** [CONFIG-001](#config-001), [MOD-001](#mod-001), [SLOT-003](#slot-003), [UI-003](#ui-003)
- **Prérequis.** Connaître portée, valeurs par défaut, dépendances et moment d’application de chaque option.
- **Approche.** Versionner les schémas, comparer l’effet avant publication et faire respecter l’instant immédiat, scène, rechargement ou redémarrage.
- **Fichiers connus.** [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs), [crates/sky-core/src/config](../../crates/sky-core/src/config), [tools/xtask/src/features.rs](../../tools/xtask/src/features.rs)
- **Complexité L et incertitude moyenne.** Un choix accepté isolément peut invalider un slot ou une combinaison en cours.
- **Performance.** Mesurer préparation, publication et surcoût résiduel désactivé.
- **Critère.** Aucune combinaison refusée ne change l’état courant. Un document inconnu reste disponible pour restauration.
- **Contrôle.** Exercer les couples du registre et les combinaisons critiques à trois options. Vérifier défauts, profils et changement d’un slot actif.
- **Preuve attendue.** Document synthétique versionné, décision de transition et comparaison des profils.
- **Documentation à tenir à jour.** [docs/architecture/CONFIGURATION.md](../../docs/architecture/CONFIGURATION.md), [docs/architecture/FEATURE_FLAGS.md](../../docs/architecture/FEATURE_FLAGS.md), [docs/features/PROFILES.md](../../docs/features/PROFILES.md)

### CONFIG-003

**P2 · BACKLOG · Configuration et profils** — Échanger les configurations sans ressources

Exporter puis importer commandes, profils graphiques et listes de mods versionnées.

- **But.** Transporter les préférences sans exposer de fichier personnel.
- **Dépendances.** [CONFIG-002](#config-002), [ANDROID-004](#android-004)
- **Prérequis.** Connaître portée, valeurs par défaut, dépendances et moment d’application de chaque option.
- **Approche.** Omettre contenu de jeu, chemins absolus, identifiants matériels et secrets. Détecter les dépendances manquantes avant application.
- **Fichiers connus.** [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs), [crates/sky-core/src/config](../../crates/sky-core/src/config), [tools/xtask/src/features.rs](../../tools/xtask/src/features.rs)
- **Complexité M et incertitude moyenne.** Un choix accepté isolément peut invalider un slot ou une combinaison en cours.
- **Performance.** Mesurer préparation, publication et surcoût résiduel désactivé.
- **Critère.** Un retour sur appareil neuf retrouve les valeurs compatibles et signale les autres sans activer de couche absente.
- **Contrôle.** Comparer les documents normalisés aller-retour, puis tester version future, migration, document tronqué et restauration des défauts.
- **Preuve attendue.** Document synthétique versionné, décision de transition et comparaison des profils.
- **Documentation à tenir à jour.** [docs/architecture/CONFIGURATION.md](../../docs/architecture/CONFIGURATION.md), [docs/architecture/FEATURE_FLAGS.md](../../docs/architecture/FEATURE_FLAGS.md), [docs/features/PROFILES.md](../../docs/features/PROFILES.md)

### INPUT-004

**P2 · BACKLOG · Contrôles** — Configurer les vibrations

Distinguer retour intégré et contrôleurs externes, intensité, catégories et arrêt.

- **But.** Éviter les vibrations bloquées ou imposées sur un appareil non compatible.
- **Dépendances.** [INPUT-003](#input-003), [CONFIG-002](#config-002)
- **Prérequis.** Conserver l’identité de vue et la chronologie des entrées jusqu’à l’action logique.
- **Approche.** Découvrir les capacités de chaque sortie et limiter les événements répétés. Respecter les réglages système et couper en arrière-plan.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [apps/android-lab](../../apps/android-lab)
- **Complexité M et incertitude moyenne.** Un changement de focus peut laisser une action appuyée ou la déclencher deux fois.
- **Performance.** Suivre délai événement-action, allocations et répétitions manquées.
- **Critère.** Une sortie absente reste sans effet et la désactivation arrête tout retour actif.
- **Contrôle.** Tester les niveaux sur matériel compatible avec confirmation humaine, déconnecter pendant un retour puis perdre le focus.
- **Preuve attendue.** Table des actions, sources et contextes testés, avec annulations et cas limites.
- **Documentation à tenir à jour.** [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/architecture/DISPLAYS.md](../../docs/architecture/DISPLAYS.md)

## M11 · Confort, suivi et règles

### QOL-004

**P1 · DONE · Ergonomie et commandes** — Utiliser les capacités du meneur avec le losange R2

Afficher les quatre emplacements en donjon et conserver les actions et refus du jeu européen.

- **But.** Lancer une capacité sans menu intermédiaire sur le lecteur actuel et préserver le favori L + A.
- **Dépendances.** [INPUT-002](#input-002), [CONFIG-001](#config-001)
- **Prérequis.** Losange validé sur la plage le 29 décembre. Reproduire les entrées du donjon et son menu des capacités.
- **Approche.** Réutiliser la direction du meneur et le choix natif sans viseur. Afficher les PP et réserver la combinaison au tour du meneur. Conserver la sélection d’origine.
- **Fichiers connus.** [crates/sky-nds](../../crates/sky-nds), [apps/android-player](../../apps/android-player), [apps/desktop-player](../../apps/desktop-player), [tools/android/tests](../../tools/android/tests)
- **Complexité L et incertitude forte.** Une pression répétée, un contexte périmé ou une direction résiduelle peut dépenser un tour.
- **Performance.** Mesurer la réponse et la composition sur PC, séparer la validation du confort sur Thor.
- **Critère.** Lancer les quatre emplacements permis sans changer le favori. Une consultation, une annulation ou un refus ne consomme rien.
- **Contrôle.** Comparer la sélection du menu, les PP et les tours. Vérifier direction native inchangée, maintien, refus et priorités. Comparer le losange avec la référence à taille égale.
- **Preuve attendue.** Rejeu du donjon, contrôles des commandes et captures privées des états validés.
- **Résultats disponibles.** [docs/experiments/QOL-004-losange.md](../../docs/experiments/QOL-004-losange.md)
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### QOL-005

**P1 · DONE · Ergonomie et commandes** — Choisir le temps réel tactique en donjon

Ajouter Tour par tour et Temps réel au réglage Rythme en donjon sur les deux lecteurs.

- **But.** Laisser les acteurs se déplacer et attaquer sans commande du meneur, avec une pause pour choisir une capacité.
- **Dépendances.** [QOL-004](#qol-004)
- **Prérequis.** Maquette L3 + R3 validée. Source C2SP vérifiée et témoins partiels du premier donjon de GAME-006.
- **Approche.** Dater les décisions par acteur dans la simulation. Conserver les résolutions natives, la grille et les menus. Isoler les délais du lecteur de la progression enregistrée.
- **Fichiers connus.** [crates/sky-nds](../../crates/sky-nds), [crates/sky-core](../../crates/sky-core), [apps/android-player](../../apps/android-player), [apps/desktop-player](../../apps/desktop-player), [tools/android/tests](../../tools/android/tests)
- **Complexité XL et incertitude forte.** Attaque doublée, direction résiduelle, coût d’une pause, effet retardé, divulgation d’une cible cachée, fatigue ou famine accélérée.
- **Performance.** Mesurer la cadence en pas de simulation et le coût comparé à chemin identique sur PC. Séparer l’essai sur Thor.
- **Critère.** Le choix persiste hors sauvegarde. Sans ordre du meneur, les acteurs agissent selon leur vitesse. Les actions, les pauses, les alertes et le retour au mode classique sont vérifiés en donjon.
- **Contrôle.** Rejouer les déplacements et le combat, vérifier activité et repos, commandes concurrentes, menus, pause tactique, reprise, limites du sol et sortie. Comparer les panneaux à la maquette et tester les deux lecteurs sur hôte.
- **Preuve attendue.** Relevés du donjon, contrôles des commandes et du rendu, comparaison classique, compilation Windows et Android ARM64.
- **Résultats disponibles.** [docs/experiments/QOL-005-temps-reel.md](../../docs/experiments/QOL-005-temps-reel.md), [docs/experiments/M06-preview.md](../../docs/experiments/M06-preview.md)
- **Documentation à tenir à jour.** [docs/architecture/CONFIGURATION.md](../../docs/architecture/CONFIGURATION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### QOL-006

**P1 · REVIEW · Ergonomie et commandes** — Piloter librement le meneur en temps réel

Séparer la trajectoire, la ruée et les frappes des cases de l’étage dans le seul mode temps réel.

- **But.** Changer immédiatement de direction, contourner un coup et frapper en courant sur les deux lecteurs.
- **Dépendances.** [QOL-005](#qol-005)
- **Prérequis.** Course libre et ruée approuvées. Parcours de reprise et de combat de QOL-005.
- **Approche.** Intégrer la vitesse analogique à chaque pas actif. Conserver les interactions de terrain du programme, vérifier les impacts et présenter les acteurs aux positions continues.
- **Fichiers connus.** [crates/sky-nds](../../crates/sky-nds), [apps/android-player](../../apps/android-player), [apps/desktop-player](../../apps/desktop-player), [tools/android/tests](../../tools/android/tests)
- **Complexité XL et incertitude forte.** Écart entre position et impact, franchissement de mur, dérive du suivi, double dépense de PP et entrée résiduelle en menu.
- **Performance.** Comparer les deux modes sur un parcours commun et vérifier un mouvement soutenu avec rendu.
- **Critère.** Arrêt et virage entre deux centres, vitesse proportionnelle, ruée bornée, frappe mobile et évitement vérifiés en donjon. Les menus, la sauvegarde et le mode classique restent accessibles.
- **Contrôle.** Contrôler directions, collisions, cibles, équipiers, raccourcis et changements de mode sur hôte, puis vérifier les commandes physiques sur Thor.
- **Preuve attendue.** Tests synthétiques et privés sur PC, rendu des deux dispositions, compilation des lecteurs et limites sur appareil.
- **Résultats disponibles.** [docs/experiments/QOL-006-course.md](../../docs/experiments/QOL-006-course.md)
- **Documentation à tenir à jour.** [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### QOL-001

**P1 · BACKLOG · Ergonomie et commandes** — Déclencher les quatre capacités par raccourci

Étendre les contrôles du losange QOL-004 aux profils personnalisés, à la Thor et aux situations de jeu restantes.

- **But.** Réduire les manipulations sans modifier les règles du tour.
- **Dépendances.** [QOL-004](#qol-004), [UI-003](#ui-003), [INPUT-003](#input-003), [GAME-006](#game-006), [CONFIG-002](#config-002)
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Faire approuver les états et conflits. Utiliser le résolveur de commande d’origine avec direction, confirmation, remapping et coût.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité L et incertitude forte.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** La commande valide consomme les mêmes PP et le même tour. Une annulation ou capacité interdite ne produit aucun effet.
- **Contrôle.** Comparer les quatre raccourcis à leur trajet menu, PP nuls, mauvais état, maintien, changement de direction et priorité de dialogue.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### QOL-002

**P1 · BACKLOG · Ergonomie et commandes** — Régler la vitesse des textes

Proposer les vitesses originale, lente, normale, rapide, très rapide et instantanée.

- **But.** Accélérer la lecture sans court-circuiter les scripts.
- **Dépendances.** [ROM-005](#rom-005), [UI-003](#ui-003), [CONFIG-002](#config-002)
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Séparer progression des glyphes, balises, pauses obligatoires, choix et synchronisations sonores.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité M et incertitude moyenne.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** Aux six vitesses, aucun choix, son déclencheur ou événement de script ne disparaît et le retour original est exact.
- **Contrôle.** Comparer J02 et J07 avec ponctuation, accents, texte long, pauses et bascule ×1 vers ×4 (ou vitesse qualifiée sur profil identique, écart consigné) au milieu d’un dialogue.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### QOL-003

**P2 · BACKLOG · Ergonomie et commandes** — Passer les scènes vérifiées dès la première lecture

Ajouter raccourci, proposition, confirmation et annulation par scène.

- **But.** Préserver intégralement choix, objets, drapeaux et changements de lieu.
- **Dépendances.** [SKY-002](#sky-002), [REPLAY-003](#replay-003), [UI-003](#ui-003), [CONFIG-002](#config-002)
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Établir une liste de scènes qualifiées par profil. Exécuter les effets et rendre les choix nécessaires, refuser les autres scènes avec motif.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité XL et incertitude forte.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** Sur chaque scène admise, les effets finaux et les étapes interactives concordent avec la lecture normale. Un mod inconnu retire l’autorisation.
- **Contrôle.** Rejouer les deux voies sur une partie neuve, annuler au dernier moment, vérifier récompense unique et transition, puis changer le script.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md)

### INV-001

**P1 · BACKLOG · Ergonomie et commandes** — Moderniser l’inventaire du bas

Afficher tri configurable par catégorie, favoris, comparaison, détails et utilisation rapide.

- **But.** Consulter et employer un objet avec les commandes du joueur.
- **Dépendances.** [UI-003](#ui-003), [CONFIG-002](#config-002), [GAME-007](#game-007)
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Faire valider vide, listes longues, restrictions et confirmation. Distinguer présentation triée et emplacement natif de l’objet.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité L et incertitude forte.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** Un tri de vue ne modifie aucun octet natif. L’objet choisi est unique et conserve coût en tour et restrictions après une mise à jour.
- **Contrôle.** Exécuter J08 tactile et manette, déplacer un objet au même instant, vérifier refus des commandes périmées, annulation et retour d’origine.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md), [docs/features/INVENTORY.md](../../docs/features/INVENTORY.md)

### MAP-001

**P1 · BACKLOG · Ergonomie et commandes** — Rendre la carte interactive en temps réel

Gérer zoom, déplacement, légende, icônes, sélection et recentrage automatique ou manuel.

- **But.** Permettre de consulter l’étage découvert sans perdre le contrôle de l’action.
- **Dépendances.** [UI-003](#ui-003), [CONFIG-002](#config-002), [GAME-009](#game-009)
- **Prérequis.** Décrire tâche, ouverture, données et sortie. Faire valider toute maquette en contexte avant implémentation visible.
- **Approche.** Valider les états de découverte. Transformer les contacts dans la vue du bas et garder un chemin manette et un mode unique.
- **Fichiers connus.** [crates/sky-core/src/input.rs](../../crates/sky-core/src/input.rs), [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs)
- **Complexité L et incertitude forte.** Un raccourci ou une information anticipée peut modifier le résultat d’un tour.
- **Performance.** Mesurer délai entrée-action, composition et mémoire sur liste longue, avec et sans option.
- **Critère.** Aucune case inconnue, entité ou icône masquée n’est révélée à travers zoom, bord ou recadrage.
- **Contrôle.** Comparer J04 et J08 avant et après découverte, lors d’un changement d’étage et d’une inversion de sortie.
- **Preuve attendue.** Grille de navigation et d’états, maquette approuvée et comparaison visuelle locale à échelle égale si visible.
- **Documentation à tenir à jour.** [docs/architecture/UI.md](../../docs/architecture/UI.md), [docs/architecture/INPUT.md](../../docs/architecture/INPUT.md), [docs/features/QUALITY_OF_LIFE.md](../../docs/features/QUALITY_OF_LIFE.md), [docs/features/INTERACTIVE_MAP.md](../../docs/features/INTERACTIVE_MAP.md)

### ACH-002

**P1 · BACKLOG · Succès et statistiques** — Lier les succès à une génération native

Collecter les événements fiables du jeu et conserver l’historique par branche de slot.

- **But.** Éviter réattribution ou effet sur le format natif.
- **Dépendances.** [ACH-001](#ach-001), [SLOT-003](#slot-003), [GAME-009](#game-009), [REPLAY-003](#replay-003)
- **Prérequis.** Utiliser des événements ordonnés et l’identité de tentative, de slot et de contenu.
- **Approche.** Définir des identifiants stables, conditions versionnées, catégories, progression et dates. Publier les annexes sous la même frontière durable que les données natives.
- **Fichiers connus.** [crates/sky-core/src/achievements.rs](../../crates/sky-core/src/achievements.rs), [experiments/trace-probe/src/bin/events-probe.rs](../../experiments/trace-probe/src/bin/events-probe.rs)
- **Complexité L et incertitude forte.** Un rejeu ou une restauration peut compter deux fois une victoire ou révéler un secret.
- **Performance.** Compter conditions visitées, mémoire de déduplication et coût du mode éteint.
- **Critère.** Une restauration, un import ou une duplication n’octroie que les faits établis. Le fichier natif reste identique avec ou sans suivi.
- **Contrôle.** Comparer les mêmes entrées à ×1 et ×4 (ou vitesse qualifiée sur profil identique, écart consigné), interrompre chaque étape de publication, restaurer puis vérifier l’absence de doublon après reprise.
- **Preuve attendue.** Historique attendu et observé par profil, population connue ou explicitement inconnue.
- **Documentation à tenir à jour.** [docs/architecture/ACHIEVEMENTS.md](../../docs/architecture/ACHIEVEMENTS.md), [docs/features/ACHIEVEMENTS.md](../../docs/features/ACHIEVEMENTS.md)

### ACH-003

**P1 · BACKLOG · Succès et statistiques** — Établir les populations et limiter les divulgâcheurs

Suivre recrutements, rencontres, objets, donjons et jalons accessibles dans le profil choisi.

- **But.** Donner un pourcentage interprétable sans révéler des contenus cachés.
- **Dépendances.** [ACH-002](#ach-002), [SAVE-008](#save-008)
- **Prérequis.** Utiliser des événements ordonnés et l’identité de tentative, de slot et de contenu.
- **Approche.** Calculer le dénominateur à partir des définitions et exclusions attestées. Conserver un total indéterminé lorsque l’accessibilité est inconnue.
- **Fichiers connus.** [crates/sky-core/src/achievements.rs](../../crates/sky-core/src/achievements.rs), [experiments/trace-probe/src/bin/events-probe.rs](../../experiments/trace-probe/src/bin/events-probe.rs)
- **Complexité L et incertitude forte.** Un rejeu ou une restauration peut compter deux fois une victoire ou révéler un secret.
- **Performance.** Compter conditions visitées, mémoire de déduplication et coût du mode éteint.
- **Critère.** Une population inaccessible est exclue, le pourcentage inconnu ne devient jamais 100 % et une migration protège les faits établis.
- **Contrôle.** Comparer deux profils, une définition retirée et une catégorie secrète. Rejouer un import avec preuves incomplètes.
- **Preuve attendue.** Historique attendu et observé par profil, population connue ou explicitement inconnue.
- **Documentation à tenir à jour.** [docs/architecture/ACHIEVEMENTS.md](../../docs/architecture/ACHIEVEMENTS.md), [docs/features/ACHIEVEMENTS.md](../../docs/features/ACHIEVEMENTS.md)

### STATS-001

**P2 · BACKLOG · Succès et statistiques** — Suivre temps, victoires et records personnels

Mesurer temps actif réel, temps simulé, temps par donjon, explorations, défaites, records et défis d’observation.

- **But.** Comparer des parcours avec leurs aides et configurations explicites.
- **Dépendances.** [ACH-002](#ach-002)
- **Prérequis.** Utiliser des événements ordonnés et l’identité de tentative, de slot et de contenu.
- **Approche.** Séparer les compteurs d’observation des règles qui changent le jeu. Marquer les périodes non observées et le contexte d’accélération.
- **Fichiers connus.** [crates/sky-core/src/achievements.rs](../../crates/sky-core/src/achievements.rs), [experiments/trace-probe/src/bin/events-probe.rs](../../experiments/trace-probe/src/bin/events-probe.rs)
- **Complexité L et incertitude moyenne.** Un rejeu ou une restauration peut compter deux fois une victoire ou révéler un secret.
- **Performance.** Compter conditions visitées, mémoire de déduplication et coût du mode éteint.
- **Critère.** Les deux durées restent distinctes et les records d’un profil ne remplacent pas ceux d’un autre.
- **Contrôle.** Comparer une session active, une longue pause et une défaite aux vitesses ×1 et ×4 (ou vitesse qualifiée sur profil identique, écart consigné). Désactiver les statistiques sans effacer l’historique.
- **Preuve attendue.** Historique attendu et observé par profil, population connue ou explicitement inconnue.
- **Documentation à tenir à jour.** [docs/architecture/ACHIEVEMENTS.md](../../docs/architecture/ACHIEVEMENTS.md), [docs/features/ACHIEVEMENTS.md](../../docs/features/ACHIEVEMENTS.md)

### ACH-004

**P2 · BACKLOG · Succès et statistiques** — Présenter les succès et notifications facultatives

Montrer catégories, conditions révélées, dates et progression, avec notifications configurables.

- **But.** Informer sans interrompre une décision ou divulguer un objectif caché.
- **Dépendances.** [ACH-003](#ach-003), [STATS-001](#stats-001), [UI-003](#ui-003)
- **Prérequis.** Utiliser des événements ordonnés et l’identité de tentative, de slot et de contenu.
- **Approche.** Valider les maquettes avec totaux connus et inconnus. Grouper la file visuelle et séparer confirmation durable et affichage.
- **Fichiers connus.** [crates/sky-core/src/achievements.rs](../../crates/sky-core/src/achievements.rs), [experiments/trace-probe/src/bin/events-probe.rs](../../experiments/trace-probe/src/bin/events-probe.rs)
- **Complexité M et incertitude moyenne.** Un rejeu ou une restauration peut compter deux fois une victoire ou révéler un secret.
- **Performance.** Compter conditions visitées, mémoire de déduplication et coût du mode éteint.
- **Critère.** Aucun succès secret n’est révélé avant son seuil et désactiver les notifications ne perd aucune attribution.
- **Contrôle.** Provoquer plusieurs attributions simultanées, reprise après interruption, défilement et retour à Vanilla.
- **Preuve attendue.** Historique attendu et observé par profil, population connue ou explicitement inconnue.
- **Documentation à tenir à jour.** [docs/architecture/ACHIEVEMENTS.md](../../docs/architecture/ACHIEVEMENTS.md), [docs/features/ACHIEVEMENTS.md](../../docs/features/ACHIEVEMENTS.md), [docs/architecture/UI.md](../../docs/architecture/UI.md)

### RULE-001

**P2 · BACKLOG · Règles et randomisation** — Déclarer équilibrage, difficulté et expérience

Valider séparément modifications d’équilibrage, difficulté et multiplicateurs d’expérience.

- **But.** Isoler les parties dont les règles changent.
- **Dépendances.** [MOD-002](#mod-002), [CONFIG-002](#config-002), [GAME-009](#game-009)
- **Prérequis.** Fixer version des règles, identité du profil et partie séparée avant l’activation.
- **Approche.** Borner valeurs et interactions, versionner l’identité et avertir avant engagement irréversible. Lier les statistiques et les succès au contexte.
- **Fichiers connus.** [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs), [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs)
- **Complexité L et incertitude forte.** Une combinaison peut empêcher une progression ou une lecture ultérieure du slot.
- **Performance.** Mesurer génération à froid, recherche d’impasses et coût par tour.
- **Critère.** Une partie existante incompatible est refusée et la valeur neutre reproduit les calculs originaux.
- **Contrôle.** Essayer valeurs extrêmes, débordements, règles incompatibles et retour à Vanilla sur un slot distinct.
- **Preuve attendue.** Vecteurs reproductibles, contre-exemples minimaux et verdict sur les parties existantes.
- **Documentation à tenir à jour.** [docs/features/MODDING.md](../../docs/features/MODDING.md), [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/features/PROFILES.md](../../docs/features/PROFILES.md)

### RAND-001

**P2 · BACKLOG · Règles et randomisation** — Créer un randomizer reproductible

Associer graine partageable, catégories sélectionnées, version de générateur et base précise.

- **But.** Éviter une progression bloquée et rendre le résultat comparable.
- **Dépendances.** [RULE-001](#rule-001), [SKY-003](#sky-003), [REPLAY-003](#replay-003)
- **Prérequis.** Fixer version des règles, identité du profil et partie séparée avant l’activation.
- **Approche.** Utiliser un flux pseudo-aléatoire dédié, contraintes de progression, vérification des prérequis et rejet explicite des cas non prouvés.
- **Fichiers connus.** [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs), [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs)
- **Complexité XL et incertitude forte.** Une combinaison peut empêcher une progression ou une lecture ultérieure du slot.
- **Performance.** Mesurer génération à froid, recherche d’impasses et coût par tour.
- **Critère.** Les deux hôtes donnent la même configuration par graine et version. Une graine impossible échoue avant création d’une partie.
- **Contrôle.** Rejouer un corpus fixé et ses contre-exemples, changer une catégorie puis la version, vérifier missions obligatoires et reprise après sauvegarde.
- **Preuve attendue.** Vecteurs reproductibles, contre-exemples minimaux et verdict sur les parties existantes.
- **Documentation à tenir à jour.** [docs/features/MODDING.md](../../docs/features/MODDING.md), [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/features/PROFILES.md](../../docs/features/PROFILES.md)

### RULE-002

**P3 · BACKLOG · Règles et randomisation** — Isoler Nuzlocke et défis personnalisés

Distinguer défis purement observés et contraintes qui modifient le jeu.

- **But.** Prévenir l’application rétroactive d’une règle ou la perte d’une partie originale.
- **Dépendances.** [RULE-001](#rule-001), [ACH-003](#ach-003), [SLOT-004](#slot-004)
- **Prérequis.** Fixer version des règles, identité du profil et partie séparée avant l’activation.
- **Approche.** Décrire déclencheurs, conséquences bornées, confirmation et persistance avec une identité de partie distincte.
- **Fichiers connus.** [crates/sky-core/src/config.rs](../../crates/sky-core/src/config.rs), [crates/sky-core/src/vfs.rs](../../crates/sky-core/src/vfs.rs)
- **Complexité L et incertitude forte.** Une combinaison peut empêcher une progression ou une lecture ultérieure du slot.
- **Performance.** Mesurer génération à froid, recherche d’impasses et coût par tour.
- **Critère.** Annulation et incompatibilité préservent les originaux. Une conséquence validée se produit exactement une fois après reprise.
- **Contrôle.** Tester défaites, recrutement, doublon d’événement, restauration, désactivation refusée et migration documentée sur copies.
- **Preuve attendue.** Vecteurs reproductibles, contre-exemples minimaux et verdict sur les parties existantes.
- **Documentation à tenir à jour.** [docs/features/MODDING.md](../../docs/features/MODDING.md), [docs/architecture/MODS.md](../../docs/architecture/MODS.md), [docs/features/PROFILES.md](../../docs/features/PROFILES.md)

## M12 · Campagne complète et endurance

### GAME-010

**P1 · BACKLOG · Parcours et fidélité** — Terminer la campagne de référence

Suivre chaque chapitre, boss, événement, embranchement nécessaire et fin principale.

- **But.** Établir la fidélité de la progression longue en français.
- **Dépendances.** [GAME-009](#game-009)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Découper le parcours par transitions et points de contrôle de sauvegarde. Conserver les preuves privées, publier les limites par chapitre.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Une campagne Vanilla complète atteint la fin principale et reprend depuis la sauvegarde attendue, sans blocage ou modification de règles.
- **Contrôle.** Repartir d’une partie neuve sur la Thor et refaire chaque divergence sur PC au moyen du rejeu autorisé. Mesurer les transitions les plus longues.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### GAME-011

**P1 · BACKLOG · Parcours et fidélité** — Qualifier le contenu secondaire et l’après-jeu

Inventorier épisodes spéciaux, missions annexes, donjons optionnels, recrutements et fonctionnalités secondaires.

- **But.** Délimiter précisément ce que la version stable prend en charge.
- **Dépendances.** [GAME-010](#game-010)
- **Prérequis.** Préparer une origine native privée et un parcours de référence documenté sur la même édition.
- **Approche.** Documenter les préconditions de déblocage, chemins alternatifs et limites liées aux services externes, tout en préservant le fonctionnement hors ligne.
- **Fichiers connus.** [experiments/trace-probe](../../experiments/trace-probe), [crates/sky-core](../../crates/sky-core), [tools/sky-inspect](../../tools/sky-inspect)
- **Complexité XL et incertitude forte.** Une étape secondaire peut changer un drapeau, une récompense ou la suite de l’histoire.
- **Performance.** Associer chaque parcours aux budgets de simulation, chargement, mémoire et présentation.
- **Critère.** Chaque famille de contenu accessible possède une validation ou un écart explicite traité avant toute annonce de parité.
- **Contrôle.** Reprendre aux jalons natifs, parcourir chaque famille, contrôler retours vers l’histoire et persistance de la progression.
- **Preuve attendue.** Liste des points de passage et première divergence par scène, sans dialogue ni capture dans Git.
- **Documentation à tenir à jour.** [docs/architecture/GAME_EXECUTION.md](../../docs/architecture/GAME_EXECUTION.md), [docs/architecture/SIMULATION.md](../../docs/architecture/SIMULATION.md), [docs/TESTING.md](../../docs/TESTING.md)

### PERF-006

**P1 · BACKLOG · Performance et énergie** — Configurer les profils d’énergie

Proposer économie, équilibré, performances et personnalisé.

- **But.** Permettre un compromis explicite entre autonomie, réactivité et effets.
- **Dépendances.** [DISPLAY-004](#display-004), [PERF-005](#perf-005), [CONFIG-002](#config-002)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Paramétrer cadence des vues et de l’interface, définition, sorties, qualité, arrière-plan et accélération maximale sans changer la simulation.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments)
- **Complexité L et incertitude forte.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Chaque mode expose ses limites et revient à son réglage initial sans altérer la partie. Les chiffres proviennent du matériel qualifié.
- **Contrôle.** Comparer J10 et J13 par durée puis progression égale, à luminosité consignée et état thermique comparable.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md), [docs/features/PROFILES.md](../../docs/features/PROFILES.md)

### PERF-007

**P2 · BACKLOG · Performance et énergie** — Ajouter une superposition de performances facultative

Présenter FPS, courbe des durées, CPU, GPU, mémoire, allocations, vitesse réelle et température disponible.

- **But.** Localiser les régressions sans masquer une information essentielle.
- **Dépendances.** [UI-003](#ui-003), [PERF-004](#perf-004)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Distinguer les compteurs sûrs du joueur du diagnostic Dev. Faire approuver la maquette. Afficher indisponible pour les capteurs absents, échantillonner hors chemin critique.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments)
- **Complexité M et incertitude moyenne.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Le profil Player admet les compteurs sûrs et refuse l’inspecteur. Le mode masqué évite collecte et allocations facultatives. Expliquer tout écart avec les traces.
- **Contrôle.** Comparer J05 pendant trois séquences sans instrumentation, superposition masquée puis active. Vérifier les valeurs indisponibles.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md), [docs/architecture/UI.md](../../docs/architecture/UI.md)

### TEST-006

**P2 · BACKLOG · Vérification et reprise** — Isoler les outils développeur et l’export de diagnostic

Inspecter états, ressources, rendu, événements, profils, sauvegardes et erreurs hors paquet joueur.

- **But.** Permettre une reproduction respectueuse de la vie privée.
- **Dépendances.** [REPLAY-003](#replay-003), [MOD-002](#mod-002), [SLOT-003](#slot-003)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Séparer capacités au build, filtrer identifiants et chemins, prévisualiser le rapport et borner les tailles.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates)
- **Complexité L et incertitude moyenne.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Le rapport synthétique permet de localiser une panne et ne contient aucune donnée sensible injectée. Le paquet joueur n’expose pas les entrées de test.
- **Contrôle.** Introduire chemins et contenu sentinelles, inspecter l’export et comparer manifestes et symboles de développement et de distribution.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

### QA-001

**P1 · BACKLOG · Vérification et reprise** — Éprouver les combinaisons fonctionnelles

Croiser Vanilla, Enhanced, Custom et profils qualifiés avec mises à jour et désactivation.

- **But.** Détecter les écarts entre options, sauvegardes et contenu.
- **Dépendances.** [GAME-011](#game-011), [SAVE-008](#save-008), [MOD-003](#mod-003), [QOL-001](#qol-001), [QOL-002](#qol-002), [QOL-003](#qol-003), [INV-001](#inv-001), [MAP-001](#map-001), [ACH-004](#ach-004), [RAND-001](#rand-001), [RULE-002](#rule-002), [INPUT-004](#input-004), [CONFIG-003](#config-003)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Construire une couverture par paires puis ajouter les combinaisons à trois facteurs les plus risquées. Enregistrer les exclusions motivées d’options facultatives.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates)
- **Complexité XL et incertitude forte.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Aucun profil annoncé ne perd de partie ni de commande ou ne révèle de contenu caché. Une fonction rejetée reste indisponible.
- **Contrôle.** Rejouer les mêmes origines sur les deux hôtes, mettre à jour le profil, désactiver chaque option puis vérifier la reprise et la base.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

### QA-002

**P1 · BACKLOG · Vérification et reprise** — Comparer les scènes et modes visuels

Tester scènes à bord, éclairage, transitions, interfaces et deux définitions d’écran.

- **But.** Empêcher les régressions de fidélité et de visibilité.
- **Dépendances.** [GFX-006](#gfx-006), [GFX-009](#gfx-009), [GFX-010](#gfx-010), [GFX-011](#gfx-011), [UI-003](#ui-003)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Séparer égalité stricte du mode original et comparaison aux références approuvées pour les options.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates)
- **Complexité L et incertitude forte.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Aucune divergence inexpliquée sur les scènes et états qualifiés. Toute extension non sûre revient au cadrage original.
- **Contrôle.** Comparer J02, J06, J07 et J08 en automatisant les différences, puis examiner à même échelle chaque écart visible.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

### PERF-008

**P0 · BACKLOG · Performance et énergie** — Qualifier chaleur, autonomie et endurance

Mesurer sessions longues, reprise, chargements répétés et budgets des scènes critiques.

- **But.** Écarter fuite lente, dérive de cadence, surchauffe et saturation des files.
- **Dépendances.** [PERF-006](#perf-006), [PERF-007](#perf-007), [QA-001](#qa-001), [QA-002](#qa-002), [FF-003](#ff-003)
- **Prérequis.** Identifier appareil, version, profil, scène, état thermique et répétitions comparables.
- **Approche.** Exécuter J01 à J13 sur la version gelée. Répéter les parcours longs avec profils sûrs et tracer les incidents.
- **Fichiers connus.** [tools/xtask/src/measurements.rs](../../tools/xtask/src/measurements.rs), [tools/android](../../tools/android), [experiments](../../experiments)
- **Complexité L et incertitude forte.** Un pilote chaud ou un processus concurrent peut inverser une médiane courte.
- **Performance.** Suivre distribution, coût CPU et GPU, PSS et réactivité. Refaire les anomalies au calme.
- **Critère.** Les budgets de livraison sont tenus sur la grille annoncée. Un mode facultatif hors budget est désactivé et documenté.
- **Contrôle.** Suivre le protocole d’endurance d’une heure et les répétitions de BENCHMARKS avec compteurs de veille, mémoire et énergie. Comparer les périodes de début et de fin.
- **Preuve attendue.** Tableau des répétitions et de leur dispersion, régression injectée et limite de portée.
- **Documentation à tenir à jour.** [docs/PERFORMANCE.md](../../docs/PERFORMANCE.md), [docs/performance/BUDGETS.md](../../docs/performance/BUDGETS.md), [docs/performance/REGRESSIONS.md](../../docs/performance/REGRESSIONS.md)

### TEST-007

**P0 · BACKLOG · Vérification et reprise** — Stabiliser la version candidate

Geler les fonctionnalités et fermer les défauts de perte de données, blocage et fidélité.

- **But.** Préparer une publication locale reproductible.
- **Dépendances.** [QA-001](#qa-001), [QA-002](#qa-002), [PERF-008](#perf-008), [TEST-006](#test-006)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Réduire chaque anomalie à un cas reproductible, le corriger puis intégrer le test de non-régression et réviser la matrice.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates)
- **Complexité L et incertitude forte.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Aucun incident critique ouvert sur le périmètre annoncé, chaque dérogation mineure a une justification et une condition de réexamen.
- **Contrôle.** Rejouer les défauts corrigés et toutes les suites de passage de jalon sur un build propre aux appareils de test.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

## M13 · APK stable local

### LIC-002

**P0 · BACKLOG · Recherche et provenance** — Contrôler la provenance du paquet final

Recenser dépendances liées, sorties des générateurs, ressources livrées et notices exigées.

- **But.** Éviter tout contenu privé ou tiers hors conditions autorisées.
- **Dépendances.** [LIC-001](#lic-001), [TEST-007](#test-007)
- **Prérequis.** Identifier la révision, le périmètre et les notices de chaque composant.
- **Approche.** Examiner binaires, archives et licences par version, calculer une nomenclature et vérifier les droits applicables à l’usage envisagé.
- **Fichiers connus.** [Cargo.lock](../../Cargo.lock), [tools/deny.toml](../../tools/deny.toml), [tools/advisories.ps1](../../tools/advisories.ps1)
- **Complexité L et incertitude forte.** Une annonce ou la licence de la racine peut masquer un composant imposé.
- **Performance.** Distinguer outils hôtes et code embarqué, mesurer le poids réellement lié.
- **Critère.** La liste effective des composants est connue. Toute provenance incertaine retire le composant ou bloque la diffusion.
- **Contrôle.** Reconstituer le paquet à partir du dépôt et du cache verrouillé sans image personnelle. Comparer les entrées à la liste autorisée.
- **Preuve attendue.** Révisions, observations datées, limites d’accès et verdict par usage.
- **Documentation à tenir à jour.** [docs/research/ECOSYSTEM.md](../../docs/research/ECOSYSTEM.md), [docs/research/REFERENCES.md](../../docs/research/REFERENCES.md), [docs/research/LICENSES.md](../../docs/research/LICENSES.md)

### REL-001

**P0 · BACKLOG · Livraison et maintenance** — Assembler l’APK de livraison locale

Créer une identité de paquet stable, une signature conservable et un build sans point d’entrée de laboratoire.

- **But.** Produire une installation maintenable indépendamment du PC.
- **Dépendances.** [LIC-002](#lic-002), [PERF-008](#perf-008)
- **Prérequis.** Utiliser uniquement des appareils de test, des copies et une identité de diffusion explicitement choisie.
- **Approche.** Confirmer le propriétaire de la clé avant engagement durable. Séparer symboles privés et paquet optimisé, vérifier ABI, permissions, pages et mode hors ligne.
- **Fichiers connus.** [tools/android](../../tools/android), [tools/xtask](../../tools/xtask), [Cargo.lock](../../Cargo.lock)
- **Complexité L et incertitude forte.** Une mise à jour ou un changement de signature peut rendre les données inaccessibles.
- **Performance.** Comparer taille installée, démarrage à froid et budgets de référence à version précédente.
- **Critère.** Deux builds de mêmes entrées ont leurs écarts expliqués. Le paquet signé correctement ne contient ni clé, données utilisateur, sonde de test ni dépendance réseau obligatoire.
- **Contrôle.** Contrôler signature, manifeste, ZIP, segments ELF et bibliothèques liées. Tester lancement à froid sans réseau sur la Thor et un Android secondaire compatible.
- **Preuve attendue.** Matrice de versions et appareils, contrôles de contenu, procédure de retour testée.
- **Documentation à tenir à jour.** [docs/BUILD.md](../../docs/BUILD.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/research/LICENSES.md](../../docs/research/LICENSES.md)

### REL-002

**P0 · BACKLOG · Livraison et maintenance** — Répéter installation et mise à jour sans perte

Tester migration de la version précédente, export préalable et retour en cas d’échec.

- **But.** Protéger les parties, réglages et profils entre versions.
- **Dépendances.** [REL-001](#rel-001), [SLOT-004](#slot-004)
- **Prérequis.** Utiliser uniquement des appareils de test, des copies et une identité de diffusion explicitement choisie.
- **Approche.** Travailler sur une installation de test et ses copies autorisées. Refuser les schémas trop récents et toute rétrogradation destructive.
- **Fichiers connus.** [tools/android](../../tools/android), [tools/xtask](../../tools/xtask), [Cargo.lock](../../Cargo.lock)
- **Complexité L et incertitude forte.** Une mise à jour ou un changement de signature peut rendre les données inaccessibles.
- **Performance.** Comparer taille installée, démarrage à froid et budgets de référence à version précédente.
- **Critère.** Installation neuve et mise à jour réussissent. Une interruption conserve les originaux et la procédure de récupération fonctionne.
- **Contrôle.** Installer deux révisions signées de test, importer deux slots, simuler espace insuffisant, reprendre, exporter et comparer la progression.
- **Preuve attendue.** Matrice de versions et appareils, contrôles de contenu, procédure de retour testée.
- **Documentation à tenir à jour.** [docs/BUILD.md](../../docs/BUILD.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/research/LICENSES.md](../../docs/research/LICENSES.md)

### REL-005

**P1 · REVIEW · Livraison et maintenance** — Proposer les versions publiées depuis le choix de partie

Distribuer le lecteur sur demande explicite et laisser le joueur choisir le moment de la mise à jour.

- **But.** Un commit ordinaire ne doit jamais provoquer de notification.
- **Dépendances.** [SLOT-005](#slot-005)
- **Prérequis.** Version commune et maquette validée sur les deux écrans.
- **Approche.** Contrôler la dernière release stable sur un fil séparé. Publier les deux binaires vérifiés ensemble.
- **Fichiers connus.** [apps/android-player](../../apps/android-player), [apps/desktop-player](../../apps/desktop-player), [crates/sky-nds/src/selection](../../crates/sky-nds/src/selection), [tools](../../tools)
- **Complexité L et incertitude moyenne.** Une interruption ou un fichier inattendu ne doit pas compromettre les parties.
- **Performance.** Garder la sélection réactive sans réseau pendant la vérification.
- **Critère.** Seule une version stable strictement supérieure permet le téléchargement. L’installation reste volontaire.
- **Contrôle.** Simuler une publication, les versions égales ou inférieures, les coupures et les erreurs de contrôle. Comparer les écrans.
- **Preuve attendue.** Tests du lecteur et de la publication, limites par plateforme.
- **Résultats disponibles.** [docs/RELEASES.md](../../docs/RELEASES.md)
- **Documentation à tenir à jour.** [docs/RELEASES.md](../../docs/RELEASES.md)

### REL-003

**P1 · BACKLOG · Livraison et maintenance** — Prononcer la qualification stable

Consolider résultats, limites et manuel d’installation, d’import et de dépannage.

- **But.** Identifier un paquet local stable, sans déclencher de publication externe.
- **Dépendances.** [REL-002](#rel-002), [GAME-011](#game-011), [TEST-007](#test-007), [SAVE-006](#save-006)
- **Prérequis.** Utiliser uniquement des appareils de test, des copies et une identité de diffusion explicitement choisie.
- **Approche.** Figer version, empreinte du livrable non privé, notices et matrice par langue, profil et matériel.
- **Fichiers connus.** [tools/android](../../tools/android), [tools/xtask](../../tools/xtask), [Cargo.lock](../../Cargo.lock)
- **Complexité M et incertitude moyenne.** Une mise à jour ou un changement de signature peut rendre les données inaccessibles.
- **Performance.** Comparer taille installée, démarrage à froid et budgets de référence à version précédente.
- **Critère.** La relecture indépendante retrouve le paquet, ses prérequis, exclusions et preuves. Toute diffusion externe reste une décision distincte.
- **Contrôle.** Rejouer les commandes documentées depuis une session neuve, comparer les résultats de qualification et vérifier le journal des changements.
- **Preuve attendue.** Matrice de versions et appareils, contrôles de contenu, procédure de retour testée.
- **Documentation à tenir à jour.** [docs/BUILD.md](../../docs/BUILD.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/research/LICENSES.md](../../docs/research/LICENSES.md)

## M14 · Maintenance et versions suivantes

### REL-004

**P1 · BACKLOG · Livraison et maintenance** — Ouvrir chaque cycle de maintenance

Revoir versions de Rust, SDK, NDK, pilotes, paquets et avis de sécurité.

- **But.** Garder une chaîne maintenable sans changement global non mesuré.
- **Dépendances.** [REL-003](#rel-003)
- **Prérequis.** Utiliser uniquement des appareils de test, des copies et une identité de diffusion explicitement choisie.
- **Approche.** Mettre à jour un groupe cohérent à la fois, préserver les références, vérifier licences et coût puis consigner le choix.
- **Fichiers connus.** [tools/android](../../tools/android), [tools/xtask](../../tools/xtask), [Cargo.lock](../../Cargo.lock)
- **Complexité M et incertitude moyenne.** Une mise à jour ou un changement de signature peut rendre les données inaccessibles.
- **Performance.** Comparer taille installée, démarrage à froid et budgets de référence à version précédente.
- **Critère.** Les versions retenues passent les suites de compatibilité et le retour arrière conserve les formats supportés.
- **Contrôle.** Comparer les deux verrous, refaire les contrôles de provenance, les builds et les mesures de régression sur les appareils annoncés.
- **Preuve attendue.** Matrice de versions et appareils, contrôles de contenu, procédure de retour testée.
- **Documentation à tenir à jour.** [docs/BUILD.md](../../docs/BUILD.md), [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/research/LICENSES.md](../../docs/research/LICENSES.md)

### QA-003

**P1 · BACKLOG · Vérification et reprise** — Éprouver les nouveaux profils et migrations

Rejouer les incidents de terrain anonymisés, variantes d’émulateur et nouveaux formats SkyTemple.

- **But.** Mettre à jour la compatibilité au niveau effectivement vérifié.
- **Dépendances.** [REL-004](#rel-004)
- **Prérequis.** Épingler versions et paramètres, préparer témoins positifs et fautes injectées.
- **Approche.** Isoler le cas fourni, ajouter un témoin synthétique et comparer les profils de version précédente et candidate.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [tools/android](../../tools/android), [crates](../../crates)
- **Complexité L et incertitude moyenne.** Une vérification partageant le même défaut que le code peut donner un faux succès.
- **Performance.** Comparer temps de campagne et coût sans instrumentation.
- **Critère.** Chaque changement de compatibilité a une régression minimale et une procédure de récupération sur copies.
- **Contrôle.** Rejouer J01 à J13 selon l’impact, les anciens fichiers d’essai, la matrice des mods et les migrations avant nouvelle qualification.
- **Preuve attendue.** Liste de cas, verdicts par plateforme et tout écart reproductible.
- **Documentation à tenir à jour.** [docs/TESTING.md](../../docs/TESTING.md), [docs/planning/ACCEPTANCE_CRITERIA.md](../../docs/planning/ACCEPTANCE_CRITERIA.md)

### DOC-002

**P1 · BACKLOG · Continuité** — Clore une version et préparer la suivante

Mettre à jour décisions, limites, preuves, tâches prêtes et guide de reprise.

- **But.** Permettre une nouvelle session autonome sans refaire les audits encore valables.
- **Dépendances.** [QA-003](#qa-003)
- **Prérequis.** Partir de l’état Git réel et relire le registre et les décisions concernées.
- **Approche.** Archiver les résultats non sensibles et créer de nouveaux identifiants pour les travaux du cycle suivant. Préserver les décisions remplacées.
- **Fichiers connus.** [tools/xtask](../../tools/xtask), [docs](../../docs)
- **Complexité M et incertitude faible.** Une commande périmée peut transformer une validation partielle en promesse de compatibilité.
- **Performance.** Mesurer le coût des contrôles et les conserver hors du produit.
- **Critère.** La validation intégrale est verte, les décisions ont une portée et les prochains travaux ont un propriétaire technique clair.
- **Contrôle.** Rejouer cargo xtask next, plan, docs et validate depuis un nouveau processus et contrôler l’index avant le commit local.
- **Preuve attendue.** Chemins et commandes réellement rejoués, écarts et points de reprise.
- **Documentation à tenir à jour.** [docs/PROJECT_STATUS.md](../../docs/PROJECT_STATUS.md), [docs/DEVELOPMENT.md](../../docs/DEVELOPMENT.md), [docs/planning/DEPENDENCIES.md](../../docs/planning/DEPENDENCIES.md)
