# PERF-002 · Coût du démarrage jusqu’à la cinquième trame

**Résultat.** La vérification de l’image européenne domine les deux campagnes. La traduction par blocs ne donne pas un gain stable sur ce préfixe. Conserver les réglages actuels. Aucune conclusion de débit sur Thor.

## Parcours et contrôles

**VERIFIED · Windows 11 Pro x64 build 26200, 28 décembre 2026.** Ryzen 7 5800X, 16 processeurs logiques, environ 64 Gio de RAM, mode d’alimentation normal. Température initiale inconnue. Rust 1.100.1 MSVC, base `fa4abe8` avec la [sonde](../../crates/sky-nds/examples/startup-cost.rs) locale. Aucun paramètre de compilation additionnel. Les deux exécutables sont construits hors ligne avec le verrou Cargo. `release` conserve les numéros de ligne. `thin` ajoute ThinLTO et une seule unité de génération.

Le parcours J01 part d’une machine neuve, édition européenne révision 0, démarrage direct et réglages par défaut. Il couvre les [cinq trames vérifiées](M02-loop.md), sans rendu, slot, touches, stylet, amélioration graphique ni périphérique sonore. Les effets audio logiques restent calculés. Le [pilote PowerShell](../../tools/performance/startup.ps1) exige le fichier privé local et son empreinte connue. Il conserve un descripteur en lecture seule et vérifie l’empreinte avant et après. Les clés de comparaison ne figurent pas dans le rapport.

```powershell
$params = @{
    Image = 'private/game.nds'
    ExpectedSha256 = (Get-Content private/game.sha256 -Raw).Trim()
    IncludeStrict = $true
}
$initial = & ./tools/performance/startup.ps1 @params | ConvertFrom-Json
$repeat = & ./tools/performance/startup.ps1 @params -ReuseBuild | ConvertFrom-Json
```

Le second appel réutilise les exécutables locaux sans recompilation. Le réserver à la répétition immédiate du même essai. Les profils et l’ordre des trois modes sont inversés un passage sur deux. Chaque campagne comprend cinq passages, deux politiques de bus, trois modes et deux profils, soit 60 processus et 240 démarrages.

- **Froid processus.** Le chronomètre hôte part avant la création du processus et s’arrête à la réception du marqueur de cinquième trame. Cela inclut la planification et le transport du marqueur. L’empreinte préalable sollicite le cache de fichiers. Le disque n’est jamais purgé.
- **Chaud processus.** Après destruction de la machine, le processus attend une commande puis recommence intégralement, lecture et vérification locales comprises. Trois répétitions par processus. La mesure commence à la commande. Chaque passage fournit leur médiane.
- **Postes.** Le temps écoulé interne sépare lecture de 128 Mio avec allocation, vérification de l’identité et du profil européen par `Cartridge::from_bytes`, construction de la machine, puis exécution de chaque trame. Les compteurs et observations sont recueillis entre les trames. La somme des cinq appels à `frame` exclut ce contrôle. Le temps CPU vient de `TotalProcessorTime` du processus enfant, par différence entre bornes, avec une granularité observée de 15,625 ms. La mémoire est relevée pendant que la machine est encore vivante.
- **Égalité.** La comparaison couvre à chaque trame les horloges, lectures de cartouche, révision, registres visibles et statuts, compteurs d’instructions, interruptions, appels de service, contrôle d’affichage et échantillons audio. Elle couvre aussi l’EEPROM finale. La collecte des accès d’E/S est comparée séparément dans son ordre, après chronométrage. Une file pleine invalide la mesure. L’égalité de ces observations ne prouve pas l’identité de chaque accès RAM.

## Résultats et dispersion

