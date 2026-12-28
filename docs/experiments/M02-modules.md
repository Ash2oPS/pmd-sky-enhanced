# MEM-005 · Chargement et remplacement des modules

**VERIFIED, Windows x64, 28 décembre 2026.** Les deux premiers modules surveillés arrivent complets en mémoire aux mêmes instants en interprétation et avec traduction. Une séquence synthétique distincte vérifie le remplacement d’une fenêtre partagée, son retrait et sa réutilisation.

## Contrat du profil EU

Le [chargeur](../../crates/sky-nds/src/boot.rs) vérifie avant le démarrage les 36 descripteurs du [catalogue C2SP révision 0](M01-memory.md). Le format des [modules](https://ndspy.readthedocs.io/en/latest/api/code.html) distingue identifiant, fichier, destination, taille initialisée, zone de données nulles (BSS), intervalle d’initialisation et indicateurs de transformation.

Le profil qualifié exige les identifiants dans l’ordre des allocations, des tailles stockées et initialisées identiques, des indicateurs nuls et quatre emplacements vacants correspondant chacun à 32 octets nuls sans BSS. Il vérifie les plages calculées sans débordement, leur alignement en RAM, les frontières des programmes et des tables et l’ordre sur disque. Un descripteur incohérent ou une transformation non reconnue empêche la création de la machine. Les cibles en RAM restent alternatives. Une zone de transit ARM7 peut être réutilisée après déplacement de ce programme. Une table d’initialisation ne garantit aucune adresse d’entrée exécutable.

## Remplacement sur le vrai bus

Le [banc synthétique](../../crates/sky-nds/src/machine/tests/boot_modules.rs) possède une fenêtre de deux pages, entourée de témoins conservés. Son modèle local contrôle les destinations avant publication et effectue les écritures par le port ARM9. Cette politique de retrait s’applique uniquement à la fenêtre du banc. En jeu, le programme invité assure les chargements.

| Génération | Action | Écritures alignées de 32 bits |
|---|---|---:|
| 1 | Copie du premier fichier et mise à zéro de sa BSS | 6 |
| 2 | Remplacement par un fichier plus court, remise à zéro de la BSS et du reste de l’ancienne fenêtre | 6 |
| 3 | Retrait et effacement de la zone encore occupée | 4 |
| 4 | Rechargement du premier fichier | 6 |

Les 22 écritures correspondent au journal attendu, dans l’ordre. Les lectures par miroir ARM7 concordent. Les anciennes références de pages restent périmées, même après retour aux mêmes octets. L’exécution réutilise la même adresse en ARM et Thumb sur ARM9 et par miroir en ARM sur ARM7. Quatre traductions ARM9 et deux ARM7 deviennent invalides. Les résultats successifs sont 7, 13 et 7. Le banc de refus contrôle une entrée vide et seize entrées invalides, notamment les troncatures du descripteur, de l’allocation et du contenu, les transformations inconnues et les débordements. Aucun de ces essais ne change les octets, les références ni la génération en cours.

Sur cinq processus optimisés après chauffe, le cycle synthétique complet prend de 45 à 57 µs, médiane 54 µs. La mesure inclut exécution, contrôles et renouvellement des références. Les [coûts unitaires et tailles des tables](M01-memory.md) concernent la même mémoire paginée. Aucun tableau de générations supplémentaire dans le lecteur.

## Parcours privé

Le [témoin de démarrage](../../crates/sky-nds/src/machine/tests/boot_modules/guest.rs) relit les deux points d’entrée de l’en-tête et confronte les compteurs et premiers mots visibles sur chaque processeur. Il lance le modèle de démarrage direct sans commande, sortie graphique ou sauvegarde externe. Après 23 trames, il surveille deux destinations, recalculées depuis les tables immuables, à chaque horloge de bus. L’essai utilise le [calendrier précis](M01-registers.md). Les données partielles ne valent jamais chargement terminé.

| Observation | Horloge de bus, identique dans les deux modes |
|---|---:|
| Premier contenu surveillé intégralement identique au fichier, BSS nulle | 17 815 674 |
| Second contenu surveillé intégralement identique au fichier, BSS nulle | 17 965 437 |
| Première arrivée ARM9 à la base du second module | 17 968 186 |

Les références des 34 pages surveillées sont invalidées. Au branchement, le témoin recalcule indépendamment la cible à partir du déplacement signé et vérifie le registre de retour, le mode ARM, le premier mot exécutable, le contenu complet et la BSS. Le passage optimisé mesuré prend 870 ms en interprétation et 1 081 ms avec traduction, hors ouverture et vérification de l’image, contrôles inclus. Une seule paire sous charge variable ne permet pas de classer ces chemins.

**Limites.** La BSS observée est nulle. L’instant de chaque mise à zéro individuelle n’est pas déduit de cette égalité. La séquence complète de remplacement et de retrait est synthétique. Le parcours privé s’arrête au branchement observé. Il ne valide ni tous les modules, ni la remise en main matérielle, ni une cadence soutenue. Aucune image de jeu envoyée sur appareil.

## Reproduction

Rust 1.100.1 MSVC. Dans un processus PowerShell dédié, fournir les variables du [protocole privé](../TESTING.md). Sans image, retirer `--include-ignored`. Répéter sans `--release` pour le profil de développement.

```powershell
$env:SKY_CONTROL_IMAGE = $image
$env:SKY_CONTROL_SHA = $sha256
cargo test --locked --offline --release -p sky-nds --lib -- boot_modules boot::tests --include-ignored --nocapture --test-threads=1
cargo test --locked --offline --release -p sky-nds --example load-map
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --tests -- -D warnings
```

Sept tests réussis dans chaque profil, dont un privé. Aucune divergence, SHA-256 inchangé. Les deux tests synthétiques du remplacement et des refus passent par le filtre `busproof` du [laboratoire ARM64](M01-arm64.md).

---

## TLDR

- Le chargeur refuse une transformation inconnue avant le démarrage.
- Les deux processeurs abandonnent les anciennes traductions des pages remplacées.
- La première entrée observée dans le second module concorde avec le branchement et les octets réellement visibles.
