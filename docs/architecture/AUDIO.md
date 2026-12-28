# Audio logique et sortie à faible latence

Les [quatre sélections approuvées](../experiments/M00-options-paint.md) incluent le choix du profil audio. Le rendu utilise la première police reçue pendant la session, avec une police de repli quand elle manque. La comparaison sur PC couvre les aides des trois profils.

Le [contrôle de focus Android](../experiments/M06-focus.md) distingue interruption transitoire, perte définitive et changement de périphérique. Une perte transitoire vide la piste et la file. Seule la demande active accepte le retour du focus. Une perte définitive rend la demande inutilisable. Une nouvelle session explicite peut ensuite ouvrir une autre sortie.

Après déconnexion de la piste, la simulation continue. Le lecteur tente une seule reconstruction au débit initial, hors du fil de jeu et sans nouvelle demande de focus. Une fermeture ou une perte définitive pendant la construction empêche la publication de la piste. Une deuxième déconnexion laisse cette session silencieuse. Les notifications provenant d’une ancienne piste sont écartées.

Les [tests des options Android](../experiments/M00-options-host.md) vérifient que le profil temporaire survit à la perte de focus sans être appliqué. Un bouton en arrière-plan ou un ancien contact après déplacement du menu ne doit jamais changer le réglage mémorisé.

Le [suivi des pertes de sortie Windows](../experiments/M03-route.md) sépare les paquets par génération. En cas d’indisponibilité, la simulation poursuit son chemin. Une réouverture ne republie aucun lot abandonné. La qualification des rappels Android reste distincte.

Le [banc AAudio silencieux](../experiments/M01-native-audio.md) ouvre uniquement une sortie. Une génération retirée ne peut plus être alimentée. Une erreur du pilote clôt le flux côté contrôle. Le test Windows emploie des tampons en mémoire et ne mesure aucune latence Android.

Le [contrôle sur une seconde entière](../experiments/M00-profiles.md) vérifie le dernier bloc partiel et le cumul exact pour les trois profils. La fréquence mesurée ici est celle du mélangeur. L’ouverture et les délais du périphérique relèvent d’un contrôle distinct.

**Architecture proposée.** La simulation possède les horloges, les canaux et les effets audio qui peuvent influer sur l’exécution. La sortie de l’appareil reçoit des échantillons datés. Elle peut être absente, changer de format ou prendre du retard sans modifier un seul événement du jeu.

**État vérifié.** [EXP-0005](../experiments/EXP-0005-time.md) borne un nombre d’échantillons fictifs. Cette expérience ne lit pas de contenu sonore, ne crée aucun flux et ne mesure aucune latence audio. Les [lectures de CPAL, AAudio et Oboe](../research/ANDROID.md) et les [calculs de débit](../research/FAST_FORWARD.md) motivent le contrat suivant. La fidélité de la source, la stabilité de la sortie et les gains du mode basse latence restent à établir.

## Choisir le rendu du lecteur

Le [mélangeur](../../crates/sky-nds/src/sound.rs) propose Original (32 768 Hz), **Enhanced** par défaut (48 000 Hz) et Enhanced+ (48 000 Hz, stéréo élargie et aigus adoucis). Sur Thor, presser L3 et R3 ensemble, choisir le profil puis valider avec A. Le lecteur recrée la sortie à la reprise sans rouvrir la partie. B annule. Voir le [menu](../experiments/EXP-0081-options.md). Voir les [mesures et limites](../experiments/EXP-0076-audio.md).

Sur la Thor autorisée, une fois la [variante Preview](../experiments/M06-preview.md) installée, vérifier le numéro de série et l’accueil libre et éveillé. Choisir un seul profil. Le point d’entrée public [ImportActivity](../../apps/android-player/src/ImportActivity.java) transmet le choix au lecteur après contrôle de la cartouche. La validation dans le menu remplace ce choix. Ne pas lancer ces commandes pendant une session.

