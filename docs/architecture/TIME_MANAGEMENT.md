# Temps demandé, temps exécuté et présentation

Les [passages sans rendu et à deux cadences](../experiments/M02-parity.md) se terminent tous au même cycle invité, malgré des nombres d’échéances hôte différents. La première image non uniforme arrive après l’activation des sorties.

**Contrat proposé · [ADR-0004](../decisions/ADR-0004-time.md).** L’horloge de l’hôte indique combien de temps le jeu pourrait avancer. La [simulation](SIMULATION.md) rend compte du temps qu’elle a effectivement parcouru. Une image présentée, une lecture de registre et une instruction exécutée ne sont pas des unités de temps interchangeables.

**M01.** Le [balayage du moteur](../experiments/EXP-0047-display-time.md) suit les cycles invités même sans rendu. Le maintien pendant un nombre de lectures décrit plus bas reste propre à la sonde d’entrée. Les [écarts de minuterie](../experiments/EXP-0030-bus.md) limitent la précision du modèle.

## Horloge existante

**VERIFIED.** [`sky_core::clock`](../../crates/sky-core/src/clock.rs) contient `Clock`, `Speed` et `Presentation`. [EXP-0005](../experiments/EXP-0005-time.md) valide le calcul en nombres entiers sur des transitions fictives. Un appel de `due(elapsed, speed, limit)` crédite les durées actives et retire immédiatement le coût des trames nominales rendues à l’appelant. `pending()` compte les trames entières qui restent après ce retrait. Ni l’une ni l’autre fonction n’observe l’exécution du programme.

| Propriété vérifiée | Conséquence |
|---|---|
| `BUS_HZ = 33 513 982`, `FRAME_CYCLES = 2 130 × 263`. | Le rythme utilisé est proche de 59,8261 Hz. Le laboratoire compte des intervalles de 560 190 cycles de bus. |
| Multiplicateurs exprimés en demi-unités 2, 3, 4, 6, 8 et 16. | Les changements de vitesse n’appliquent aucune nouvelle valeur aux fractions déjà acquises. |
| `due` conserve la fraction, plafonne le résultat et emploie une addition saturante sur `u128`. | Un appel avec durée nulle peut traiter de la dette. Une saturation extrême n’est pas signalée par cette API. |
| `pause(true)` interrompt l’acquisition et la restitution. | Le propriétaire doit rétablir son point de départ temporel à la reprise. La dette existante reste intacte. |
| Une `Presentation` par sortie, fréquence entière de 1 à 480 Hz. | Le détachement réinitialise la phase de cette sortie. Le nombre d’occasions de présentation ne mesure pas les images réellement affichées. |

**Limite.** Une fois qu’une trame a été accordée, `Clock` ne sait pas si le moteur ne l’a parcourue qu’à moitié, si une interruption l’a arrêtée ou si la vidéo a changé de durée. Brancher directement cette API sur un exécuteur à sorties partielles ferait disparaître du crédit. Ne jamais comptabiliser les mêmes durées à la fois dans cette horloge nominale et dans une nouvelle horloge d’exécution.

## Pourquoi le démarrage requiert une horloge vidéo

**VERIFIED · [EXP-0015](../experiments/EXP-0015-entry.md).** La [sonde d’entrée](../../experiments/entry-probe/src/main.rs) teste les 263 positions initiales possibles de `VCOUNT`, le registre du numéro de ligne vidéo. Elle maintient une valeur pendant 1, 3 ou 11 lectures puis avance d’une ligne. Les 789 parcours européens atteignent la première demande de lecture de `CP15 c1`, registre de contrôle du processeur. La [machine restreinte](../../experiments/entry-probe/src/machine.rs) s’arrête avant d’exécuter cette instruction. Une valeur constamment égale à 1 atteint la limite de sécurité. Zéro constant permet de franchir cette attente précise.

