# ROM-005 · Du choix de langue aux pixels du menu

**VERIFIED, Windows x64, C2SP révision 0, 28 décembre 2026.** Les cinq langues européennes produisent les descriptions attendues aux trois mêmes étapes du menu. Les trois captures françaises complètes concordent avec la référence locale. Le profil de démarrage reste en français.

## Mesure et indépendance

Le [banc](../../crates/sky-nds/src/machine/tests/menu_language.rs) ouvre une machine neuve par langue. Il utilise les mêmes commandes du début à la trame 1 302. Le premier passage emploie les réglages français du lecteur sans les modifier. Pour les quatre autres, le seul choix différent est le [code de langue du profil synthétique](../../crates/sky-nds/src/spi/devices.rs). Ce chemin existe uniquement dans les tests. Les trois bits de langue changent dans les deux copies et les paramètres de démarrage, avec mise à jour des sommes de contrôle. Les compteurs, le niveau de luminosité, la calibration et le reste du profil sont préservés. Un [second calcul](../../crates/sky-nds/src/spi/tests.rs) contrôle les deux copies par le bus série. Les valeurs sont documentées dans les [réglages utilisateur DS](https://mgba-emu.github.io/gbatek/#language-and-flags-entry-064h).

Le [lecteur de ressources](M02-resource-reader.md) résout la table de messages et la police dans la source vérifiée. Le premier décalage d’une table borne son index, le dernier pointe juste après le fichier. Les décalages intermédiaires croissent strictement. Chaque chaîne se termine par un seul zéro. Les cinq tables passent ces contrôles sur 18 482 entrées chacune. Elles sont distinctes des [tables de scripts](EXP-0001-cartridge.md).

| Profil | Code de réglage | Indice observé en RAM | Octets des trois descriptions vérifiés | Pixels d’encre |
|---|---:|---:|---:|---:|
| Anglais | 1 | 0 | 152 | 1 589 |
| Français | 2 | 1 | 167 | 1 777 |
| Allemand | 3 | 2 | 179 | 1 981 |
| Italien | 4 | 3 | 177 | 1 794 |
| Espagnol | 5 | 4 | 172 | 1 723 |

Pour chaque description, la chaîne entière avec son terminateur est présente en RAM et quatre mots alignés en contiennent l’adresse. La [sonde de bus](M02-loop.md) observe les lectures de données ARM9 hors DMA depuis la trame 1 000, avec remise à zéro après chaque contrôle. La dernière valeur lue à chaque position du texte, hors terminateur, doit être identique à l’octet de la table. Les 847 octets des quinze descriptions concordent. Les deux pointeurs de police résolvent les 231 enregistrements et les 6 472 octets de la ressource d’origine. La comparaison des pixels reconstruit chaque masque depuis cette ressource, indépendamment du rendu et du [lecteur des fenêtres](EXP-0040-letters.md).

## Trois points de contrôle français

| Trame | Point de contrôle | Octets lus | Accents | Retours | Pixels d’encre |
|---|---|---:|---:|---:|---:|
| 1 180 | Première commande sélectionnée | 38 | 0 | 0 | 412 |
| 1 268 | Seconde commande sélectionnée | 72 | 3 | 1 | 745 |
| 1 302 | Première commande du sous-menu | 57 | 4 | 1 | 620 |

Le masque vérifie aussi l’absence de pixels blancs supplémentaires dans la zone des descriptions. Les lignes sont espacées de 13 pixels. La légende supérieure fournit une autre vérification de 429 octets et deux références en RAM au premier contrôle. Son titre centré, le saut de ligne vide, les huit libellés, les décalages de colonnes et les huit commandes de boutons sont contrôlés. Les boutons sont vérifiés par identifiant, position et surface occupée. Leur dessin est couvert par la comparaison intégrale des captures, sans second décodeur d’icônes.

Les [captures de référence](../../crates/sky-nds/src/machine/tests/menu_video.rs) et les deux panneaux recalculés donnent les mêmes 294 912 pixels français. Ces captures proviennent du lecteur local. Le témoin distinct de police et de messages fournit la contre-vérification du texte. Les autres langues sont qualifiées sur les descriptions, sans comparaison intégrale à une capture externe.

## Reproduction et bornes

Depuis PowerShell 7 avec Rust 1.100.1 MSVC. Employer la source et l’empreinte du [protocole privé](../TESTING.md). Les autres variables désignent le journal privé des commandes et le dossier contenant les trois BMP natifs.

```powershell
$env:SKY_MENU_IMAGE = $image
$env:SKY_MENU_SHA = $sha256
$env:SKY_MENU_INPUTS = $inputs
$env:SKY_MENU_FRAMES = $frames
cargo test --locked --offline -p sky-nds --lib busproof_eu
cargo test --locked --offline --release -p sky-nds --lib -- busproof_eu private_language --include-ignored --nocapture --test-threads=1
if ((Get-FileHash -LiteralPath $image).Hash -ne $sha256) { throw 'Image changed' }
cargo clippy --locked --offline -p sky-nds --tests -- -D warnings
```

Deux contrôles synthétiques en développement, trois tests en release avec l’essai privé, zéro échec. Les refus couvrent les troncatures, décalages et terminaisons erronés, le bouton inattendu, une commande inconnue et un glyphe dépassant sa largeur. Le test limite la table à 2 Mio et 20 000 décalages, les messages choisis à 512 octets et la police à 8 Kio. Les vues des fichiers restent empruntées. Les comparaisons portent sur une seule machine à la fois. Le passage optimisé des cinq langues dure 31,73 s avec un pic résident de 169 242 624 octets pour le processus de test, relevé par `PeakWorkingSet64` toutes les 20 ms. Le SHA-256 de la source reste inchangé.

Aucune nouvelle interface, aucune modification du choix par défaut ou de la sauvegarde. Les dialogues ultérieurs, les autres commandes de formatage et l’affichage Android ne sont pas qualifiés par ce test.

---

## TLDR

- Les cinq profils lisent la bonne table.
- Les accents, retours et commandes du menu français correspondent aux références locales des trois trames.
