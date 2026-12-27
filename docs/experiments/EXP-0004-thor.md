# EXP-0004 · Identifier la Thor et construire une sonde double écran

**VERIFIED · 27 décembre 2026.** Le matériel est accessible par ADB. Le modèle, la RAM et le stockage sont compatibles avec une Base. La désignation commerciale exacte est une déduction. Les [spécifications et retours publiés](../research/AYN_THOR.md) sont suivis séparément.

## Mesure non intrusive

Choisir l’appareil avec `adb devices -l`. Utiliser `adb -s "$serial" shell` suivi des commandes ci-dessous. Ne pas conserver les identifiants, les fenêtres d’autres applications ni les rapports complets dans le dépôt.

| Source locale | Observation | Limite |
|---|---|---|
| `getprop ro.product.model`, `ro.soc.model`, `ro.soc.manufacturer`, `ro.build.version.release`, `ro.build.version.sdk`, `getconf PAGE_SIZE` | AYN Thor, QCS8550 QTI, Android 13 API 33, arm64-v8a, pages 4 096 octets | Build compatible 16 Kio à tester aussi sur noyau 16 Kio. |
| `/sys/devices/system/cpu/cpufreq/policy*/related_cpus` et `cpuinfo_max_freq` | 0–2 à 2 016 MHz, 3–6 à 2 803,2 MHz, 7 à 3 187,2 MHz | Plafonds déclarés, fréquence soutenue inconnue. |
| `head -1 /proc/meminfo`, `df -h /data` | 7 363 580 Kio visibles, volume environ 108 Gio | Budget du processus et technologie du stockage inconnus. Prévoir le manque de place. |
| `cmd gpu vkjson`, `dumpsys SurfaceFlinger` | Adreno 740, pilote Vulkan brut 2150252597, API périphérique 4206720 (1.3.128), chargeur 4206592 (1.3.0). OpenGL ES 3.2 V@0676.53. | Vulkan effectivement employé par [EXP-0007](EXP-0007-gpu.md). GLES juste annoncé. |
| `dumpsys display` | Identifiants transitoires 0 et 4. Orientation native 1 080 × 1 920 et 1 080 × 1 240. Paysage 1 920 × 1 080 et 1 240 × 1 080. Le second a FLAG_PRESENTATION. Les deux exposent des modes 60 et 120 Hz. | Les modes actifs varient. Un relevé initial donne 120/120. L’état logique du second peut indiquer OFF malgré une base ON. Relire la surface et son état à chaque changement. |
| `dumpsys input`, `dumpsys vibrator_manager` | Deux sources tactiles, manette et axes, vibreur système 0 avec contrôle d’amplitude déclaré | Le routage humain, les combinaisons et l’intensité ressentie restent à vérifier. |
| `dumpsys battery` | Secteur, 100 %, batterie 20 °C au relevé | Pas de mesure de température du SoC, de consommation ni d’autonomie. |

Les binaires de test en espace shell sont indépendants de l’APK. Leurs mesures sont dans [l’exécution](EXP-0002-execution.md), [les sauvegardes](EXP-0003-saves.md), [l’horloge](EXP-0005-time.md), [le montage](EXP-0006-vfs.md) et [le GPU](EXP-0007-gpu.md).

## Hypothèse et protocole de présentation

Deux surfaces Vulkan partageant un périphérique doivent pouvoir présenter à des cadences différentes et tolérer la disparition de l’une sans doubler l’horloge. [LabActivity](../../apps/android-lab/java/LabActivity.java) ouvre la sortie de l’activité et une seule `Presentation` admissible. Chaque `SurfaceView` a son fil de rendu et une génération. [JNI](../../apps/android-lab/src/lib.rs) conserve une référence native par fenêtre. Les soumissions et reconfigurations se sérialisent. La grille procédurale est un témoin géométrique sans ressource de jeu.

