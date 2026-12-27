# Passage des jalons

La [vue produite par le registre](BACKLOG.md#progression) contient le critère de sortie de chaque jalon, le nombre de tâches et l’avancement. Les [dépendances](DEPENDENCIES.md) déterminent les travaux qui peuvent commencer avant un passage. Les vérifications suivantes doivent accompagner la preuve fonctionnelle.

| Jalon | Contrôle déterminant | Preuve de coût à conserver |
|---|---|---|
| M00 | Reprise autonome des expériences sans ROM | Rapports CPU et GPU, tailles, profils, mesures courtes réelles |
| M01 | Première divergence localisée et rejouable sur les deux processeurs | Coût des accès, segments et instrumentation |
| M02 | Première boucle vidéo EU répétable | Démarrage à froid et à chaud, débit par cycle |
| M03 | Menu français répondant sur PC | Temps avant interaction et régularité des deux images |
| M04 | Point de sauvegarde normal atteint dans l’ordre du jeu, puis rouvert | Publication, confirmation, mémoire et durée de reprise |
| M05 | Premier donjon qualifié contre la référence | Coût CPU par système et transitions, repli interprété |
| M06 | Partie hors ligne sur Thor, sortie de donjon et reprise | Cadence par dalle, entrées, focus, PSS et audio |
| M07 | Copie externe et slot restaurables sans perte | Latence d’import, sauvegarde, restauration et coût de l’historique |
| M08 | Rejeu fidèle aux vitesses admises | Multiplicateur soutenu et retour à ×1 |
| M09 | Verdict par profil de contenu | Montage, invalidation, mémoire et temps de refus |
| M10 | Maquettes approuvées, cadrage fidèle et effets réglables | Images comparées, coût par option, latence et caches |
| M11 | Confort et suivi sans dérive, règles isolées | Coût masqué, coût par fait, taille des annexes |
| M12 | Campagne et contenu secondaire, combinaisons et endurance | Parcours complets, chaleur, stabilité et énergie |
| M13 | Paquet local qualifié après installation et migration | Poids, démarrage et non-régression de la version signée |
| M14 | Nouvelle version en conservant les compatibilités annoncées | Évolution des mesures à contexte identique |

Un résultat incomplet reste attaché à son contexte. Reporter les branches non qualifiées dans le registre. Aucun décompte de tâches ne donne une estimation de durée fiable.
