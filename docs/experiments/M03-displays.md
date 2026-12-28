# DISPLAY-002 · Lecteur Windows 0.1.0

**VERIFIED, Windows x64, 28 décembre 2026, Rust 1.100.1 MSVC.** La maquette validée conserve les deux écrans originaux et la barre de raccourcis. Le [lecteur](../../apps/desktop-player/src/session.rs) démarre en français avec la cartouche privée contrôlée. Toutes les dispositions partagent une seule machine, une seule horloge invitée, le même [domaine de commandes](M03-input.md) et la même [file sonore Windows](M03-windows-audio.md).

## Utilisation

- Ouvrir `target/release/sky-desktop.exe` depuis le dépôt préparé. Le lecteur lit les seules entrées `private/game.nds` et `private/game.sha256`. Les générations de la partie Windows sont indépendantes de la Thor et des bancs sous `target`. Ne pas supprimer `private/desktop`.
- F2 alterne paysage, vertical et deux fenêtres. La fermeture de la seconde revient à la vue combinée. F3 échange les panneaux sans déplacer la commande du stylet vers l’écran non tactile. L’espace de jeu exclut la barre inférieure. Les flèches déplacent la sélection. Entrée confirme et Échap annule. Le contact suit le bouton gauche, y compris pendant un glissement.
- La perte de focus neutralise les commandes, suspend la simulation et vide le son. La fenêtre principale ferme la session. Attendre la fin de la sauvegarde en jeu avant de quitter. Une écriture incomplète ne peut pas remplacer la génération confirmée. Aucune sauvegarde d’état machine.

## Fenêtres et événements

Le [module Win32](../../apps/desktop-player/src/win.rs) crée et détruit ses propres fenêtres sur un seul fil. La procédure native ne conserve aucun emprunt Rust. Le contrôleur détache les anciens rôles avant de publier leurs nouveaux jetons. [StretchDIBits](https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-stretchdibits) reçoit le tampon client opaque déjà composé sans redimensionnement supplémentaire. Le [comparatif à taille égale](M03-paint.md) vérifie les trois dispositions. La fermeture et l’ouverture utilisent un fondu de 110 ms. Le changement de disposition conserve le processus de simulation.

Les [tests](../../apps/desktop-player/src/session/tests.rs) utilisent une puis deux fenêtres Win32 masquées, sans déplacement du focus du poste. Chaque génération sert à 60 compositions et soumissions synthétiques. Le tableau donne les dimensions de chaque client, barre comprise. Mesures en µs sur un passage optimisé.

| Génération dans le parcours | Disposition | Dimensions | P50 | P95 | Maximum |
|---|---|---|---:|---:|---:|
| 1 | Paysage | 1024 × 412 | 117 | 223 | 298 |
| 2 | Réduite | 512 × 220 | 24 | 28 | 72 |
| 3 | Inversée | 512 × 220 | 18 | 26 | 29 |
| 4 | Verticale inversée | 256 × 412 | 17 | 17 | 34 |
| 5 | Verticale | 256 × 412 | 17 | 20 | 27 |
| 6 | Deux fenêtres | 256 × 220 | 27 | 30 | 85 |
| 7 | Deux fenêtres inversées | 256 × 220 | 27 | 55 | 122 |
| 8 | Retour combiné | 512 × 220 | 18 | 25 | 52 |
| 9 | Paysage initial | 1024 × 412 | 117 | 226 | 359 |

Aucune des 540 soumissions n’excède 16,67 ms dans ce test. À chaque étape, une perte simulée de focus entre pression et lecture ne laisse pas de commande et les anciens jetons sont refusés. Les deux couleurs de contrôle suivent leur rôle. Un autre test rejoue 1 494 trames EU avec 355 présentations en fenêtres masquées et vérifie les deux surfaces aux instants 1 180, 1 268, 1 302, 1 348 et 1 494. Tous les points natifs concordent avec les captures privées de chaque état. Aucune écriture de sauvegarde sur ce parcours.

## Cadence

Le calendrier est celui du [lecteur Rust](EXP-0036-pacing.md). La boucle attend une échéance locale ou un message avec [MsgWaitForMultipleObjectsEx](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-msgwaitformultipleobjectsex). Sur 90 périodes synthétiques, le délai de réveil médian était de 8 258 µs avec l’attente en millisecondes, P95 de 15 605 µs. Avec le [minuteur local haute résolution](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createwaitabletimerexw), une première mesure donne 243 et 493 µs. Une seconde donne 248 et 516 µs, maximum de 834 µs. Les 90 échéances sont servies en 90 lots sur 1 504 ms, sans dette supprimée. Le repli en millisecondes subsiste si Windows refuse le minuteur. Aucune modification de la résolution globale ni demande de réveil du poste.

Ces relevés décrivent l’attente et les soumissions hors écran. Ils ne mesurent pas la cadence du moniteur, le déplacement physique entre écrans, l’écoute, la manette réelle, l’autonomie ou la Thor.

## Reproduction

```powershell
cargo test --locked --offline --release -p sky-desktop
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_FRAMES = $frames
cargo test --locked --offline --release -p sky-desktop --bin sky-desktop -- --include-ignored --nocapture --test-threads=1
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Desktop verification failed' }
```

Les entrées sont les chemins absolus de l’image, du dossier contenant les cinq captures BMP et l’empreinte indépendante attendue. Voir la [comparaison du menu](M03-video.md) pour le protocole de capture.