Sous PowerShell 7 sur Windows, choisir une Thor autorisée. Vérifier la disponibilité avant chaque lancement. Le contrôle d’accueil sur console éveillée est désormais obligatoire, même sans `-IfIdle`. Elle ne modifie aucun réglage système et termine sa propre activité. La toucher sur l’un ou l’autre écran ou appuyer sur un bouton reconnu de manette demande l’arrêt du test.

**Durcissement après la mesure.** [idle.ps1](../../tools/android/idle.ps1) compare la classe d’accueil résolue et accepte également le [composant secondaire Android](https://android.googlesource.com/platform/packages/apps/Launcher3/%2B/refs/heads/main/AndroidManifest-common.xml). Fenêtre ambiguë, focus nul, réglages d’un lanceur ou une seule sortie identifiée pour le mode double entraînent un refus. Les 18 cas de `./tools/android/idle.ps1 -SelfTest` passent. Sur la console, une observation sans focus sur une dalle a bien été refusée sans lancement. Requalifier le cas positif sur les deux fenêtres du constructeur. Un changement de focus entre contrôle et lancement reste possible.

```powershell
./tools/android/compositor.ps1 -SelfTest
./tools/android/build.ps1
./tools/android/display.ps1 -Serial $serial -CheckIdle
./tools/android/display.ps1 -Serial $serial -IfIdle -Install -Run -Seconds 10 -SampleMemory
./tools/android/display.ps1 -Serial $serial -IfIdle -Run -Single
./tools/android/display.ps1 -Serial $serial -IfIdle -Run -PrimaryHz 120 -SecondaryHz 60
./tools/android/display.ps1 -Serial $serial -IfIdle -Run -Cycle -Recreate
```

Attendre une fin propre, une soumission par sortie demandée au minimum, aucun échec, un couple bas/haut du bouton A et un point synthétique par vue. L’option `-Cycle` détruit la présentation secondaire après 2,3 s et la redemande une seconde après. `-Recreate` redémarre l’activité après 4,1 s. La mesure de ticks redémarre avec elle. Le premier appel de la simulation après reprise ne doit jamais rattraper le temps suspendu.

Les périodes de soumission et le coût appel–retour sont en microsecondes, moyenne, médiane, P95, P99, P99,9 et maximum des 8 192 dernières périodes au plus. Les échéances sautées viennent de l’échéancier logiciel. Quand `SurfaceFlinger --latency` est disponible, la seconde colonne fournit des horodatages distincts de couche. Le script donne fréquence estimée, médiane, P95, P99, P99,9 et maximum. Une lacune de collecte, une file de 127 entrées saturée, une recréation ou une pause peuvent minorer ce débit. Aucune de ces valeurs ne mesure la lumière émise par les dalles.

## Premier résultat

**VERIFIED.** Avant l’ajout de [la sonde de stockage privé](EXP-0021-sandbox.md), deux assemblages de suite avec la même clé locale et la même bibliothèque ont donné le même fichier signé, 4 608 474 octets. Signature v2 et v3, ABI unique ARM64, minimum 26, cible 36. Les segments ELF et l’alignement ZIP passent le contrôle à 16 Kio. Le manifeste ne réclame aucune permission. Le test négatif de disponibilité a laissé l’application au premier plan en place.

## Exécution physique et mise en veille

**VERIFIED.** La première exécution a révélé une erreur réelle absente des builds. Sous Android 13 l’accès au contrôleur des marges plantait quand la fenêtre ne possédait pas encore sa vue racine. Déplacer la demande de plein écran après `setContentView` a corrigé ce démarrage. L’installation suivante a passé la vérification d’identité et d’empreinte sur la console. Lancement à froid de 410 ms selon le gestionnaire d’activités, sans mesure du premier pixel visible.

La séquence suivante, demandée à 60/60, a connu une veille réelle après 771 153 700 ns de temps simulable. Le système déclare le motif `sleep_button`. La fenêtre principale de 1 920 × 1 080 et la secondaire de 1 240 × 1 080 ont chacune rendu 37 images, zéro erreur et zéro acquisition sautée. Le rythme déclaré à l’attachement était 120/120. Pour 36 intervalles seulement, les médianes de soumission sont de 16,740 et 16,818 ms, les maxima de 125,796 et 116,515 ms. Les retards initiaux représentent 6 et 5 échéances. Les 46 ticks n’ont plus progressé pendant la suspension. Les fenêtres ont été libérées, l’activité a signalé sa destruction. PSS relevée après la suspension de 28 821 Kio, impropre à dimensionner une scène active.

**Échec partiel attendu du contrôle.** La veille est intervenue avant les entrées synthétiques programmées à 1,7 s. Le script a rendu un code non nul. Cette séquence valide la création et la suspension, pas le routage, la reprise sur la durée ni la cadence. La suite a été exécutée à l’accueil, console ouverte.

## Présentation et lacunes de collecte

**VERIFIED.** À 60/60 pendant 12 s, les deux fenêtres ont d’abord produit 713 et 712 soumissions, sans erreur. Deux appuis synthétiques au centre ont atteint les bonnes vues et le bouton A synthétique a effectué son cycle complet. Sur 8 s, le mode `-Single` n’a soumis que sur la vue principale, 472 images à 59,161/s. À 120/60 pendant 15 s, les deux fils ont soumis à 115,338 et 59,896/s. Ces nombres ne suffisent pas à localiser les images effectivement présentées par le système.

Le nom de la seconde couche était vide sur cet appareil. Nommer la fenêtre par ses [paramètres de présentation](https://developer.android.com/reference/android/view/WindowManager.LayoutParams#setTitle(java.lang.CharSequence)) permet de suivre séparément les deux surfaces BLAST de l’application. Le [code du suivi AOSP](https://android.googlesource.com/platform/frameworks/native/+/refs/tags/android-13.0.0_r1/services/surfaceflinger/FrameTracker.cpp) et la [taille de sa file](https://android.googlesource.com/platform/frameworks/native/+/refs/tags/android-13.0.0_r1/services/surfaceflinger/FrameTracker.h) montrent 127 entrées exposées au maximum, dont certaines encore en attente. En pratique une pause de collecte de 5,113 s donnait une estimation trompeuse de 84,861/s pour 114,657 soumissions/s.

Le [collecteur révisé](../../tools/android/compositor.ps1) ignore les valeurs nulles et en attente, déduplique la seconde colonne et refuse d’afficher un débit si deux fenêtres successives non vides n’ont aucun point commun. La [commande hôte](../../tools/android/display.ps1) groupe les deux requêtes sur la console. L’absence de trou interne ne garantit pas la capture du début et de la fin de chaque couche. `observed_fps` couvre seulement l’intervalle entre le premier et le dernier point effectivement reçus.

### Série finale de 10 secondes par demande

Les deux sorties déclarent environ 120 Hz lors de leur création. Le taux déclaré et les instants de présentation sont distincts. Aucune erreur de rendu, aucune acquisition sautée. Le lancement a pris 97 ms à 60/60 et 104 ms à 120/60. Un seul passage par réglage avec ce protocole final. Les latences du tactile au photon restent inconnues.

| Demande haut/bas | Vue | Soumissions | Par seconde | Échéances manquées | Points de couche | Par seconde observés | P50 / P95 / P99 / P99,9 / max de couche en ms |
|---|---|---:|---:|---:|---:|---:|---|
| 60/60 | Principale | 592 | 59,419 | 6 | 592 | 59,340 | 16,773 / 16,781 / 16,942 / 50,317 / 50,317 |
| 60/60 | Secondaire | 589 | 59,140 | 8 | 565 | 59,014 | 16,773 / 16,937 / 16,942 / 50,317 / 50,317 |
| 120/60 | Principale | 1 144 | 115,066 | 49 | 1 144 | 115,043 | 8,470 / 8,473 / 16,941 / 16,944 / 17,033 |
| 120/60 | Secondaire | 595 | 59,995 | 0 | 578 | 60,020 | 16,940 / 16,944 / 16,946 / 25,418 / 25,418 |

Zéro lacune détectée, espacement maximal entre collectes de 1 106 et 857 ms. Le P99,9 dépend de très peu de points. Les deux périodes actives de 9,985 et 9,995 s donnent **597 ticks nominaux chacune**. À chaque fin ou pause enregistrée, le script recalcule la partie entière de `elapsed_ns × 33513982 / (560190 × 10⁹)` et échoue en cas d’écart. Cette égalité à ×1 concerne la sonde, pas un moteur DS complet.

**Recréation validée.** En combinant `-Cycle -Recreate -Seconds 7`, deux créations d’activité, deux productions principales et quatre productions secondaires réussissent. Les quatre segments secondaires donnent 134, 46, 134 et 218 images. La vue principale déclare 120 Hz à la première création et 60 à la suivante. L’horloge de la nouvelle activité donne 417 ticks avant sa sortie. Un scénario de jeu devra conserver la session au-delà de cette recréation.

## Essai de cinq minutes interrompu

Version précédant le nouveau collecteur. Perte de focus puis pause après 297,169 s actives sur 300 demandées, sans fin automatique confirmée. **Résultat partiel.** Les fenêtres ont été détachées, 17 778 ticks comptés. Les événements réels ont atteint les deux vues pendant l’essai. Il n’y a pas de test utilisateur étalonné de précision ni de confirmation de confort.

| Vue | Soumissions | Débit soumis | Échéances manquées | Périodes moyenne / P50 / P95 / P99 / P99,9 / max en ms |
|---|---:|---:|---:|---|
| Principale | 17 649 | 59,392 | 180 | 16,841 / 16,769 / 18,788 / 20,302 / 35,702 / 49,092 |
| Secondaire | 17 670 | 59,468 | 157 | 16,819 / 16,751 / 18,824 / 20,245 / 34,491 / 48,161 |

Aucune erreur de rendu. Durées sur les 8 192 derniers intervalles par sortie. Le PC n’a pas tenu le rythme de collecte avec des pauses atteignant 20,864 s. Le débit du compositeur est donc **inexploitable sur cette série**. Sur 23 prélèvements, mémoire proportionnelle PSS entre 120 174 et 127 785 Kio, médiane 124 098 Kio. Mémoire résidente RSS entre 204 980 et 217 196 Kio, médiane 213 820 Kio. Sur secteur, batterie 100 % à 22 °C et statut thermique Android 0 avant et après. Ces prélèvements ne quantifient ni fuite lente, ni énergie, ni température du processeur.

## Décision et limites

Conserver 60 Hz comme cible de travail par sortie. À 120 Hz la médiane mesurée en haut excède déjà les 8,33 ms, même sur la mire. Ne valider ni mode 120 Hz garanti, ni endurance. Qualifier [les parcours J10 et J13](../performance/BENCHMARKS.md) avec le jeu et l’audio.

La sonde révisée ne journalise les positions et codes que pour les injections synthétiques. Le lancement exige désormais que l’appelant ait la permission système `DUMP`. Le shell de la Thor la possède et le lancement a été vérifié. L’APK ne demande aucune permission pour lui-même. Voir [le contrat Android de l’activité](https://developer.android.com/guide/topics/manifest/activity-element). L’arrêt sur toucher physique de la version révisée reste à valider séparément. Le verrou autour des soumissions et l’attente synchrone avant destruction exigent une revue avant tout produit. Aucun délai arbitraire ne permet de libérer une fenêtre encore utilisée. Le laboratoire reste exclu de la distribution.

---

## TLDR

- La Thor accepte deux surfaces Vulkan, une seule horloge, des cadences différentes et la recréation de l’activité.
- Le test de cinq minutes s’est interrompu après 297 secondes. La tenue prolongée du jeu reste à mesurer.
- La cible initiale est de 60 images par seconde sur chaque sortie.
