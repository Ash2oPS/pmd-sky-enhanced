# EXEC-008 · Premières tranches de démarrage sur PC

**VERIFIED, Windows x64, 28 décembre 2026.** Les trois processus retrouvent les mêmes effets, mais le chemin de blocs existant prend plus de temps que l’interpréteur sur les cinq premières trames. Aucune spécialisation supplémentaire retenue. La mesure concerne ce seul départ à froid. Elle ne modifie aucun choix du lecteur et ne conclut rien sur le coût en donjon.

## Périmètre et effets

Le [test](../../crates/sky-nds/src/machine/tests/block_dispatch.rs) emploie le [traducteur en mémoire](EXP-0025-recomp.md) et l’interpréteur existants. La comparaison privée part du contexte direct C2SP révision 0 de [SIM-003](M02-loop.md), sans commande, sortie graphique ou slot. Elle s’arrête à cinq trames, avec la taille ordinaire de tranche de 32 horloges au plus. Les trois intervalles de chaque ligne s’arrêtent aux échéances vidéo. Cela représente 90 735 tranches pour 2 800 950 horloges de bus.

Chaque processus compare d’abord les deux chemins sur deux machines neuves instrumentées. Après chaque trame le test confronte les accès observés dans l’ordre, la RAM, le PCM, les registres visibles des deux cœurs, les statuts, compteurs, masques, appels de service, états de contrôle et dettes. Le diagnostic localise la première différence d’événement, d’octet, d’échantillon ou de registre. Les cinq journaux totalisent 807 085 observations par chemin. Aucun écart et aucune révision de sauvegarde. Les deux modes partagent les mêmes périphériques et certaines routines d’interprétation.

Les huit vecteurs synthétiques combinent ARM et Thumb, avec et sans interruption, avec et sans remplacement de page. La continuation est d’abord mise en cache. En présence d’une IRQ, la deuxième instruction active la livraison. Le moteur rend la main avant la troisième malgré le budget disponible et refuse tout travail tant que l’événement reste en attente. L’essai acquitte puis restaure le statut et le mode par retour d’exception. Une écriture ARM7 par miroir remplace éventuellement la prochaine instruction. La référence précédente expire, l’instruction de remplacement est exécutée une seule fois et le journal contient exactement les écritures prévues. Une altération temporelle et une troncature sont chacune localisées à l’indice 1.

## Mesure et décision

Le chronométrage redémarre avec une machine neuve par chemin sans observation de bus. L’ouverture initiale et le chargement de l’image sont exclus. L’ordre est inversé au deuxième processus. Coût moyen par tranche en nanosecondes entières, durée totale en millisecondes.

| Processus | Interpréteur, ms | Blocs, ms | Interpréteur, ns/tranche | Blocs, ns/tranche |
|---|---:|---:|---:|---:|
| 1 | 38,3087 | 45,5237 | 422 | 501 |
| 2 | 29,8369 | 33,7072 | 328 | 371 |
| 3 | 35,6371 | 44,1984 | 392 | 487 |

Les deux chemins terminent 2 476 303 instructions ARM9 et 362 734 instructions ARM7. La dette finale est de zéro et 169 cycles locaux respectivement. Le moteur de blocs construit 86 et 138 blocs et relève quatre et deux invalidations. Les opérations spécialisées comptent pour 2 331 801 et 360 787 instructions. Les 144 502 et 1 947 replis conservent le décodeur ordinaire lorsque le sous-ensemble spécialisé ne prend pas en charge l’opération.

Le test lié commun aux deux chemins mesure 6 012 416 octets. Les caches des deux cœurs occupent ensemble 5 517 312 octets, alloués dans les deux modes. Aucun bloc de l’image ne devient du code natif lié. La taille du binaire entier ne mesure pas la part du traducteur. Les trois comparaisons sous charge variable ne séparent pas le coût de chaque bloc. Elles ne justifient aucune promotion individuelle. Une qualification complète reste dépendante des mesures PERF-003 et d’une comparaison matérielle.

## Reproduction

Rust 1.100.1 MSVC, PowerShell 7. Le [lanceur](../../tools/performance/block-dispatch.ps1) réemploie le même exécutable de test pour les trois processus et contrôle l’empreinte avant et après lecture.

```powershell
pwsh -NoProfile -File tools/performance/block-dispatch.ps1 -Image $image -ExpectedSha256 $sha256
```

Deux tests réussis dans chaque processus, empreinte inchangée, contrôle de formatage et Clippy strict réussis en release. Aucun appareil ni autre parcours du donjon.
