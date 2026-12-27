# EXP-0033 · Sauvegarde normale, interruption et copie de test

**VERIFIED · Windows et Thor, 27 décembre 2026.** La sauvegarde normale et la reprise à froid sont passées sur les deux hôtes. L’interruption et la reprise en donjon ont également été vérifiées sur les deux hôtes. Une copie de la partie associée à la même cartouche européenne a été relue par le moteur sur PC. La source, la copie sélectionnée et le contenu initial de la première génération créée par le lecteur sur Thor avaient la même empreinte. Les noms, lieux, identifiants, empreintes et données du joueur ne sont pas publiés.

## Deux frontières différentes

Les transactions du [périphérique](EXP-0024-spi.md) rendent les pages visibles séparément. Le [gestionnaire de session](../../crates/sky-nds/src/storage.rs) surveille la dernière écriture achevée, la fin de sélection et les trois sommes du [profil C2SP](EXP-0009-integrity.md). Il exige deux copies normales identiques et valides et une zone d’interruption valide ou vide. Une quatrième somme additive est observée sur la page de 256 octets à `0x1ea00`. Le premier mot est la somme non signée des 63 suivants en ordre petit-boutiste, modulo 2³². Ce constat est limité aux parcours testés.

| Séquence privée | Observation | Décision |
|---|---|---|
| Première sauvegarde normale | Début à 77 172, deuxième copie seule cohérente à 77 247, deux copies cohérentes à 77 322. La page de contrôle précède les copies. La dernière écriture commence à `0xb600` et mesure 92 octets. | Admettre cette fin si la zone d’interruption n’a pas changé depuis la dernière publication. |
| X puis Repos et Interrompre en donjon | Zone d’interruption complète à 28 938 après 88 pages. Deux copies normales complètes à 29 100. Page de contrôle à 29 101, révision 455. | Ne pas publier les 88 pages seules ni les deux copies sans la page finale. |
| Reprise de cette interruption | À 711, seule la page de contrôle change. Les trois sommes premières restent valides. Une nouvelle génération est créée. | Respecter la consommation de l’interruption par le jeu, comme décrit dans le [manuel Nintendo](https://www.nintendo.com/eu/media/downloads/games_8/emanuals/nintendo_ds_21/Manual_NintendoDS_PokemonMysteryDungeonExplorersOfSky_EN.pdf#page=6). |

Le contre-exemple de la version locale 0.1.1 est conservé par le test `normal_record_ends_at_92_bytes_and_changed_interrupt_waits_for_control`. Exiger systématiquement la page de contrôle en dernier empêchait de publier une partie normale. La version 0.1.2 accepte les deux fins. Rejeu des 78 088 étapes sur Windows et Android, 1 301 points concordants avec le [passage initial](EXP-0032-play.md). Redémarrages Windows et Thor de 3 050 et 2 650 étapes, 50 et 44 contrôles concordants, génération 1 puis 2 dans le second cas.

La séquence d’interruption de 29 464 étapes est partie de deux emplacements de laboratoire vides, sans les données de l’utilisateur. Les 491 contrôles des deux panneaux et processeurs, le flux audio et les 131 072 octets de sauvegarde ont donné les mêmes empreintes globales. Sur ce trajet, le calcul vidéo complet est limité aux contrôles et aux opérations de capture nécessaires au jeu. Les deux reprises à froid utilisent le rendu permanent. Sur les quatre exécutions, l’arrêt a acquitté toutes les générations attendues.

Un délai de huit étapes silencieuses limite les soumissions rapprochées. Il ne prouve pas la cohérence. La pause demande la vidange sans attendre ce délai. Les images validées passent au fil d’écriture avec une file bornée. La confirmation ne précède pas le retour du [stockage par générations](../architecture/SAVE_SLOTS.md). Le message du jeu et la confirmation de stockage sont deux événements distincts. Ne pas interrompre une écriture. Une tête illisible n’est jamais remplacée par une ancienne génération. Le contrôle ne qualifie pas encore l’effacement volontaire, toutes les autres séquences de jeu ni les variantes modifiées.

## Copie de test isolée

Une recherche ciblée de sauvegardes autorisées a trouvé un fichier vide dans le répertoire des sauvegardes du paquet WatermelonDS 0.8.1 et un fichier brut conforme auprès de la cartouche sur carte SD. La ROM associée a la même empreinte que l’entrée vérifiée du projet. Les archives de tests plus anciennes ou modifiées ont été écartées. La source brute de 131 072 octets a été vérifiée avant et après lecture. La configuration active et la provenance exacte du dernier auteur de cette sauvegarde restent inconnues. L’aller-retour complet vers l’émulateur n’est pas certifié.

Après ouverture du lecteur 0.1.2 sur la console, la tête de test était la génération 1. Le fichier privé de cette génération a été contrôlé en lecture seule contre la copie PC vérifiée de la source. Une suite de quatre fenêtres de 300 étapes a été observée dans le journal du lecteur. Ce contrôle confirme l’initialisation effective du slot par le paquet installé. Il ne prouve pas une nouvelle écriture décidée par le joueur.

```powershell
cargo test --locked --release -p sky-nds --lib storage::tests
cargo run --locked -p sky-nds --bin sky-run -- --check-trial $copy
$env:SKY_TRIAL = $copy
cargo run --locked --release -p sky-nds --bin sky-run -- $image $sha256 1200
```

Sans `SKY_SLOT` ni `SKY_LOAD_PROBE`. Le contrôle préalable valide la structure, jamais la région. La copie PC utilise `target/evidence/qa-slot`. Une autre graine ne peut pas écraser le même emplacement. Dans le [joueur Android](../../apps/android-player/src/lib.rs), `files/trial.sav` sélectionne le slot `trial`. L’absence de ce sélecteur ouvre `main`. Les générations restent dans `files/profiles/local/saves/<slot>`. La copie initiale en lecture seule et la première génération sont contrôlées avant réouverture. Seule la tête du slot est jouée. Aucun instantané arbitraire du moteur.

---

## TLDR

- Le jeu peut écrire sa page de contrôle au début ou à la fin. Les deux ordres ont été rejoués.
- La copie de test et la partie principale ont des historiques distincts. La partie d’origine reste chez le joueur.
