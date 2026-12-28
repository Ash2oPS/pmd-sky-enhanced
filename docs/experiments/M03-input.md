# INPUT-002 · Commandes Windows et menu français

**VERIFIED, Windows x64, 28 décembre 2026.** Les [commandes du lecteur](../../apps/desktop-player/src/controls.rs) associent chaque événement clavier ou pointeur à une génération de fenêtre. La manette est lue à l’échéance invitée. Le moteur reçoit les mêmes douze bits et la même position de stylet que sur le chemin de référence. Ni la souris ni le clavier ne sont lus globalement.

| Source | Commandes de départ | Perte de la source |
|---|---|---|
| Clavier | Flèches, Entrée ou position US Z pour A, Échap ou X pour B. Positions US A/S pour X/Y, Q/W pour L/R, Espace pour Start et Retour arrière pour Select. | Annuler les appuis et les impulsions. Les répétitions système ne créent aucun front à la reprise. |
| XInput | A/B/X/Y, LB/RB, Back/Start, croix et stick gauche. Activation à 18 022, relâchement sous 11 469. | Purger seulement le port déconnecté. Exiger une position neutre avant la première activation, y compris au retour du focus. |
| Pointeur | Presser dans le panneau inférieur, même après inversion. Les marges et la bande de raccourcis sont inactives. | Annuler le contact à la sortie, à la perte de focus ou au retrait de la vue. |

La [documentation du clavier](https://learn.microsoft.com/en-us/windows/win32/inputdev/wm-keydown) décrit le code physique étendu et le bit de répétition. Les deux positions de validation restent indépendantes jusqu’au dernier relâchement. Le masque cumule les sources. Les directions opposées se neutralisent par axe. Le maintien reste visible à chaque étape, le jeu décide de ses répétitions. La file accepte deux fronts par bouton et source avant le prochain échantillon, avec un relâchement intercalaire. Un troisième front trop rapproché se confond avec le second. Un clic rapide est conservé jusqu’à la première lecture. Seul un contact est admis pour le stylet.

[Windows-sys 0.61.2](https://docs.rs/windows-sys/0.61.2/windows_sys/Win32/UI/Input/XboxController/index.html) est déjà verrouillé dans Cargo, sous MIT ou Apache-2.0. Pour les quatre emplacements disponibles, [XInputGetState](https://learn.microsoft.com/en-us/windows/win32/api/xinput/nf-xinput-xinputgetstate) fournit un rapport synchrone. Son unique [appel natif](../../apps/desktop-player/src/xinput.rs) emprunte une destination locale sur le fil de la fenêtre. Un échec est traité comme une déconnexion, avec nouvelle tentative après 60 étapes. Les touches accessibles seulement par d’autres protocoles, la disposition de chaque modèle et la latence physique restent à qualifier. Les [alternatives d’intégration](../research/ANDROID.md) restent disponibles pour étendre ce périmètre.

## Vérification

Les [tests](../../apps/desktop-player/src/controls/tests.rs) injectent les codes de message et rapports de manette, sans piloter le clavier du poste. Cinq tests automatiques passent. En release, 100 000 échantillons avec changement de touche et rapport de manette prennent 4 990 µs, simulation et appel au pilote exclus. Le routage ne demande aucune allocation au fil des lectures.

Un sixième contrôle ouvre deux machines EU à neuf sans slot. Il compare le masque attendu au registre des touches et au point appliqué pendant 1 494 trames, avec une perte de focus après un appui en attente à la trame 1 240. Les deux panneaux concordent intégralement aux six contrôles, dont l’entrée et la sortie du sous-menu, au clavier puis au pointeur. Le déplacement vient du rapport simulé de la croix. Pas de modification de sauvegarde. Aucun essai physique de manette, tactile ou Android.

```powershell
cargo test --locked --offline -p sky-desktop --lib
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
cargo test --locked --offline --release -p sky-desktop --lib controls::tests -- --include-ignored --nocapture --test-threads=1
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Input check failed' }
```
