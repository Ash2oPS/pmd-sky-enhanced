# EXP-0044 · Maintenir la file audio quand la sortie Android reprend

**Vérifié sur Windows x86-64 le 27 décembre 2026.** La sortie simulée refuse trois écritures successives puis retrouve 2 048 places. L’ancien lecteur perdait 1 643 trames stéréo, soit 50,14 ms. La [file corrigée](../../apps/android-player/src/PlayerPcmQueue.java) envoie 2 048 trames et garde les 143 restantes. Le test vérifie l’ordre des paires et leur conservation. Aucun son émis, enregistrement, accès au jeu ou changement de volume. Les résultats concernant les horloges sont des simulations.

## Pourquoi la file perdait des données

Une trame audio contient deux entiers signés de 16 bits, gauche puis droite. Le [mixeur](../../crates/sky-nds/src/sound.rs) garde la fraction de trame issue des cycles du bus entre deux appels. Chaque [étape invitée](../../crates/sky-nds/src/machine.rs) de 560 190 cycles à 33 513 982 Hz produit 547 ou 548 trames à 32 768 Hz. La lecture de la prochaine étape efface la sortie de la précédente. Le pont doit donc remettre un bloc à [PlayerAudio](../../apps/android-player/src/PlayerAudio.java) **après chaque étape réussie**, même lors d’un rattrapage. Une présentation intermédiaire à 120 Hz ne doit rien resoumettre. Voir [EXP-0026](EXP-0026-sound.md) et [EXP-0036](EXP-0036-pacing.md).

