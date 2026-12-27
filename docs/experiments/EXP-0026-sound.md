# EXP-0026 · Canaux sonores ARM7 et mixage stéréo

**VERIFIED · Windows x64 · 27 décembre 2026.** Les 14 tests passent en debug et en release. Une seconde du bus donne exactement 32 768 paires gauche/droite. Le temps médian de calcul sur 60 images synthétiques atteint 33,526 µs par image sans canal actif, 101,495 µs avec 16 canaux synchrones et 301,026 µs avec 16 périodes distinctes. Aucun flux audio hôte, fichier de jeu, enregistrement ou contenu musical dans cette expérience.

**Question.** Peut-on faire avancer les canaux par les cycles de l’invité sans perdre les changements d’état visibles du logiciel, même lorsque la sortie est coupée, lue en retard ou traitée avec des lots de tailles différentes ?

## Périmètre réalisé

Le [moteur sonore](../../crates/sky-nds/src/sound.rs) possède les échéances des 16 canaux, la phase de sortie et la file. Le [canal](../../crates/sky-nds/src/sound/channel.rs) possède son curseur, sa période, ses gains, son état de répétition et son dernier échantillon. Le [décodeur IMA](../../crates/sky-nds/src/sound/adpcm.rs) est local au canal compressé. L’ensemble utilise du Rust sûr, sans dépendance nouvelle. Les lectures de données passent par la vue ARM7 de [Memory](../../crates/sky-nds/src/memory.rs), sans lecture d’un périphérique par effet de bord.

1. Après avoir fusionné une écriture dans les registres ARM7, le bus appelle `on_write(offset, regs)` avec le décalage entre `0x400` et `0x51F` et la page complète. Un passage du bit 31 de zéro à un lance le canal. Le format, l’adresse, la répétition et les bornes sont pris à cet instant. Volume, division, panoramique, rapport cyclique et maintien restent modifiables. Un changement de période s’applique au rechargement suivant.
2. `advance(n, regs, mem)` consomme une seule fois les cycles du bus à 33 513 982 Hz. L’échéance la plus proche permet de sortir sans parcourir les canaux avant le prochain changement. Quand le dernier échantillon d’une lecture simple commence, le bit occupé retombe. La valeur de sortie reste disponible pendant la dernière période, puis indéfiniment si le maintien est demandé. L’arrêt du maître rend la sortie silencieuse et laisse les compteurs avancer.
3. `samples()` fournit des entiers signés de 16 bits entrelacés, gauche puis droite. La sortie suit la fraction exacte `32768 / 33513982`. Le premier échantillon tombe au cycle 1 023. Le reste de la division entière survit aux lots et aux lectures. `clear_samples()` acquitte le contenu de la file sans remettre l’horloge à zéro.
4. Chaque emplacement du tampon circulaire a un miroir. Le consommateur reçoit une tranche contiguë sans déplacement des anciennes données. La file retient au plus 4 096 paires, soit 125 ms à ce débit. Une lecture tardive perd les paires les plus anciennes. Ce plafond ne fixe pas une latence de lecture souhaitée. Un appel de `u32::MAX` cycles évite de produire les paires déjà périmées et conserve exactement les 4 096 dernières dans le test PCM.

## Choix vérifiés sur vecteurs

