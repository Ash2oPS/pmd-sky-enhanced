# EXP-0048 · Couper une écriture SPI et rouvrir le slot

**SAVE-003 · VERIFIED sur Windows x86-64, 27 décembre 2026.** Sur 42 scénarios synthétiques, 38 conservent uniquement la génération initiale et quatre publient exactement une nouvelle génération. Après chaque coupure, la nouvelle machine charge les 131 072 octets attendus. La première génération reste identique dans les 42 cas.

## Ce que relie le banc

[EXP-0024](EXP-0024-spi.md) vérifiait les commandes en mémoire. [EXP-0003](EXP-0003-saves.md) éprouvait les incidents du stockage. [EXP-0033](EXP-0033-saves.md) décrit les fins de sauvegarde reconnues sur les parcours essayés. Le [nouveau test](../../crates/sky-nds/src/storage/cut_tests.rs) relie les trois mécanismes sans fichier de joueur, cartouche commerciale, micrologiciel externe ou modification de la production.

1. Construire une cartouche de test et un slot temporaire distinct par scénario. Sa première génération contient deux enregistrements normaux égaux à sommes valides, une zone d’interruption vide et une page de contrôle cohérente. L’identité de la cartouche synthétique est calculée sur le programme exact du cas.
2. Ouvrir la session par [`NativeStore::selected`](../../crates/sky-nds/src/storage.rs) puis vérifier qu’une seconde ouverture concurrente du slot échoue. Le processeur ARM9 dort. Un programme ARM7 de quatorze instructions lit sa suite de commandes en RAM, écrit les ports [`AUXSPICNT` et `AUXSPIDATA`](../../crates/sky-nds/src/hardware/ports.rs) et attend la libération du port après chaque octet. Une instruction d’attente permet de séparer les programmations ou de les décaler en fin de trame.
3. Vérifier l’arrêt au bout du programme, la fin du transfert série, l’état de la [mémoire de cartouche](../../crates/sky-nds/src/spi/backup.rs), la dernière plage écrite et tous les octets en mémoire. Dans le cas interrompu en cours de programmation, le programme lit aussi le registre d’état par la commande `05`. Le bit bas `WIP` vaut encore 1.
4. Appeler `after_frame`. Selon le scénario, fermer sans publication, exiger `flush` ou attendre le déclenchement automatique. Une image modifiée sans fin valide reste en attente et `flush` signale `InvalidNativeData`. Si aucune donnée n’a encore changé, `flush` peut réussir sans créer de génération. Répéter une synchronisation réussie doit conserver le même numéro.
5. Fermer le gestionnaire et la machine. Rouvrir le [slot](../../crates/sky-saves/src/store.rs), vérifier l’historique exact, la première génération, les [sommes](EXP-0009-integrity.md) et l’image la plus récente. Démarrer ensuite une machine neuve avec la même cartouche synthétique. Vérifier sa génération, ses 131 072 octets, l’absence d’écriture héritée et la disponibilité de la puce avant d’exécuter une instruction. Fermer explicitement le répertoire temporaire.

## Vecteurs et résultats

| Groupe | Cas | Génération 1 seule | Générations 2 puis 1 |
|---|---:|---:|---:|
| Sélection maintenue, autorisation et programmation en cours | 13 | 13 | 0 |
| Troncatures avec désélection, commandes et plages invalides | 15 | 15 | 0 |
| Bord de page et fin d’image | 2 | 2 | 0 |
| Page de contrôle complète et moment de publication | 6 | 4 | 2 |
| Fin des copies normales et zone d’interruption | 6 | 4 | 2 |
| **Total** | **42** | **38** | **4** |

