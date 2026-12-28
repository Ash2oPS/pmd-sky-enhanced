# MEM-004 · Registres et échéances sans écran

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les cinq [tests de registres](../../crates/sky-nds/src/machine/tests/busproof_registers.rs) passent en debug et release. Ils couvrent le calendrier entier du modèle M01. Leur horloge dépend exclusivement du nombre de cycles invités. Android, Thor et chronométrage sur DS physique non exécutés pour ce contrôle du modèle hôte.

## Contrat et écart reproduit

Dans la [machine](../../crates/sky-nds/src/machine.rs), `set_precise_bus(true)` donne un cycle de bus aux processeurs par tranche, deux cycles locaux pour ARM9 et un pour ARM7. Les accès prennent effet au début du cycle d'émission de l'instruction. La dette de l'instruction reste à payer. Les échéances des périphériques sont visibles avant la prochaine tranche des deux processeurs. L'état de ligne est publié avant la première lecture de la nouvelle ligne. L'activation de la trace reste indépendante du choix de tranche.

Le parcours courant conserve par défaut ses tranches d'au plus 32 cycles. Le test désactive aussi le mode fin et retrouve le décalage d'[EXP-0030](EXP-0030-bus.md). Avec un délai de 64 cycles après l'écriture du programme synthétique, les événements observés sont les suivants.

| Événement en cycles de bus | ARM9 | ARM7 |
|---|---:|---:|
| Écriture de démarrage en mode fin | 8 | 16 |
| Apparition du bit de demande dans IF | 72 | 80 |
| Écriture d'acquittement dans IF | 79 | 95 |
| Première demande par tranches de 32 | 64 | 64 |

Chaque processeur traite une interruption et se rendort. Les deux programmes terminent respectivement 21 et 23 instructions. L'exécution avec collecte utilise l'interpréteur, celle sans collecte autorise le cache. Les deux donnent les mêmes échéances de demande en mode fin.

**Défaut corrigé.** La [commande de cascade](https://mgba-emu.github.io/gbatek/#4000102h---tm0cnt_h---timer-0-control-rw) repose sur le débordement de la minuterie précédente. TM0 n'en a aucune. Avant correction, l'écriture du bit 2 bloquait TM0 à 65 532 au lieu de 65 535 après trois incréments. Le [port](../../crates/sky-nds/src/hardware/ports.rs) ignore maintenant ce bit sur TM0. Les quatre diviseurs 1, 64, 256 et 1 024 sont testés. Modifier la valeur de rechargement en marche laisse le compteur courant intact jusqu'au débordement. L'acquittement d'un autre octet laisse la demande en place.

## Traces et coût observé

- **Deux trames sans rendu.** Un programme ARM7 en veille se réveille sur la minuterie sans entrée dans un gestionnaire. Les deux appels à `frame` totalisent 1 120 380 cycles. Les 525 réveils produisent 2 100 événements. À chaque ligne, la lecture de DISPSTAT/VCOUNT, celle de TM0, celle de IF puis son acquittement se placent aux cycles locaux 0, 3, 6 et 9 depuis le début de la ligne. Le premier réveil de la deuxième trame voit la ligne zéro. La dernière demande reste en attente pour la trame suivante. Chaque événement est comparé sur son cycle, son processeur, son adresse d'instruction, son registre, sa largeur, son sens et sa valeur.
- **Balayage des limites.** Le second test place explicitement les deux blancs horizontaux et le début de ligne. Les deux ports relisent les valeurs avant, à et après chaque transition, sur les 263 lignes, retour à zéro compris. TM0 déborde chaque ligne et alimente TM1 en cascade. La référence entière calcule aussi les demandes simultanées de comparaison et de blanc vertical. Aucun écart sur 56 808 accès de 8, 16 et 32 bits par passage, avec ou sans trace. Le stockage réservé aux événements atteint 1 817 888 octets avec collecte.
- **Un million de lectures de 16 bits.** Un passage release sur VCOUNT, TM0, IF et IME prend 8,427 ms sans trace et 13,121 ms avec trace circulaire de 1 024 entrées, soit 32 768 octets de données. Boucle et somme incluses. Aucun cycle invité ajouté. Aucun changement de génération de la page de code surveillée, y compris après acquittement. Ces temps isolés ne qualifient pas un débit de jeu.
- **Non-régression locale.** Sans entrée ni sauvegarde, les dix lignes de diagnostic de `sky-run` sur 240 trames de l'image EU vérifiée sont identiques avant et après correction en mode par défaut, durée hôte exclue. Cette comparaison ne mesure ni les pixels ni une partie prolongée.

**Limites.** Le modèle conserve les coûts d'instruction expérimentaux et l'ordre ARM9 puis ARM7. L'arbitrage dans un même cycle, les écritures de synchronisation VCOUNT et les délais du matériel réel restent ouverts. Le mode fin est une référence facultative. Les tranches ordinaires peuvent encore anticiper une minuterie.

## Rejouer

```powershell
cargo test --locked --offline -p sky-nds --lib busproof_registers -- --test-threads=1 --nocapture
cargo test --locked --offline --release -p sky-nds --lib busproof_registers -- --test-threads=1 --nocapture
cargo clippy --locked --offline -p sky-nds --lib --tests -- -D warnings
```

Le contrôle privé facultatif emploie la source en lecture seule et son empreinte connue, sans variable de slot ou de partie. Garder les sorties hors de Git.

```powershell
cargo run --locked --offline --release -p sky-nds --bin sky-run -- $image $sha256 240
```

---

## TLDR

- Le mode fin retrouve les échéances 72 et 80 sans écran.
- Le bit de cascade inutilisé ne fige plus la première minuterie.
- Le lecteur garde ses tranches de 32 cycles au maximum.
