# TEST-004 · Référence privée du menu

**VERIFIED · Windows x86-64, Rust 1.100.1, release, 28 décembre 2026.** Les trois parcours avec zéro, une et deux sorties concordent avec la référence privée. Les modifications d'ordre, d'état logique, de couleur et de masque du texte sont distinguées à leur première étape. Les fichiers d'entrée, captures et observations restent hors de Git.

## Capture et comparaison

Le [banc de régression](../../apps/desktop-player/src/session/tests/menu/regression.rs) reprend les commandes et les 125 points de passage de [GAME-001](M03-game.md). Une simulation neuve, sans slot ni fenêtre, produit un [journal REPLAY-001](M02-replay.md) de 221 594 octets. L'identité de la source est vérifiée séparément. Le contexte du journal identifie aussi la version du lecteur, la langue française, le démarrage sans sauvegarde, le pas maximal de 32 cycles et la révision du protocole de menu.

Les 3 690 trames donnent 7 380 admissions puis une fin. La trame 1 correspond au temps 0. À chaque temps, les deux actions avant simulation décrivent les boutons résolus puis l'état du stylet, y compris les relâchements. Leurs champs d'observation correspondent aux effets après ce pas.

1. Rang pair, temps invité, lectures de cartouche, empreinte audio, registres visibles, CPSR, interruptions, compteurs, masques et veille des deux processeurs.
2. Rang impair, empreintes des deux panneaux natifs ordonnées haut puis bas. Les observations utilisent les huit premiers octets de SHA-256, entiers sérialisés en petit-boutiste. Ces valeurs ne permettent aucune reprise d'état.

Le fichier est créé exclusivement à la demande sur un chemin neuf, synchronisé puis relu. La vérification refuse l'absence du journal, une mauvaise identité, une altération ou une troncature. Elle relance le parcours depuis le fichier d'intervalles indépendant puis compare les journaux complets, sans injecter les observations dans la simulation. Les positions des actions et leurs effets sont contrôlés même en cas d'état final identique.

Les empreintes n'établissent pas l'égalité absolue des images. Aux 125 points privés, la comparaison pixel par pixel reste obligatoire sur les deux panneaux. Le masque blanc de la zone de description française qualifiée par [ROM-005](M03-language.md) est distingué des autres altérations. Ce test contrôle les pixels du texte affiché, sans faire d'analyse linguistique.

## Contre-exemples

| Modification en mémoire | Premier écart attendu et observé |
|---|---|
| Permuter boutons et contact au premier appui du stylet, sans changer l'état final | Entrée de la trame 1 388, rang 2 774 |
| Modifier le compteur d'instructions ARM9 | Effet logique de la trame 1 302, rang 2 602 |
| Inverser un bit du dernier pixel du panneau haut | Couleur, panneau 0, indice 49 151, puis effet image de la trame 1 302, rang 2 603 |
| Inverser un bit du premier pixel blanc de la zone de description du panneau bas | Masque de texte au point modifié, puis effet image de la trame 1 302, rang 2 603 |

Chaque modification part des données privées vérifiées et est retirée avant la suivante. Le témoin restauré concorde de nouveau. La campagne synthétique ordinaire contrôle aussi la priorité du premier écart lorsque deux effets divergent.

## Coût du sous-parcours J02

Un passage par configuration. La vérification complète dure 88,23 s. La référence sans observation intermédiaire ne conserve que les durées et un contrôle final. Elle retrouve le même état final que les trois parcours instrumentés, y compris l'audio et les deux images. Avec zéro sortie, les deux panneaux sont tout de même calculés. Avec une ou deux sorties, les fenêtres Windows restent masquées.

| Sorties | Durée complète | Menu, 2 511 pas | Pas de menu médian / P95 | Maximum | Encodage et comparaison du journal |
|---|---:|---:|---:|---:|---:|
| 0 sans collecte intermédiaire | 25,406 s | 17,034 s | 6,720 / 9,767 ms | 17,777 ms | Sans objet |
| 0 | 22,053 s | 13,237 s | 4,608 / 7,380 ms | 11,397 ms | 2,013 ms |
| 1 | 19,572 s | 12,286 s | 4,255 / 6,910 ms | 16,998 ms | 1,663 ms |
| 2 | 21,145 s | 14,229 s | 4,361 / 9,393 ms | 56,353 ms | 1,863 ms |

Les durées complètes comprennent le chargement, la simulation, la présentation éventuelle et les vérifications intermédiaires. Le chronométrage par pas exclut les lectures des témoins, leur comparaison et le calcul des empreintes. L'encodage final est mesuré séparément. Le passage sans collecte a été le plus lent. La variation de charge du poste empêche d'isoler le surcoût des observations par différence. Les deux sorties ont dépassé le budget de 16,666 ms sur 29 pas de menu. Aucune conclusion de fluidité en fenêtre visible, sur Android ou Thor.

## Rejouer

Utiliser les mêmes quatre entrées locales que pour GAME-001 et un journal existant pour la vérification. Pour constituer une nouvelle référence, choisir un fichier neuf dans un dossier privé ignoré, puis lancer séparément le test de capture. Ne jamais remplacer automatiquement un témoin en cas de divergence.

```powershell
cargo test --locked --offline -p sky-desktop --bin sky-desktop replay_catches
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_INPUTS = $commands
$env:SKY_MENU_FRAMES = $frames
$env:SKY_MENU_JOURNAL = $journal
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --release --locked --offline -p sky-desktop --bin sky-desktop private_replay_and_detect_first_difference -- --ignored --nocapture --test-threads=1
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Regression failed' }
```

Capture initiale uniquement, après définition des mêmes variables et avant la première vérification du fichier neuf.

```powershell
cargo test --release --locked --offline -p sky-desktop --bin sky-desktop private_record_reference -- --ignored --nocapture --test-threads=1
```

---

## TLDR

- La référence correspond aux trois configurations de sortie.
- Quatre écarts provoqués sont détectés séparément et la restauration est vérifiée.
