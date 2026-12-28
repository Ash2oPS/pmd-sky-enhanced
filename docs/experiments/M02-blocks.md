# CORE-002 · De la première attente à l’initialisation mémoire ARM9

**VERIFIED, Windows x64, 28 décembre 2026.** Sur l’image C2SP révision 0 fournie, l’interpréteur et le moteur de blocs du lecteur franchissent l’attente vidéo et initialisent les 16 Kio de mémoire locale de données. Le [banc isolé](../../crates/sky-nds/src/machine/tests/boot_blocks.rs) arrête les deux chemins **avant le premier transfert d’écriture hors de la zone initialisée**. Aucun opcode supplémentaire n’a été nécessaire dans le moteur. Cette qualification concerne le démarrage direct du simulateur.

## Vérification indépendante

Le [calcul scalaire](../../crates/sky-nds/src/machine/tests/boot_blocks/oracle.rs) lit les instructions et les littéraux dans le segment immuable, indépendamment des deux décodeurs et de la mémoire active. L’inspection locale avec LLVM 18.0.3 pour ARMv5TE a identifié les familles à vérifier. Le banc se limite à l’état ARM, aux opérations entières observées, aux branchements et retours, aux banques système, superviseur et interruption, aux transferts CP15 retenus et aux accès mémoire prévus. La [référence de l’architecture ARM](https://documentation-service.arm.com/static/5f8dacc8f86e16515cdb865a) précise les effets sur le compteur, les registres et les drapeaux.

- À chaque instruction, le contrôle porte sur les seize registres, le statut, le mot visible au compteur, les cycles, c1 et les deux c9. Le [bus du lecteur](../../crates/sky-nds/src/hardware/ports.rs) reçoit au plus un transfert de données ou de contrôle par instruction admise. Le banc refuse les écritures inattendues avant transmission et vérifie les lectures. La [trace commune](../../crates/sky-core/src/trace.rs) est comparée événement par événement. Chaque changement de mapping doit invalider le témoin de page précédent.
- Le calendrier avance au rythme de deux unités locales ARM9 par horloge du bus. Les [échéances vidéo du modèle](M01-timing.md) déclenchent les blancs horizontaux à 1 606 et 1 613, puis la ligne suivante à 2 130. Le témoin calcule séparément la ligne attendue par division entière. Le départ à zéro suit le profil direct. Le départ synthétique à la dernière ligne impose le passage par le retour à zéro, sans injecter une réponse aux lectures.
- Le [contrat direct-1](M01-control.md) est le seul contexte de contrôle admis. Le banc vérifie l’ordre, les sélecteurs et les valeurs des 22 transferts CP15, dont deux lectures de c1. Les caches matériels et le tampon d’écriture sont absents de ce modèle. Les commandes de vidage à opérande nul ne publient aucun effet mémoire ici. Les permissions et les régions configurées sont vérifiées comme valeurs de registres. Seule la correspondance des mémoires locales est exercée, sans conclure sur l’application matérielle des permissions. Voir [ARM946E-S DDI 0201D, chapitres 2 et 5](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82).
- Le premier remplissage doit déposer exactement 4 096 mots nuls consécutifs sur le support physique DTCM que le DMA ne voit pas. Le programme synthétique démarre avec des octets sentinelles. Il remplit intégralement la zone puis tente une écriture supplémentaire. Le parcours privé garde la mémoire initiale du lecteur et contrôle chaque écriture, même quand les octets étaient déjà nuls. La prochaine écriture hors périmètre est arrêtée dans les deux cas.
- Une sélection CP15 inconnue, une opération de cache prématurée, un appel système, un littéral mal aligné et une écriture décalée sont refusés avant toute instruction terminée par le témoin.

## Résultats

Trois tests par profil, dont un privé explicitement sélectionné. Zéro échec, zéro divergence. Clippy strict et formatage réussis. L’empreinte indépendante de l’image est identique après lecture. La limite par passage est de 50 000 instructions. Durées médianes de cinq passages optimisés en microsecondes, après un passage de chauffe, machine sous charge variable. Le temps comprend le témoin, la progression vidéo et les contrôles à chaque instruction, hors ouverture de l’image et création de la machine.

| Programme et ligne de départ | Instructions | Lectures vidéo | Cycles ARM9 du modèle | Interpréteur, µs | Blocs, µs |
|---|---:|---:|---:|---:|---:|
| Synthétique, 0 | 12 296 | 1 | 24 584 | 1 003 | 759 |
| Synthétique, 262 | 14 123 | 610 | 28 847 | 807 | 1 224 |
| Européen, 0 | 16 472 | 1 | 37 051 | 750 | 1 155 |
| Européen, 262 | 18 299 | 610 | 41 314 | 1 327 | 1 084 |

```powershell
# PowerShell dédié, Rust 1.100.1 MSVC. Entrées du protocole local.
$env:SKY_CONTROL_IMAGE = $image
$env:SKY_CONTROL_SHA = $sha256
cargo test --locked --offline -p sky-nds --lib boot_blocks -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline --release -p sky-nds --lib boot_blocks -- --include-ignored --nocapture --test-threads=1
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --tests -- -D warnings
```

Sans image, retirer `--include-ignored`. Les cas synthétiques sont aussi sélectionnés par le filtre `busproof` du [laboratoire ARM64](M01-arm64.md).

**Limites.** La comparaison impose une instruction terminée à la fois, même au moteur de blocs. Les durées ne permettent aucune conclusion sur le gain du cache en jeu. Le second processeur reste immobile. J01 est partiel. Les coûts matériels, les préconditions de remise en main physique et la suite après le premier remplissage ne sont pas établis. Aucun essai Android ou Thor effectué sur ce lot.

---

## TLDR

- L’attente vidéo et les 4 096 écritures concordent dans les deux chemins.
- La première écriture suivante hors du domaine vérifié reste bloquée dans ce banc.
