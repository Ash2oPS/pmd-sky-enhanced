# EXP-0019 · Observer les événements sans dépendre de l’affichage

**VERIFIED · Windows x64 et Thor ARM64 · 27 décembre 2026.** Les 11 tests ciblés passent sur les deux plateformes. Sur 1 024 règles et 768 faits originaux, le profil complet visite 87 544 abonnements et attribue 651 objectifs. Le calcul de référence parcourt 786 432 règles et donne exactement les mêmes attributions dans le même ordre. Les entrées sont entièrement synthétiques, sans capture du jeu, fichier de sauvegarde ou accès réseau.

**Hypothèse.** Une séquence métier et un index par type suffisent à traiter des lots de tailles variables sans perdre ou compter deux fois une preuve. Un lot contradictoire doit laisser intact tout l’état antérieur. L’arrêt du suivi doit coûter au plus le contrôle de l’option et la remise d’un résultat vide.

## Reproduction

[Réducteur Rust](../../crates/sky-core/src/achievements.rs), [tests du contrat](../../crates/sky-core/src/achievements/tests.rs) et [sonde avec calcul indépendant](../../experiments/trace-probe/src/bin/events-probe.rs). Rust 1.100.1, Windows 11 Ryzen 7 7745HX et [Thor Android 13 ARM64](EXP-0004-thor.md). La sonde de mesure utilise le profil `release` sans argument. Les commandes suivantes partent de la racine.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-events'
cargo +1.100.1 test -p sky-core --locked --offline achievements::tests
cargo +1.100.1 test -p trace-probe --bin events-probe --locked --offline
cargo +1.100.1 build -p trace-probe --bin events-probe --release --locked --offline
1..3 | ForEach-Object { & target/worker-events/release/events-probe.exe }
```

Les tests Windows passent aussi avec `--release`. Sur Thor, utiliser le [lanceur](../../tools/android/probes.ps1) depuis une session Android configurée. L’exécution a lieu dans le shell, sans fenêtre. La première collecte interrompue sur l’hôte est écartée. La seconde fournit trois passages entiers, soit 102 lignes de mesure.

```powershell
./tools/android/probes.ps1 -Mode Test -Serial $serial
./tools/android/probes.ps1 -Mode Events -Serial $serial -Repeat 3
```

### Corpus et comparaison

1. Créer 12 tentatives de 64 faits, une ouverture, 62 rencontres, recrutements, découvertes, utilisations ou jalons, puis une conclusion. Alterner quatre victoires, quatre défaites et quatre abandons sur sept identités de donjon. Trois séquences peuvent partager la même étape simulée. Réinsérer un ancien fait toutes les sept positions avec sept séquences de décalage. Le flux contient 877 présentations dont 109 répétitions non adjacentes.
2. Présenter 1 024 définitions en ordre décroissant d’identifiant. Répartir les seuils entre occurrences et identités distinctes, tentative et branche. Les quatre catégories principales peuvent se recouper avec une cinquième. Chaque objectif conserve son identifiant et sa version.
3. La référence conserve les faits dans un dictionnaire ordonné, les sujets dans des ensembles et les attributions dans une liste triée après traitement. Elle examine tout le catalogue à chaque fait neuf. Pour la complétion, elle calcule l’union des identifiants par catégorie avant intersection avec les objectifs obtenus. Elle n’utilise ni l’index du réducteur, ni sa fenêtre circulaire, ni sa représentation des sujets par bits.
4. Le réducteur préclasse les règles éligibles par type, puis vérifie des lots de 1, 8, 64 ou 128 entrées. Les tailles représentent des regroupements de travail sous accélération. Aucun changement de fréquence réelle, de simulation ou de quantité d’événements n’est supposé.
5. Pour chacun des deux profils, croiser les quatre tailles avec quatre réglages, soit **32 scénarios**. Vérifier la dernière séquence, les compteurs d’occurrences, les ensembles et nombres de sujets distincts de branche et tentative, chaque attribution avec sa version, sa séquence et son étape, ainsi que huit filtres de catégories selon les services exposés. Un test dédié recalcule les 12 préfixes à la fin de chaque tentative du profil 2.

## Résultats fonctionnels

| Profil de contenu synthétique | Éligibles connus | Exclus | Inconnus | Visites de l’index | Comparaisons de seuil | Résultat |
|---|---:|---:|---:|---:|---:|---|
| 1 · catalogue complet | 1 024 | 0 | 0 | 87 544 | 38 375 | 651 sur 1 024 |
| 2 · population partielle | 744 | 205 | 75 | 63 580 | 28 020 | 471 confirmés, total indéterminé |

Le profil 2 exclut les indices à partir de zéro divisibles par 5. Parmi les autres, ceux divisibles par 11 restent inconnus. Le dénominateur n’est donc pas 744. Les règles acquises peuvent rester dans l’index mais ne repassent pas le test de seuil. Le balayage de référence visite 786 432 entrées dans les deux cas. Le premier [témoin JavaScript](../architecture/ACHIEVEMENTS.md#essai-synthétique-de-lindex) utilisait huit types uniformes et d’autres seuils. Ses nombres de visites ne sont pas directement comparables.

Les six passages complets concordent pour chaque valeur fonctionnelle imprimée et pour les capacités réservées. Les sommes de contrôle d’ordre valent 45 993 815 269 et 24 276 497 145. Chacune additionne le produit du rang à partir de 1, du numéro de séquence et de l’identifiant de l’objectif. Elles facilitent la lecture croisée des sorties. L’égalité exacte est contrôlée en mémoire contre la référence locale de chaque exécution.

| Cas négatif ou limite | Résultat vérifié |
|---|---|
| Répétition exacte récente, y compris après plusieurs faits | Aucun nouveau compteur ni doublon d’attribution. À la limite des 32 preuves récentes, le plus ancien fait conservé est accepté comme doublon. Le précédent est refusé. |
| Même séquence, autre sujet ou autre étape, trou, ordre temporel inversé | Refus de tout le lot. Comparaison de l’état complet avant et après. Une répétition corrigée peut ensuite produire l’attribution attendue. |
| Version inconnue, contexte étranger, sujet hors plage, tentative absente ou terminée, mauvais donjon | Erreur contrôlée sans mutation. Profil, slot, branche, génération et catalogue sont vérifiés séparément. |
| 4 096 règles déclenchées ensemble | Attribution par identifiant croissant, version conservée, capacité inchangée. Au-delà du plafond, refus avant compilation du catalogue. |
| 128 faits, puis 129 | Lot maximal accepté, dépassement refusé. Une erreur après déplacement provisoire de la fenêtre laisse les preuves antérieures intactes. |
| Objectif partagé, catégorie vide, population inconnue, arrêt du suivi | Une seule occurrence dans l’union. Distinguer dénominateur nul, dénominateur indisponible et service désactivé. |

## Temps et mémoire

Chaque passage commence par un échauffement pour chaque cas puis neuf mesures. Les tableaux donnent la **médiane des trois médianes de neuf, en microsecondes pour les 877 entrées du flux entier**. Les lots de 128 ne font que sept appels. Le temps de construction du catalogue, les contrôles de résultat et le calcul des filtres restent hors chronomètre de l’index.

| Cible | Profil | Suivi | Lot 1 | Lot 8 | Lot 64 | Lot 128 |
|---|---:|---|---:|---:|---:|---:|
| Windows | 1 | Ensemble | 177,000 | 141,700 | 135,600 | 135,100 |
| Windows | 1 | Succès | 166,400 | 140,900 | 134,800 | 136,500 |
| Windows | 1 | Statistiques | 34,800 | 8,400 | 5,200 | 7,600 |
| Windows | 1 | Désactivé | 3,700 | 0,500 | 0,100 | 0,100 |
| Windows | 2 | Ensemble | 138,500 | 108,700 | 102,000 | 101,300 |
| Windows | 2 | Succès | 133,200 | 109,400 | 105,600 | 102,500 |
| Windows | 2 | Statistiques | 35,600 | 8,600 | 5,300 | 5,100 |
| Windows | 2 | Désactivé | 3,700 | 0,500 | 0,100 | 0,100 |
| Thor | 1 | Ensemble | 149,635 | 112,448 | 107,500 | 106,667 |
| Thor | 1 | Succès | 149,479 | 112,760 | 106,979 | 106,042 |
| Thor | 1 | Statistiques | 45,417 | 9,688 | 5,312 | 4,948 |
| Thor | 1 | Désactivé | 4,271 | 0,573 | 0,105 | 0,104 |
| Thor | 2 | Ensemble | 132,187 | 92,917 | 86,979 | 85,729 |
| Thor | 2 | Succès | 131,198 | 91,666 | 86,667 | 85,521 |
| Thor | 2 | Statistiques | 45,209 | 9,740 | 5,261 | 4,948 |
| Thor | 2 | Désactivé | 4,271 | 0,573 | 0,104 | 0,104 |

Pour le profil 1, lot de 64, suivi complet, les 27 observations vont de 134,500 à 174,200 µs sous Windows et de 106,614 à 121,302 µs sur Thor. Un premier essai Windows sous une autre charge donnait 272,900 µs de médiane. Le coût absolu dépend de la charge, de la fréquence et de l’ordonnancement. La désactivation conserve la boucle de la sonde, les appels et les barrières d’optimisation. Les valeurs proches de 0,1 µs sont au voisinage de la résolution observée du chronomètre.

Le calcul indépendant prend respectivement 1 511,700 et 1 198,800 µs sous Windows, 3 063,386 et 1 830,573 µs sur Thor, profils 1 puis 2. Il construit en plus un journal exhaustif, des ensembles ordonnés et trie le résultat. Cette comparaison ne mesure pas isolément le bénéfice CPU de l’index. Le nombre de visites mesure le travail évité sur les règles étrangères.

**Stockage réservé par l’observateur.** Même taille calculée sur les deux cibles 64 bits, 69 928 octets pour le suivi des succès avec ou sans exposition des statistiques, 2 344 pour les seules statistiques et 8 en mode désactivé. Le calcul additionne les structures et les capacités d’éléments réservées. Elles restent stables pour toutes les mesures. Il exclut les entrées, la configuration, les temporaires de pile, la référence et les frais de l’allocateur. Aucune mesure du RSS ou du nombre d’allocations système n’est déduite de ce contrôle.

## Décision et limites

Conserver le traitement à l’arrivée des faits et l’index par type. Consulter les catégories à la demande. Ne jamais retarder une décision de jeu ou une sauvegarde pour remplir un lot. Le type et l’ordre des faits priment sur la cadence graphique. Le mode désactivé ignore son entrée et ne peut attester une période non observée.

Le [contrat des succès](../architecture/ACHIEVEMENTS.md) reste expérimental. La référence compare les flux valides. Les rejets suivent les tests négatifs explicites. Le prototype ne détermine pas l’éligibilité réelle d’un mod, ne couvre ni dates civiles, ni records de temps, ni notifications ou spoilers, ni persistance, ni réactivation dans une partie existante. Les coûts de production des faits, de sauvegarde, d’interface, de session prolongée et d’énergie restent ouverts. La prochaine preuve doit synchroniser les annexes avec la génération native et tester les interruptions sans perdre ni doubler un fait.
