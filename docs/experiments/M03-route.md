# AUDIO-003 · Reprise de la sortie Windows

**VERIFIED · Banc Windows x86-64, Rust 1.100.1, 28 décembre 2026.** La perte de sortie simulée ne modifie aucun des états invités suivis sur le menu européen. La vérification emploie exclusivement un périphérique fictif, sans écoute ni enregistrement. **AUDIO-003 reste ouverte.** L'essai physique d'[AUDIO-002](M01-native-audio.md) et les contrôles de route Android restent à effectuer.

## Propriété et décisions

La [première file Windows](M03-windows-audio.md) restait silencieuse après échec d'ouverture, d'écriture ou de purge. Désormais, le [fil de sortie](../../apps/desktop-player/src/audio/route.rs) possède seul le périphérique et les paquets WinMM. La simulation continue de produire les échantillons, que le périphérique soit présent ou absent. Le fil de simulation ne bloque pas sur l'ouverture et ne reçoit aucun rappel du pilote.

- Deux lots au maximum attendent dans le canal. Chaque lot contient au plus 1 024 paires stéréo signées sur 16 bits. Le producteur abandonne le reste de sa soumission si le canal est plein. La [file du pilote](../../apps/desktop-player/src/audio.rs) conserve ses quatre tampons stables. Un lot en cours de traitement est distinct de ces deux files.
- La perte de focus change la génération, invalide les lots antérieurs et demande une purge au fil propriétaire. Celui-ci vérifie de nouveau la génération et l'âge du lot après l'ouverture et après la préparation, avant écriture. Un lot de plus de 34 ms est périmé. Une écriture déjà engagée relève du pilote jusqu'au retour du tampon.
- Un refus de préparation ou d'écriture retire la sortie défaillante. Une file continûment occupée pendant 250 ms suit le même chemin. Une ouverture refusée ou un retrait réussi autorise une nouvelle tentative au prochain lot frais après une seconde. Aucun lot refusé n'est conservé pour la reprise.
- Seule la [libération réussie](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutunprepareheader) rend le tampon modifiable. Si une libération reste incertaine après [purge](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutreset) ou si la [fermeture](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutclose) échoue, l'instance reste muette. Aucun nouveau périphérique ne s'ajoute à celui dont la propriété est incertaine. Les allocations encore détenues par le pilote restent vivantes, au plus quatre pour cette instance.
- À la fermeture du lecteur, l'attente de fin du fil est limitée à 100 ms. Si un pilote reste bloqué, le fil conserve ses objets et aucune autre tâche ne les libère à sa place.

Ces seuils sont des choix de l'adaptateur Windows. Ils ne décrivent ni les délais matériels ni une politique Android.

## Vérification synthétique

Les [tests de sortie](../../apps/desktop-player/src/audio/route/tests.rs) utilisent des marqueurs numériques. Un essai lance le vrai fil de sortie avec un faux périphérique dont l'ouverture est suspendue. La saturation du canal ne bloque pas le producteur. Une purge pendant cette ouverture empêche toute remise en file des anciens marqueurs. Le premier marqueur reçu appartient à la nouvelle génération.

Le temps simulé couvre la limite de fraîcheur et son dépassement d'une nanoseconde, l'expiration pendant la préparation, la réouverture après absence et erreur d'écriture, la saturation continue et la fermeture refusée. Sur 2 001 soumissions milliseconde par milliseconde, seules trois tentatives d'ouverture ont lieu. Les [tests de paquets](../../apps/desktop-player/src/audio/tests.rs) continuent de contrôler les deux fréquences, les bornes, les refus et les purges répétées.

## Parcours privé

Le [banc de menu](../../apps/desktop-player/src/audio/route/tests/menu.rs) reprend les commandes de [GAME-001](M03-game.md) trois fois sans slot. Il conduit directement la même logique de sortie avec une horloge injectée issue du nombre de cycles invités. Ce choix isole les délais fictifs de la vitesse variable du PC. Les trois parcours de 3 690 pas produisent chacun 2 960 580 paires stéréo à 48 000 Hz. Pour chaque pas, les empreintes des échantillons dans l'ordre, des registres, des appels de service, des interruptions, des lectures de cartouche et des compteurs concordent avec le parcours muet.

| Parcours | Lots acceptés | Paires écartées | Tampons préparés simultanément au maximum |
|---|---:|---:|---:|
| Sans sortie | 0 | Toutes, volontairement | 0 |
| Route saine simulée | 3 690 | 0 | 4 |
| Perte et retour simulés | 3 510 | 144 418 | 4 |

L'écriture échoue à la trame 1 302. Aucune sortie n'est disponible à la nouvelle tentative de la trame 1 362. Le retour a lieu à 1 422, après 120 pas, soit 2,006 s simulées. La purge échoue à 1 600. La sortie est libérée puis rétablie à 1 660, après 60 pas, soit 1,003 s simulée. La vérification compare les échantillons de chaque lot accepté à ceux du pas courant. Aucun rattrapage des 180 lots perdus.

Sur le dernier passage release, la préparation du lot et son traitement direct par la sortie fictive ont pris 2,8 µs en médiane et 4,6 µs au P95 sur route saine. Le parcours interrompu, lots écartés inclus, donne 2,0 µs en médiane et 3,9 µs au P95. Les maxima atteignent respectivement 51,4 µs et 784,2 µs. Ces mesures excluent le canal interfil, le pilote et le mélange invité.

**Limites.** La sortie [WinMM sans rappel](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutopen) n'a pas été ouverte pour cet essai. Les compteurs de lots ne mesurent ni les ruptures physiques, ni la latence audible, ni les rappels Android. Les quatre tampons préparés ne donnent pas la profondeur de lecture réelle. Aucun enregistrement ou fichier audio n'est écrit.

## Rejouer

Les tests synthétiques passent en debug et release. Le contrôle privé est facultatif et utilise l'image, l'empreinte et le fichier de commandes autorisés.

```powershell
cargo test --locked --offline --lib -p sky-desktop audio::
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_INPUTS = $commands
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --release --locked --offline --lib -p sky-desktop audio:: -- --include-ignored --test-threads=1 --nocapture
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Audio route check failed' }
```

---

## TLDR

- La perte simulée laisse la progression et les échantillons invités inchangés.
- La reprise ne rejoue pas les lots perdus. L'écoute réelle et le contrôle Android restent ouverts.
