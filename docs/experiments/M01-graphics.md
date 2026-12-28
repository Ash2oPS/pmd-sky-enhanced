# GFX-003 · Relecture sur Quadro P620

**VERIFIED · 28 décembre 2026.** Les cinq exécutions du [banc de composition](../../experiments/gpu-probe/src/native_video.rs) reproduisent [EXP-0031](EXP-0031-native-video.md) sur un second PC. Les 306 708 480 comparaisons de pixels donnent une égalité exacte avec le témoin scalaire. Les trois chemins contrôlent les deux panneaux de 256 × 192 sur CPU, après copie Vulkan et après composition Vulkan.

## Reproduction

Windows x64 build 26200, Ryzen 7 5800X, Quadro P620, pilote 582.53, Rust 1.100.1 MSVC, wgpu 31.0.1. Depuis la racine, en PowerShell, conserver le type tableau même pour une seule option.

```powershell
cargo test --locked --release -p gpu-probe --features native-video
cargo build --locked --release -p gpu-probe --features native-video
foreach ($n in 1..5) {
    [string[]]$options = if ($n % 2 -eq 0) { '--native-video','--reverse' } else { '--native-video' }
    & ./target/release/gpu-probe.exe @options
    if ($LASTEXITCODE) { throw "Échec au passage $n" }
}
```

Les huit tests passent, dont les refus de longueur tronquée, d’écrans permutés et d’un seul bit modifié. Les essais séparés avec `--atlas --native-video` et `--native-video --native-video` échouent comme prévu avant l’ouverture du pilote.

Chaque processus contrôle les 64 configurations trois fois après 16 paires de chauffe. Les compteurs de chevauchement mesurés sont identiques dans les deux ordres, avec 18 864 à gauche, 18 816 à droite, 18 096 en haut et 18 144 en bas. Les textures occupent 786 432 octets utiles pour une paire CPU de 393 216 octets.

## Coût par paire

Médianes des cinq percentiles en microsecondes, 192 paires chronométrées par processus.

| Mesure | P50 | P95 | P99 |
|---|---:|---:|---:|
| Préparation CPU | 0,50 | 0,70 | 1,00 |
| Rendu CPU | 1 178,40 | 1 560,30 | 2 019,40 |
| Copie CPU | 9,60 | 25,70 | 39,40 |
| Copie GPU | 17,41 | 19,46 | 19,46 |
| Composition GPU | 29,70 | 30,72 | 30,72 |
| Envoi jusqu’à relecture synchronisée | 420,60 | 974,40 | 1 412,00 |

Le matériel diffère de celui d’EXP-0031. Ces mesures n’établissent aucune évolution des performances. Les images sont synthétiques et hors écran. Les périodes de présentation, la tenue en jeu et le parcours J01 complet restent hors de ce contrôle. Android et Thor non rejoués pour cette fiche PC. Si Vulkan échoue, seul le chemin CPU contrôlé par les tests reste qualifié.
