# M01 · Entrées des deux processeurs et témoins

**VERIFIED · 28 décembre 2026, Windows x64, Rust 1.100.1 MSVC.** Bancs isolés. Le parcours J01 reste partiel. Ces contrôles s’arrêtent avant le lancement d’une partie et ne sollicitent ni sauvegarde, ni sortie vidéo, ni réglage du lecteur. Aucune Thor connectée pendant cette reprise.

## EXEC-005 · Première frontière ARM7

La [sonde ARM7](../../experiments/entry-probe/src/bin/arm7-entry.rs) sélectionne exclusivement le programme ARM7 de l’inventaire vérifié. Le binaire ARM9 reste la cible par défaut. La sonde exige un point d’entrée ARM aligné dans son programme, lit au plus 256 octets et limite le parcours à 64 opérations. Elle reconnaît les formes inconditionnelles de branchement direct, de chargement immédiat dans un registre et d’écriture de mot avec déplacement positif. Les autres formes, registres inconnus et sorties de fenêtre provoquent un refus. Le [manuel ARM7TDMI](https://documentation-service.arm.com/static/5f4786a179ff4c392c0ff819) et la [carte des ports ARM7](https://mgba-emu.github.io/gbatek/#arm7-memory-and-irq-control) servent de références.

- Trois tests réussis dans chaque profil. Le branchement synthétique saute un mot invalide et atteint une attente sur place à l’octet 8. Le contrôle indépendant avec Clang 18.0.3 pour ARMv4T et LLVM retrouve les deux cibles à 8. Les autres tests couvrent les bornes, le budget, l’entrée désalignée, un registre absent, l’accès CP15 refusé et la classification avant écriture.
- C2SP révision 0, lecture locale. Le premier accès aux données est une demande d’écriture de mot sur IME, bit 0 à zéro, après une instruction terminée. Aucun effet publié. Le décodage indépendant par LLVM des premiers mots depuis l’offset ARM7 relu dans l’en-tête confirme le mode ARM, le déplacement et la valeur du bit. La même frontière revient à chaque essai. Le contrôle avec une empreinte erronée échoue et le SHA-256 initial reste identique après lecture.
- Trois processus optimisés, 100 000 parcours en mémoire chacun. Durées de 1 128, 620 et 1 148 µs, hors inventaire. Aucun cycle matériel attribué. L’ARM9 de [l’autre sonde](EXP-0015-entry.md) bénéficie d’un modèle IME et VCOUNT et poursuit jusqu’à CP15. L’ordre réel entre processeurs et le premier échange restent inconnus.

```powershell
cargo test --locked -p entry-probe --bin arm7-entry
cargo test --locked --release -p entry-probe --bin arm7-entry
cargo build --locked --release -p entry-probe --bins
# $image et $sha256 proviennent du contrôle local de la source autorisée.
1..3 | ForEach-Object {
    & target/release/arm7-entry.exe $image $sha256
    if ($LASTEXITCODE) { throw 'ARM7' }
}
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
```

La compilation croisée de la sonde a produit un exécutable ARM64 Android avec le pilote Clang du NDK et la cible API 26, sans installation ni exécution sur appareil.

## CORE-001 · Vecteurs indépendants

Le protocole d’[EXP-0022](EXP-0022-cpu.md) est reproduit sur les [vecteurs](../../crates/sky-nds/src/cpu/vectors.rs). Les 24 tests CPU passent en développement et en optimisation, dont l’inversion volontaire de V, les refus d’encodages, les transitions ARM et Thumb, les 8 000 cas arithmétiques et les 43 840 décalages. Le réassemblage des deux boucles de six instructions avec Clang 18.0.3 pour `armv4t-none-eabi` puis `llvm-objdump -d --mcpu=arm7tdmi` retrouve les douze encodages. Les coûts médians de la série optimisée sont de 9,944 et 9,770 ns par instruction ARM puis 8,128 et 7,143 ns en Thumb, lecture sur bus puis prélèvement anticipé. Chaque série couvre 393 216 instructions et 720 894 cycles conventionnels, sans divergence.

```powershell
cargo test --locked -p sky-nds --lib cpu:: -- --skip translate::
$src = 'crates/sky-nds/src/cpu.rs'
rustc --edition 2024 --test $src --crate-name cpu -O -o target/cpu-m01.exe
$env:SKY_CPU_BENCH = '1'
& target/cpu-m01.exe --skip translate:: --nocapture
rustc --edition 2024 --test $src --crate-name cpu -O --target aarch64-linux-android --emit=obj -o target/cpu-test-m01-arm64.o
git diff b3039b3 -- crates/sky-nds/src/cpu.rs crates/sky-nds/src/cpu/
```

**ARM64.** L’objet de test a été recompilé aujourd’hui. Les sources CPU et leurs tests sont identiques à ceux de `b3039b3`. Le [lanceur](../../tools/android/probes.ps1) inclut la bibliothèque sky-nds dans le mode Test. Les passages Thor du 27 décembre couvrent 203 tests dans [EXP-0030](EXP-0030-bus.md) puis 263 sans exclusion dans [EXP-0047](EXP-0047-display-time.md). La couverture CPU sur appareil est déduite de ces campagnes complètes. Aucune nouvelle mesure de débit ARM64.

## TEST-002 · Témoin de remise en main

Les deux tests de [lecture et de comparaison](../../crates/sky-core/src/trace/witness.rs) passent dans les deux profils. Le rejet des coupures, d’une phase différente, d’un champ absent ou contenant `null` et d’un ordre erroné reste vérifié. Le contrôle en ligne de commande réussit sur les cinq lectures identiques et refuse le second fichier dès la pile système à l’indice 2. La [confrontation des deux démarrages et la liste des champs CP15](EXP-0029-trace.md) restent applicables. Aucune lecture physique de c1 à la remise en main n’a été fournie. Le zéro du témoin ne vaut que pour ce scénario synthétique.

```powershell
cargo test --locked -p sky-core --lib trace::witness
cargo test --locked --release -p sky-core --lib trace::witness
$w = 'crates/sky-core/src/trace/witness'
& target/release/entry-probe.exe --witness "$w/synthetic.json" "$w/synthetic.json"
if ($LASTEXITCODE) { throw 'Rejected control' }
& target/release/entry-probe.exe --witness "$w/synthetic.json" "$w/divergent.json"
if ($LASTEXITCODE -ne 1) { throw 'Unexpected result' }
cargo run --locked --release -p entry-probe -- --trace
```

Sur les 789 parcours synthétiques de démarrage, une chauffe et cinq mesures alternées donnent 3,405 ms sans collecte et 6,998 ms avec collecte, pour 1 555 908 instructions terminées dans les deux cas. Cette mesure exclut les lectures JSON privées.

---

## TLDR

- L’ARM7 atteint IME et s’arrête avant l’écriture.
- Les vecteurs CPU concordent sur Windows. La compilation ARM64 passe et les campagnes matérielles citées sont antérieures.
- Le témoin repère la première divergence sans attribuer de valeur initiale à CP15.
