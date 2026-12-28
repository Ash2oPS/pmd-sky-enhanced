# GAME-001 · Trois démarrages du menu français sur Windows

**VERIFIED · Windows x86-64, Rust 1.100.1, release, 28 décembre 2026.** Trois démarrages sans slot ont reproduit la même navigation sur 3 690 trames chacun. Chaque parcours a retrouvé les 125 paires d'images privées dans le bon ordre et les mêmes transitions. Les trois parcours ont utilisé une, deux puis une fenêtre Win32 masquée.

## Protocole

Le [banc de session](../../apps/desktop-player/src/session/tests/menu.rs) crée à chaque passage une cartouche, une simulation, des commandes et des fenêtres neuves dans le même processus. L'image EU et son empreinte connue sont explicites. Aucune sauvegarde personnelle, aucun slot, aucun périphérique sonore ni entrée système. La révision de la sauvegarde invitée reste à zéro. Chaque pas calcule les deux écrans natifs. Le chemin de présentation appelle le [lecteur Windows](../../apps/desktop-player/src/session.rs) à l'échelle entière 1.

1. Rejouer les intervalles privés du lecteur en ligne de commande. Les impulsions clavier passent par les événements de la session. À la première descente, retirer le focus, vérifier qu'aucune trame n'avance, rétablir le focus et appliquer le geste. Le premier choix, le deuxième choix, le sous-menu, le retour et le second retour sont contrôlés aux trames 1 180, 1 268, 1 302, 1 348 et 1 494.
2. Alterner les directions de la croix par rapports XInput synthétiques. Vérifier cent changements, tous les douze pas à partir de la trame 1 506. Chacune des deux sélections réapparaît exactement cinquante fois.
3. Vérifier dix consultations de détail, alternativement par clavier et par souris, puis dix retours. Les contacts utilisent le panneau tactile et ses coordonnées de fenêtre. Contrôler les ouvertures à partir de la trame 2 734 et les retours à partir de 2 790, par pas de cent. Un appui maintenu est distingué d'un nouveau front.
4. Aux 125 points, comparer exactement les 98 304 pixels natifs à la paire BMP privée, puis vérifier les pixels des tampons clients dans chaque fenêtre. En cas d'écart natif, indiquer la première trame, le panneau et la position. Une altération synthétique du premier pixel du panneau haut puis du dernier pixel du panneau bas est détectée séparément.

La [vérification de la langue](M03-language.md) et le [contrôle de composition](M03-video.md) qualifient les trois premiers états du menu. Les autres captures de référence proviennent du même moteur en ligne de commande. L'essai vérifie l'intégration Windows à commandes égales.

## Effets ordonnés

Chaque pas compare les commandes reçues aux intervalles et vérifie le nombre de cycles et de trames. Les deuxième et troisième passages sont confrontés au premier, trame par trame. La comparaison porte sur les échantillons de commande, l'horloge, les lectures de cartouche, les registres visibles des deux processeurs, le CPSR, les compteurs d'instructions et d'interruptions, les masques, la veille et les empreintes des deux écrans et de l'audio. Les empreintes servent uniquement à détecter un changement dans le processus. Aucun journal privé n'est publié.

Les trois passages ont chacun donné 540 changements d'image entre trames adjacentes, 2 067 101 100 cycles de bus, 1 253 782 lectures cartouche et 19 345 / 46 465 interruptions ARM9 / ARM7. Aucun écart sur les effets suivis. Les 375 comparaisons exactes portent au total sur 36 864 000 pixels natifs, puis autant de pixels clients.

## Durées observées

Le démarrage couvre les 1 179 premiers pas. La mesure du menu couvre les 2 511 suivants. Les durées par pas incluent les commandes à l'échéance, la simulation, les deux rendus et la copie vers les fenêtres. L'ouverture de la cartouche, les lectures des fichiers témoins et les calculs des empreintes sont hors de ces chronomètres. La colonne « copie » donne la médiane de présentation sur les 3 690 pas.

| Passage | Chargement | Démarrage médian | Menu médian | Menu P95 | Maximum menu | Menu au-delà de 16,666 ms | Copie médiane |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1 · combiné | 204 ms | 3,980 ms | 4,011 ms | 6,316 ms | 21,595 ms | 1 | 61 µs |
| 2 · séparé | 187 ms | 3,564 ms | 4,277 ms | 6,965 ms | 14,776 ms | 0 | 94 µs |
| 3 · combiné | 207 ms | 5,450 ms | 5,788 ms | 10,313 ms | 32,747 ms | 6 | 102 µs |

Les trois campagnes ont duré 17,36 s, 17,90 s et 24,40 s, validations comprises, sans attente de présentation. Le dernier passage a aussi dépassé le budget douze fois au démarrage. Ces mesures n'isolent ni la contention de l'hôte ni le coût des glyphes. Deux formes de présentation concordent sur leurs résultats. Ces trois passages ne classent pas leurs performances.

## Rejouer

Donner explicitement l'image, son empreinte indépendante, le fichier d'intervalles et le dossier des BMP privés numérotés. La vérification synthétique ne dépend pas de ces entrées.

```powershell
cargo test --locked --offline -p sky-desktop --bin sky-desktop menu_checkpoints
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_INPUTS = $commands
$env:SKY_MENU_FRAMES = $frames
if ((Get-FileHash $image).Hash -ne $sha256) { throw 'Unexpected source' }
cargo test --release --locked --offline -p sky-desktop --bin sky-desktop session::tests::menu::private_menu_three_cold_starts -- --ignored --exact --test-threads=1 --nocapture
if ($LASTEXITCODE -or (Get-FileHash $image).Hash -ne $sha256) { throw 'Menu campaign failed' }
```

**Limites.** Le périmètre couvre le démarrage sans slot de J01 et la navigation native accessible depuis le premier menu de [J02](../performance/BENCHMARKS.md). La reprise de slot, les listes défilantes et confirmations de scènes ultérieures restent hors du parcours. Le banc ne vérifie pas les touches physiques, le retour du système après une perte de focus réelle, le son audible, la cadence visible ou la consommation au repos. Il n'établit pas l'exhaustivité des services matériels ni l'exactitude de la RAM entière. Android et Thor ne sont pas inclus dans cette vérification Windows.

---

## TLDR

- Trois démarrages, cent changements et dix consultations par démarrage, sans écart observé.
- Sept pas de menu dépassent 16,666 ms au total. La cadence en fenêtre visible reste à mesurer.
