# TEST-003 · Contrat commun ARM9 et ARM7

**VERIFIED · Windows x64, Rust 1.100.1, 28 décembre 2026.** Le [témoin](../../crates/sky-nds/src/machine/tests/busproof_contract.rs) vérifie séparément le calendrier des accès matériels et les compteurs d’instructions. Il fixe deux courtes suites ARM originales en mémoire. Les deux processeurs écrivent IME, relisent la ligne 205, écrivent IE et attendent. Aucune sortie graphique. Deux opérations à la même date portent sur des registres propres à chaque processeur.

## Attentes indépendantes

- Les cinq dates d’émission locales sont 0, 1, 3, 6 et 8. La dernière instruction consomme trois cycles. L’ARM9 reçoit deux unités de crédit par cycle de bus et l’ARM7 une seule. Le contrôle vérifie les deux compteurs, les deux dettes, les générations et l’horloge après **chacun des douze cycles**.
- Au niveau du bus, l’ordre attendu est ARM9 au cycle 0, ARM9 puis ARM7 au cycle 1, ARM9 puis ARM7 au cycle 3 et ARM7 au cycle 6. Le journal porte aussi la position du code, le registre, le sens, la largeur et la valeur. Les deux processeurs terminent avec cinq instructions, zéro dette et le même masque 205.
- Les seize fautes provoquées sont détectées. Une horloge fausse, une génération périmée, un compte court ou une dette résiduelle sur chaque cœur sont distingués. Pour la quatrième opération, les sept champs erronés, l’inversion, la répétition et la troncature produisent chacun le premier écart à l’indice 3, même à compteurs finaux identiques.
- Le test de calendrier est rejoué en interprétation avec ou sans journal puis avec traduction sans journal. À l’activation du journal, la machine impose l’interpréteur. Les [frontières](../experiments/M01-ir.md) couvrent séparément les effets du code généré.

## Conditions du démarrage européen

Le [catalogue](M01-memory.md) borne le code accessible et les quatre entrées vides. Les deux [points d’entrée](M01-cpu.md) sont en mode ARM. La [sonde de contrôle](M01-control.md) exige une identité de modèle, un statut, des régions locales et des conditions d’accès vérifiés avant tout effet. La sonde sans contexte s’arrête à CP15. Aucune déduction sur les valeurs du micrologiciel d’origine. La suite du travail peut comparer les effets internes au modèle de démarrage direct. Aucune promotion de ce modèle au rang de référence matérielle.

## Reproduction

```powershell
cargo test --locked --offline -p sky-nds --lib busproof -- --test-threads=1 --nocapture
cargo test --locked --offline --release -p sky-nds --lib busproof -- --test-threads=1 --nocapture
pwsh -NoProfile -File tools/arm64-lab/run.ps1
```

- **Windows.** En ajoutant les variables privées et `--include-ignored` selon le [protocole ARM9](M01-control.md), les 32 essais passent en debug et en release, sans exclusion. Durées du filtre 12,63 et 1,43 s sous charge. En release, les douze intervalles totalisent 61,7 µs avec journal, 3,2 µs sans journal et 42,4 µs en traduction à froid. Ces passages uniques incluent le coût de mesure et ne constituent pas une estimation du débit.
- **Linux ARM64 émulé.** Les [31 essais synthétiques](M01-arm64.md) passent et l’essai privé reste exclu. Les contrôles de registres sont ceux du [mode à un cycle](M01-registers.md). Aucun emprunt de données privées dans la machine virtuelle.
- **Android ARM64.** Compilation release des binaires de test avec NDK r27c, API 26, sans installation. La Thor n’est pas connectée. Le comportement physique, la cadence et le reste de J01 ne sont pas vérifiés ici.
