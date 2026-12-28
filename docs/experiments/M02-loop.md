# SIM-003 · Cinq trames du démarrage direct vérifiées

**VERIFIED, 28 décembre 2026, Windows x64, C2SP révision 0.** Les cinq premières trames concordent depuis une machine neuve en mode précis. Les deux processeurs progressent pendant 2 800 950 horloges de bus. Chacun des trois passages instrumentés retrouve les 807 085 événements attendus dans l’ordre. Les modes d’affichage restent à zéro. Les écrans blancs seuls ne prouvent donc aucune progression.

## Comparaison indépendante

Le [banc](../../crates/sky-nds/src/machine/tests/boot_loop.rs) utilise le moteur de blocs du lecteur avec des tranches d’une horloge et l’origine [direct-1](M01-control.md). Le [témoin](../../crates/sky-nds/src/machine/tests/boot_loop/reference.rs) repart de la RAM déjà chargée et des mêmes paramètres initiaux. Il appelle l’interpréteur instruction par instruction avec une carte mémoire, des services et un calendrier distincts. Il calcule la prochaine émission de chaque cœur en temps absolu. Le premier instant ARM9 est divisé par deux pour le comparer à l’échéance ARM7. En cas d’égalité ARM9 passe devant. La dette vérifiée à chaque fin de trame est la différence entre les horloges déjà engagées et le budget écoulé.

- La [sonde de test](../../crates/sky-nds/src/hardware.rs) conserve une trame à la fois, au maximum deux millions d’événements. Un dépassement arrête le test. Aucune éviction. Les [ports](../../crates/sky-nds/src/hardware/ports.rs) enregistrent les lectures et écritures de données, y compris les accès RAM et les adresses inconnues, les transferts CP15 et les services BIOS. Les échantillons restent en mémoire. Les lectures spéculatives du traducteur ne sont pas des transferts de données invités.
- Le témoin prédit les valeurs, largeurs, adresses, supports physiques, auteurs et dates des accès. Après chaque trame, il compare aussi les registres visibles et statuts des deux cœurs, les instructions terminées, la dette, la RAM complète, les registres de contrôle, les compteurs d’interruptions, les palettes et la mémoire des objets.
- Les 263 lignes de 2 130 horloges et les deux blancs horizontaux par ligne sont comparés à leurs échéances. Sans sortie, le rendu des lignes est désactivé. À 60 ou 120 Hz simulés, le banc utilise l’[horloge entière](../../crates/sky-core/src/clock.rs) à vitesse normale. Six et onze échéances hôte respectivement sont nécessaires pour obtenir les cinq trames. La sortie prévue à chaque échéance est constituée de deux surfaces blanches de 256 × 192 pixels, vérifiées intégralement.

| Trame | Événements dans la trame | Instructions ARM9 cumulées | Instructions ARM7 cumulées | Dette ARM9 / ARM7 | Appels d’attente cumulés |
|---|---:|---:|---:|---:|---:|
| 1 | 198 495 | 495 046 | 232 260 | 0 / 0 | 0 |
| 2 | 157 807 | 992 993 | 333 448 | 1 / 48 | 313 |
| 3 | 127 448 | 1 490 939 | 343 222 | 0 / 777 | 856 |
| 4 | 127 444 | 1 988 886 | 352 978 | 0 / 473 | 1 398 |
| 5 | 195 891 | 2 476 303 | 362 734 | 0 / 169 | 1 940 |

## Frontières de confiance

- Après les [22 transferts de configuration](M02-blocks.md), 48 159 triplets de commandes de maintenance portent le total à 144 499 transferts CP15. Le modèle garde une mémoire cohérente, sans ligne sale ni écriture en attente. Il distingue chaque commande de vidage et les opérations sur les lignes adressées. La [table 2-19 du manuel ARM946E-S](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=50) documente ces commandes. Les durées de cache et les effets physiques de protection ne sont pas qualifiés.
- L’ARM7 émet 1 940 écritures [IPCSYNC](https://mgba-emu.github.io/gbatek/#4000180h---nds9nds7---ipcsync---ipc-synchronize-register-rw) à partir de la deuxième trame. Le seul service appelé est [WaitByLoop](https://mgba-emu.github.io/gbatek/#swi-03h-nds7nds9dsi7dsi9---waitbyloop) sur ARM7. Le témoin vérifie pour chaque appel le nombre positif de tours, le résultat nul et la charge de quatre unités par tour du modèle. La durée physique reste inconnue.
- Zéro demande ou entrée d’interruption, zéro lecture de données cartouche, zéro DMA et zéro accès non qualifié sur ces cinq trames. Le chargement initial des programmes précède ce décompte. Tout appel ou port hors contrat invalide la comparaison au lieu de fournir une réponse par défaut.
- Le démarrage et le décodeur d’interprétation utilisé pour certains replis sont communs. Cette preuve couvre le calendrier, le bus et la comparaison entre chemins. Elle ne constitue pas un second émulateur indépendant. Le contrôle strict s’arrête à la cinquième trame. Les accès suivants, notamment aux zones du micrologiciel, ne sont pas admis par ce témoin. Aucune conclusion sur une partie jouable, les cadences physiques ou une session prolongée.

## Reproduction et mesures

PowerShell dédié, Rust 1.100.1 MSVC. Employer les variables privées du [protocole local](../TESTING.md). Sans image, retirer `--include-ignored`. Les programmes synthétiques échantillonnent les lignes vidéo en RAM pendant les attentes ARM7. Ils couvrent deux trames avec et sans présentation. Un témoin négatif vérifie les refus d’adresses, de largeurs, de commandes CP15 et de service. Il détecte aussi un événement manquant, supplémentaire, décalé, attribué à l’autre cœur ou remplacé par une interruption. Une capacité de un événement dans le journal ordinaire ne tronque pas la nouvelle observation.

```powershell
$env:SKY_CONTROL_IMAGE = $image
$env:SKY_CONTROL_SHA = $sha256
cargo test --locked --offline -p sky-nds --lib boot_loop -- --include-ignored --nocapture --test-threads=1
cargo test --locked --offline --release -p sky-nds --lib boot_loop -- --include-ignored --nocapture --test-threads=1
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --tests -- -D warnings
```

Trois tests par profil, tous réussis. Image inchangée. Après chauffe, cinq processus optimisés donnent les médianes de temps moteur suivantes pour cinq trames, hors lecture du fichier, calcul de référence et comparaison. Sans présentation, 120,017 ms sans collecte et 124,214 ms avec collecte. Avec collecte et rendu, 145,259 ms à 60 Hz simulés et 119,255 ms à 120 Hz simulés. Les intervalles se recouvrent et la machine est chargée. Ces résultats ne démontrent aucun avantage de cadence. Aucun essai Android ou Thor dans cette campagne Windows.

---

## TLDR

- Les cinq trames concordent sur les événements et les états des deux processeurs.
- La première progression se mesure dans la RAM et les échanges de contrôle. Les deux sorties restent blanches.
