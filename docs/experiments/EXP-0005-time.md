# EXP-0005 · Séparer les cadences sans perdre de logique

**VERIFIED · Windows x64 et Thor ARM64 · 27 décembre 2026.** Les sept parcours de 60 000 étapes synthétiques concordent étape par étape sur chaque machine. Le générateur pseudo-aléatoire finit à `7d9982df67f06823`. La simulation fictive ne lit ni le jeu, ni une sauvegarde, ni l’heure de la machine.

## Hypothèse et protocole

Une dette de temps conservée en nombres entiers doit permettre la même évolution malgré les vitesses, les réveils irréguliers et les présentations sautées. [GBATEK](https://problemkaputt.de/gbatek.htm#dsvideotiming) indique 263 lignes et environ 59,8261 Hz. Le modèle prend 33 513 982 cycles par seconde et 560 190 cycles par trame. Cela donne 16,7151 ms par trame nominale. L’horloge ne connaît ni le GPU ni les écrans.

- `cargo test --locked -p sky-core -p trace-probe` contrôle la dette, la conservation de fractions de cycle, la suspension, le détachement d’une sortie et un parcours perturbé. Une erreur volontaire de l’inventaire à la seule étape 103 doit faire échouer le comparateur à cet instant.
- `cargo run --release --locked -p trace-probe` construit en mémoire une trajectoire directe sans horloge. Les six vitesses et un régime changeant tous les 17 réveils rejouent les mêmes entrées, indexées par étape simulée. La trajectoire de test est jetée à la sortie, jamais utilisée comme moyen de reprise.
- `./tools/android/probes.ps1 -Serial $serial -Mode Trace` répète l’expérience sur l’appareil. Les durées injectées vont de 7 à 10,099 ms avec une pointe à 90 ms tous les 419 réveils. Plafond de douze étapes par réveil. Suspendre quatre réveils sur 701 et détacher périodiquement la sortie secondaire. Deux échéanciers indépendants visent 120 et 60 Hz.

## Résultats

| Vitesse | Réveils | Présentations demandées haut / bas | Dette maximale en trames |
|---|---:|---:|---:|
| ×1 | 115 369 | 110 779 / 58 150 | 0 |
| ×1,5 | 76 914 | 73 867 / 38 768 | 0 |
| ×2 | 57 691 | 55 403 / 29 086 | 0 |
| ×3 | 38 458 | 36 942 / 19 385 | 5 |
| ×4 | 28 850 | 27 709 / 14 541 | 10 |
| ×8 | 14 418 | 13 846 / 7 273 | 32 |
| Variable | 35 527 | 34 121 / 17 907 | 31 |

Le comparateur couvre temps simulé, générateur pseudo-aléatoire, case, PV, inventaire, étage, événements et marque d’enregistrement fictive. Une file audio modélisée en échantillons, bornée à 2 400, se vide au changement de régime. Aucun son n’est synthétisé. L’oracle partage la fonction de transition avec le parcours accéléré. Il isole les erreurs de calendrier et de rejeu, pas les erreurs de règles. La logique réelle, les fichiers de jeu et le périphérique audio restent à éprouver.

Les vecteurs d’une heure donnent 215 373 trames et 534 330 cycles restants à ×1, 323 060 et 521 400 à ×1,5, 1 722 991 et 353 310 à ×8. Ces calculs ne représentent pas une heure d’endurance physique.

Le microtest de transition en release emploie 100 lots de chauffe et 4 000 lots de 4 096 appels. Au premier passage, médiane de lot ramenée à une étape de 7,153 ns sur le Ryzen et 4,260 ns sur la Thor. Les P99 correspondants sont 11,963 et 5,239 ns. Aucune conclusion de débit de jeu ni de supériorité entre plateformes ne suit de ce calcul simplifiable.

**Décision.** Garder les horloges séparées. Faire évoluer le contrat vers un nombre de cycles remonté par l’exécuteur réel, notamment en cas d’écriture de VCOUNT. Les sauvegardes, délais de confirmation et entrées externes restent en temps réel. Une vitesse demandée est distincte de celle mesurée.
