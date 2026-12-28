# AUDIO-004 · Focus et changement de sortie sous Android simulé

**Contrôle préalable sur PC · 28 décembre 2026.** Les 15 essais passent dans cinq processus JVM successifs. Le [banc de focus](../../tools/android/tests/AudioFocusCheck.java) appelle le [gestionnaire de sortie du lecteur](../../apps/android-player/src/PlayerAudio.java) et sa [file stéréo](../../apps/android-player/src/PlayerPcmQueue.java). Les pistes, le gestionnaire audio et les changements de sortie sont simulés par Robolectric API 35. Tous les échantillons sont nuls. Aucun appareil, son audible, réglage système, fichier de jeu, appel JNI ou lancement d’activité.

## Contre-exemples reproduits

| Événement | Avant correction | Après correction |
|---|---|---|
| Perte définitive suivie d’un ancien gain | Une seconde écriture atteignait la piste | L’ancienne piste ne reçoit aucune nouvelle écriture |
| Haut-parleur vers casque avec transfert partiel | 48 valeurs proposées au lieu des 10 fraîches, soit 19 paires périmées en plus | Les 19 paires expirent. Seules les cinq nouvelles paires sont proposées |
| Piste déconnectée après un transfert partiel | Aucun remplacement dans la fenêtre d’essai | Une piste de même fréquence reprend sans nouvelle demande de focus. Une deuxième panne désactive la sortie |

Une barrière bloque la construction de la piste de secours juste avant sa publication. Le test provoque séparément une fermeture et une perte définitive, puis relâche la barrière. La piste candidate est libérée une seule fois sans recevoir de données. Le test vérifie aussi le refus d’ouverture, le refus de focus, l’indisponibilité du remplacement, une exception pendant la pause et la libération différée d’une génération après ouverture de la suivante.

## Transitions et mesures

- Les trois profils utilisent deux canaux PCM 16 bits, à 32 768 ou 48 000 Hz. Une interruption transitoire et une demande de réduction de volume suspendent la sortie et écartent chacune 14 paires en attente. Le premier envoi après gain contient exactement les nouvelles données. Toute tentative de régler ou d’ajuster le volume du flux système fait échouer le test.
- En vingt réactivations, les demandes et abandons de focus s’équilibrent, 40 de chaque. Un ancien rappel ne peut pas réveiller la sortie suspendue ou fermée. Cinq notifications identiques de routage conservent le reliquat. Un ancien rappel de route ne purge pas la piste de secours.
- Vingt interruptions alternant casque et haut-parleur virtuels donnent 40 écritures, un pic de 548 paires, 10 960 purgées, 10 940 acceptées et aucun débordement. Une réponse partielle suivie d’un refus temporaire vérifie le journal final en paires, y compris les 34 restantes avant purge. Les compteurs de pilote imposés par la sonde sont retrouvés ou annoncés indisponibles avec `-1` si leur lecture échoue.
- Sur 60 secondes nominales, les 3 589 étapes complètes de 560 190 cycles à 33 513 982 Hz produisent 2 879 545 paires à 48 kHz. Les 3 589 soumissions non bloquantes comprennent 40 réponses partielles et 39 nulles. Pic de 1 405 paires sur 2 048. La file termine vide, sans perte. Les fractions de l’étape suivante ne sont pas exécutées.

Windows x64, JDK 17.0.21, Robolectric 4.16 et JUnit 4.13.2. Les cinq P99 du temps écoulé par soumission valent 61,4, 63,6, 63,8, 61,9 et 61,4 µs. Médiane 61,9 µs. Le chronomètre hôte reste distinct du temps Android simulé. Il inclut les contrôles de silence et la piste fictive. Le lot complet coûte 46,875 ms CPU en médiane sur le fil de test, avec une granularité de 15,625 ms. Ces valeurs ne mesurent ni un rappel natif ni une latence acoustique.

## Reproduction et limites

```powershell
pwsh -NoProfile -File tools/android/tests/audio-focus.ps1 -Repeat 5
```

Le [lanceur](../../tools/android/tests/audio-focus.ps1) réutilise le cache hors ligne de [la préparation JVM](../../tools/android/tests/import-flow.ps1) et place ses classes sous `target/audio-focus`. Le SDK 36 sert à la compilation. L’avertissement de Robolectric sur Java 21 pour simuler l’API 36 ne concerne pas les essais explicitement fixés à 35.

La conservation de la partie, le routage physique, les sous-alimentations mesurées par le pilote, le volume réellement entendu, l’absence de craquement et la veille de la Thor restent à contrôler sur appareil. Les essais PC ne clôturent pas AUDIO-004.
