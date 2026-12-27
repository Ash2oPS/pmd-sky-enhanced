# Dépendances et chemin critique

Le [registre JSON](backlog.json) porte les dépendances obligatoires et les statuts. Le [tableau des jalons](BACKLOG.md) donne les critères de sortie. Les étapes ci-dessous indiquent où réunir les résultats. Un jalon ultérieur peut commencer sur une branche indépendante. Son numéro ne rend pas toutes les tâches précédentes obligatoires.

## Choisir une tâche

1. Lire [TODO](../../TODO.md), puis lancer `cargo xtask next` et `cargo xtask next EXEC-004` en remplaçant l’identifiant. Vérifier les preuves et les fichiers de la fiche. Une dépendance doit être `DONE` avant de commencer l’intégration qui l’utilise.
2. Reprendre d’abord le travail en cours et les vérifications ouvertes. Parmi les tâches `READY`, privilégier les P0 qui lèvent une incertitude sur le chemin critique. Une fiche `BACKLOG` aux dépendances satisfaites reste à préciser avant promotion.
3. En cas d’obstacle, renseigner `BLOCKED` et le moyen de le lever. Laisser les tâches dépendantes en attente. Continuer les autres travaux. Après toute évolution du registre, régénérer et contrôler les vues selon les [critères de fin](ACCEPTANCE_CRITERIA.md).

## Chemin vers une première partie jouable

**VERIFIED, M00.** Les [789 parcours de démarrage](../experiments/EXP-0015-entry.md) atteignent la lecture du registre de contrôle ARM9. La [projection symbolique](../experiments/EXP-0017-control.md) s’arrête avant l’écriture. Les [blocs générés](../experiments/EXP-0020-generated.md) sont synthétiques. Le premier risque est de confondre une valeur supposée avec une condition réelle de démarrage.

| Jalon | Travaux parallèles et point de rencontre |
|---|---|
| M01 | EXEC-004 fixe la trace, TEST-002 son témoin indépendant. CORE-001, MEM-002 et ROM-002 apportent les vecteurs, le bus et les plages à EXEC-006. En parallèle, TIME-002 et SIM-002 alimentent MEM-004. Réunir le contrôle ARM9, l’entrée ARM7 d’EXEC-005, les registres et les invalidations de MEM-003 dans TEST-003. |
| M02 | Après TEST-003, faire progresser ARM9 et les échanges ARM7. Croiser chargements, transferts et ressources dans SIM-003. Exiger deux trames identifiées sans réponse fictive. Toute inconnue se traduit par un arrêt localisé. |
| M03 | Réunir images, fenêtres PC, entrées, français et coût du démarrage dans GAME-001. TEST-004 vérifie le témoin du menu avant la partie neuve. |
| M04–M05 | Depuis GAME-002, vérifier dans GAME-003 le chemin réel jusqu’à la première sauvegarde normale, y compris le donjon si nécessaire. SAVE-004, SLOT-001 et GAME-004 établissent la reprise. Qualifier ensuite le donjon depuis la création rejouée ou une origine native pertinente. Ne pas supposer de sauvegarde antérieure à son entrée. TEST-005 exige le parcours complet sur PC. |
| M06 | Préparer ANDROID-002 dès le menu PC. Réunir exécution ARM64, vues, commandes et son dans THOR-002. Mesurer la voie de référence dans PERF-004 puis vérifier deux lancements du parcours dans THOR-003. |

Dès M01, SAVE-003, GFX-003, AUDIO-002 et ROM-003 peuvent avancer sur des témoins séparés. Réserver les fichiers communs à un intégrateur. Pour deux essais partageant un format, fixer ensemble les champs observables et garder des calculs de référence indépendants. Décaler les chronométrages concurrents sur le même appareil.

## Branches jusqu’à la livraison

- **Exécution.** EXEC-007 et EXEC-008 évaluent une traduction facultative. PERF-003 classe les coûts de référence. Un candidat refusé reste désactivé avec son motif. Les mesures de la référence restent utiles.
- **M07.** SAVE-005 attend une copie WatermelonDS autorisée. SAVE-006 requiert aussi le transfert Android. Continuer slots, migrations et autres conteneurs sur copies indépendantes. Le cycle réel reste obligatoire avant qualification stable.
- **M08–M09.** Progresser en jeu de base pendant la qualification des relectures, vitesses et profils. Chaque classe SkyTemple reçoit son propre verdict. Le parcours Vanilla reste testable sans paquet.
- **M10–M11.** Préparer les données et les essais hors écran indépendamment des maquettes. UI-003 attend UI-002 et l’accord explicite de l’utilisateur. Appliquer la même règle à chaque nouvelle interface. Tester à part commandes, règles et observation des événements.
- **M12–M14.** Faire converger campagne, contenu secondaire, essais fonctionnels et visuels, endurance et diagnostics. Après TEST-007, contrôler provenance, signature, installation et migration. REL-003 clôt la qualification. REL-004 rouvre le contrôle des versions, QA-003 rejoue les parcours affectés et DOC-002 prépare la relève.

---

## TLDR

- Commencer par le témoin de démarrage, le bus et les échéances. La première écriture de contrôle reste à établir.
- Le premier parcours jouable doit fonctionner avec la référence. La compilation de blocs reste une piste mesurée séparément.
- L’absence de sauvegarde WatermelonDS et l’attente de maquettes ne bloquent que les branches concernées.
