# EXP-0024 · Périphériques série et image de sauvegarde

**VERIFIED · Windows x64 · 27 décembre 2026.** Les 14 tests autonomes passent en mode debug et avec optimisation. Les 512 pages d’une image synthétique de 131 072 octets sont programmées puis relues exactement. La conversion tactile retrouve les 49 152 pixels de l’écran inférieur. Aucun accès à un fichier de jeu, à une partie personnelle ou à une horloge hôte. Ces résultats portent sur le modèle. La fidélité de la puce physique, les échanges réels, la publication dans un slot et la jouabilité restent à établir séparément.

## Contrat et hypothèses

[Façade SPI](../../crates/sky-nds/src/spi.rs) et [EEPROM](../../crates/sky-nds/src/spi/backup.rs). Les deux bus conservent des sélections indépendantes. Les méthodes attendent un octet par écriture du registre de données, y compris les zéros factices nécessaires à une lecture. L’appelant gère les droits d’accès, le délai de transfert, le registre de réponse, le bit occupé et les interruptions.

| Périphérique | Paramètres du modèle | Preuve et portée |
|---|---|---|
| Sauvegarde C2SP | EEPROM de 128 Kio, initialement remplie de `FF`. | **VERIFIED** pour la capacité indiquée par [deux sources de l’audit](../research/SAVE_FORMATS.md) et la désignation du jeu dans [GBATEK, mémoire de cartouche](https://mgba-emu.github.io/gbatek/#ds-cartridge-backup). Le fabricant et la taille de page n’y sont pas identifiés. |
| Programmation | Adresse de trois octets, poids fort en tête. Page de 256 octets. Cycle de 167 570 périodes du bus, soit 5 ms arrondies au-dessus. | **HYPOTHESIS** pour C2SP. La [fiche ST M95M01-R, DS5137 révision 16, §§6.5–6.6](https://www.st.com/resource/en/datasheet/m95m01-r.pdf#page=16) donne un modèle documenté de même capacité. Le délai adopte la limite indiquée par ST. |
| Commande ARM7 | `SPICNT` actif au bit 15, cible aux bits 8–9, maintien au bit 11. | [GBATEK, bus SPI](https://mgba-emu.github.io/gbatek/#ds-serial-peripheral-interface-bus-spi). Le bus peut lever l’interruption série si le bit 14 est actif. Les anomalies du mode 16 bits ne sont pas simulées. |
| Commande cartouche | `AUXSPICNT` actif aux bits 15 et 13, maintien au bit 6. | [GBATEK, ports de la cartouche](https://mgba-emu.github.io/gbatek/#ds-cartridge-io-ports). Le bit 14 concerne le transfert ROM. Il ne demande aucune interruption de fin d’octet série. |

Le logiciel invité efface le maintien **avant** l’envoi du dernier octet. `transfer` et `backup` désélectionnent **après** cet octet. Une simple baisse du bit de maintien ne doit donc pas couper la trame. Appeler `deselect(false)` si le SPI est désactivé ou change de cible, `deselect(true)` si le slot est désactivé ou quitte le mode série. Appeler `advance` une seule fois par intervalle du bus à 33 513 982 Hz, y compris pendant une attente des processeurs.

## SAVE-003 et limite de publication

1. `load_save` accepte une image brute de taille exacte, sans commande active, autorisation d’écriture en attente ni cycle en cours. Un refus conserve l’image. Une importation différente fait avancer `revision`. Prendre la référence après succès.
2. `06` arme et `04` désarme une écriture. `05` lit les indicateurs de programmation et d’autorisation, y compris en continu. `01` modifie la protection du quart supérieur, de la moitié supérieure ou du tout. La broche physique de protection est supposée inactive. L’image brute ne transporte pas ces indicateurs.
3. `03` lit en séquence et repart au début après le dernier octet. `02` ne programme qu’après une adresse complète, une autorisation, 1 à 256 octets de données et un relâchement. Le compteur d’écriture reboucle dans **la même page**. Par exemple, deux octets depuis `0x01FFFF` atteignent `0x01FFFF` puis `0x01FF00`.
4. Le modèle refuse une adresse initiale supérieure à `0x01FFFF` et rejette intégralement les envois de plus de 256 octets. Ce choix évite d’écraser une page par alias d’adresse ou une deuxième rotation dans un transfert anormal. La fiche ST autorise des bits hauts indifférents et décrit le rebouclage.
5. Le front de fin lance une programmation différée. Pendant ce délai, `save()` expose encore l’ancienne image. Seule la consultation d’état est acceptée. À la fin du cycle, un changement effectif de page incrémente `revision` une fois. Une écriture identique et un changement de protection laissent cette valeur intacte.

**Limite essentielle.** Une seule donnée suivie d’une désélection constitue déjà une écriture de puce valide. Une interruption après quelques octets peut donc ressembler à une commande courte intentionnelle. Une interruption entre deux pages peut laisser un ensemble partiel. `revision` permet de détecter un changement en mémoire. Elle ne prouve ni la fin d’une sauvegarde du jeu ni sa validité. Pour une publication durable, vérifier la frontière côté jeu, conserver le dernier état valide et appliquer le [contrat des slots](../architecture/SAVE_SLOTS.md). Le [diagnostic des zones](EXP-0009-integrity.md) et les [tests de générations temporaires](EXP-0003-saves.md) sont indépendants. La reprise depuis une nouvelle machine en mémoire testée ici ne qualifie pas encore leur intégration.

## Paramètres, tactile et horloge

Les [périphériques ARM7](../../crates/sky-nds/src/spi/devices.rs) simulent un profil DS Lite synthétique. Le modèle de 256 Kio est clairsemé. En plus de `03`, `0B`, `05` et `9F`, il gère l’autorisation d’écriture `06/04` et programme les pages du dernier quart avec `02/0A`. La requête d’autorisation avant le menu attendait indéfiniment quand la réponse d’état restait nulle. Les modifications restent volatiles, sans modifier la fiche de démarrage en RAM, la ROM ou la sauvegarde. Les seuls champs initiaux fournis concernent la taille, la famille de console, le pointeur et les paramètres. Les autres octets valent `FF`. Aucun code de démarrage, identifiant réseau ou contenu de micrologiciel externe. Voir [identification de la mémoire](https://mgba-emu.github.io/gbatek/#ds-firmware-serial-flash-memory), [en-tête](https://mgba-emu.github.io/gbatek/#ds-firmware-header) et [réglages personnels](https://mgba-emu.github.io/gbatek/#ds-firmware-user-settings).

- Les deux fiches à `0x3FE00` et `0x3FF00` ont les compteurs 0 et 1. Le contrôle CRC16 des 112 octets vaut `0x1CC6`. Le témoin fixe provient d’un calcul indépendant avec décalage à gauche, polynôme `0x8005` et réflexion des bits. Copier `user_settings()` à `0x027FFC80` lors du démarrage direct. Langue 2 pour le français, pseudonyme générique « Joueur ».
- `set_touch` prend des coordonnées natives depuis zéro, de 0 à 255 et de 0 à 191. Une ordonnée hors écran libère le stylet. Le bus doit aussi positionner le bit 6 actif bas de `EXTKEYIN`. Le convertisseur reçoit des points fictifs cohérents avec les deux repères de calibration, en base 1. Une commande peut commencer pendant le retour de l’octet bas de la conversion précédente. Les modes 8 et 12 bits sont couverts. Pression, température et entrée micro sont synthétiques. Pas de modèle analogique ni de temporisation de la broche de contact. Voir [Texas Instruments TSC2046, révision G](https://www.ti.com/lit/ds/symlink/tsc2046.pdf) et [calibration NTR](https://mgba-emu.github.io/gbatek/#ds-touch-screen-controller-tsc).
- Les [registres d’alimentation](https://mgba-emu.github.io/gbatek/#ds-power-management-device) simulent les masques et miroirs du modèle Lite, batterie chargée. Les demandes de mise hors tension restent dans le registre. Aucun effet sur l’hôte.
- L’[horloge](../../crates/sky-nds/src/spi/rtc.rs) échange les bits sur `0x04000138` et accepte les deux ordres de commande. Les données passent bit faible en tête. Chaque lecture fige un instant. Les écritures de date ou d’heure doivent être complètes et valides en décimal codé binaire. L’époque est le samedi 1er janvier 2000 à minuit, dimanche numéroté 0. Le calendrier 2000–2099 progresse en cycles invités. Les registres d’alarme et de réglage sont mémorisés sans livraison d’interruption ni dérive. La persistance de la date entre sessions reste ouverte. Voir [GBATEK, horloge série](https://mgba-emu.github.io/gbatek/#ds-real-time-clock-rtc) et [famille compatible S-35190A d’ABLIC](https://www.ablic.com/en/semicon/datasheets/rtc/realtime-clock/s-35190a/).

## Reproduire les 14 tests

[Vecteurs synthétiques](../../crates/sky-nds/src/spi/tests.rs). Depuis la racine, sur Windows x64 avec Rust 1.100.1. Le module autonome dépend uniquement de la bibliothèque standard.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-spi'
New-Item -ItemType Directory -Force target/worker-spi | Out-Null
rustfmt +1.100.1 --edition 2024 --check crates/sky-nds/src/spi.rs
rustup run 1.100.1 clippy-driver --edition=2024 --crate-name spi --test -Funsafe_code -Dwarnings crates/sky-nds/src/spi.rs -o target/worker-spi/lint.exe
rustc +1.100.1 --edition=2024 --test --crate-name spi -Funsafe_code -Dwarnings crates/sky-nds/src/spi.rs -o target/worker-spi/check.exe
& target/worker-spi/check.exe
rustc +1.100.1 --edition=2024 -O --test --crate-name spi -Funsafe_code -Dwarnings crates/sky-nds/src/spi.rs -o target/worker-spi/release.exe
& target/worker-spi/release.exe
cargo +1.100.1 test -p sky-nds --lib --locked --offline spi::tests
```

| Groupe | Contrôles réussis |
|---|---|
| 6 tests de cartouche | Images distinctes, tailles rejetées, 512 pages puis réimportation, interruption avant chaque octet d’adresse et avant la première donnée, attente avant désélection, comparaison à une période de la fin puis à l’échéance, protections, refus, lectures et rebouclages. |
| 5 tests ARM7 | Deux fiches et contrôle fixe, 49 152 conversions complètes, libération et chevauchement de commandes, écriture volatile différée, masques et indépendance des sélections. |
| 3 tests d’horloge | Deux ordres de commandes, modes 12 et 24 heures, 29 février, changement de siècle, lecture traversant minuit, grand lot de cycles, champs invalides et trames tronquées ou trop longues. |

Le formatage et Clippy strict du module autonome passent. Les 14 tests passent aussi après rattachement à la bibliothèque `sky-nds` en debug. La validation matérielle doit encore confirmer les commandes du programme, la taille et la cadence des écritures, l’acceptation d’une partie complète après redémarrage et la reprise sur la cible. Aucun débit ou gain d’autonomie n’est déduit de ces tests.
