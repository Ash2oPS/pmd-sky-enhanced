# SIM-003 · Démarrage européen sur deux architectures

**VERIFIED · 28 décembre 2026.** Deux passages confirment que les 66 premières trames concordent entre Windows x64 et Linux ARM64 émulé. Le contrôle porte sur 73 lignes de résultats par exécution, après exclusion des seules durées de l’hôte. Aucun écart observé. Le lancement part à neuf, sans touches, stylet, slot, sauvegarde importée ou sortie physique.

## Protocole privé

Préparer le [laboratoire ARM64](M01-arm64.md) dans son emplacement ignoré. Le [lanceur synthétique](../../tools/arm64-lab/run.ps1) reste indépendant de cette vérification privée. Les [fonctions communes](../../tools/arm64-lab/common.ps1) contrôlent les outils, l’architecture de l’exécutable et la construction du système initial.

Depuis la racine du dépôt sous PowerShell 7, fournir explicitement le chemin de l’image autorisée et son SHA-256 local de référence. Aucun téléchargement, aucune installation. Les deux programmes sont construits en release avec Rust 1.100.1, le verrou Cargo et le réseau désactivé.

```powershell
& ./tools/arm64-lab/boot-check.ps1 -Image private/game.nds -ExpectedSha256 (Get-Content private/game.sha256 -Raw).Trim()
```

Le [contrôle](../../tools/arm64-lab/boot-check.ps1) maintient un descripteur hôte ouvert en lecture seule avec partage en lecture. Il refuse un autre emplacement, une taille différente de 128 Mio ou une empreinte erronée. L’identité de la source est contrôlée avant et après le test. Chaque [sky-run](../../crates/sky-nds/src/bin/sky-run.rs) vérifie également l’image reçue avant le démarrage.

- Sur Windows, le processus lit le fichier original. Sur Linux, QEMU TCG présente le même fichier comme unique disque brut virtio en lecture seule. Le script invité contrôle le mode et les 262 144 secteurs avant de rediriger le périphérique vers l’entrée standard. Aucune partition montée et aucune copie du jeu écrite sur disque.
- Le système Linux 6.12.115-0-virt utilise un Cortex-A72 virtuel et 768 Mio, sans interface réseau, affichage, moniteur ou partage de dossiers. L’archive temporaire contient uniquement le système initial, le binaire et le script. Elle est supprimée à la sortie. Les données de comparaison restent en mémoire. La commande locale transmet l’empreinte au processus de contrôle, donc ne pas exporter sa ligne de commande ou ses diagnostics privés.
- Toutes les variables héritées `SKY_*` sont retirées des processus. Les seuls réglages de la sonde sont `SKY_PERIOD=1` et `SKY_VERIFY=1`. Une empreinte étrangère et un autre emplacement ont été refusés. Des surcharges hostiles de slot, de rejeu, de capture, de cache et de profil audio n’ont pas modifié le parcours.

## Résultats

| Mesure cumulée à la trame 66 | Résultat commun |
|---|---:|
| Cycles du bus attendus, 66 × 263 × 2 130 | 36 972 540 |
| Instructions ARM9 / ARM7 | 19 460 369 / 1 060 449 |
| Interruptions ARM9 / ARM7 | 255 / 643 |
| Mots lus sur cartouche | 88 748 |
| Révisions de sauvegarde | 0 |

Chaque ligne de trame contrôle les compteurs d’instructions et d’interruptions, les deux compteurs ordinaux, les états d’éveil, les mots lus, la révision et les registres de contrôle vidéo. Le temps simulé entre dans l’empreinte ordonnée des états à chaque trame. Les 66 instants ne sont pas imprimés séparément. La ligne des quatre empreintes vérifie les pixels des deux écrans à chaque pas, le flux audio intégral, les états CPU et l’image finale de la mémoire de sauvegarde. Les statistiques de traduction, les compteurs graphiques et sonores, les registres finaux et les appels BIOS sont également comparés.

Le lanceur synthétique a également été rejoué après extraction des fonctions communes. Les 50 tests du bus et les 24 tests CPU passent. Le cas privé du bus reste volontairement exclu. Les 565 056 parcours générés correspondent au témoin.

Cette expérience vérifie la reproductibilité du même code sous deux architectures. Elle ne constitue pas un témoin matériel indépendant de fidélité. Le parcours J01 reste partiel. Aucune mesure de performance sur Android ou Thor ne peut être extrapolée du temps de traduction de QEMU.