```powershell
$profil = 'original' # ou 'enhanced' ou 'enhanced+'
adb -s $serial shell am start -n org.skyfoundation.player.preview/org.skyfoundation.player.ImportActivity --es audio_profile $profil
```

Sur Windows, définir par exemple `$env:SKY_AUDIO_PROFILE = 'enhanced+'` avant la commande habituelle de `sky-run`. Les trois noms sont identiques. Cet outil mesure les échantillons sans les envoyer au haut-parleur. Utiliser Original pour comparer les anciennes empreintes audio.

## Trois propriétaires et un seul sens de circulation

`AudioBlockV1` désigne ici un contrat à expérimenter. Les noms de cette page ne présupposent pas de nouvelles crates.

| Propriétaire | Données et droits | Limite |
|---|---|---|
| [Exécution](GAME_EXECUTION.md) et [simulation](SIMULATION.md) | Conserver compteurs entiers, état des canaux, mémoire et échéances. Exécuter tous les effets observables par le programme, notamment les lectures et écritures de capture audio interne. Publier des blocs datés par cycle et numéro de trame audio. | Aucune consultation de l’horloge du haut-parleur. Couper le son ne supprime pas les effets internes. Le microphone de l’appareil reste hors du chemin de lecture. |
| Adaptateur audio Rust | Recevoir le format de la source et le format réellement ouvert. Convertir en lots préalloués, régler le gain de sortie, rééchantillonner et remplir une file circulaire. | Un producteur, un consommateur, aucune référence à une ressource mutable du jeu. L’adaptateur ne lit pas directement une ROM ou un mod. Les [ressources](RESOURCES.md) sont décodées et validées en amont. |
| Service de [plateforme](PLATFORM.md) | Un thread de contrôle possède le flux et traite focus, routage, reprise et erreurs. Le rappel temps réel emprunte le tampon de sortie pour la durée de l’appel. | Le rappel n’ouvre ni ne ferme le flux. Aucune allocation, attente bloquante, journalisation, conversion lourde, lecture disque ou invocation JNI dans notre rappel. Le chemin interne du fournisseur reste à mesurer. |

Chaque bloc décrit génération, premier cycle source, cadence rationnelle, format, disposition des canaux, nombre de trames valides et tranche possédée. Une trame audio regroupe un échantillon de chaque canal. Valider le produit trames × canaux × octets et le plafond du bloc. Ne pas arrondir à un nombre fixe de trames audio par image vidéo. Conserver la phase de conversion entre deux lots et la vérifier sur les [vecteurs horaires](../research/FAST_FORWARD.md).

## Ouvrir puis éprouver la sortie