Les 480 parcours réussissent. Dans chaque campagne, le contrôle d’état concorde entre politiques, profils et modes. Au terme de 2 800 950 cycles, les compteurs valent 2 476 303 instructions ARM9 et 362 734 ARM7. Aucune interruption prise, aucun mot lu par les ports de cartouche et aucune modification de sauvegarde sur ce préfixe. La lecture initiale du fichier reste nécessaire. Une empreinte étrangère et un chemin hors périmètre échouent avant la campagne.

**Répétition avec les mêmes exécutables.** Temps écoulé jusqu’à la boucle en millisecondes, par ordre chronologique puis médiane. Le profil de bus par défaut admet jusqu’à 32 horloges par tranche. Les valeurs chaudes sont les médianes de trois mesures.

| Blocs, bus 32 | 1 | 2 | 3 | 4 | 5 | Médiane | CPU médian |
|---|---:|---:|---:|---:|---:|---:|---:|
| Release froid | 736,1 | 272,7 | 269,7 | 795,5 | 287,1 | 287,1 | 265,6 |
| Release chaud | 464,5 | 251,5 | 232,5 | 458,4 | 260,4 | 260,4 | 265,6 |
| Thin froid | 526,7 | 243,8 | 254,6 | 259,4 | 278,0 | 259,4 | 234,4 |
| Thin chaud | 461,2 | 223,5 | 224,0 | 648,3 | 266,3 | 266,3 | 265,6 |

**Exécution des cinq trames seules.** Médiane en ms et étendue des cinq mesures chaudes de la seconde campagne. Le P95 individuel est le 72e temps trié sur les 75 appels chauds par configuration. La politique stricte avance d’une seule horloge.

| Bus | Mode | Release froid | Release chaud (min–max) | Thin froid | Thin chaud (min–max) | P95 par trame release / thin |
|---|---|---:|---:|---:|---:|---:|
| 32 | Blocs | 46,1 | 47,1 (30,0–102,2) | 29,3 | 41,7 (25,8–87,2) | 40,9 / 28,5 |
| 32 | Interpréteur | 37,2 | 34,1 (29,0–54,1) | 32,3 | 49,8 (30,2–56,3) | 12,6 / 14,3 |
| 32 | Trace | 41,8 | 38,1 (29,3–60,2) | 58,2 | 50,0 (43,1–93,3) | 13,0 / 31,7 |
| 1 | Blocs | 100,4 | 102,3 (79,5–110,5) | 91,4 | 87,9 (72,2–93,7) | 30,7 / 23,7 |
| 1 | Interpréteur | 89,2 | 86,5 (82,0–90,0) | 84,9 | 93,9 (91,3–99,1) | 23,6 / 24,0 |
| 1 | Trace | 90,4 | 93,5 (82,8–112,2) | 112,1 | 106,7 (93,4–140,7) | 24,1 / 36,6 |

La [machine](../../crates/sky-nds/src/machine.rs) suspend la traduction en présence du diagnostic. Le coût de trace se compare donc à l’interpréteur simple. Sur bus 32 à chaud, l’écart médian est de +4,0 ms en release et +0,2 ms en thin, avec recouvrement. Le collecteur observe 3 895 accès sur 8 192 places réservées (256 Kio). Cette trace partielle exclut notamment les accès ordinaires en RAM et se distingue des 807 085 événements de l’audit de SIM-003.

**Classement par temps cumulé** sur 240 parcours de la seconde campagne. La validation de l’image et du profil prend 42,36 s, l’exécution 17,34 s, la lecture 13,61 s et la construction 0,82 s. Le temps hôte cumulé atteint 76,92 s pour 67,56 s CPU. Les cinq blocs temporels de simulation prennent respectivement 4,20, 3,54, 3,37, 3,19 et 3,03 s. Les moteurs traduisent 224 blocs sur bus 32 et 435 sur bus strict, pour 2 692 588 opérations spécialisées dans les deux cas. Aucun temps par adresse invitée n’est attribué.