L’ancienne file possédait 4 096 valeurs de 16 bits, soit 2 048 trames. Avant chaque appel à la sortie, le lecteur remettait tout le reliquat à zéro si l’ajout suivant dépassait cette taille. L’[API AudioTrack.write](https://developer.android.com/reference/android/media/AudioTrack#write(short%5B%5D,%20int,%20int,%20int)) autorise pourtant un retour nul ou partiel en mode non bloquant. Le nombre renvoyé est en valeurs de 16 bits, multiple du nombre de canaux. Un refus précédent ne renseigne pas sur la place libre à l’appel suivant.

| Étape du témoin | Arrivée | Capacité libre simulée | Acceptées | Reliquat après correction | Rejetées après correction |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | 548 | 0 | 0 | 548 | 0 |
| 2 | 547 | 0 | 0 | 1 095 | 0 |
| 3 | 548 | 0 | 0 | 1 643 | 0 |
| 4 | 548 | 2 048 | 2 048 | 143 | 0 |
| 5, vidage du banc | 0 | 2 048 | 143 | 0 | 0 |

La nouvelle file réserve 1 024 trames de travail en plus des 2 048 trames de reliquat permanent. Ce bloc de travail reprend la limite du tableau JNI de 2 048 valeurs. Cela représente 12 288 octets de données préallouées au total, soit 4 096 octets supplémentaires par sortie. Une seule écriture `WRITE_NON_BLOCKING` est tentée par appel non vide. Si le reliquat **après** écriture dépasse encore 2 048 trames, seules les paires les plus anciennes en excès sont retirées. Au quatrième appel du témoin, si la sortie reste entièrement bloquée, le rejet est donc de 143 trames. Le lecteur ne boucle pas en attendant de la place. La file n’alloue rien par soumission normale.

## Focus, pause et fin de piste

La [gestion Android du focus](https://developer.android.com/media/optimize/audio-focus) reste active. Un refus initial interdit la lecture, même si un rappel isolé de gain arrive ensuite. Une perte transitoire suspend la piste, vide son tampon et efface le reliquat local. Un gain ultérieur peut rétablir les soumissions de cette même session. Après `suspend()`, même un gain tardif ne peut plus les rétablir.

Un retour négatif ou une exception de sortie détache la piste. La simulation peut continuer en silence. Le nettoyage est envoyé au gestionnaire principal. Si celui-ci refuse la tâche, le lecteur l’exécute immédiatement. La piste retirée ne peut être retirée une seconde fois par `close()`. L’[abandon du focus](https://developer.android.com/reference/android/media/AudioManager#abandonAudioFocusRequest(android.media.AudioFocusRequest)) emploie la demande qui a été accordée et intervient même si la libération de la piste échoue. Le refus de l’abandon est signalé, sans nouvelle demande automatique. Le changement ne crée ni fil, ni temporisation, ni reprise audio forcée. Le mode non bloquant concerne l’écriture. Il ne garantit pas une borne sur les appels Android de cycle de vie.

Chaque retrait de piste produit une ligne agrégée, sans donnée audio ni identifiant. Les compteurs cumulés de la file sont sur 64 bits.

| Mesure | Interprétation |
| --- | --- |
| `writes`, `partial`, `zero` | Tentatives, transferts positifs incomplets, retours nuls. Une écriture partielle peut être normale. |
| `offered`, `accepted` | Trames soumises à une sortie autorisée et acceptées par Android. Les blocs ignorés faute de focus ne sont pas inclus. Accepter une trame ne prouve pas sa diffusion physique. |
| `peak`, `remaining` | Maximum du reliquat local conservé et reliquat juste avant le nettoyage final. Les pauses ou erreurs peuvent déjà avoir vidé la file. |
| `dropped`, `cleared` | Rejets par dépassement et trames locales effacées sur pause, erreur ou clôture. À la fin, `offered = accepted + dropped + cleared`. `remaining` est déjà inclus dans `cleared`. Le contenu d’un tampon Android vidé n’est pas compté deux fois. |
| `underruns` | [Nombre de sous-alimentations côté application](https://developer.android.com/reference/android/media/AudioTrack#getUnderrunCount()) communiqué par la piste. Il ne donne ni leur durée ni une mesure acoustique. |
| `capacity`, `size`, `threshold` | Capacité, taille effective et [seuil de démarrage](https://developer.android.com/reference/android/media/AudioTrack#getStartThresholdInFrames()) en trames. Seuil accessible à partir de l’API 31. Une valeur indisponible est notée `-1`. |

## Témoins reproductibles

Le [test Java autonome](../../tools/android/tests/PlayerAudioCheck.java) utilise la file de production. Il injecte des paires numérotées, compare leur ordre et vérifie la conservation à chaque transition. Les cas couvrent le retour de place, la saturation persistante, 20 000 écritures mêlant disponibilités et pauses, les retours négatifs et mal formés, les exceptions et les tailles invalides. Avec un JDK 17 accessible depuis le terminal, lancer à la racine du dépôt.

```powershell
$sources = @(
    'apps/android-player/src/PlayerPcmQueue.java'
    'tools/android/tests/PlayerAudioCheck.java'
)
javac --release 8 -encoding UTF-8 -Xlint:all -Werror -d target/audio-check @sources
java -cp target/audio-check org.skyfoundation.player.PlayerAudioCheck
```

Le test finit par `PASS`, avec zéro perte lors de la reprise, 143 trames d’excès en saturation, 20 000 écritures mixtes et deux journées simulées. Les classes de production ont aussi été compilées isolément avec les interfaces de l’API Android 36 et `core-lambda-stubs.jar`, `-source 8 -target 8 -Xlint:all -Werror`.

Un contrôle local complémentaire compile la classe Android réelle face à des doublures sans sortie système. Il reproduit la perte avant correction et le transfert complet après correction. Il vérifie une acceptation initiale de 100 trames sur 547, le retour du focus, son refus, la pause, le gain tardif, une panne terminale et la clôture avant exécution du nettoyage différé. Sept scénarios de panne ont conservé une seule libération de la piste et un seul abandon par demande accordée, y compris si les métriques et la libération remontent une exception. Ces doublures ne valident pas le service audio de l’appareil.

## Durée simulée et points à mesurer

Le test public échantillonne l’horloge à 60 puis 120 Hz sur 24 heures par cadence. Seules les étapes invitées échues alimentent la file. La piste fictive démarre après 2 048 trames et consomme ensuite exactement 32 768 trames par seconde. Elle ne modélise aucun périphérique réel. Les deux cadences terminent **sans rejet ni sous-alimentation simulée**. Les totaux théoriques ci-dessous prennent les étapes entières échues à partir de zéro, sans avance initiale.

| Temps actif | Étapes invitées | Trames stéréo produites | Excès de temps si 60 étapes invitées par seconde étaient imposées |
| --- | ---: | ---: | ---: |
| 1 min | 3 589 | 1 965 770 | 174,4 ms |
| 30 min | 107 686 | 58 981 864 | 5,232 s |
| 24 h | 5 168 974 | 2 831 154 711 | 251,146 s |

Les fractions de fin d’intervalle sont inférieures à une étape invitée plus une trame audio. Les horloges physiques peuvent néanmoins diverger. La [documentation Android sur la latence](https://developer.android.com/ndk/guides/audio/audio-latency) signale que l’horloge audio peut différer de l’horloge monotone. Un modèle indépendant de compteurs a donc exploré des hypothèses défavorables. Les valeurs suivantes sont **illustratives**, sans mesure sur Thor.

- En soumission directe aux échéances invitées, le premier remplissage de 2 048 trames demande quatre blocs, soit 50,15 ms du premier au quatrième, hors chemin physique. Avec 4 096 trames, le même modèle demande huit blocs et 117,01 ms.
- Pour une consommation plus rapide de 50 parties par million, le premier manque survient vers 16 min 42 s. Pour une consommation plus lente de 50 parties par million, l’ancienne logique supprimait environ 45,8 ms d’un coup dès 13 min 49 s. La logique corrigée commence à écarter une trame à la fois vers 19 min 23 s, soit 1 043 trames cumulées à 30 minutes. Elle ne corrige pas une dérive durable.
- Avec un retard supplémentaire toutes les 300 échéances pendant une minute et un rattrapage borné à quatre étapes, 35 ms ne vident pas la piste fictive. À 48 ms, les onze retards provoquent chacun un manque. Le modèle autorise le rattrapage instantané des étapes dues. Il ne prédit pas le coût de calcul du moteur.

Sur appareil, relever pour une même route les compteurs à 60 et 120 Hz, puis après interruption et reprise, sans changer le volume. Chercher une augmentation des rejets, des manques ou du retard sous charge. L’absence de rejet ne suffit pas à établir la latence. Pour une mesure de dérive ultérieure, comparer des horodatages audio valides à l’horloge monotone. Si la [tête de lecture](https://developer.android.com/reference/android/media/AudioTrack#getPlaybackHeadPosition()) sert de repli, traiter sa valeur comme non signée et repartir après vidage. À 32 768 Hz, le bit de signe change après 18 h 12 min 16 s. Une correction de fréquence ne serait à étudier qu’après confirmation d’un écart durable sur le matériel.