- **Coupures.** Arrêts pendant et après l’autorisation d’écriture, après l’opcode, après chacun des trois octets d’adresse, après 1, 7, 8, 128, 255 ou 256 octets de données sous sélection et après le début du cycle interne. Les coupures sont choisies par phase et aux frontières des longueurs utiles. Le test ne balaie pas chaque bit.
- **Refus.** Absence d’autorisation, désélection avant toute donnée, adresse `0x020000`, `0x800000`, `0xffffff`, page valide envoyée à `0x03ea00` et envoi de 257 octets. Masquer les bits hauts de `0x03ea00` redirigerait une page valide vers la frontière de publication `0x01ea00`.
- **Écriture courte.** Relâcher la sélection après une seule donnée peut déjà modifier la puce. Après huit octets de ce vecteur, la somme et l’intégralité des octets de la page correspondent même au résultat voulu. La fin de contrôle de 256 octets reste obligatoire. Aucune des cinq longueurs 1, 7, 8, 128 ou 255 n’est publiée.
- **Rebouclage.** Quatre octets à partir de `0x18ffe` ou `0x1fffe` modifient les deux derniers puis les deux premiers octets de la même page. La génération du slot reste inchangée.
- **Contrôle complet.** Fermer immédiatement ou après sept trames calmes conserve la version initiale. La synchronisation explicite et la soumission automatique à la huitième trame produisent chacune une seule génération supplémentaire. Une nouvelle commande encore ouverte et une somme incorrecte empêchent la publication.
- **Fin normale.** La fin à `0xb600` doit mesurer 92 octets. Le témoin croise 91 et 92 octets avec une ou deux copies mises à jour. Seul le couple de copies concordantes et une fin de 92 octets passent. Une zone d’interruption modifiée impose ensuite la page de contrôle entière. Ces deux fins peuvent réécrire des octets identiques après des modifications antérieures.

## Reproduction et coût

Rust 1.100.1, verrou du dépôt, un seul fil de test. Les cinq nouveaux tests et les dix-huit tests associés passent en debug et en release. Clippy passe avec les avertissements interdits.

```powershell
cargo +1.100.1 test -p sky-nds --lib --locked --offline -- --test-threads=1 --nocapture storage:: spi::tests::
cargo +1.100.1 test -p sky-nds --lib --locked --offline --release -- --test-threads=1 --nocapture storage:: spi::tests::
cargo +1.100.1 clippy -p sky-nds --lib --tests --offline --locked -- -D warnings
1..5 | ForEach-Object {
    cargo +1.100.1 test -p sky-nds --lib --locked --offline --release storage::cut_tests -- --test-threads=1 --nocapture
}
```

Le chronomètre mesure le premier `flush` réussi des quatre publications, cinq exécutions release après le premier passage. Pour la soumission automatique, le travailleur peut avoir déjà commencé lorsque le chronomètre démarre. Les durées incluent les attentes de l’hôte et excluent la création du slot, la simulation et les contrôles de réouverture.

| Sortie `barrier` et longueur de la suite de commandes en mots | Médiane Windows | Min–max |
|---|---:|---:|
| `Flush` 125 · fin normale | 11,263 ms | 10,644–12,729 ms |
| `Flush` 261 · contrôle explicite | 11,657 ms | 11,529–13,367 ms |
| `Flush` 373 · interruption puis contrôle | 10,963 ms | 10,690–12,283 ms |
| `Quiet` 261 · après soumission automatique | 12,142 ms | 11,461–13,955 ms |

Une génération brute occupe 128 Kio de données utiles. Deux générations en représentent 256 Kio hors métadonnées et frais du système de fichiers. Le pic d’espace physique et la latence de l’interface restent à mesurer. Ces temps de synchronisation ne constituent pas une mesure du chemin asynchrone par image.

## Portée de la preuve

**DOCUMENTED.** La [fiche ST M95M01, §6.6, pages 17–18](https://www.st.com/resource/en/datasheet/m95m01-r.pdf#page=17) documente la désélection en fin d’octet, le compteur interne de page et la programmation différée. Le modèle retient 167 570 cycles de bus, soit une borne de 5 ms arrondie au cycle supérieur. Le refus des adresses hors image et des écritures de plus de 256 octets est un choix protecteur du modèle.

**UNKNOWN.** Le composant exact et ses délais réels restent à établir. Ces coupures détruisent une session simulée dans un processus sain. Elles ne reproduisent pas une perte d’alimentation du support, une panne du noyau ou un arrêt au milieu d’un appel système. Les mutations du stockage et les reprises après incidents de publication sont traitées séparément dans [EXP-0003](EXP-0003-saves.md). Aucun test de cette série ne qualifie une partie réelle ou l’interopérabilité avec un autre programme.

Le 27 décembre 2026, `tools/android/probes.ps1 -Mode Test` a aussi exécuté les cinq tests de coupure sur la Thor ARM64. Les 263 tests du binaire de cette série passent sans exclusion en 2,05 s. Les durées Windows et Android ne sont pas interchangeables.

---

## TLDR

- Les 42 reprises chargent la bonne image. Les quatre publications attendues conservent aussi la version précédente.
- Une page partiellement écrite peut déjà avoir une somme valide. Le gestionnaire exige en plus la fin de commande reconnue et une puce disponible.