1. **Négocier.** Sur Windows et Android, commencer par une sonde CPAL. Sous Android, vérifier le contexte JNI, l’option `realtime` et la fréquence native selon l’[audit](../research/ANDROID.md). Observer format, partage, usage, cadence et tailles des rappels obtenus. Marquer « inconnu » tout attribut inaccessible. Comparer à AAudio via ndk ou à Oboe lorsque la latence, le routage ou les informations disponibles l’exigent. Le cœur n’importe aucun de ces fournisseurs.
2. **Dimensionner.** Partir de la taille de rafale observée. Le [guide Android](https://developer.android.com/games/sdk/oboe/low-latency-audio) suggère deux rafales pour le tampon du périphérique. Mesurer séparément notre file, le délai de conversion, le tampon du système et le délai jusqu’au transducteur. À 48 kHz, une rafale hypothétique de 192 trames donne 4 ms de temps de traitement. Un rappel de taille différente modifie cette échéance. Une file supplémentaire de 480 trames ajouterait déjà jusqu’à 10 ms.
3. **Amorcer.** Remplir jusqu’au seuil mesuré, demander la lecture après accord du focus et appliquer une rampe de gain. Conserver le volume maître de l’application indépendant du volume système. N’ajouter des gains séparés que pour des sources identifiées et isolables. Vérifier absence d’écrêtage, polarité et canaux à gain neutre.
4. **Consommer.** Lire exactement le nombre demandé, éventuellement sur plusieurs blocs. En manque, terminer le tampon en silence avec transition courte, compter les trames manquantes et prévenir le contrôleur. En saturation, ne jamais réécrire une tranche en cours de lecture. Signaler une discontinuité de sortie et réamorcer à partir du temps courant. Les compteurs de la simulation restent intacts.
5. **Corriger la dérive.** Observer le remplissage et, si disponibles, les positions de présentation audio. Corriger progressivement le rapport de conversion dans des bornes mesurées à ×1. Si la dérive excède ces bornes, diagnostiquer la cadence, le routage ou la charge. Une correction brutale doit être comptée. Ne jamais accélérer le monde pour satisfaire le tampon.

## Transitions et priorités

Une génération identifie le format et la chronologie de sortie. L’adaptateur publie une nouvelle génération sur changement de périphérique, de vitesse ou de session. Le consommateur ignore les anciennes données. Rendre un tampon à son propriétaire seulement après acquittement de sa dernière lecture.

| Événement | Action du contrôleur | Reprise |
|---|---|---|
| Refus ou délai du [focus Android](https://developer.android.com/media/optimize/audio-focus) | Rester silencieux. Enregistrer le résultat de la demande d’usage jeu. | Démarrer seulement si le focus est obtenu, l’application est active et l’intention de lecture reste valable. |
| Perte transitoire, demande d’atténuation | Suspendre la sortie ou atténuer avec rampe selon la demande. Éviter la double atténuation par le système et le jeu. | Rétablir le gain sur accord, en respectant une pause décidée entre-temps. |
| Perte durable, veille ou fin de partie | Arrêter le flux, invalider la file et libérer le focus. La plateforme décide indépendamment de la pause logique. | Nouvelle demande de lecture au premier plan. Aucune restitution des sons de la veille. |
| Débranchement, changement Bluetooth ou [sortie vers haut-parleur](https://developer.android.com/media/platform/output) | Couper la sortie à la notification, empêcher une reprise forte involontaire. Sur erreur [AAudio](https://developer.android.com/ndk/guides/audio/aaudio/aaudio), signaler la déconnexion au thread de contrôle. | Fermer hors rappel après synchronisation, renégocier, réamorcer. En cas d’échec persistant, rester silencieux avec diagnostic et possibilité de réessai. |
| [Accélération](../features/FAST_FORWARD.md) | À faible facteur, comparer son accéléré et conservation de hauteur. L’atténuation seule ne résout pas la saturation. Au-delà du débit validé, passer au silence. | Dès ×1, arrêter l’ancien traitement de durée, vider seulement la sortie obsolète, réamorcer et mesurer le premier son correct. |

## Validation avant activation

- Vérifier les événements et les échantillons avant conversion par comparaison locale à une référence autorisée. Une sortie muette ou un périphérique à 44,1 ou 48 kHz doit conserver le même état logique et les mêmes [relectures](REPLAYS.md).
- Sur un signal synthétique non musical, injecter impulsions et silences, alterner taille des rappels, pause, saturation, coupures, changement de route et bascules rapides ×1/×8. Vérifier ordre des canaux, absence d’ancien bloc audible, nombre de ruptures, durée de la rampe et premier échantillon valide.
- Publier par périphérique la distribution des durées du rappel, remplissages extrêmes, compteurs de rupture du système et de l’application, mémoire, dérive et délai commande → signal acoustique par référence externe. Un horodatage de logiciel seul ne mesure pas ce dernier délai. Répéter en charge avec les deux sorties vidéo actives.

---

## TLDR

- La logique audio continue même lorsque le son est coupé. Seule la sortie peut perdre une donnée devenue trop ancienne.
- CPAL est le premier candidat à mesurer. Un flux AAudio direct servira de comparaison si les réglages effectifs restent opaques.
- La fondation vérifie une file simulée. La fidélité et la latence audible demandent encore un essai sonore.