La première campagne avait des médianes release sur bus 32 de 324,2 ms à froid et 262,0 ms à chaud, dont 39,0 et 41,4 ms pour les cinq trames. La validation était déjà première avec 41,66 s cumulées. Des compilations et tests concurrents ont perturbé le poste pendant les deux séries. L’extrême de la seconde série atteint 1 410,8 ms à chaud, en thin avec trace sur bus 32, dont 431,6 ms en lecture et 881,1 ms en validation pour 265,6 ms CPU au total. Cet écart ne permet pas d’attribuer le délai à la simulation.

## Réfutation des budgets

Les [seuils du projet](../performance/BUDGETS.md) restent des hypothèses produit. Les essais suivants précisent quel travail peut les mettre en défaut.

| Limite | Source de coût et contrôle |
|---|---|
| Premier écran interactif à 3 s froid / 1 s chaud | La lecture et l’inspection précèdent l’exécution. Le seul dépassement de 1 s à chaud survient avant toute interaction. Refaire à charge maîtrisée jusqu’au premier pixel puis à la première commande acceptée sur Thor. |
| Simulation à 4 ms au P95 | Les deux cœurs, le bus, le service audio et les événements dépassent cette enveloppe PC dans toutes les variantes mesurées. Faire varier le mode de bus et la traduction à effets constants puis refaire sur scène établie. |
| 60/60 et 120/60, 16,67 et 8,33 ms | Entrées et publication 0,50 / 0,35 ms, interface 1 / 0,60 ms, ressources 0,30 / 0,20 ms, préparation 2 / 1,25 ms, indicateurs 0,20 / 0,10 ms et GPU 4 / 2,50 ms sont hors du préfixe. Ajouter chaque poste sur deux surfaces synchronisées, puis une au repos et une reprise. Contrôler délais et périodes physiques. |
| Accélération ×2, ×4, ×8 à 8,36, 4,18, 2,09 ms moyens | Le coût CPU de cinq trames de démarrage ne qualifie aucun régime soutenu. Tester les mêmes cycles à chaque débit, suivre dette, files et ruptures de cadence. |
| État 16 Mio et tables 32 Mio | Les tables de même configuration occupent 5 517 312 octets utiles. Le pic résident Windows atteint 146,75 Mio et la mémoire privée observée 142,14 Mio, image de 128 Mio comprise. Mesurer séparément allocations de l’état, tables actives, invalidations et plateau PSS Android. |
| VFS 16 / 96 Mio, décodage 64 / 96 Mio | L’inspection parcourt les tables du fichier. Aucun montage de mods ni préchargement de scène. Mesurer les pics au montage maximal et au remplacement de génération. |
| Cibles 64 Mio, atlas 64 Mio, transferts 8 Mio | Aucun GPU dans cette série. Tracer les allocations du pilote et les doublons en vol lors d’un changement des deux vues. Vérifier aussi les allocations évitables par trame. |
| Rappel sous une demi-rafale, sauvegarde sous 100 ms au P95, transition sous 250 ms ajoutées | Aucun périphérique ni slot. Mesurer le rappel et ses ruptures, la synchronisation d’un slot isolé et l’arrivée dans une nouvelle scène avec puis sans préchargement. Comparer ensuite les régimes thermiques et l’autonomie en endurance. |

**Régression injectée.** Le [seuil de 15 % avec séparation des étendues](../performance/REGRESSIONS.md) est testé sur cinq points. Ajouter leur maximum aux cinq mesures froides release sur bus 32 déclenche `REGRESSION`. La comparaison identique retourne `ok` et une hausse avec recouvrement retourne `REVIEW`. Sur les 24 comparaisons réelles de chaque série, aucun `REGRESSION`, deux puis quatre `REVIEW`. Seule la trace chaude sur bus 32 reste en revue dans les deux séries. Refaire cette comparaison sur un poste au repos avant d’isoler un coût de compilation.

Aucun essai Android ou QEMU dans cette campagne Windows. L’énergie, les mesures physiques de présentation et la suite interactive de J01 restent ouvertes.
