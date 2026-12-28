# EXEC-006 · Frontière de contrôle ARM9

**VERIFIED · Windows x64, 28 décembre 2026, Rust 1.100.1 MSVC.** Dans le [banc isolé](../../crates/sky-nds/src/machine/tests/busproof_control.rs), le démarrage direct du moteur et le calcul indépendant donnent le même état avant et après chacun des quatre effets examinés sur l’image européenne C2SP révision 0. Le premier changement de c1 désactive les deux mémoires locales dans ce modèle. La [sonde sans contexte](../../experiments/entry-probe/src/control.rs) continue de refuser toute écriture.

**UNKNOWN · Remise en main matérielle.** Aucune mesure indépendante du micrologiciel européen ne fixe les valeurs réellement reçues. Le profil de simulation ne vaut pas preuve de ces valeurs. Aucune promotion vers une exécution matérielle de référence. Le sous-parcours J01 s’arrête ici avant l’instruction suivant le premier transfert vers c1.

## Préconditions du banc

Le [manuel ARM946E-S DDI 0201D, §2.3.5](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=39) documente la lecture et la réécriture de c1. Les bits réservés lus ont une valeur imprévisible. Les [régions locales, chapitre 5](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=90) affectent les adresses desservies quand on modifie les activations. Ni ces descriptions ni la valeur de réinitialisation ne déterminent le contenu du registre au transfert. La [confrontation des démarrages](EXP-0029-trace.md) détaille les champs inconnus.

Le témoin synthétique de TEST-002 valide le format. Il ne sert jamais à initialiser la machine. Le banc fixe séparément un contrat de simulateur nommé `direct-1` et compare les cinq lectures de la [machine](../../crates/sky-nds/src/machine.rs) à l’aide du [comparateur de remise en main](../../crates/sky-core/src/trace/witness.rs). Le contrat est vérifié à la ligne zéro, avant la première instruction.

| Point contrôlé | Valeur ou condition exigée |
|---|---|
| PC, statut, pile système | Entrée ARM9 validée par le chargeur, CPSR système ARM 0x1F, pile 0x03002F7C |
| [Mémoire](../../crates/sky-nds/src/memory.rs) | c1 du modèle 0x52078, c9 données 0x0300000A, c9 instructions 0x20. Partage de RAM réglé sur 3 |
| Accès locaux | Fenêtre instructions de 32 Mio à partir de zéro, fenêtre données de 16 Kio à partir de 0x03000000. Contrôles des deux extrémités, de la pile, du premier mot extérieur et des accès DMA et instruction à la pile |
| Activité concurrente | Machine neuve, ARM9 seul, aucun avancement du calendrier ou de l’ARM7. Pas d’attente, de délai, de faute, de sommeil ni d’interruption demandée. Les lectures et écritures du [port](../../crates/sky-nds/src/hardware/ports.rs) sont synchrones. Ce modèle ne simule ni ligne sale ni file d’écriture matérielle |
| Code et constante | Comparaison des mots du programme chargé avec le segment immuable, adresses alignées, privilège système et état ARM. Précontrôle des quatre formes, de leurs dépendances de registres et du masque avant toute opération CP15 |

## Comparaison des effets

Le banc refuse aussi un témoin d’une autre origine ou révision avant toute comparaison des valeurs. Le comparateur générique de TEST-002 continue de permettre la confrontation de sources distinctes. Seule la qualification du contrat `direct-1` exige cette identité.

Le cas privé reproduit les six instructions du départ à ligne zéro d’[EXP-0015](EXP-0015-entry.md). Le désassemblage local indépendant avec Clang et LLVM 18.0.3 pour ARMv5TE confirme le branchement, les quatre opérations et la provenance du littéral. Le calcul du masque relu dans la fenêtre recoupe les huit bits d’[EXP-0017](EXP-0017-control.md). Le calcul scalaire n’appelle ni le décodeur du moteur ni la projection symbolique. Il utilise l’état observé à la frontière pour les registres inchangés.

| Étape | Prédiction testée avant de passer à la suivante |
|---|---|
| 0 · MRC | Le registre destination reçoit la lecture c1 du modèle |
| 1 · LDR | Le registre distinct reçoit le littéral vérifié à partir du PC visible |
| 2 · BIC | Le résultat attendu est calculé par soustraction des poids des bits 16 et 18. Les six autres bits masqués sont déjà nuls dans ce profil |
| 3 · MCR | Les deux activations passent à zéro. Les régions c9 restent inchangées. Les vues locales disparaissent et l’ancienne génération de traduction devient invalide |

Les seize registres, le statut, c1, les deux c9, les vues mémoire, la validité de la traduction et les conditions d’attente sont contrôlés de part et d’autre de chaque étape. Aucune instruction supplémentaire, aucun vidage de cache et aucune synchronisation matérielle ne sont qualifiés.

**Refus provoqués.** Un bit de c1 inversé à la remise en main donne le premier écart de champ à l’indice 3 et un bit de c9 données à l’indice 4. Une observation manquante, une région instructions différente ou un délai actif arrêtent le contrôle. Cinq masques hors contrat et une modification de la constante en RAM sont refusés avant le premier MRC. Sur le programme synthétique, un bit inversé dans chacun des cinq états attendus donne un écart avant l’étape 0 ou juste après l’étape fautive.

## Reproduction et mesures

Depuis la racine, dans un processus PowerShell dédié, fournir uniquement les variables privées `$image` et `$sha256` du [protocole local](../TESTING.md). Le cas privé exige la sélection explicite du filtre et des tests ignorés.

```powershell
$env:SKY_CONTROL_IMAGE = $image
$env:SKY_CONTROL_SHA = $sha256
cargo test --locked --offline -p entry-probe
cargo test --locked --offline --release -p entry-probe
cargo test --locked --offline -p sky-nds --lib busproof_control -- --include-ignored --nocapture
cargo test --locked --offline --release -p sky-nds --lib busproof_control -- --include-ignored --nocapture
cargo build --locked --offline --release -p entry-probe --bin entry-probe
& target/release/entry-probe.exe --control $image $sha256
& target/release/entry-probe.exe --trace $image $sha256
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
```

- Quatre tests ciblés dont un privé et les seize tests du paquet entry-probe réussissent dans les deux profils. Clippy strict sur les tests du moteur réussit. SHA-256 inchangé.
- Sur cinq répétitions optimisées du contrôle privé, quatre instructions et dix cycles conventionnels par tranche. Médiane 1,7 µs, plage 1,2 à 2,3 µs, surveillance incluse, chargement et construction du témoin exclus. L’intervalle est trop court pour conclure sur le débit.
- Les 789 cas privés de projection concordent, avec trois opérations symboliques et un arrêt avant écriture par cas. La trace d’entrée compte 1 555 119 instructions terminées, 2 367 projections et 789 refus. Médianes de cinq passages après chauffe de 11,048 ms sans collecte et 26,856 ms avec collecte, charge de compilation concurrente.
- Nouvelle campagne ARM64 non exécutée, aucune Thor connectée. Aucun essai de cadence prolongée, aucun déploiement. Sauvegardes, profils graphiques et commandes hors du banc.

Pour lever l’incertitude matérielle, une observation autorisée doit fixer au même instant le point d’entrée, CPSR, les piles, c1, les régions c9, le partage de RAM, les caches, les écritures en attente et les événements concurrents. Une concordance des seules cinq lectures ne suffit pas.

---

## TLDR

- Le premier transfert vers c1 concorde avec le témoin du démarrage direct.
- L’état matériel reste inconnu. La sonde sans contexte conserve son arrêt.
