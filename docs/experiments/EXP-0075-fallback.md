# EXP-0075 · Conserver la phase au passage de GLES à Canvas

**VERIFIED, banc JVM, Windows x86-64, 27 décembre 2026.** Une panne simulée du rendu au milieu d’un déplacement faisait sauter sa seconde moitié. Le [test de routage](../../tools/android/tests/PlayerRouteCheck.java) compare la reprise à une sortie continue. Les vingt cas retrouvent les mêmes commandes, la même phase, les mêmes zones tactiles et la même demande de mélange des couleurs.

## Contre-exemple

La phase est un entier de 0 à 65 536, du début à la fin du déplacement. Sur une publication mobile de donjon, le premier dessin réussit à 16 383. Une exception survient à 8 357 556 ns après l’échéance, soit la phase 32 767. Le remplacement de tout le présentateur effaçait l’identité de l’image précédente. Le présentateur neuf choisissait alors 65 536, puis ignorait le rappel suivant. Ce comportement convient à un démarrage sans historique. Il produit un saut lorsque seule la cible graphique change.

Sur ce même vecteur synthétique, la reprise conserve désormais 32 767 et le rappel suivant présente une phase plus avancée. Le test versionné vérifie aussi 8 357 557 ns, soit 32 768, puis 49 152 et 65 536. La différence d’une unité provient de la division entière de l’horloge.

## Règles de reprise

[PlayerSurface](../../apps/android-player/src/PlayerSurface.java) garde le même [PlayerBlitter](../../apps/android-player/src/PlayerBlitter.java) sur le fil de rendu de la même surface. Après fermeture de GLES, il lui confie une nouvelle cible [Canvas](../../apps/android-player/src/PlayerCanvas.java) et réutilise la publication et l’instant du même [rappel Android](https://developer.android.com/reference/android/view/Choreographer.FrameCallback). La destruction de la surface continue de supprimer tout historique, conformément au [cycle de vie de SurfaceHolder](https://developer.android.com/reference/android/view/SurfaceHolder.Callback).

- La première soumission de secours reconfigure les dimensions, recharge la texture et reconstruit la projection des menus. Le numéro de session, celui de publication et la dernière phase réussie survivent au changement de cible.
- Une phase déjà affichée ne recule jamais sur la même publication. Une panne de la seconde cible laisse la recharge obligatoire pour l’essai suivant. Seule une soumission réussie valide le nouvel état.
- Une nouvelle session, un changement de géométrie ou de mode et un saut de publication sans paire vérifiée imposent une image complète. Les paires et les décalages de sprint restent ceux de [PlayerFeed](../../apps/android-player/src/PlayerFeed.java).
- La soumission d’une phase ultérieure de la même publication conserve le code 2. La première image d’une nouvelle publication conserve le code 1. Un rappel sans évolution conserve le code 0. Le moteur, les notifications, les commandes et la cadence restent inchangés.

## Essais reproductibles

Depuis la racine du dépôt, avec un JDK 17 accessible dans le terminal PowerShell.

```powershell
$out = 'target/evidence/blend-audit/host'
New-Item -ItemType Directory -Force $out | Out-Null
$src = 'PlayerProjection','PlayerClock','PlayerLayout','PlayerFeed','PlayerTarget','PlayerBlitter','PlayerFrame'
$src = $src | ForEach-Object { "apps/android-player/src/$_.java" }
$tests = 'PlayerRouteCheck','PlayerProjectionCheck','PlayerFeedCheck'
$checks = $tests | ForEach-Object { "tools/android/tests/$_.java" }
javac -encoding UTF-8 --release 8 -Xlint:all -Werror -d $out $src $checks
foreach ($test in $tests) {
    java -Xmx128m -cp $out "org.skyfoundation.player.$test"
    if ($LASTEXITCODE -ne 0) { throw $test }
}
```

Deux endroits de panne, chargement de texture et soumission du dessin, sont croisés avec l’éclairage activé ou désactivé et cinq états de menu. Ces états couvrent l’absence de fenêtre, les projections opaques et translucides et leur repli sur le masque natif. L’atlas de 512 × 512 contient un monde, un acteur, un bandeau et une fenêtre sur une sortie de 1 920 × 1 080. Le test vérifie les indicateurs `data[45]` pour les fenêtres translucides et `data[60]` pour les ombres et liserés. La première image de secours et la publication suivante sont comparées à la référence. Les phases ultérieures de la même publication ne rechargent rien.

Un second groupe couvre la panne de redimensionnement, l’échec répété pendant la reprise, une date antérieure, le sprint, la rupture de session, de taille, de mode et de séquence. Les douze routes d’origine sur six formats gardent 40 soumissions et 38 chargements. Les tests de projection sur dix tailles et de cadence sur 100 000 publications avec deux lecteurs passent également.

La compilation ciblée des 18 classes de la chaîne de rendu avec `android.jar` API 36, les stubs lambda et `-source 8 -target 8 -Xlint:all -Werror` réussit. Les exceptions sont injectées dans une cible Java. Le banc ne déclenche aucune panne réelle d’EGL, ne mesure aucun délai d’allocation de Canvas et ne compare aucun pixel de pilote. Le passage effectif d’un producteur graphique à l’autre reste à vérifier sur appareil.

---

## TLDR

- Le premier dessin sur Canvas retrouve la phase attendue après une panne simulée de GLES.
- Les vingt combinaisons de menus, d’éclairage et de pannes passent sur PC.
- Le transfert sur une surface Android réelle reste à vérifier.
