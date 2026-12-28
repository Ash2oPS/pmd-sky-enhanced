# Détection et traitement des régressions

Le [banc de démarrage](../experiments/M02-startup-cost.md) vérifie les cas identique, à examiner et dégradé avec une injection isolée. Trois répétitions à chaud par processus complètent chaque départ à froid.

Comparer un seul changement à la fois sur un trajet reproductible. Établir d’abord que le travail rendu et l’ordre des effets restent équivalents. Mesurer ensuite les durées, les extrêmes, la mémoire et l’énergie. Deux critères distincts s’appliquent aujourd’hui. Le banc hôte peut signaler une dégradation relative. Les [budgets du produit](BUDGETS.md) restent à éprouver sur les [parcours de jeu](BENCHMARKS.md#scenarios-de-jeu).

## Comparateur actuel

**VERIFIED, banc synthétique hôte.** Conserver les deux chemins de `report.json` issus de la [même commande de mesure](PROFILING.md#desktop). Placer dans `$reference` le chemin du témoin validé et dans `$candidate` celui du changement à examiner. Aucun rapport n’est promu automatiquement.

```powershell
cargo xtask compare "$reference" "$candidate"
```

Le [code du comparateur](../../tools/xtask/src/measurements.rs) accepte des rapports de version 1 d’au plus 1 Mio. Il vérifie la présence de cinq valeurs finies strictement positives pour chacune des 16 séries CPU ou des 40 séries CPU et GPU. Il exige le même identifiant de compilateur, le même libellé de processeur, la même mention de GPU et de pilote si présente, ainsi que les mêmes clés. L’absence d’horodatage GPU empêche de produire le rapport complet. Les CSV des variantes de compilation, les sorties du shell Android et les journaux de l’APK ont des protocoles distincts.

| Famille | Garde-fou à la production | Valeurs chronométrées par exécution |
|---|---|---|
| `tick_ns` | Sept résultats de 60 000 étapes concordantes avec état aléatoire final attendu. | P50, P95, P99 et P99,9 du coût par étape synthétique en ns, sur 4 000 lots de 4 096. |
| `block_ns` | 8 192 comparaisons différentielles, quatre images, huit instructions par bloc, deux chauffes, assertions de développement désactivées. | Médiane et P95 en ns par bloc sur 24 mesures de 131 072 blocs, pour C, Rust et interprétation, par lots de 1 et 64. |
| `cpu_encode_us` et `gpu_both_passes_us` | Deux cibles de 1 920 × 1 080 et 1 240 × 1 080, 2 048 tuiles chacune, points de contrôle de la mire conformes, même adaptateur. | P50, P95, P99 et P99,9 en µs sur 1 200 mesures, pour 2, 128 et 4 096 appels. L’ordre est inversé aux passages deux et quatre. Le délai jusqu’à soumission et la relecture restent dans les journaux bruts. |

Sur chaque série, l’outil trie les cinq résultats des processus. Sa médiane est la troisième valeur. Pour une série `.p99`, il s’agit donc de la médiane de cinq P99. Le logiciel ne fusionne pas les échantillons des cinq passages.

| Verdict | Condition appliquée à une série | Exemple en unités identiques |
|---|---|---|
| `REGRESSION` | Nom terminé par `.p50`, médiane candidate strictement supérieure à 1,15 fois la référence **et** minimum candidat strictement supérieur au maximum de référence. | Cinq fois 10 puis cinq fois 12 pour un P50. |
| `REVIEW` | Rapport des médianes supérieur à 1,15 sans satisfaire le cas précédent. | Témoin 10, 10, 10, 11, 14 puis cinq fois 12 pour un P50. Ou cinq fois 10 puis cinq fois 12 pour un P99. |
| `ok` | Autres cas. | Cinq fois 10 puis cinq fois 11. |

Une série `REGRESSION` suffit à faire échouer la commande. `REVIEW` demande un examen humain. Une erreur de lecture ou un protocole incompatible provoque aussi un échec, sans preuve de ralentissement. [EXP-0012](../experiments/EXP-0012-profiles.md) consigne les contrôles positifs et négatifs.

**Pourquoi garder ce seuil provisoire.** Sur les rapports locaux marqués `67d9c08` (CPU) et `be111f8` (CPU et GPU), le plus grand écart absolu médian relatif des séries `.p50` atteint respectivement 8,0 % et 8,5 %. Le calcul par série est `100 × médiane(abs(x − médiane(x))) / médiane(x)`, sur cinq mesures. Ces deux calculs caractérisent la dispersion interne de chaque passage de banc. Ils ne comparent pas deux versions. Le seuil de 15 % laisse une marge face à cette dispersion. Il ne garantit aucune significativité statistique. Sur le second rapport, le P50 GPU à 4 096 appels s’étend de 86,02 à 628,74 µs. Une seule valeur extrême peut masquer une vraie hausse en faisant se chevaucher les intervalles. Conserver les extrêmes, refaire le témoin et rechercher la cause.

## Compatibilité des mesures

1. **Refaire le témoin à l’identique.** Comparer deux exécutions du même binaire. Une alarme dans ce contrôle indique une instabilité du banc ou du contexte à examiner avant attribution. Alterner ensuite témoin → candidat, puis candidat → témoin, à température initiale comparable. Conserver chaque résultat et sa chronologie.
2. **Contrôler le contexte réel.** Remplir la [fiche de mesure](PROFILING.md#fiche-de-mesure). La révision Git courte du rapport peut être `unversioned`. Elle ne décrit ni les modifications locales, ni `Cargo.lock`, ni les options de compilation. Contrôler notamment `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, les profils Cargo, le compilateur C et les versions de wgpu. Le libellé CPU peut se limiter à l’architecture. Employer les rapports originaux de la même machine.
3. **Isoler chaque changement de protocole.** Construire une nouvelle référence si la charge, le compilateur ou l’outil de mesure change. Garder l’ancienne et documenter le recouvrement possible. Pour une migration de pilote ou de backend, mesurer la même scène des deux côtés et publier les deux contextes. Ne jamais modifier les champs du JSON pour forcer la comparaison.
4. **Garder les catégories distinctes.** PC natif, WSL2, ARM64 en shell et APK ont chacun leur série. Une et deux surfaces, 60/60 et 120/60, audio local et sans fil, démarrage froid et régime établi ont leurs propres témoins. Tout essai incomplet ou dont la source de temps est inconnue reste partiel.

## Seuils

**HYPOTHESIS, critères proposés pour le premier parcours jouable.** Les seuils de cette section ne sont pas exécutés par `xtask compare`. Les recalibrer sur la variabilité du témoin pour chaque classe de matériel. Les invariants fonctionnels restent obligatoires.

| Observation | Critère de revue ou de refus |
|---|---|
| Correction et compatibilité | Refuser toute divergence inexpliquée de la trace logique, transaction perdue, écriture incohérente, activation en double, entrée bloquée, fuite d’information visuelle ou reprise d’un profil incompatible. Vérifier les états intermédiaires et les effets dans l’ordre. [EXP-0011](../experiments/EXP-0011-boundaries.md) montre la limite d’une comparaison du seul état final. |
| Cadence d’une surface active | Pour une période demandée et réellement prise en charge `T`, viser P95 ≤ 1,10 T et P99 ≤ 1,50 T. Examiner un P99,9 ≥ 2 T ou un intervalle > 3 T. À 60 Hz cela correspond à environ 18,33, 25, 33,33 et 50 ms. Les deux sorties sont évaluées séparément. |
| Échéances | Viser au plus une échéance manquée sur 1 000 demandées en régime établi. Examiner toute série de deux manques consécutifs. Exclure les pauses et les vues volontairement statiques. Conserver dans un relevé distinct transitions, reprises et première image. Ne compter les manques physiques qu’avec une observation de la sortie et un calendrier fiable. |
| Vitesse et simulation | Vérifier les cycles attendus à chaque point de contrôle avec une horloge injectée. En temps réel stable, examiner un écart de plus de 1 % sur 60 s au facteur annoncé. Une dette croissante interdit de publier ce régime comme soutenu. Suspendre sans rattrapage de veille. |
| Commande et son | Examiner une dégradation reproductible du P95 de latence d’au moins une période de la sortie, avec incertitude de capture inférieure à l’écart. Suivre séparément événement → traitement, événement → lumière et événement → son. Refuser les ruptures en régime stable ou les marqueurs obsolètes après reprise. Mesurer les transitions à part. |
| Temps et ressources | Examiner tout dépassement des [enveloppes par système](BUDGETS.md#temps-par-systeme), du [budget mémoire](BUDGETS.md#memoire) ou toute allocation évitable par boucle. Une hausse persistante de mémoire au même endroit de trois cycles consécutifs déclenche une recherche des objets conservés. Répéter avant de diagnostiquer une fuite. |
| Endurance et options | Sur [J13](BENCHMARKS.md#endurance), examiner toute perte de la cadence de référence ou de la vitesse normale entre les deux fenêtres de dix minutes. Comparer les décharges hors alimentation au bruit du témoin répété. Désactiver chaque option et vérifier l’absence de réveil, de passe ou de travail de collecte propre à cette option. |

Les seuils d’intervalle séparent une petite variation autour de la période, une demi-période de retard et un intervalle double. Le seuil d’un manque sur mille cible les à-coups que le P99 masque encore. Une répétition normale du dernier état DS, due à la différence de cadence, ne constitue pas un manque si le contenu demandé a été présenté à temps.

Pour chaque nouvelle distribution d’intervalles, conserver l’effectif, la moyenne, la médiane, P95, P99, P99,9 et le maximum. Indiquer la convention choisie. Pour les futurs percentiles supérieurs, prendre le rang `plafond(p × N)` dans l’échantillon trié, compté à partir de 1. À 60 Hz pendant 180 s, environ onze observations seulement se trouvent dans le dernier millième. Sur 1 200 valeurs, il n’en reste qu’une ou deux. Examiner la chronologie brute et répéter avant d’interpréter un changement de cette extrémité.

<a id="decision"></a>
## Décision

- **Refuser** en cas de défaut fonctionnel confirmé. Conserver le premier point divergent et un cas minimal de reproduction. Pour une sauvegarde, préserver l’original et contrôler la reprise dans un emplacement isolé.
- **Enquêter** sur toute alarme. Localiser le poste avec le [protocole de profilage](PROFILING.md). Refaire le trajet avec et sans instrumentation, puis vérifier l’effet sur le programme complet. Une alarme limitée au mode 120 Hz empêche sa promotion tant que le 60 Hz de référence demeure prioritaire.
- **Laisser ouvert** si la mesure décisive manque. Inscrire quel compteur, quel scénario ou quel accès matériel est nécessaire. Un chiffre issu de la sonde hors écran ne valide pas les dalles.
- **Accepter et référencer** uniquement le périmètre démontré. Archiver la configuration, les résultats expurgés, les exceptions motivées, l’effet sur chaque cible et la raison du changement de référence. Conserver localement les journaux nécessaires à la reproduction.

---

## TLDR

- Le comparateur bloque un ralentissement de plus de 15 % sur une médiane si les cinq valeurs du candidat dépassent toutes celles du témoin.
- Les autres hausses, les saccades et la chauffe demandent une lecture des essais. Un rapport compatible ne prouve pas à lui seul un environnement identique.
- Toute perte de données ou de fidélité bloque le changement concerné, quel que soit le gain de vitesse.
