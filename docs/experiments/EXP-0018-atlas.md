# EXP-0018 · Lots texturés, transparence et tampons d’instances

**VERIFIED · Windows 11 x64 et Thor ARM64 · 27 décembre 2026.** Sur cette mire texturée hors écran, passer de 108 dessins à deux réduit le temps GPU médian des deux sorties d’environ 193 µs sur la Thor. Sur le PC, le gain apparaît dans l’encodage CPU. Les cinq variantes qui doivent représenter le même contenu donnent exactement les mêmes pixels sur chaque appareil.

## Question

[EXP-0007](EXP-0007-gpu.md) emploie des rectangles opaques sans textures. Est-ce que le regroupement reste correct et utile avec des couches transparentes, deux ressources possibles et une partie des données renouvelée à chaque présentation ? Le [banc Rust](../../experiments/gpu-probe/src/atlas.rs) est indépendant du chemin par défaut, sans dépendance supplémentaire. Le [shader WGSL](../../experiments/gpu-probe/src/atlas.wgsl) ne lit aucune ressource externe.

## Protocole

Deux cibles `Rgba8Unorm` de 1 920 × 1 080 et 1 240 × 1 080, sans conversion sRGB. Chaque couche couvre les 3 412 800 pixels avec des carrés de 40 × 40 pixels, soit 48 ou 31 colonnes et 27 lignes. Le [motif arithmétique](../../experiments/gpu-probe/src/atlas/scene.rs) détermine 32 tuiles de 16 × 16 texels dans une texture de 128 × 64. Les huit valeurs d’alpha incluent 0 et 255. Un [chargement à coordonnées entières](https://www.w3.org/TR/WGSL/#textureload) choisit le texel au centre du pixel, sans filtrage ni mipmap.

Deux phases alternent. Seule la première rangée de la couche de devant change. Chaque instance occupe 16 octets. Les tableaux source sont préparés avant les chronométrages. L’ordre de dessin est toujours arrière puis avant lorsque les deux couches sont présentes.

| Cas | Comparer à | Modification isolée pour les deux sorties réunies |
|---|---|---|
| `Packed` | Référence | Deux appels, un par sortie. Deux couches et 4 266 instances, atlas unique, mélange alpha et deux tampons réutilisés. Deux écritures de 68 256 octets au total. |
| `Rows` | `Packed` | Découper chaque couche en 27 appels contigus. 108 appels, deux sélections de texture. |
| `Switch` | `Rows` | Même découpage. Alterner deux textures à chaque rangée, soit 108 sélections. Chaque texture a la taille de l’atlas entier. Sa moitié non valide est magenta opaque pour rendre observable un mauvais choix. |
| `Single` | `Packed` | Dessiner seulement la couche avant. Même envoi de données et mêmes deux appels. La couverture, le nombre de sommets traités et le nombre de lectures de texture sont réduits ensemble. |
| `Replace` | `Packed` | Désactiver le mélange avec un second pipeline préparé à l’avance. La couche avant écrit directement ses quatre composantes. |
| `Patch` | `Packed` | Après initialisation complète, n’écrire que la rangée modifiée par vue. Toujours deux écritures, 1 264 octets au total, soit 54 fois moins. |
| `Fresh` | `Packed` | Remplacer les deux tampons d’instances avant chaque envoi complet. La soumission précédente est terminée. |

`Single` et `Replace` changent volontairement le résultat. Ce sont des témoins pour mesurer le coût des couches et du mélange. `Switch` mesure le changement de ressource et les appels nécessaires. Il ne mesure pas l’alternance de pipelines.

## Vérification indépendante

1. La référence CPU déduit la tuile, sa page et le texel à partir de la position de chaque pixel. Elle partage la définition arithmétique des couleurs avec le générateur. Elle n’utilise ni les octets transférés, ni le shader, ni le résultat GPU pour calculer la couleur attendue.
2. Sur fond noir opaque, [le mélange choisi](https://github.com/gfx-rs/wgpu/blob/c1581b33f57e9fa48a2fa9dcaa2f7d367abd4951/wgpu-types/src/render.rs#L195) utilise l’alpha non prémultiplié. Pour chaque composante RGB, la référence calcule la division entière de `source × alpha + fond × (255 − alpha) + 127` par 255 après chaque couche. L’alpha de sortie doit rester exactement 255. `Replace` exige les quatre octets exacts de la source.
3. **Tolérance du banc.** Accepter un écart d’un niveau RGB par mélange partiel depuis le dernier écrasement opaque, soit deux au maximum. Une source transparente conserve la tolérance précédente. Une source opaque la ramène à zéro. Cette borne tient compte d’une unité d’arrondi par opération et d’un poids du fond au plus égal à un. C’est une règle de comparaison locale, à distinguer des [garanties de précision de Vulkan](https://docs.vulkan.org/spec/latest/chapters/framebuffer.html#framebuffer-blending).
4. **Égalité stricte entre variantes.** Conserver la première sortie de chaque phase et de chaque taille parmi les cinq cas équivalents. Sur le même appareil et dans le même processus, le moindre octet différent échoue, même dans la tolérance CPU. En ordre inverse, `Fresh` sert de première sortie à la place de `Packed`.
5. Le [contrôle de relecture](../../experiments/gpu-probe/src/atlas/check.rs) vérifie les deux phases en entier pendant la chauffe, sans lire les octets de remplissage des lignes. À chacun des 258 passages suivants, il vérifie une ligne tournante dans la zone modifiée et une dans le reste, sur les deux sorties. Le pas de 137 est premier avec les 1 040 lignes restantes. Total par cas, `2 × 3 412 800 + 258 × 6 320 = 8 456 160` pixels. Chaque processus contrôle 59 193 120 pixels.

Les cinq tests CPU couvrent la reconstruction par écriture partielle, un changement de phase oublié, l’ordre du mélange et ses bornes, la disposition de relecture et une altération d’un seul bit normalement tolérée par la référence CPU. Cette altération est refusée par le contrôle strict des variantes équivalentes.

## Reproduire

Depuis la racine du dépôt sous PowerShell, avec la cible Cargo par défaut.

```powershell
cargo test --locked --release -p gpu-probe
cargo build --locked --release -p gpu-probe
foreach ($n in 1..5) {
    $options = if ($n % 2 -eq 0) { @('--atlas','--reverse') } else { @('--atlas') }
    & ./target/release/gpu-probe.exe @options
    if ($LASTEXITCODE -ne 0) { throw "Échec de la sonde au passage $n" }
}
```

Sur [Thor](EXP-0004-thor.md) disponible, `./tools/android/probes.ps1 -Mode Atlas -Repeat 3 -Serial $serial` lance les mêmes cas en ARM64 avec ordre alterné. L’identifiant reste local. Attendre sept lignes `pixels=ok` et la fin `atlas_complete cases=7 equivalent=5 phases=2` par processus. Sans requêtes d’horodatage, la sonde indique `gpu_both_passes=unavailable`. Conserver cette absence explicite.

**Échantillonnage.** Ignorer 20 passages par cas, dont les deux contrôles complets. Mesurer ensuite 240 paires, 120 par phase et six cycles des 40 lignes modifiées. Le P95 garde une douzaine d’observations au-dessus du seuil. Le P99,9 se confond ici avec le maximum. Les processus distincts en ordre alterné vérifient la sensibilité à l’ordre et à la charge.

**Intervalles.** `cpu_update` couvre le remplacement éventuel des tampons et les deux appels à `write_buffer`. Le [contrat de la file wgpu 31.0.1](https://docs.rs/wgpu/31.0.1/wgpu/struct.Queue.html#method.write_buffer) prévoit une copie vers une zone temporaire. Le transfert GPU démarre à la soumission suivante. Réutiliser le tampon de destination ne supprime donc pas toute allocation. `cpu_draw_encode` couvre la création de l’encodeur et les deux passes enregistrées. `cpu_through_submit` part avant la mise à jour et s’arrête au retour de la soumission, copies de contrôle incluses. `gpu_both_passes` additionne deux intervalles GPU sans le transfert préalable. `sync_readback` part du même début CPU et attend la disponibilité des octets avant la comparaison. Les intervalles se recouvrent.

## Résultats Windows

Ryzen 7 7745HX, RTX 4070 Laptop, pilote 596.36, Vulkan avec wgpu 31.0.1, rustc 1.100.1 MSVC release. Cinq processus mesurés en 4,27 à 8,23 s chacun, fréquences non verrouillées et charge variable. Aucune différence avec la référence CPU sur les 295 965 600 contrôles de pixels. Les deux commandes historiques sans option et avec `--reverse` ont aussi passé les trois tailles de lots, 30 chauffes et 1 200 mesures par cas.

Médianes des cinq P50 par processus en µs, sauf plage des P50 GPU et médiane des cinq P95 GPU. L’encodage exclut la mise à jour. La dernière colonne inclut l’attente synchrone.

| Cas | Mise à jour | Encodage | Jusqu’à soumission | GPU | Plage GPU | P95 GPU | Avec relecture |
|---|---:|---:|---:|---:|---:|---:|---:|
| `Packed` | 24,80 | 6,10 | 195,30 | 111,62 | 111,62–113,66 | 112,64 | 449,80 |
| `Rows` | 23,20 | 12,40 | 222,90 | 111,62 | 111,62–113,66 | 112,64 | 479,80 |
| `Switch` | 26,10 | 16,10 | 248,90 | 111,62 | 111,62–112,64 | 112,64 | 503,00 |
| `Single` | 25,10 | 6,10 | 199,70 | 58,37 | 58,37–59,39 | 59,39 | 393,60 |
| `Replace` | 22,70 | 6,00 | 193,00 | 109,57 | 108,54–110,59 | 110,59 | 436,20 |
| `Patch` | 15,50 | 6,10 | 186,10 | 112,64 | 112,64–112,64 | 113,66 | 421,20 |
| `Fresh` | 34,60 | 5,80 | 199,70 | 112,64 | 111,62–113,66 | 112,64 | 430,90 |

Un essai préliminaire séparé a duré 53,46 s. Des compilations s’exécutaient en parallèle et le processeur a été observé à 100 %. Pour `Packed`, le P50 de la relecture atteignait 27 443,20 µs malgré un P50 GPU de 111,62 µs. Les contrôles fonctionnels ont passé. Cette série illustre la sensibilité des attentes à la charge. Elle reste hors des cinq répétitions ci-dessus. Même dans celles-ci, le P50 avec relecture de `Packed` s’étend de 412,20 à 1 003,50 µs.

## Résultats Thor

**VERIFIED.** Android 13 ARM64, Adreno 740, pilote 69e13475cb, Vulkan avec wgpu 31.0.1, release dans le shell Android. Console alimentée. Au début et à la fin, batterie à 100 % et à 23 °C, statut thermique Android 0. Ces lectures ne donnent ni la température interne du GPU, ni l’évolution de ses fréquences. Trois processus dans l’ordre normal, inverse, normal. Aucune différence avec la référence CPU sur les 177 579 360 contrôles de pixels.

Même méthode en µs, sur trois processus. Chaque série comporte 240 mesures par processus en plus des 20 chauffes. Les observations ne couvrent ni la présentation sur dalle, ni le fonctionnement prolongé sur batterie.

| Cas | Mise à jour | Encodage | Jusqu’à soumission | GPU | Plage GPU | P95 GPU | Avec relecture |
|---|---:|---:|---:|---:|---:|---:|---:|
| `Packed` | 72,34 | 13,33 | 776,25 | 1 038,85 | 1 038,85–1 038,91 | 1 052,40 | 2 375,00 |
| `Rows` | 81,77 | 20,68 | 1 046,09 | 1 232,03 | 1 231,82–1 236,87 | 1 243,44 | 2 837,45 |
| `Switch` | 70,57 | 28,02 | 1 109,74 | 1 233,02 | 1 231,46–1 233,44 | 1 239,06 | 2 884,53 |
| `Single` | 60,05 | 11,77 | 671,09 | 533,75 | 533,65–533,91 | 546,61 | 1 698,75 |
| `Replace` | 67,45 | 12,66 | 730,26 | 1 038,33 | 1 038,18–1 038,49 | 1 050,52 | 2 299,48 |
| `Patch` | 58,23 | 12,24 | 725,73 | 1 038,80 | 1 038,80–1 038,85 | 1 052,40 | 2 300,21 |
| `Fresh` | 117,19 | 13,33 | 777,60 | 1 038,91 | 1 038,80–1 038,96 | 1 052,81 | 2 352,45 |

À ordre de couches constant, découper le travail en 108 dessins augmente le P50 GPU de 192,97 à 198,02 µs selon le processus. Passer ensuite de deux à 108 sélections de texture donne des écarts GPU de −3,43 à +1,20 µs, sans direction stable. En revanche, ce changement ajoute 5,94 à 8,34 µs à l’encodage CPU dans les trois essais. L’écart GPU de la première comparaison ne peut donc pas être imputé aux changements de texture de la seconde.

La recréation ajoute 33,65 à 51,09 µs de mise à jour CPU. Le changement de délai jusqu’à soumission varie de −46,56 à +100,62 µs, ce qui empêche d’annoncer un gain global stable pour la réutilisation. L’écriture partielle réduit le P50 de mise à jour de 10,83 à 25,94 µs et le délai jusqu’à soumission dans les trois processus. Les durées GPU de ces trois modes restent proches.

## Décision de rendu

**INFERRED.** Conserver les lots contigus dans l’ordre des couches. Dans chacun des cinq processus PC, le passage de `Packed` à `Rows` augmente le P50 d’encodage de 3,9 à 8,8 µs. De `Rows` à `Switch`, l’augmentation est de 3,2 à 4,1 µs. Les médianes GPU des trois cas sont identiques sur PC à la précision publiée. La Thor donne une raison supplémentaire de grouper les dessins. Un atlas commun évite ici un coût CPU sans justifier le tri de couches transparentes.

Réutiliser les tampons quand la soumission précédente est terminée. Sur le PC, la recréation ajoute 4,8 à 29,9 µs de mise à jour selon le processus. L’écriture partielle améliore la médiane de mise à jour dans quatre processus PC sur cinq. Sa complexité devient pertinente si les changements sont déjà connus et contigus. Mesurer aussi la collecte des zones modifiées, les copies temporaires, la fragmentation des écritures et les ressources encore en vol.

Le retrait complet de la couche arrière économise 53,25 à 54,27 µs de GPU sur PC et 505,00 à 505,20 µs sur Thor. Couper le mélange économise seulement 2,05 à 3,08 µs sur PC et 0,36 à 0,67 µs sur Thor. Les deux variantes modifient les pixels. Tester d’abord l’élimination des zones intégralement masquées, avec preuve d’opacité et contrôle par image. Les couches translucides doivent conserver la contribution du fond. Les transferts simultanés, le filtrage aux bords d’atlas, les scènes réelles et la présentation d’une telle scène sur les deux surfaces restent à mesurer.

---

## TLDR

- Regrouper les dessins dans leur ordre d’origine réduit l’encodage CPU sur les deux appareils et le temps GPU sur la Thor. Chaque octet contrôlé est préservé.
- Réutiliser les tampons est utile. Les mises à jour partielles réduisent les octets transférés, avec un gain de temps variable.
- Sur la Thor, retirer une couche entière fait gagner environ 505 µs de GPU. Désactiver le mélange fait gagner moins de 1 µs. Ces deux changements altèrent l’image.
