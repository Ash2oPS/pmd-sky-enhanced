# Mesurer sur PC et sur Android

Commencer par le [cas reproductible](BENCHMARKS.md#bancs-disponibles) qui isole la question. Mesurer une première fois sans capture lourde. Utiliser les outils supplémentaires pour expliquer un résultat, puis vérifier le changement dans le protocole initial. Les [capacités et limites des outils](../research/OPTIMIZATION.md) sont tenues séparément.

## Fiche de mesure

Conserver les rapports bruts sous `target/evidence` ou dans le répertoire de résultats Cargo configuré. Garder les références contenant des données personnelles en stockage privé local. Versionner le protocole, la décision et les données agrégées expurgées. Ne pas publier de trace système brute, chemin personnel, numéro de série, capture du jeu, ROM ou sauvegarde.

| Champ | À relever avant de comparer |
|---|---|
| Code et construction | Date, révision, modifications locales affectant le binaire, état de `Cargo.lock`, `rustc -vV`, cible, profil, options effectives, NDK, compilateur C, versions du backend et des shaders. |
| Hôte | Modèle, système et version, processeur, GPU, pilote, RAM utilisable, secteur ou batterie, température initiale accessible, profil de puissance, ventilation, luminosité des deux dalles et activités concurrentes. |
| Scénario | Identifiant du parcours, version des données, réglages, langue, ordre de mods, référence initiale, graine, entrées, vitesse demandée, sorties et fréquences réellement acceptées. Ne conserver les identifiants privés que localement. |
| Protocole | Unité, début et fin de chaque intervalle, durée active, pauses, chauffe, nombre d’essais, ordre des variantes, instrumentation, taille des files, pertes de trace et portions exclues avec la raison. |
| Conclusion | Résultat fonctionnel, médiane et dispersion entre passages, extrêmes, métriques manquantes, effet sur chaque [budget](BUDGETS.md), anomalie reproduite ou non et décision de suite. |

## Desktop

Depuis la racine, commencer par les [prérequis du projet](../BUILD.md). Les commandes suivantes ne recherchent pas de fichiers de jeu.

```powershell
cargo xtask doctor
cargo xtask test --release
cargo xtask benchmark
```

Le [banc](../../tools/xtask/src/measurements.rs) exécute cinq fois les deux binaires de test CPU en release. Chaque invocation crée un nouveau dossier `evidence/bench-…` sous la destination Cargo. Conserver le chemin de `report.json` imprimé à la fin, ainsi que les cinq fichiers `run-1.txt` à `run-5.txt`. Une erreur laisse éventuellement un répertoire incomplet. Seul un rapport achevé et vérifié entre dans la comparaison.

Pour associer la mire Vulkan, lancer `cargo xtask benchmark --gpu`. La sonde a besoin de requêtes d’horodatage GPU pour produire le rapport complet. Si elles sont indisponibles, garder le rapport CPU distinct, exécuter au besoin `cargo run --release --locked -p gpu-probe` pour diagnostiquer l’adaptateur et déclarer la mesure GPU indisponible. Le [code de la sonde](../../experiments/gpu-probe/src/main.rs) distingue quatre intervalles en microsecondes.

| Mesure brute | Ce qu’elle couvre |
|---|---|
| `cpu_encode_us` | Temps écoulé jusqu’à l’encodage des deux passes de dessin. Ne comprend pas la préparation de leur relecture. |
| `cpu_through_submit_us` | Même départ, jusqu’au retour de la soumission, y compris les commandes de relecture et les attentes du pilote. C’est la colonne CPU d’[EXP-0007](../experiments/EXP-0007-gpu.md). |
| `gpu_both_passes_us` | Somme des intervalles horodatés au début et à la fin de chaque passe GPU. Ne couvre pas les attentes précédant le premier point ou la présentation sur écran. |
| `sync_readback_us` | Temps écoulé du parcours avec synchronisation et lecture de contrôle. Ce délai n’est pas le débit en pipeline. |

Le [comparateur](REGRESSIONS.md#comparateur-actuel) suit uniquement les séries d’encodage et de GPU pour cette sonde. Les temps des différentes lignes se recouvrent. Ne pas les additionner. Vérifier la révision wgpu des deux binaires, même lorsque le nom du pilote est identique.

### Compiler plusieurs variantes

- `cargo xtask profile` construit six variantes de `trace-probe` et `exec-probe` pour la **cible hôte**. Le [pilote](../../tools/xtask/src/measurements/profiles.rs) isole les résultats par répertoire, sans seconde copie des sources. Lire `compiler.txt`, les fichiers de passage et `results.csv`.
- `cargo xtask profile --pgo` ajoute une variante guidée par profil, avec `llvm-tools-preview` du Rust sélectionné. Voir les [prérequis et résultats](../experiments/EXP-0012-profiles.md). Mesurer à part compilation instrumentée, entraînement, fusion et reconstruction. Ce mode n’analyse ni les présentations Android ni les piles d’appels.
- Pour isoler le coût d’une modification, rejouer les mêmes changements de contenu et options. Distinguer une première compilation dans un dossier vide, une relance inchangée et une reconstruction après édition. La procédure actuelle mesure les deux premières. Comparer `single` à `thin` ou `full` pour garder le même nombre d’unités de génération. Le mode `small` change plusieurs réglages à la fois.

Pour localiser un coût CPU sur Windows, choisir un échantillonneur adapté aux symboles du binaire. Sur Linux natif, vérifier d’abord les piles de `perf` et la prise en charge du pilote. Une mesure WSL2 doit conserver sa propre référence, notamment pour l’I/O et l’affichage virtualisé.

## Thor

Confirmer l’appareil cible localement. La variable `$serial` contient l’identifiant choisi dans la liste ADB. Ne jamais le reporter dans le dépôt. Les commandes de cette section supposent que l’appareil est autorisé et disponible.

```powershell
cargo xtask doctor --android
adb devices -l
./tools/android/probes.ps1 -Serial $serial -Mode Test
```

Le [lanceur ARM64](../../tools/android/probes.ps1) exécute les binaires sélectionnés en release dans un répertoire temporaire dédié du shell Android. Les modes suivants reproduisent les mesures ciblées. Les lancer séparément en revenant aux mêmes conditions initiales, sans tirer de conclusion d’une comparaison entre deux appareils.

| Question | Option à donner à `./tools/android/probes.ps1 -Serial $serial` |
|---|---|
| Blocs et échéances | `-Mode Exec -Repeat 3` puis, à part, `-Mode Boundary -Repeat 3`. |
| Simulation et file audio | `-Mode Trace` puis `-Mode Audio`. Les deux utilisent des données synthétiques. |
| GPU hors écran | `-Mode Gpu -Repeat 3`. L’ordre des lots est inversé au deuxième passage. |
| Publications durables | `-Mode Saves -Repeat 8`. Distinguer la première chauffe. |
| Index et pression mémoire | `-Mode Vfs` pour les durées, `-Mode VfsMemory` pour les relevés par phase du processus enfant. |

Le mode `Benchmark` regroupe plusieurs programmes. Son ordre modifie la chauffe. Les rapports du shell ne sont pas les fichiers JSON de `cargo xtask benchmark`. Sur Android générique, refaire les contrôles compatibles avec le matériel présent. Une compilation croisée ne prouve ni disponibilité de Vulkan, ni support de deux affichages, ni comportement sur un noyau à pages de 16 Kio.

<a id="deux-ecrans"></a>
## Deux écrans

**Essai plein écran.** Attendre que la console soit éveillée sur l’accueil, sans interrompre une autre application. Pour une mesure à deux panneaux, prévoir aussi la console ouverte et les deux affichages disponibles pendant toute la durée. Le contrôle échoue si la disponibilité ne peut être établie. Ne pas contourner ce refus. Une veille pendant la mesure devient un cas d’interruption à documenter.

```powershell
cargo xtask build-android
./tools/android/display.ps1 -Serial $serial -CheckIdle
./tools/android/display.ps1 -Serial $serial -IfIdle -Install -Run -Seconds 10 -SampleMemory
```

Le [script de laboratoire](../../tools/android/display.ps1) vérifie l’identité du paquet et l’empreinte installée. Une vérification préalable réussie n’efface pas le besoin de `-IfIdle` lors du lancement. Lire la progression et les limites dans [EXP-0004](../experiments/EXP-0004-thor.md). Ne pas reporter un essai interrompu comme un passage de cadence complet.

1. **Démarrage et fin.** Exiger l’ouverture des sorties demandées, des soumissions, les contacts de test, les deux phases du bouton, la fin et la destruction sans erreur. Vérifier les dates des callbacks et la génération concernée. L’injection synthétique locale ne mesure ni la détection par le matériel, ni le chemin complet du focus.
2. **Comparaisons.** Reprendre `./tools/android/display.ps1 -Serial $serial -IfIdle -Run` avec `-Single`, sans option pour 60/60, puis `-PrimaryHz 120 -SecondaryHz 60` lorsque pertinent. Séparer la capture mémoire du passage de référence. Sur un autre passage, ajouter `-Cycle -Recreate` pour éprouver le retrait et la recréation. Le plafond de durée du lanceur n’autorise pas d’en déduire une heure continue.
3. **Application.** Dans [LabActivity](../../apps/android-lab/java/LabActivity.java), `fps` décrit les retours réussis depuis le premier jusqu’au dernier. `period_us` porte sur les intervalles entre retours réussis et `work_us` sur le temps appel-retour natif. Lire moyenne, médiane, P95, P99, P99,9 et maximum dans cet ordre. Les tableaux ne gardent que les 8 192 dernières périodes par génération au maximum. Distinguer `missed` (échéances logicielles), `skipped` (appels sans soumission) et `errors`. Ils ne s’additionnent pas comme des images physiques perdues.
4. **Compositeur.** Les lignes `compositor` indiquent un débit observé et cinq valeurs d’intervalle, de la médiane au maximum, sans moyenne. Le script trie les dates positives distinctes de la deuxième colonne de `SurfaceFlinger --latency` par nom de couche et écarte la sentinelle d’attente. Examiner `max_poll_ms` et l’historique limité du [collecteur Android](../research/OPTIMIZATION.md). Un trou, un nom réutilisé après recréation ou une pause peuvent invalider le rapprochement. L’absence de mesures du compositeur ne rend pas à elle seule le script en échec.
5. **Dalle et contrôles, essai à préparer.** Ajouter une mire numérotée avec un changement d’état sur entrée. Filmer simultanément les deux panneaux et une référence physique de l’action. À 240 images/s, une période caméra vaut environ 4,17 ms. Signaler exposition, phase et incertitude. Vérifier déchirures, répétitions et première variation lumineuse. Le [protocole Thor](../research/AYN_THOR.md) détaille les contrôles. La mire actuelle n’implémente pas ce test optique.

## Du symptôme à la capture

**Procédures complémentaires, à qualifier.** Ces outils ne sont pas requis pour les bancs Rust. Leur disponibilité sur cette Thor et cette version de pilote doit être prouvée avant de fixer un seuil matériel.

| Symptôme | Premier contrôle | Confirmation ciblée |
|---|---|---|
| Images irrégulières | Comparer dates de réveil, temps actif, acquisition, attente de verrou et commandes GPU par sortie. | [Perfetto](https://developer.android.com/tools/perfetto) sur une fenêtre courte englobant le défaut. Ajouter des sections ATrace pour entrée, simulation, acquisition et soumission. Vérifier ordonnancement, fréquence et pertes. [FrameTimeline](https://perfetto.dev/docs/data-sources/frametimeline) exclut actuellement `SurfaceView`. |
| Travail CPU excessif | Refaire le parcours sans traces, puis échantillonner le même binaire avec ses symboles exacts. | Simpleperf sur Android si le processus est profilable. Flamegraph sur PC, Tracy seulement sur variante de développement isolée. Chercher volumes traités, défauts de cache et réveils avant toute parallélisation. |
| Hausse du coût GPU | Comparer lots et temps GPU, puis activer une passe à la fois. | Vérifier les compteurs d’Android Performance Analyzer ou d’AGI si le modèle est validé. RenderDoc sur une image synthétique pour les états et transferts. Refaire les mesures sans capture. |
| Démarrage lent | Dater démarrage du processus, création GPU, préparation des pipelines, première surface et première commande acceptée. | Comparer démarrage froid et chaud, puis les [mesures de démarrage Macrobenchmark](https://developer.android.com/topic/performance/benchmarking/macrobenchmark-metrics) si un APK instrumentable existe. Un retour du gestionnaire d’activités ne prouve pas l’interactivité. |
| Mémoire qui monte | Relever mémoire privée et résidente sous Windows. Sur Android, comparer PSS et RSS du même processus à chaque phase. | `-SampleMemory` extrait ponctuellement des lignes de `dumpsys meminfo` pour le paquet. Distinguer sommet et plateau, pages mappées, mémoire native, Java et compteurs GPU accessibles. Utiliser heapprofd ou un allocateur de diagnostic Rust sur un passage isolé. |
| Débit qui baisse avec le temps | Contrôler réglages de puissance, ventilation, température initiale, activité d’arrière-plan et alimentation. | État et [marge thermiques](https://developer.android.com/games/optimize/adpf/thermal), évolution de la décharge, comparaison avec le repos. Échantillonner prudemment. Une lecture indisponible ou `NaN` ne vaut jamais zéro. |

### Isoler le coût après localisation

Les variantes suivantes restent à éprouver sur les [scénarios de jeu](BENCHMARKS.md#scenarios-de-jeu). Choisir un seul facteur par comparaison. Les [recherches sur les optimisations](../research/OPTIMIZATION.md) précisent les contrôles d’équivalence.

- **Simulation et appels natifs.** Sur J04 puis J05, dénombrer accès au bus, octets copiés, appels FFI, attentes et réveils. Selon les compteurs disponibles, relever défauts de cache et erreurs de prédiction des branches par tour. Comparer parcours séquentiel, disposition compacte, lots, vectorisation SIMD puis partition parallèle stable. Inclure la préparation, les échanges et le regroupement des résultats.
- **Rendu.** Rejouer J05 et J06 à ordre de couches constant. Compter sprites visibles, appels, changements d’atlas et de pipeline, octets transférés et zones redessinées. Comparer dessins séparés, lots instanciés, tampons réutilisés et suppression d’une passe redondante. Mesurer les pixels traités plusieurs fois si le pilote le permet. Contrôler les bords, transparences et couleurs à l’étape de référence sur les deux sorties.
- **Chargement.** Sur J01 et J07, croiser préparation à la demande, préchargement borné et éviction sous pression. Dater la première utilisation de chaque pipeline. Simuler une invalidation par changement de shader, de version ou de pilote selon le [contrat du moteur de rendu](../architecture/RENDERER.md). Comparer coût à froid, coût de réemploi et pic pendant la transition. Le banc GPU n’active aucun cache persistant de l’application.
- **Construction et diagnostic.** Comparer le binaire ARM64 compatible et chaque variante ciblée sur la Thor. Garder les symboles correspondants à part. Mesurer le code encore présent après édition de liens, la taille du paquet, le démarrage et le chemin de repli sur Android générique. Sur J12, comparer le mode développeur actif, masqué puis absent du binaire de distribution. Vérifier les coûts de collecte et la présence de tout outil réservé au développement.

## Mesures manquantes

Au stade de la fondation, restent notamment **inconnus sur une scène réelle** la vitesse soutenue de simulation, le nombre de nouveaux contenus par dalle, la latence entrée → lumière et entrée → son, les ruptures audio, la mémoire GPU résidente, les allocations par boucle, les temps de chargement en stockage applicatif, l’effet des packs et la décharge en session prolongée. Noter pour chaque absence si la scène manque, si le compteur n’est pas exposé, si la capture a échoué ou si le nombre d’échantillons ne suffit pas. Un zéro n’est recevable qu’après une observation valide.

---

## TLDR

- Le banc PC produit un JSON comparable. Les programmes ARM64 et l’APK répondent à des questions distinctes.
- Lancer la mire sur une console éveillée à l’accueil. En veille, seule la sonde de stockage privé sans fenêtre est prévue.
- Les fenêtres, le compositeur, les dalles et les entrées humaines demandent chacun une preuve adaptée.