Pour vérifier les compteurs sans exécuter le programme, soit `s` la ligne initiale, `h` la durée en lectures et `d = (263 − s) mod 263`. Le protocole attend `1 + d × h` lectures et `6 + 3 × d × h` instructions terminées. L’énumération indépendante des positions donne des maxima de 792, 2 364 et 8 652 instructions. **Aucune durée physique ne se déduit de ces nombres.** La cadence de lecture du registre a été imposée pour l’essai. Elle ne sert pas d’oscillateur dans le moteur proposé.

**DOCUMENTED.** [GBATEK, DS Video Stuff](https://problemkaputt.de/gbatek.htm#dsvideostuff) décrit 355 points de six cycles par ligne, 263 lignes nominales dont 192 visibles et un compteur modifiable. [Les temps d’accès](https://problemkaputt.de/gbatek.htm#dsmemorytimings) dépendent des composants. **VERIFIED · lecture externe.** [melonDS enregistre séparément le compteur vidéo et le nombre de lignes parcourues](https://github.com/melonDS-emu/melonDS/blob/068ef39083b4983819ee4ee25c748ff4be59f049/src/GPU.cpp#L1174-L1249). La [recherche sur les cadences](../research/FAST_FORWARD.md) présente les variantes et la portée de cette comparaison. Ces observations ne démontrent pas que le jeu écrit lui-même dans `VCOUNT` au démarrage.

**INFERRED.** Les lectures consultent la ligne à l’instant simulé de leur accès. Le calendrier vidéo progresse même sans écran, pendant une attente active ou lorsque l’affichage intermédiaire est omis. Ne pas incrémenter une ligne à chaque lecture ni forcer le retour de zéro. Une optimisation de boucle d’attente doit prouver l’absence d’autre effet observable et s’arrêter à la première échéance pertinente.

## Domaines temporels

| Domaine | Autorité proposée | Ne doit pas dépendre de |
|---|---|---|
| Durées réelles actives | Horloge monotone de la [plateforme](PLATFORM.md), intervalles de premier plan explicitement bornés par les transitions. | Fréquence de rafraîchissement, heure civile ou multiplicateur précédent appliqué après bascule. |
| Temps invité | Position commune de la machine, processeurs, bus et périphériques. Les instructions et attentes expliquent l’avancement. | Nombre de réveils, somme des cycles des deux processeurs ou nombre d’images envoyées. |
| Vidéo invitée | Lignes, transitions de registres, interruptions et captures commandées par le calendrier invité. | Cadence des dalles physiques. |
| Présentation et UI moderne | Échéances propres à chaque sortie et temps réel des gestes, confirmations et interactions. | Nombre de tours exécutés et dette de l’autre sortie. |
| Son | Événements audio internes en temps invité. Conversion et consommation à la cadence réelle négociée par la [sortie](AUDIO.md). | Nombre entier fixe d’échantillons par image ou remplissage imposant une nouvelle vitesse logique. |
| Heure civile | Date humaine pour l’affichage. Toute lecture civile ayant un effet logique devient une entrée explicite du [rejeu](REPLAYS.md). | Horloge monotone utilisée pour les délais. |
| Stockage | Écritures invitées ordonnées par simulation. Délais de publication, d’attente et de récupération pilotés en temps réel. | Facteur d’accélération de la partie. |

[`Instant` en Rust](https://doc.rust-lang.org/std/time/struct.Instant.html) ne fixe pas de sémantique portable pour la veille. [Android SystemClock](https://developer.android.com/reference/android/os/SystemClock) distingue notamment le temps avec ou sans sommeil profond. Garder l’unité, l’origine et le statut d’activité avec chaque mesure. Une différence d’horloges inconnues ne doit jamais alimenter le compteur de simulation.

## Comptabilité proposée en demi-cycles de bus

**HYPOTHESIS.** Une unité commune `q` vaut un demi-cycle du bus. Elle représente un pas de l’horloge interne nominale ARM9 et permet au bus et à l’ARM7 d’avancer en multiples de deux. Les temps d’attente et les autres fréquences imposent encore des règles propres. Si une source demande une fraction plus fine, conserver son reste rationnel ou versionner une nouvelle base de temps. La fréquence nominale commune est `2F` avec `F = 33 513 982`.

À vitesse finie `m/2`, séparer l’acquisition du crédit et son règlement. Les noms ci-dessous décrivent une interface à tester.

1. `accrue` ajoute `Δns × F × m` au crédit entier. Une unité `q` coûte `1 000 000 000` unités de crédit. La formule redonne le coût actuel d’une trame nominale de 1 120 380 demi-cycles. Vérifier les produits et sommes avant mise à jour. Signaler toute saturation.
2. `offer` calcule le quotient entier disponible sans le retirer. Borner la proposition par la prochaine échéance observable et le budget de travail de l’hôte. Déduire une seule échéance absolue depuis la position commune. Ne pas la réattribuer simultanément à un autre appel.
3. [`run_until`](GAME_EXECUTION.md) rend la position commune atteinte, les opérations achevées et le motif d’arrêt. Un processeur peut exécuter plusieurs instructions pendant que l’autre attend. Compter une seule fois la durée de l’intervalle commun. Avancer sans instruction est légitime si la machine attend réellement et que tous les effets intermédiaires sont traités.
4. `settle` retire seulement `(fin − début) × 1 000 000 000`. Exiger une position monotone et au plus égale à la limite annoncée. Conserver le crédit non utilisé et la fraction. Un même retour ne peut être acquitté deux fois. Une faute après effet conserve la progression connue et bloque la continuation non qualifiée.

Une opération plus longue que le crédit disponible demande soit une exécution partielle définie, soit l’attente du crédit minimal nécessaire. Lorsqu’un événement peut intervenir en cours d’opération, il faut savoir le traiter à son instant exact. Attendre la fin du bloc pour l’annoncer change l’ordre des effets. [EXP-0011](../experiments/EXP-0011-boundaries.md) illustre la distinction entre demande et prise d’interruption dans un modèle réduit.

### Vecteurs de réfutation

| Cas de test | Résultat requis par le nouveau contrat |
|---|---|
| Offre de 1 000 unités `q`, interruption après 350 | Reste de 650 unités entières, fraction inchangée. Un appel sans durée ajoutée peut en consommer une partie. |
| Les deux processeurs atteignent la même position à 2 000 unités du départ | Débiter 2 000 unités en tout. Le nombre d’instructions de chaque processeur reste une mesure séparée. |
| Trames fictives de 262 puis 264 lignes de durée normale | Respectivement 558 060 et 562 320 cycles de bus. Leur somme égale deux trames nominales. Le coût de la première ne peut pas être remplacé par la moyenne. |
| Une seconde à ×8, dix trames rendues puis pause | L’horloge actuelle laisse 468 trames entières en dette. La pause n’ajoute rien. Le reliquat conserve sa valeur à ×1. |
| Découpage d’un même intervalle actif en plusieurs réveils | Même crédit total et même reste, y compris à ×1,5. Vérifier les [vecteurs d’une heure](../experiments/EXP-0005-time.md) puis les alternances de vitesse. |
| Aucune progression et aucune attente justifiée | Diagnostic d’ordonnancement. Ne pas boucler en continu ni inventer du temps. |

### Contrôle arithmétique des sorties partielles

**VERIFIED · calcul indépendant du moteur, 27 décembre 2026.** Deux calculs en entiers de précision arbitraire donnent les mêmes résultats sur sept séries de 1 000 offres. Le premier, en JavaScript, ajoute puis déduit du crédit à chaque retour. Le second, en PowerShell sous Windows, conserve le temps total demandé depuis le départ et en retranche la position totale atteinte. Ce contrôle fournit des valeurs attendues pour une future API Rust. Il n’exécute aucun processeur invité et ne mesure aucune latence.

1. Partir de zéro. Pour `i` de 0 à 999 inclus, ajouter `5 000 000 + ((71 × i) mod 13 007)` nanosecondes, soit 5 006 198 750 ns par série. Utiliser une vitesse fixe par série. Pour la dernière, parcourir les six vitesses dans l’ordre du tableau, 17 offres à chacune, puis recommencer.
2. À chaque offre, autoriser tout le crédit entier disponible en unités `q`. Simuler un retour après `plancher(offre / (1 + (i mod 3)))` unités. Maintenir le reste en crédit, sans arrondir la fraction. Relever le plus grand nombre d’unités entières encore dues **après** règlement.
3. Contrôler à chaque pas l’égalité `position × 1 000 000 000 + crédit restant = somme(Δns × F × m)`. Le dernier retour consomme toute la partie entière. La fraction finale est exprimée en milliardièmes de `q`. La dernière colonne divise le crédit cumulé par le coût nominal d’une trame avant tout débit.

| Régime | Position finale en `q` | Fraction finale | Pic restant en `q` | Trames nominales entières |
|---|---:|---:|---:|---:|
| ×1 | 335 555 309 | 591 845 000 | 336 005 | 299 |
| ×1,5 | 503 332 964 | 387 767 500 | 504 007 | 449 |
| ×2 | 671 110 619 | 183 690 000 | 672 009 | 599 |
| ×3 | 1 006 665 928 | 775 535 000 | 1 008 014 | 898 |
| ×4 | 1 342 221 238 | 367 380 000 | 1 344 018 | 1 198 |
| ×8 | 2 684 442 476 | 734 760 000 | 2 688 036 | 2 396 |
| Variable | 1 062 737 008 | 387 251 996 | 2 688 006 | 948 |

Le total à ×1 comprend 299 trames nominales entières et une fraction de trame. Déduire uniquement 299 trames à la fin masquerait une partie du temps déjà parcouru. Une comparaison doit contrôler à la fois la position, le reliquat et les retours intermédiaires.

## Changement de régime et vitesse effective

- **Bascule.** Solder l’intervalle actif écoulé jusqu’à la commande avec l’ancien facteur, puis changer le facteur et recalculer la prochaine échéance. Réveiller le contrôleur si nécessaire. Au relâchement, appliquer immédiatement la consigne ×1 et interrompre le lot accéléré à la première frontière sûre.
- **Dette importante.** Conserver la dette ancienne à sa valeur. Limiter aussi la quantité exécutée par intervalle après le retour à ×1. Un arriéré ne doit pas entretenir une accélération perceptible après le relâchement. Il peut rester en attente. L’afficher en diagnostic, abaisser les futures consignes si nécessaire et ne jamais sauter une étape pour le masquer. Politique exacte d’admission et limites de rattrapage à mesurer.
- **Sans plafond demandé.** Régime expérimental distinct. Aucun crédit fictif infini. Utiliser des fenêtres de travail bornées et rendre régulièrement le contrôle. Consommer d’abord la dette acquise, préserver les fractions, puis enregistrer directement les unités parcourues hors régulation. Recréer l’ancre temporelle en revenant au régime fini.
- **Pause.** Fermer le dernier intervalle actif, traiter les effets déjà engagés puis geler l’acquisition. À la reprise, ignorer le temps d’absence, réinitialiser les mesures glissantes et les échéances de présentation. Les délais réels de stockage suivent leur propre politique.
- **Mesure.** Pour une fenêtre active de durée positive, calculer `Δq / (2F × secondes actives)`. Inclure les attentes subies pendant une partie active. Afficher indisponible si le dénominateur est nul ou le compteur invité absent. Compter séparément débit par fenêtre, temps actif cumulé, pauses, crédit restant, travail maximal par réveil et présentations réellement effectuées. Les [commandes et critères de vitesse soutenue](../features/FAST_FORWARD.md) relèvent de la fonctionnalité.

Les références techniques de cette page ont été consultées le 27 décembre 2026.

---

## TLDR

- L’horloge en place distribue des trames nominales. Le moteur devra rendre le temps réellement parcouru, y compris lors d’une interruption.
- Le démarrage européen attend une valeur du compteur vidéo. Ce compteur doit vivre sans dépendre de l’affichage Android.
- Le retour à ×1 change immédiatement la consigne. Les étapes déjà attendues et les fractions de cycle restent comptabilisées.
