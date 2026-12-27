# EXP-0036 · Présenter à 120 Hz en conservant la vitesse nominale

**Vérifié sur Windows x86-64 et par tests unitaires sur la Thor ARM64, le 27 décembre 2026.** Sur une heure simulée à 120 Hz, le [planificateur Rust](../../crates/sky-nds/src/pacing.rs) compte 432 000 occasions d’affichage et 215 373 étapes invitées. Le total invité, les fractions restantes et la suite des commandes concordent aux autres cadences testées. Cette expérience vérifie la séparation des horloges. Elle ne mesure ni les images distinctes produites par un rendu ni les images réellement affichées sur la Thor.

## Choix et portée

- [ADR-0004](../decisions/ADR-0004-time.md), [contrat temporel](../architecture/TIME_MANAGEMENT.md) et [EXP-0005](EXP-0005-time.md) fixent la période nominale à 560 190 cycles pour 33 513 982 cycles par seconde, soit environ 59,8261 Hz. [Machine::frame](../../crates/sky-nds/src/machine.rs) parcourt aujourd’hui une période complète en cas de succès. [EXP-0030](EXP-0030-bus.md) documente les écarts internes au bus.
- L’[horloge de fondation](../../crates/sky-core/src/clock.rs) attribue et retire immédiatement des périodes, gère les multiplicateurs et cache le reliquat. La nouvelle façade du moteur à vitesse normale réserve le travail avant exécution, demande un acquittement puis expose la fraction. Elle conserve le calcul rationnel et utilise la constante `FRAME_CYCLES` du moteur. Les deux bibliothèques restent indépendantes. Une seule horloge crédite une session.
- La première version du [lecteur Android](../../apps/android-player/src/) utilisait dans `PlayerClock` une échéance entière par étape, immédiatement disponible au démarrage, avec remise à l’heure après un retard de plus de deux périodes. La boucle lisait les entrées, avançait le moteur et proposait les pixels ensemble. `PlayerInput.sample()` efface les impulsions et les appuis tactiles brefs. Le rappeler pour une image intermédiaire pourrait consommer une commande sans étape invitée.
- [Fix Your Timestep!](https://gafferongames.com/post/fix_your_timestep/) décrit le report du temps fractionnaire et le risque de rattrapage sans borne. [Godot](https://docs.godotengine.org/en/stable/tutorials/physics/interpolation/physics_interpolation_introduction.html) décrit le retard d’un pas quand on interpole les deux derniers états calculés. Le planificateur fournit seulement un coefficient entier. L’historique des pixels, le mouvement et les ruptures appartiennent au rendu.
- [Android Frame Pacing](https://developer.android.com/games/sdk/frame-pacing) décrit le retard introduit par des files de présentation saturées. La bibliothèque vise les soumissions OpenGL et Vulkan. Le lecteur examiné dessine sur un canevas matériel. Le module Rust reprend la séparation des échéances et laisse l’attente et la soumission au propriétaire de chaque sortie. Aucune nouvelle bibliothèque.

## Contrat d’exécution

Utiliser une origine monotone unique. [System.nanoTime()](https://developer.android.com/reference/java/lang/System#nanoTime()) peut avoir une origine arbitraire et une valeur signée négative. Soustraire la même origine côté hôte et vérifier le résultat avant le passage en `u64`. Un ancien échantillon ne recule jamais la dernière date acquise. Les échéances et durées d’attente sont en nanosecondes.

| Appel | Effet |
| --- | --- |
| `Pacer::new(now_ns)` | Aucun pas initial gratuit. Première étape après 16 715 114 ns. Avant le premier succès, ne pas présenter d’image non initialisée. |
| `poll(now_ns)` | Crédite l’intervalle réellement observé. `steps` réserve 0, 1 ou 2 étapes. `pending` compte toute la dette entière, réservations incluses. Un second appel avant la fin du lot ne renouvelle aucune réservation. |
| `commit()` | Acquitte un pas terminé. Renvoie faux hors réservation, sans mutation. Un seul fil règle les pas dans l’ordre. Un lot de deux ne comporte pas d’identifiants individuels. Le propriétaire doit associer exactement un acquittement à chaque succès. |
| `reserved_ns()` | Instant nominal du prochain pas réservé, dans le même référentiel que `poll`. Lire avant de l’exécuter. Sans réservation, aucune valeur. La date tient compte du rang du pas en attente, du décalage après un retard et de la durée de pause. |
| `alpha_q16()` | Poids du plus récent des deux derniers états, de 0 à 65 536. La valeur 65 536 sélectionne le dernier état si moins de deux états existent ou si la dette persiste. Lire après les acquittements. |
| `pause(now_ns)` et `resume(now_ns)` | Terminer le pas engagé. Fermer l’intervalle actif et rendre les réservations inutilisées à la dette. Conserver la fraction et ignorer l’absence. En pause, bloquer jusqu’à un signal de reprise. |
| `Cadence::new(now_ns, hz)` | Échéancier facultatif par sortie fixe de 1 à 480 Hz. Recréer après détachement, changement de mode ou reprise. |
| `cadence.poll(now_ns)` | `present` autorise une seule présentation. `missed` dénombre les occasions antérieures regroupées. `wait_ns` indique la durée jusqu’à la prochaine occasion. |

Pour le jeu, chaque nanoseconde active rapporte 33 513 982 unités. Le coût d’une étape est `C = 560 190 × 10⁹`. Le quotient donne les périodes entières. Le reste `r` donne le poids `⌊65 536 × r / C⌋` et le prochain délai `⌈(C − r) / 33 513 982⌉`. Le délai vaut zéro tant que du travail reste dû. Les produits utilisent `u128` et la phase reste entière. Pour une sortie fixe, remplacer le taux par la fréquence de sortie et le coût par 10⁹. Le plafond de la division empêche un réveil prévu une nanoseconde trop tôt.

Le planificateur conserve jusqu’à quatre périodes entières impayées, dont au plus deux réservées. Au-delà, `rephased` rapporte les périodes de **temps hôte** écartées depuis le dernier relevé. La fraction et les réservations restent valides. Une seconde de blocage depuis le départ donne 59 périodes entières, 4 à exécuter et 55 écartées. Le jeu prend du retard réel en cas de blocage. Aucun numéro de commande ou d’étape invitée n’est sauté pour le masquer. Ces limites de 2 et 4 sont des choix de première intégration à réévaluer avec la latence et le son.

La relation contrôlée à chaque échantillon actif est la suivante.

```text
étapes acquittées + dette entière + somme des périodes écartées
    = plancher(nanosecondes actives × 33 513 982 / 560 190 000 000 000)
```

### Façade Android et JNI

Exemple de séquence logique du fil propriétaire. Les noms JNI sont indicatifs. Le moteur conserve le `Pacer` avec sa session. La façade Java peut ainsi obtenir le nombre de lectures de commandes nécessaires avant de les consommer.

```text
t = System.nanoTime() - origine
offre = nativePoll(session, t)
répéter offre.steps fois
    commande = input.sample()
    nativeStep(session, commande)   // machine.frame puis commit une fois au succès
    transmettre le son de cette étape une fois
si une sortie demande une image et un état existe
    dessiner avec nativeAlphaQ16(session)
```

Conserver les effets de stockage à chaque étape exécutée. Une erreur après effet partiel impose l’arrêt de la session. Cette façade ne reprend pas une instruction interrompue. Elle ne reconstruit pas non plus des transitions physiques déjà fusionnées dans la file d’entrée de l’hôte. Vérifier la génération d’activité entre les pas. En cas de suspension, annuler les réservations encore inutilisées via `pause`.

Après le lot, rééchantillonner le temps, traiter tout travail nouvellement offert et attendre la plus proche échéance du jeu et des sorties actives. Déduire le temps de calcul écoulé depuis l’échantillon. Au réveil, relire l’horloge, y compris si l’attente se termine tôt. Ne pas ignorer une offre reçue à ce moment. En rafraîchissement variable, chaque rappel réel du système fournit une occasion de dessiner. Le délai de simulation reste indépendant. [FrameTimeline](https://developer.android.com/reference/android/view/Choreographer.FrameTimeline) distingue l’instant prévu de présentation et l’échéance de remise. Aucun instant futur prévu ne crédite le jeu. Une sortie secondaire ne lit ni les commandes ni l’audio.

L’interpolation d’états passés situe le mouvement environ 16,715 ms derrière le temps nominal. Elle évite d’inventer un état futur. Après une coupure, un changement de fenêtre ou une téléportation, le rendu doit écarter l’historique incompatible. Pour une commande, un texte ou un menu exigeant une réponse immédiate, sélectionner le plus récent. La continuité d’un mouvement et les défauts visuels exigent un contrôle séparé.

## Résultats des tests intégrés

[Neuf tests Rust](../../crates/sky-nds/src/pacing/tests.rs), Windows x86-64, Rust 1.100.1, debug et release réussis. Clippy passe avec les avertissements interdits. Les quatre tests de l’horloge de fondation réussissent aussi. Les calendriers sont injectés sans dormir.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline pacing:: -- --test-threads=1 --nocapture
cargo +1.100.1 test -p sky-nds --lib --release --locked --offline pacing:: -- --test-threads=1 --nocapture
cargo +1.100.1 test -p sky-core --lib --locked --offline clock::tests::
cargo +1.100.1 clippy -p sky-nds --lib --tests --offline --locked -- -D warnings
```

La référence calcule directement chaque date absolue depuis l’origine et le nombre total de périodes. Elle n’utilise aucun accumulateur glissant. À chaque cadence fixe, l’essai sonde une nanoseconde avant l’échéance, à l’échéance puis une seconde fois à la même date. Il vérifie le prochain délai, le nombre d’étapes et la position fractionnaire. Une fois les deux états disponibles, la position temporelle interpolée augmente strictement. Des pixels immobiles peuvent rester identiques.

| Une heure simulée | Occasions | Avec deux états | Étapes invitées | Poids Q16 final |
| --- | ---: | ---: | ---: | ---: |
| 60 Hz | 216 000 | 215 998 | 215 373 | 62 510 |
| 90 Hz | 324 000 | 323 997 | 215 373 | 62 510 |
| 120 Hz | 432 000 | 431 996 | 215 373 | 62 510 |
| 144 Hz | 518 400 | 518 396 | 215 373 | 62 510 |
| Rappels variables espacés de 5 à moins de 30 ms | 206 001 | Non compté | 215 373 | 62 510 |

- **Dette et cycle de vie.** Sur 100 000 relevés avec pauses, retards de trois secondes et acquittements partiels, les 3 542 394 396 112 ns actives donnent 80 483 pas acquittés, 1 en attente et 131 443 périodes hôte écartées. La somme vaut 211 927 à la fin. D’autres cas couvrent la réservation répétée, les échantillons anciens, les dates proches de `u64::MAX` et la recréation d’une sortie.
- **Machine réelle du projet, programmes synthétiques.** Deux programmes de mise en attente laissent le bus, la vidéo et le son progresser. En une seconde, à 60 Hz, 120 Hz et 120 Hz avec cinq rappels supprimés, les trois traces de lecture des touches, de numéros d’étapes, de cycles et de nombres cumulés de paires stéréo concordent à chaque pas. Chaque parcours compte 59 commandes, 33 051 210 cycles et 32 315 paires. L’essai utilise le registre des touches et les tailles de tampons. Il n’ouvre aucune sortie sonore ou graphique.
- **Coût isolé.** Un million de réveils aux dates `⌈i × 10⁹ / 120⌉`, avec une horloge du jeu et deux sorties à 120 et 60 Hz, donnent 498 550 acquittements, 1 000 000 et 500 000 occasions, somme des poids 32 768 097 305. Sur sept lancements release après échauffement, la médiane est 16,194 ms par million, bornes 16,135 à 16,884 ms. Soit environ 16,2 ns par réveil sur cet hôte. Ces mesures incluent les appels à `black_box` et les compteurs. Le calcul seul ne prédit pas le coût JNI, de simulation, d’interpolation, de soumission ou d’attente. Les structures occupent 32 octets pour le jeu et 24 par sortie sur cet hôte. Aucun tampon dynamique dans la planification.

## Confrontation directe sur 24 heures simulées

Un pilote temporaire compilé contre les deux bibliothèques du dépôt vérifie l’égalité après chacun des 5 243 001 intervalles irréguliers. Ils durent de 1 à 33 000 000 ns. Ce plafond évite une remise en phase et limite l’offre à deux pas, condition pour comparer les deux politiques. Les 5 168 974 pas concordent et le poids final vaut 58 464. Les 10 368 000 occasions à 120 Hz se répartissent en 4 576 244 signaux de présentation et 5 791 756 occasions coalescées.

Reproduction PowerShell sans dépendance de production entre les deux bibliothèques. Le programme entre par le flux standard de Rust et les sorties restent sous `target`.

```powershell
cargo +1.100.1 build --lib -p sky-core -p sky-nds --release --locked --offline --target-dir target/pacing-check
$rel=(Resolve-Path target/pacing-check/release).Path
$libs=Get-ChildItem $rel -Recurse -Directory |
  Where-Object { $_.Name -in @('out', 'deps') } |
  ForEach-Object { "-L$($_.FullName)" }
@'
use std::time::Duration;
use sky_core::clock::{Clock, Speed, Presentation};
use sky_nds::pacing::{Pacer,Cadence};
fn main() {
 let mut p=Pacer::new(0);
 let mut c=Clock::default();
 let mut now=0;
 let mut done=0_u64;
 let mut s=0x9a543f2d_u32;
 let mut batches=0;
 let mut panel=Cadence::new(0,120).unwrap();
 let mut reference=Presentation::new(120).unwrap();
 let mut shown=0_u64;
 let mut missed=0;
 let day=86_400_000_000_000;
 while now<day {
  s=s.wrapping_mul(22_695_477).wrapping_add(1);
  let dt=(1+u64::from(s%33_000_000)).min(day-now);
  now+=dt;
  let t=Duration::from_nanos(dt);
  let expected=c.due(t,Speed::Normal,2);
  let batch=p.poll(now);
  assert_eq!(u32::from(batch.steps),expected);
  assert_eq!(c.pending(),0);
  assert_eq!(batch.rephased,0);
  for _ in 0..batch.steps { assert!(p.commit()); done+=1; }
  let out=panel.poll(now);
  assert_eq!(reference.advance(t),u64::from(out.present)+out.missed);
  shown+=u64::from(out.present);
  missed+=out.missed;
  batches+=1;
 }
 println!("day_ns={now} polls={batches} guest={done} display={shown} missed={missed} alpha={}",p.alpha_q16());
}
'@ | rustc +1.100.1 - --edition 2024 -O -Dwarnings --extern sky_core="$rel/libsky_core.rlib" --extern sky_nds="$rel/libsky_nds.rlib" @libs -o "$rel/pacing-diff.exe"
& "$rel/pacing-diff.exe"
```

L’exécution directe des tests Rust sur ARM64 inclut les tests du planificateur parmi les 203 tests du moteur, tous passés le 27 décembre 2026. Le calcul à la journée ci-dessus reste une expérience PC.

## Qualification encore nécessaire sur appareil

[Android peut refuser la fréquence demandée](https://developer.android.com/media/optimize/performance/frame-rate). Le [premier essai de double écran](EXP-0004-thor.md) a déjà distingué les soumissions du compositeur. Mesurer par fenêtre active les rappels, les soumissions, les présentations observées, les images réellement différentes pendant un mouvement, les intervalles longs, les remises en phase, la latence d’entrée, les sous-alimentations audio et la tenue thermique. Inclure les modes 60/60 et 120/60 et les reprises. Le module ne constitue pas à lui seul une qualification de la fiche DISPLAY-004.

---

## TLDR

- Le planificateur peut proposer 120 affichages par seconde en conservant le rythme invité de 59,8261 étapes par seconde.
- Les tests vérifient les commandes, les fractions et la dette, jusque sur 24 heures simulées.
- Les 120 images effectivement visibles, leur qualité et la latence restent à mesurer sur l’appareil.
