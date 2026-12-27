# EXP-0076 · Trois profils audio

**Vérifié sur Windows x64 le 27 décembre 2026.** Les 17 tests du mélangeur passent en debug et release. Les 14 tests historiques utilisent explicitement Original. Les contrôles Java de sélection et de file passent, dont sept cas de mille blocs. Le lecteur Rust compile en release ARM64 et les sources Java compilent avec l’API 36. Aucun enregistrement ni essai sur appareil. Voir le [choix du profil](../architecture/AUDIO.md).

## Décision de rendu

Original conserve la sortie à 32 768 Hz et la réduction à 10 bits du [mélangeur initial](EXP-0026-sound.md). Enhanced évalue directement le mélange à 48 000 Hz. L’interpolation linéaire entre les deux derniers points PCM ou ADPCM introduit un retard d’une période de source au maximum et peut adoucir les attaques. Elle ne lit aucun point futur en RAM. Les impulsions et le bruit gardent leur forme. Le volume maître précède l’arrondi à 16 bits. Les profils améliorés écartent la polarisation du convertisseur DS.

Enhanced+ mélange 15 parts du point courant pour une du précédent, puis élargit la différence gauche-droite de 12,5 %. À niveau élevé, les crêtes peuvent saturer. Le témoin vérifie la limite signée, la stabilité au centre et la réponse aux alternances rapides. La phase, les boucles et le dernier point du filtre survivent au découpage en lots. Les registres et prochaines échéances concordent sur le vecteur mixte après 7 234 121 cycles.

## Mesures et reprise

Sur 60 étapes synthétiques à 16 canaux de périodes distinctes, deux passages donnent respectivement 0,798 et 0,634 ms par image en Original, 0,830 et 0,646 ms en Enhanced, 0,929 et 0,699 ms en Enhanced+. Le poste était partagé. Ces valeurs ne prédisent ni le coût ARM64 ni la latence. La file Rust garde 4 096 paires. Chaque étape de 560 190 cycles produit 802 ou 803 paires à 48 kHz, sous le plafond de 1 024 du pont Android.

Rejouer les tests depuis la racine.

~~~powershell
cargo test --locked --offline -p sky-nds --lib --release sound::tests -- --nocapture
. ./tools/android/common.ps1
Invoke-SkyNdk @('build','--release','--locked','--offline','-p','sky-player')
~~~

Compiler [PlayerAudioProfileCheck](../../tools/android/tests/PlayerAudioProfileCheck.java) avec les sources Java du lecteur et lancer sa classe dans le paquet org.skyfoundation.player. Garder la [vérification de la file](EXP-0044-audio-queue.md). Le contrôle global Clippy a signalé des avertissements dans le relief graphique hors périmètre. Sur Thor, comparer les profils à volume constant, les attaques et fins de sons, la saturation, les pertes et les reprises après interruption. Vérifier la préférence au lancement suivant. Aucun gain auditif ou de latence mesuré à ce stade.
