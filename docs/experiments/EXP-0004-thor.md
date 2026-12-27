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

Sous PowerShell 7 sur Windows, choisir une Thor autorisée. Vérifier la disponibilité avant chaque lancement. La sonde peut réveiller un écran. Elle ne modifie aucun réglage système et termine sa propre activité.

```powershell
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

**VERIFIED.** Deux assemblages de suite avec la même clé locale et la même bibliothèque ont donné le même fichier signé, 4 608 474 octets. Signature v2 et v3, ABI unique ARM64, minimum 26, cible 36. Les segments ELF et l’alignement ZIP passent le contrôle à 16 Kio. Le manifeste ne réclame aucune permission. Le test négatif de disponibilité a laissé l’application au premier plan en place.

## Exécution physique et mise en veille

**VERIFIED.** La première exécution a révélé une erreur réelle absente des builds. Sous Android 13 l’accès au contrôleur des marges plantait quand la fenêtre ne possédait pas encore sa vue racine. Déplacer la demande de plein écran après `setContentView` a corrigé ce démarrage. L’installation suivante a passé la vérification d’identité et d’empreinte sur la console. Lancement à froid de 410 ms selon le gestionnaire d’activités, sans mesure du premier pixel visible.

La séquence suivante, demandée à 60/60, a connu une veille réelle après 771 153 700 ns de temps simulable. Le système déclare le motif `sleep_button`. La fenêtre principale de 1 920 × 1 080 et la secondaire de 1 240 × 1 080 ont chacune rendu 37 images, zéro erreur et zéro acquisition sautée. Le rythme déclaré à l’attachement était 120/120. Pour 36 intervalles seulement, les médianes de soumission sont de 16,740 et 16,818 ms, les maxima de 125,796 et 116,515 ms. Les retards initiaux représentent 6 et 5 échéances. Les 46 ticks n’ont plus progressé pendant la suspension. Les fenêtres ont été libérées, l’activité a signalé sa destruction. PSS relevée après la suspension de 28 821 Kio, impropre à dimensionner une scène active.

**Échec partiel attendu du contrôle.** La veille est intervenue avant les entrées synthétiques programmées à 1,7 s. Le script a rendu un code non nul. Cette séquence valide la création et la suspension, pas le routage, la reprise sur la durée ni la cadence. Attendre la console ouverte et libre pour la suite.

**Limites.** Le verrou autour des soumissions, l’attente synchrone avant destruction et l’accessibilité d’une activité de diagnostic exportée exigent une revue avant tout produit. Aucun délai arbitraire ne permet de libérer une fenêtre encore utilisée. Le laboratoire doit rester exclu de la distribution. Décider d’une cadence par défaut après les essais physiques et une mesure prolongée.
