# SIM-003 · Contrôle indépendant du premier fondu

**VERIFIED · Windows x86-64, Rust 1.100.1, 28 décembre 2026.** Les deux panneaux concordent sur six trames EU, dont les trames 38 et 39 consécutives et différentes. La comparaison porte sur **589 824 pixels** au total. Elle contrôle le rendu depuis la mémoire vidéo courante, sans valider le calcul des données par les processeurs invités.

## Méthode

Le [témoin scalaire](../../crates/sky-nds/src/machine/tests/scanout_checks.rs) part de l'image EU révision 0 vérifiée, sans sauvegarde, sans commande et sans fenêtre. La trame 1 est le premier appel à `frame` suivant l'ouverture. La simulation utilise le pas courant d'au plus 32 cycles et active le calcul des deux écrans à chaque étape.

Avant chaque appel contrôlé, le témoin lit les registres et les [mémoires physiques](../../crates/sky-nds/src/video/memory.rs) de tuiles, de palettes et d'attributs d'objets. Il calcule la prédiction complète avant la production des pixels natifs. L'accès brut en lecture seule existe uniquement dans les tests. Le témoin ne consulte ni la table de pages du moteur, ni son décodeur de tuiles, ni son compositeur. Les principes d'adressage sont documentés dans [GBATEK, mémoire vidéo](https://mgba-emu.github.io/gbatek/#ds-memory-control---vram) et les [références du banc vidéo](EXP-0023-video.md).

1. Vérifier le routage des panneaux, le mode texte du moteur B, les banques C et H, l'absence de fenêtres, de mosaïque, d'objet actif et de mélange applicable. Refuser les configurations hors du sous-ensemble décrit.
2. Pour chaque point, déduire séparément pour les quatre fonds sa position défilée, le bloc de carte, la tuile, les retournements, l'indice à 4 ou 8 bits et sa palette normale ou étendue. Un indice nul est transparent.
3. Ordonner les candidats depuis le premier plan par priorité puis numéro de fond. Conserver le premier opaque ou la couleur de fond. Convertir les composantes avec la luminosité générale. Pour le moteur A, vérifier que le réglage de luminosité impose le blanc complet. Les plans masqués par ce blanc ne sont pas qualifiés.
4. Après le pas invité, comparer tous les points des panneaux physiques haut et bas. Inverser ensuite un bit dans chacune des deux prédictions, séparément, et vérifier la première divergence en panneau, colonne et ligne. Ne jamais écrire dans la simulation.

## Résultats

- Trames 38, 39, 40, 41, 50 et 66, chacune à 256 × 192 par panneau. Le panneau haut est non uniforme aux six points. Les trames 39 et 40 concordent entre elles. Le passage 38 → 39 et le passage 40 → 41 changent l'image. Le panneau bas est blanc.
- Par trame, 49 152 points opaques de BG3 et 147 456 échantillons transparents sur les trois autres fonds. Aucun chevauchement opaque dans cette phase. Les douze erreurs provoquées sont retrouvées au point attendu.
- Le cas synthétique superpose deux tuiles, dont une retournée. Il contrôle une priorité différente, une égalité départagée par numéro, la transparence, la couleur de fond et l'inversion des panneaux. Quatre essais négatifs refusent mode, objet, banque ou effet non couvert.
- Deux passages release donnent entre 1,59 et 2,36 ms par prédiction CPU des deux panneaux, allocation incluse. Ce coût supplémentaire est propre au banc. Aucun appel au GPU hôte.

## Rejouer

Les deux tests synthétiques sont ordinaires. Le troisième est privé, exclu par défaut et ne produit aucun fichier. Les trois passent en debug et release. Les commandes suivantes emploient le chemin local autorisé et l'empreinte connue. Retirer `--release` pour le profil debug.

```powershell
$env:SKY_SCAN_IMAGE = $image
$env:SKY_SCAN_SHA = $sha256
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --locked --offline --release -p sky-nds --lib scanout_checks -- --include-ignored --nocapture --test-threads=1
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Scanout check failed' }
```

**Limites.** La prédiction suppose que les entrées pertinentes au début de la trame suffisent pour cette phase. Cet essai ne qualifie ni les effets à mi-ligne ni les scènes avec objets actifs, le menu, les captures d'une DS physique ou le comportement sur Android et Thor. Il ne couvre pas les services de démarrage et leurs éventuels effets manquants.

---

## TLDR

- Les deux panneaux correspondent à la prédiction indépendante aux six points du fondu.
- Le chevauchement et l'inversion des écrans sont contrôlés sur données synthétiques.
