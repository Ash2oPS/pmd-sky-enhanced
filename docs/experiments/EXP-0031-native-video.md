# EXP-0031 · Deux écrans natifs, priorités et transfert Vulkan

**VERIFIED · GFX-003 sur Windows x64, 27 décembre 2026.** Les deux images complètes de 256 × 192 concordent avec le témoin dans les 64 configurations. Cinq processus ont contrôlé 306 708 480 pixels, répétitions et chauffe comprises. Aucun écart sur les quatre composantes. La copie CPU des deux écrans coûte 8,00 µs en médiane sur ce PC. Trois processus supplémentaires sur Thor ont vérifié 184 025 088 pixels sans écart.

## Ce qui est comparé

Le [banc Rust](../../experiments/gpu-probe/src/native_video.rs) emploie la dépendance locale facultative `sky-nds`. Aucune cartouche, sauvegarde, capture, illustration ou fenêtre. Toutes les valeurs viennent de formules entières. Trois résultats sont confrontés séparément au même [témoin scalaire](../../experiments/gpu-probe/src/native_video/reference.rs).

| Chemin | Construction | Erreurs recherchées |
|---|---|---|
| CPU | Le [générateur](../../experiments/gpu-probe/src/native_video/scene.rs) remplit banques vidéo, palettes, attributs d’objets et registres des deux moteurs. Le vrai [Video](../../crates/sky-nds/src/video.rs) exécute 192 appels à `render_line` puis `end_visible`. Lecture des deux sorties physiques de `screens`. | Décodage des tuiles, palette, ordre, arrondi, découpage et permutation des écrans. |
| Vulkan après copie | Les mots `0xFFRRGGBB` des deux sorties CPU sont regroupés en petit-boutiste dans une texture `R32Uint` de 256 × 384. Le [shader](../../experiments/gpu-probe/src/native_video.wgsl) lit le bon demi-plan par [textureLoad](https://www.w3.org/TR/WGSL/#textureload) et écrit les quatre octets RGBA. | Taille, canaux, ordre des panneaux, décalage d’une ligne, réutilisation d’une image précédente. |
| Vulkan direct | Le second point d’entrée du shader ne lit aucune texture. Il retrouve le centre de grille le plus proche puis calcule couverture, couleur et mélange en entiers à partir de la position et de la configuration. | Décalage d’un pixel, division et saturation, sélection du gagnant et permutation. Ce calcul est propre au motif. |

Le témoin part du pixel physique. Il replie ses coordonnées dans une cellule périodique signée de 128 × 96, teste les deux rectangles, puis choisit la couleur. Il ne consulte ni mémoire vidéo ni octets GPU. Les trois constructions partagent la définition du motif. Une erreur commune de spécification reste donc possible. Les [tests du module vidéo](EXP-0023-video.md) complètent ce contrôle.

## Configurations et critères d’échec

- **Mouvement.** Pour chaque moteur, une carte de fond BG0 à 8 bits par pixel défile sur les deux axes en traversant la limite de 256. Neuf points d’ancrage combinent `x = 0, 128, 256` et `y = 0, 96, 192`. Chacun porte deux objets de 32 × 32 à 4 bits par pixel, décalés l’un de l’autre de 5 pixels horizontalement et 4 verticalement. Les deux bougent. Retournement horizontal du second objet, vertical des deux sur le moteur B. L’indice zéro réserve des trous transparents.
- **Composition.** Le premier objet est semi-transparent. S’il gagne, il se mélange au fond ou à la couleur de fond par défaut. L’autre objet est opaque. Un seul objet participe au mélange. Chaque composante sur 5 bits vaut `min(31, (objet × EVA + fond × EVB) div 16)`. De la phase 0 à 14, `EVA = (5 × phase + 1) mod 17` et `EVB = 16 − EVA`. La phase 15 emploie 16 et 16 pour exercer la saturation. Extension vers 8 bits par `8 × c + c div 4`. L’alpha final doit valoir 255.
- **Indépendance des ordres.** Les 16 phases sont croisées avec deux choix de priorité des objets et deux affectations des moteurs aux panneaux. Les bits 4 et 5 du numéro de configuration contrôlent ces deux inversions séparément. `--reverse` inverse le parcours des 64 cas et l’ordre des deux méthodes GPU. Il conserve tous les croisements.
- **Couverture réelle.** Sur chaque bord de chaque écran et pour chaque configuration, il faut au moins un pixel où les deux objets couvrent le fond et où changer la priorité change la couleur finale. Par processus, les 192 paires mesurées comptent 18 864 témoins à gauche, 18 816 à droite, 18 096 en haut et 18 144 en bas. Un coin peut contribuer à deux bords.
- **Tolérance nulle.** Les [deux cibles Vulkan](../../experiments/gpu-probe/src/native_video/vulkan.rs) `Rgba8Uint` sont effacées à zéro et réutilisées. Chaque sortie est copiée dans une zone différente avant réécriture. Le pas de 1 024 octets par ligne respecte [l’alignement des copies](https://www.w3.org/TR/webgpu/#gputexelcopybufferlayout) sans remplissage. Aucun filtrage, changement d’échelle ou mélange matériel. Le premier écart de couleur indique voie, configuration, panneau, position et couleurs observée et attendue.

Les tests CPU vérifient les 64 paires, les quatre bords de chaque panneau, les effets indépendants des deux inversions et l’ordre des octets. Ils refusent une longueur tronquée, des panneaux échangés et des changements d’un bit, y compris au raccord et sur l’alpha. Huit tests réussis avec la fonctionnalité, dont les cinq tests historiques d’[EXP-0018](EXP-0018-atlas.md). Les cinq réussissent également sans elle. Formatage et Clippy strict validés. Sans la fonctionnalité, `--native-video` demande explicitement de recompiler. Le mélange des modes `--atlas --native-video` et les options répétées sont refusés.

## Reproduire sur PC

Depuis la racine du dépôt avec le répertoire cible Cargo standard.

```powershell
cargo test --locked --release -p gpu-probe --features native-video
cargo build --locked --release -p gpu-probe --features native-video
foreach ($n in 1..5) {
    [string[]]$options = if ($n % 2 -eq 0) { '--native-video','--reverse' } else { '--native-video' }
    & ./target/release/gpu-probe.exe @options
    if ($LASTEXITCODE -ne 0) { throw "Échec de la sonde au passage $n" }
}
```

Chaque processus vérifie 16 paires de chauffe puis mesure 192 paires, soit trois cycles complets. Le prédicat de fin exige trois mesures de chaque configuration. En comptant la chauffe, `208 × 98 304 = 20 447 232` pixels sont comparés par voie à chaque exécution. Le dernier message doit être `native_complete configs=64 phases=16 checked_each=20447232 checked_total=61341696 pixels=ok`.

## Durées sur Windows

Windows 11 build 26300, Ryzen 7 7745HX, GeForce RTX 4070 Laptop GPU, Vulkan 596.36, wgpu 31.0.1, Rust 1.100.1 MSVC, profil `release`. Cinq processus successifs en ordre normal puis inverse en alternance. Durée totale par processus de 0,69 à 2,45 s, initialisation comprise. Aucun contrôle des fréquences ou de la charge externe.

**Microsecondes par paire.** Chaque percentile est au rang entier supérieur dans les 192 mesures d’un processus. Les colonnes P50, P95 et P99 donnent les médianes des cinq percentiles correspondants. La plage couvre les cinq P50. Le maximum est le plus élevé des cinq processus. Avec cet effectif, P99,9 donne déjà le maximum.

| Intervalle | P50 | Plage des P50 | P95 | P99 | Max |
|---|---:|---:|---:|---:|---:|
| `cpu_prepare` | 0,50 | 0,40–0,50 | 0,80 | 1,00 | 1,60 |
| `cpu_video_pair` | 944,60 | 943,20–951,50 | 1 213,80 | 1 693,50 | 1 848,50 |
| `cpu_copy_pair` | 8,00 | 7,70–12,60 | 10,90 | 19,60 | 38,50 |
| `cpu_write_texture` | 45,40 | 44,90–46,60 | 52,10 | 58,10 | 81,80 |
| `cpu_encode` | 51,90 | 51,10–55,00 | 65,20 | 99,40 | 118,70 |
| `cpu_upload_through_submit` | 134,30 | 131,80–140,80 | 159,20 | 218,10 | 259,40 |
| `sync_upload_through_readback` | 334,90 | 324,40–342,50 | 388,80 | 613,90 | 860,40 |
| `gpu_copied_pair` | 6,14 | 5,12–6,14 | 6,14 | 6,14 | 6,14 |
| `gpu_composed_pair` | 6,14 | 6,14–6,14 | 6,14 | 7,17 | 7,17 |

`cpu_prepare` met à jour registres et attributs. Les palettes et les tuiles ont été initialisées avant la boucle. `cpu_video_pair` rend les deux panneaux. `cpu_copy_pair` réunit leurs octets dans le tampon d’envoi réutilisé. `cpu_write_texture` mesure l’appel à [Queue::write_texture](https://docs.rs/wgpu/31.0.1/wgpu/struct.Queue.html#method.write_texture). Cette étape peut employer une allocation temporaire. Elle ne chiffre pas le transfert matériel isolé.

`cpu_encode` prépare quatre passes et les copies de contrôle. `cpu_upload_through_submit` commence avant `write_texture` et finit au retour de la soumission. `sync_upload_through_readback` commence au même instant et attend l’accès CPU aux deux résultats GPU. Le calcul du témoin et les comparaisons sont postérieurs. Les durées se recouvrent. Les deux lignes GPU additionnent chacune les horodatages des deux passes de sa méthode, hors transfert préalable et copies de contrôle. Les médianes proches ne suffisent pas à départager les shaders.

## Empreinte

| Élément réutilisé | Octets utiles |
|---|---:|
| Deux écrans de `Video` | 393 216 |
| [Mémoire vidéo simulée](../../crates/sky-nds/src/video/memory.rs) | 671 744 |
| Tampon d’envoi hôte | 393 216 |
| Référence scalaire hôte | 393 216 |
| Texture source et deux textures de destination | 786 432 |
| Relecture des quatre sorties et huit horodatages | 786 496 |
| Résolution des horodatages | 64 |

Ces tailles excluent le placement matériel, les allocations temporaires et les autres données du moteur. `scene_inline=19600` inclut les registres et les champs directs de la scène, sans les allocations pointées. Sur Windows, lancement par `Start-Process` sans fenêtre et lecture des compteurs après `Refresh()` toutes les 10 ms environ. Les maxima observés de [mémoire résidente](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.peakworkingset64) vont de 142,42 à 142,57 Mio. Les maxima échantillonnés de [mémoire privée](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.process.privatememorysize64) vont de 264,28 à 266,00 Mio. Ces compteurs concernent le processus entier, pilote compris. Ils ne s’additionnent pas.

## Vérification Android et limites

**VERIFIED · Thor ARM64, Android 13, Adreno 740, pilote Vulkan 69e13475cb.** Trois passages au repos en mode normal, inverse, puis normal. Par passage, 16 chauffes, 192 paires mesurées et 61 341 696 pixels vérifiés, sans écart. Médianes des trois P50 en microsecondes, 32,24 pour `write_texture`, 37,08 pour la paire GPU transférée et 42,92 pour la paire recomposée, 885,99 aller-retour synchrone. Les quatre bords ont respectivement 18 864, 18 816, 18 096 et 18 144 échantillons par passage. Température et consommation non mesurées. Aucun affichage ou accès à une partie.

Sur Thor disponible, construire le même binaire ARM64 en `release` avec `--features native-video`. Prévoir trois processus hors écran, ordre normal, inverse, normal. Conserver le modèle GPU, le pilote, les compteurs des quatre bords, les trois fins de contrôle et les percentiles. Vérifier les conditions d’alimentation et de température avant et après. L’absence de compteurs GPU laisse `gpu_copied_pair=unavailable` et `gpu_composed_pair=unavailable`. Une erreur de Vulkan, de format, de synchronisation ou de pixels invalide le passage. Dans ce cas, conserver le test logiciel seul et signaler la voie Vulkan non qualifiée.

La sonde ne mesure ni présentation sur deux surfaces, ni rafraîchissement physique, ni jeu complet. Pour les périodes sur appareil, suivre [EXP-0004](EXP-0004-thor.md). La scène ne couvre pas la 3D, les captures vidéo DS ou le redimensionnement vers les dalles. Les charges diffèrent d’[EXP-0023](EXP-0023-video.md). Comparer leurs durées comme une évolution du moteur serait trompeur.

---

## TLDR

- Sur le PC testé, les deux images complètes correspondent au témoin à chaque passage, même aux quatre bords et après permutation des écrans.
- La copie CPU des deux images prend 8,00 µs en médiane. L’appel d’écriture de texture prend 45,40 µs.
- Les trois comparaisons ARM64 passent sur la Thor. Ce banc ne valide aucune cadence physique.
