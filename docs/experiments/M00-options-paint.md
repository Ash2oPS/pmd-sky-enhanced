# UI-004 · Captures actuelles du menu de pause

**VERIFIED sur PC · Windows x86-64, Rust 1.100.1, JDK 17, API Android 35, Robolectric 4.16.** Le [banc visuel](../../tools/android/tests/OptionsPaintCheck.java) rend la vue actuelle de pause à 1 240 × 1 080, avec la police du jeu et celle de repli Android. Les 320 zones de texte contrôlées sont visibles sans bord coupé. Aucun code de production ou dessin de l'interface n'a été modifié.

**Référence approuvée le 28 décembre 2026.** Les quatre sélections présentées avec l’écran supérieur ont été validées pour la comparaison sur Thor. Le dossier privé `private/options-preview/current` contient les fichiers de référence. Le banc refuse d’y écrire. Un nouveau rendu des quatre vues a été placé à droite de chacune des références, sans redimensionnement. L’inspection visuelle confirme la comparaison des pixels. Aucun écart sur les 5 356 800 pixels du panneau inférieur. Les images d’origine conservent leurs empreintes. La présentation physique reste à vérifier sur la Thor.

## Méthode

1. Vérifier localement le SHA-256 de la source EU fournie. Créer un dossier d'essai jetable et importer la cartouche avec le contrôleur du lecteur. Ouvrir le moteur JNI de test compilé sous Windows. Le banc ne lance ni activité de joueur, ni fenêtre, ni sortie audio. Le répertoire personnel de partie n'est jamais fourni au moteur.
2. Rejouer les commandes initiales jusqu'à la trame 1 180. Après chaque validation du [paquet](../../apps/android-player/src/PlayerFrame.java), conserver la première police reçue selon la règle de [PlayerActivity](../../apps/android-player/src/PlayerActivity.java). La première table est disponible à la trame 23. Le banc contrôle les 50 caractères distincts nécessaires aux libellés, aux valeurs, aux actions et aux aides. La table reste en mémoire.
3. Vérifier les 98 304 pixels natifs à la trame 1 180 face à la capture privée du menu français. Fermer le moteur et supprimer le répertoire temporaire. Reprendre le dernier paquet dans [PlayerBlitter](../../apps/android-player/src/PlayerBlitter.java) et [PlayerCanvas](../../apps/android-player/src/PlayerCanvas.java) pour obtenir l'écran haut à 1 920 × 1 080. Le support de surface est un canevas mémoire. Les éventuelles vues sœurs de l'activité, notamment l'étiquette de version, ne font pas partie de cette surface.
4. Appeler [PlayerOptionsView](../../apps/android-player/src/PlayerOptionsView.java) et son [dessin d'origine](../../apps/android-player/src/PlayerOptionsPaint.java) avec un canevas Android natif. Répéter chaque état avec une police absente pour obtenir la présentation de repli. La planche des quatre sélections et les paires de panneaux assemblent les captures sans redimensionnement. Elles ne proviennent pas d'une photographie ni d'une capture matérielle.

## Contrôle de cadrage

Le banc exerce les trois profils sonores, les deux dispositions, les deux demandes de cadence et les trois états de relief, y compris le cas indisponible. Il recherche les pixels de premier plan dans des zones distinctes pour le titre, la mention de pause, les quatre réglages, leurs quatre valeurs, les deux lignes d'aide et les quatre éléments des actions. Les zones évitent les flèches et les contours de panneaux. Le relevé mesure le minimum entre les pixels de la couleur du texte et le bord de leur zone de contrôle. Il exclut les ombres et l'anticrénelage partiel.

| Police | États | Zones contrôlées | Marge minimale |
|---|---:|---:|---:|
| Jeu, édition européenne | 10 | 160 | 8 pixels |
| Repli Android | 10 | 160 | 6 pixels |

L'inspection visuelle des sélections et des combinaisons longues n'a pas révélé de libellé coupé ou superposé. Ces mesures ne couvrent ni les polices propres à une autre version du système, ni une mise à l'échelle intermédiaire imposée par une surface réelle. Le [contrôle de cycle de vie](M00-options-host.md) vérifie séparément les commandes.

## Rejouer

Le [script](../../tools/android/tests/options-paint.ps1) réutilise le classpath JVM hors ligne de l'import, compile uniquement la bibliothèque hôte et limite le parallélisme à deux. Fournir l'image locale, son empreinte connue, les intervalles initiaux sans contact et le dossier contenant le BMP privé de la trame 1 180. Choisir un nom de relevé neuf. Les PNG restent sous le dossier privé ignoré par Git. Le script refuse un répertoire de destination existant.

```powershell
./tools/android/tests/options-paint.ps1 -Image $image -ExpectedSha256 $sha256 -InputPath $initialCommands -ReferencePath $frames -Run $run -CompareApproved
```

Le test produit vingt captures de la vue inférieure, la surface haute, les quatre paires de panneaux et la planche des quatre sélections. Avec `-CompareApproved`, il ajoute les quatre comparaisons de 2 480 × 1 080, référence à gauche et rendu à droite. Les intervalles d’entrée sont ceux de la reprise courte, jusqu’à la trame 891. L'empreinte de la source est vérifiée de nouveau en sortie.

---

## TLDR

- Les dix aides et les quatre réglages restent cadrés avec les deux polices sur PC.
- Les quatre références approuvées sont reproduites à l’identique sur PC. Le contrôle sur Thor reste ouvert.
