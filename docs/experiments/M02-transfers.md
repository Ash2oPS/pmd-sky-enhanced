# MEM-006 · DMA, cartouche et fin de transfert

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les sept [témoins synthétiques](../../crates/sky-nds/src/machine/tests/boot_transfers.rs) et le contrôle privé passent en debug et release. Quatre témoins échouaient avant correction. Le contrôle EU couvre les premiers accès à la cartouche, sans écran ni sauvegarde.

## Contrat et corrections

La [description de ROMCTRL](https://mgba-emu.github.io/gbatek/#ds-cartridge-io-ports) distingue l'activité du bloc, bit 31, et la disponibilité d'un mot, bit 23 en lecture seule. La [machine](../../crates/sky-nds/src/hardware/transfer.rs) modélise le délai initial en cycles de bus par `(12 + attente) × diviseur`, puis attend `4 × diviseur` après chaque lecture consommée. Les diviseurs sont 5 et 8. Le premier mot prêt déclenche le canal DMA associé, s'il est armé. Une lecture du processeur non propriétaire ne consomme rien. Le dernier mot consommé termine la requête et peut lever le bit 19 de demande d'interruption. Le décompte du canal DMA est indépendant. Sur DMA0, sa fin peut lever le bit 8.

- Les [écritures partielles](../../crates/sky-nds/src/hardware/ports.rs) pouvaient fabriquer ou retirer le signal de disponibilité en modifiant l'octet voisin. Le port conserve désormais le bit matériel.
- Après un premier mot, le retrait de la commande au cycle 79 pouvait encore publier le second au cycle 80. Le retrait par le propriétaire annule le délai et le reliquat. La page suivante reste inchangée, sans interruption de fin.
- Une image synthétique plus courte qu'une page provoquait une panique après son dernier mot. Le lecteur signale désormais `InvalidTransfer` avant tout accès hors plage. Le premier mot reste visible. Aucun mot supplémentaire n'est compté ou publié.
- Un déclenchement DMA imbriqué refusé signalait pourtant la fin du canal initial. Le canal ne décompte désormais que les unités réussies. Un défaut de lecture interrompt la copie avant écriture. Un défaut d'écriture préserve le préfixe et empêche le signal de fin.

## Vérification des dates, des alias et des bornes

Le [mode fin](M01-registers.md) exécute une trame par cas. Les délais initiaux de 416 ou 256 unités font passer la première échéance au-delà de la ligne de 2 130 cycles. La commande et la destination commencent désalignées. Le banc contrôle chaque mot de 32 bits, sa date, son adresse de port, le processeur, la destination alignée, les gardes avant et après le tampon et les deux interruptions. La progression source revient au début de la même fenêtre de 4 Kio. Les lectures attendues sont recalculées depuis un motif arithmétique indépendant.

| Propriétaire | Mots | Pages physiques modifiées | Premier et dernier cycles, diviseur 5 | Premier et dernier cycles, diviseur 8 |
|---|---:|---:|---:|---:|
| ARM9 | 1 | 1 | 2 140 et 2 140 | 2 144 et 2 144 |
| ARM7 | 128 | 2 | 2 140 et 4 680 | 2 144 et 6 208 |
| ARM9 | 4 096 | 5 | 2 140 et 84 040 | 2 144 et 133 184 |

Une écriture ARM7 par miroir précède le premier dépôt DMA. Le DMA remplace cette valeur au cycle 60. Une écriture postérieure par le même miroir gagne à son tour. Seule la page suivante est invalidée au cycle 80. Le canal s'arrête après deux mots. Le mot suivant reste disponible au port pour le propriétaire, sans écriture au-delà des deux mots. Les transferts immédiats de 16 et 32 bits sur des adresses physiques chevauchantes relisent les effets de chaque unité précédente.

Sur un passage release, les six trames isolées coûtent entre 7,39 et 9,26 ms chacune, ordonnanceur compris. La plus grande trace synthétique réserve 131 104 octets. Ces durées ne permettent pas d'isoler le coût d'un seul mot ou d'une invalidation. Le [banc RAM](M01-memory.md) mesure séparément les accès et les générations.

## Contrôle EU

Les 22 premières trames sans entrée donnent 12 324 180 cycles avec le pas courant d'au plus 32 cycles. Le témoin reconstruit les commandes depuis les écritures des ports et compare les données avec les plages correspondantes de l'image immuable. Il contrôle la disponibilité et le délai minimal avant consommation. Aucun accès ne sort du bloc attendu.

- 821 requêtes d'identité et 283 blocs de 128 mots, soit 37 045 lectures consommées. Les 802 740 événements tiennent dans la trace privée bornée à un million d'entrées.
- Les compteurs de lecture de chaque trame, registres finaux, CPSR, interruptions et nombres d'instructions coïncident entre interprétation instrumentée et traduction sans trace. Sur un passage release, les deux parcours prennent respectivement 233,68 et 171,19 ms, hors vérification initiale de l'image.
- L'empreinte indépendante concorde avant et après le parcours. Sur 240 trames de `sky-run`, les dix lignes de diagnostic avant et après correction sont identiques après exclusion de la durée hôte.

## Rejouer

```powershell
cargo test --locked --offline -p sky-nds --lib boot_transfers -- --test-threads=1 --nocapture
```

Le contrôle privé, exclu par défaut, exige le chemin autorisé et l'empreinte connue. Retirer `--release` pour reproduire le contrôle complet en debug. Conserver toute sortie du lecteur en privé.

```powershell
$env:SKY_TRANSFER_IMAGE = $image
$env:SKY_TRANSFER_SHA = $sha256
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --release --locked --offline -p sky-nds --lib boot_transfers -- --include-ignored --test-threads=1 --nocapture
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Transfer check failed' }
```

**Limites.** Ces dates qualifient le modèle invité. Le délai des transferts immédiats reste groupé, l'ordre matériel de plusieurs canaux simultanés et les détails électriques d'une annulation ne sont pas établis. La comparaison EU porte sur les lectures du processeur. Les copies directes depuis la cartouche sont vérifiées sur signaux synthétiques. Aucun essai privé sur Android ou Thor.

---

## TLDR

- Une annulation ou un défaut préserve le préfixe livré sans notifier une fausse fin.
- Les 37 045 lectures du démarrage européen concordent avec la source fournie.
