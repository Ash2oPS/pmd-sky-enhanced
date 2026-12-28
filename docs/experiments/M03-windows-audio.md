# Sortie sonore du lecteur Windows

Le relevé initial ci-dessous précède la [gestion des pertes et des reprises](M03-route.md). La version actuelle confie l’ouverture et les paquets WinMM au fil de sortie.

**VERIFIED · Windows x64, 28 décembre 2026.** Les cinq tests de la file passent en debug et release avec un périphérique fictif. Aucun périphérique réel ouvert pendant ces essais. L’écoute, la latence, les ruptures et la reprise matérielle restent à vérifier.

## Contrat

L’[adaptateur](../../apps/desktop-player/src/audio.rs) reçoit uniquement les échantillons stéréo signés sur 16 bits du [mélangeur invité](../../crates/sky-nds/src/sound.rs). Les fréquences admises sont 32 768 et 48 000 Hz. Le fil du lecteur ouvre la sortie Windows par défaut avec [waveOutOpen](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutopen), sans rappel ni autorisation de pilote synchrone. Une sortie absente ou incompatible permet de poursuivre silencieusement. Aucun réglage système de volume.

- Les quatre allocations ont chacune une capacité de 1 024 paires. Les adresses de l’en-tête et des données restent fixes quand le propriétaire se déplace. Le nombre d’octets soumis est celui du lot réel, y compris pour le dernier lot partiel. Une entrée comportant une demi-paire est refusée.
- Après [préparation](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutprepareheader), le pilote peut modifier l’en-tête et [lire le tampon](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutwrite). Le lecteur ne lit aucun drapeau concurrent. Seul un [retour réussi du tampon](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutunprepareheader) rétablit le droit de le modifier ou de le libérer. Si la sortie travaille encore, le reste du lot est abandonné sans attente. Aucune allocation ou boucle d’attente dans la soumission Rust. Les coûts internes de WinMM restent à mesurer.
- À la perte de focus, appeler `clear` pour [arrêter la lecture et rendre les tampons](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutreset). Une erreur de préparation, de soumission ou de purge désactive les envois de cette instance. La destruction tente à nouveau la purge avant [fermeture](https://learn.microsoft.com/en-us/windows/win32/api/mmeapi/nf-mmeapi-waveoutclose). Si un pilote refuse toujours de rendre une allocation, cette allocation reste vivante jusqu’à la fin du processus. Aucun pointeur de rappel à conserver.

## Reproduction

Rust 1.100.1 MSVC, liaisons Windows de `windows-sys` 0.61.2. Les [tests](../../apps/desktop-player/src/audio/tests.rs) utilisent des valeurs numériques synthétiques. Ils couvrent les deux formats, les bornes, la longueur du dernier paquet, le déplacement de la file, la saturation, vingt purges et reprises, les refus et la destruction après incident.

```powershell
cargo test --locked --offline -p sky-desktop --lib audio::
cargo test --locked --offline --release -p sky-desktop --lib audio::
cargo clippy --locked --offline -p sky-desktop --lib --tests -- -D warnings
```