| Fonction | Comportement couvert | Référence technique |
|---|---|---|
| PCM signé | Octets signés étendus par décalage de 8 bits et mots de 16 bits petit-boutistes. Début de lecture au bout de trois périodes. Préfixe et longueur exprimés en mots de 4 octets. | [GBATEK, registres de canal](https://mgba-emu.github.io/gbatek/#40004x0h---nds7---soundxcnt---sound-channel-x-control-register-rw). |
| IMA-ADPCM | En-tête de 4 octets, quartet bas en premier, onze périodes de démarrage. Arrondis distincts des poids, saturation entre −32 767 et +32 767. Le décodeur retrouve son prédicteur et son indice à chaque retour au point de boucle. | [ST AN4453, principes de décompression](https://www.st.com/resource/en/application_note/dm00109192-implementing-the-adpcm-algorithm-in-stm32l1xx-microcontrollers-stmicroelectronics.pdf#page=5) et [GBATEK, spécificités NTR](https://mgba-emu.github.io/gbatek/#ima-adpcm-format). Les 89 valeurs normalisées du pas de quantification concordent avec la table publiée. |
| Générateurs matériels | Canaux 8 à 13 pour les impulsions, huit configurations de rapport cyclique dont une toujours basse. Canaux 14 et 15 pour le bruit déterministe. Une période de démarrage. | [GBATEK, démarrage, formes et bruit](https://mgba-emu.github.io/gbatek/#ds-sound-notes). |
| Mélange et routage | Volume et panoramique où 127 signifie le gain unitaire. Diviseurs 1, 2, 4 et 16. Huit bits fractionnaires conservés avant la somme. Routage direct des canaux 1 et 3, exclusion du mélange, volume maître puis écrêtage sur 10 bits. Le niveau continu de polarisation est retiré après écrêtage pour la sortie signée. | [GBATEK, contrôle général](https://mgba-emu.github.io/gbatek/#ds-sound-control-registers) et [schémas de mélange](https://mgba-emu.github.io/gbatek/#ds-sound-block-diagrams). |

Les [14 tests synthétiques](../../crates/sky-nds/src/sound/tests.rs) couvrent en plus la lecture hors mémoire, les états interdits ou trop courts, l’effacement d’une file et le redémarrage avec maintien. Le cas mixte de 7 234 121 cycles compare une avancée unique à une succession de lots de 0 à 10 721 cycles. Les registres et les dernières 4 096 paires concordent. Après acquittement, les 25 003 cycles suivants donnent le même résultat non nul.

Un premier essai des huit rapports cycliques arrondissait séparément la durée de chaque bloc de huit paires. Au quatrième démarrage, il ne restait que 1 021 cycles avant la sortie pour une période de canal de 1 022 cycles. Le silence initial obtenu était donc cohérent. Le témoin calcule désormais chaque durée par différence entre deux échéances absolues. L’horloge du moteur garde sa phase.

## Mesure et reproduction

Windows x64, Ryzen 7 7745HX, Rust 1.100.1, profil release du projet. Cinq exécutions séparées du test après compilation. Chacune traite 60 images, avec 263 lignes de 2 130 cycles. Chaque ligne est découpée en 1 606, 7 et 517 cycles, chaque portion en appels d’au plus 32 cycles, comme dans la [machine](../../crates/sky-nds/src/machine.rs) lors de cette mesure. Cela représente 18 147 appels par image et 32 863 paires par série de 60 images. Les données sont figées avant le chronométrage. La sortie est consultée et acquittée à chaque image.

| Charge | Moyenne de chaque série en ns/image | Médiane des cinq moyennes |
|---|---|---|
| Aucun canal, maître actif | 35 623 · 33 250 · 33 526 · 33 678 · 33 440 | 33 526 ns |
| 16 canaux, période commune de 1 022 cycles | 106 851 · 101 495 · 101 138 · 101 220 · 103 118 | 101 495 ns |
| 16 canaux, périodes de 992 à 1 052 cycles par pas de 4 | 315 758 · 299 881 · 298 506 · 301 993 · 301 026 | 301 026 ns |

Les deux charges actives comptent 4 PCM8, 4 PCM16, 4 ADPCM, 2 impulsions et 2 bruits. Les voix PCM et ADPCM bouclent sur six mots après deux mots de préfixe. Le premier banc, avec uniquement le repos et les canaux synchrones, donnait 33,230 et 99,730 µs par image. Cette charge régulière partageait les échéances. Dans les cinq nouvelles séries du tableau, répartir les périodes autour de la même valeur moyenne multiplie le coût médian par 2,97. Le moteur vérifie les canaux actifs à chaque échéance atteinte. Mesurer ce parcours sur la cible avant d’envisager une autre organisation des échéances.

Le temps mesuré inclut la boucle du banc. Il exclut les processeurs invités, le rendu, la copie vers Android, le rééchantillonnage et le périphérique physique. La concurrence avec les deux processeurs invités et la décompression à haute fréquence restent à chronométrer.

**Mémoire mesurée.** `size_of::<Sound>()` vaut 1 216 octets sur cette cible. Les deux vues du tampon contiennent ensemble 32 768 octets de données allouées une seule fois. Le total de 33 984 octets exclut les métadonnées de l’allocateur, la RAM invitée et la page de registres déjà détenues par la machine. Le test de saturation vérifie que l’adresse de l’allocation reste stable. Aucun compteur global d’allocations n’est installé.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-spi'
rustfmt +1.100.1 --edition 2024 --check crates/sky-nds/src/sound.rs
cargo +1.100.1 test -p sky-nds --lib --locked --offline sound::tests
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release sound::tests
cargo +1.100.1 clippy -p sky-nds --lib --tests --offline --locked -- -D warnings
1..5 | ForEach-Object {
    cargo +1.100.1 test --quiet -p sky-nds --lib --locked --offline --release sound::tests::sixty_frames -- --nocapture --test-threads=1 | Select-String -Pattern "voices="
}
```

## Limites de fidélité

- **HYPOTHESIS.** Le mode manuel laisse le bit occupé actif en silence une fois les données consommées, jusqu’à un arrêt explicite. Une boucle vide ou une configuration interdite reste silencieuse. Les longueurs inférieures à quatre mots restent occupées. Les bornes de boucle ADPCM commencent au plus tôt après l’en-tête. Les modifications de ces bornes en cours de lecture sont ignorées.
- La source mémoire est relue à l’échéance sans reproduire la file de prélecture de la puce, ses conflits de bus ni les délais analogiques. La modulation physique à haute fréquence est remplacée par une évaluation aux instants de sortie. L’état d’alimentation externe, les contrôles de lecture des registres réservés et l’entrée micro relèvent d’autres périphériques.
- La référence mémoire en lecture seule interdit d’écrire le résultat d’une [capture interne](https://mgba-emu.github.io/gbatek/#ds-sound-capture) dans la RAM. Les deux captures et les additions dépendant de leur activation ne sont pas implémentées. L’utilisation éventuelle de ces fonctions doit être vérifiée par le bus.
- **UNKNOWN.** La fidélité auditive, la cadence sous charge sur Thor, le coût des copies, les pertes de blocs, la latence et la reprise après interruption de sortie restent à valider avec le [contrat audio hôte](../architecture/AUDIO.md). La présente mesure ne qualifie aucun haut-parleur.
