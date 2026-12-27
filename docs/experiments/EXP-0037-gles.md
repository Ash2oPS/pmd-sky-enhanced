# EXP-0037 · Présenter des rectangles en pixels physiques avec GLES 3

**Vérifié hors écran sur la Thor ARM64, le 27 décembre 2026.** Les 22 lectures de la surface de test concordent avec la référence CPU sur 9 612 pixels, soit 38 448 composantes RGBA. Les trois phases du premier lot concordent aussi avec le PC. Le test ouvre zéro fenêtre. Le résultat établit la justesse des pixels sur ce lot. Le débit réel à 120 Hz reste à mesurer sur les surfaces visibles.

## Périmètre du moteur

[PlayerGl.java](../../apps/android-player/src/PlayerGl.java) reçoit une surface Android déjà créée. [PlayerGlCheck.java](../../tools/android/tests/PlayerGlCheck.java) utilise le même rendu avec un tampon EGL hors écran, appelé `pbuffer`. La [construction du lecteur](../../tools/android/build.ps1) ne prend que les sources de son propre répertoire. La classe de test reste à l’extérieur de l’application.

La [planification](EXP-0036-pacing.md) choisit les instants et le poids des deux états. Le moteur de présentation ignore le temps, les entrées, la simulation et le contenu du jeu. L’hôte fournit les positions, l’atlas et l’ordre de dessin. Ce dernier doit déjà refléter les priorités souhaitées. Les [essais natifs Vulkan](EXP-0031-native-video.md) vérifient un autre chemin de transfert.

| Appel | Contrat |
| --- | --- |
| `PlayerGl(Surface, width, height)` | Sur le fil de rendu dédié, créer le contexte GLES 3 sans partage d’objets et la surface EGL. Le propriétaire conserve sa `Surface` Android. Un contexte EGL déjà courant sur ce fil empêche l’ouverture. |
| `resize(width, height)` | Appliquer les dimensions physiques au viewport et au shader. Fournir une taille positive correspondant à la surface active. Cette opération ne redimensionne aucune fenêtre. |
| `upload(pixels, width, height)` | Lire les `width × height` premiers entiers `0xAARRGGBB`, rangées du haut vers le bas. Une marge à la fin du tableau est admise. Appeler seulement si l’atlas change. |
| `draw(commands, count, phaseQ16)` | Valider 0 à 256 rectangles, interpoler les positions et soumettre le lot dans l’ordre. Le fond est noir opaque. Un lot vide l’efface aussi. Appeler `eglSwapBuffers` une fois. |
| `close()` | Sur le même fil, détacher le contexte de l’instance s’il est courant, détruire la surface EGL puis le contexte. Un second appel sur ce fil ne fait rien. |

Le fil doit rester réservé à cette instance entre l’ouverture et la fermeture. Le module n’installe aucun rappel de fenêtre. La [durée de vie de SurfaceHolder](https://developer.android.com/reference/android/view/SurfaceHolder.Callback#surfaceDestroyed(android.view.SurfaceHolder)) impose au propriétaire d’arrêter les soumissions et d’attendre la libération sur le fil de rendu avant de rendre la surface au système. Une perte de surface ou de contexte nécessite une nouvelle instance puis un nouvel envoi de l’atlas. Les erreurs d’argument sont signalées avant toute soumission du lot. Une erreur GL détectée ou un échange refusé ferme le moteur concerné et remonte une exception contrôlable par l’hôte. La fermeture peut aussi signaler une erreur de libération.

La connexion à l’affichage EGL est partagée avec un compteur synchronisé pour les deux panneaux. Le premier l’initialise et le dernier la libère. Chaque contexte détient ses propres objets, y compris les objets créés avant une erreur de construction. Aucune opération ne détache le contexte d’un autre fil. Le module ne libère ni la `Surface` Android ni le fil. La séparation des surfaces et des files est décrite par [AOSP](https://source.android.com/docs/core/graphics/arch-egl-opengl). La comparaison avec [Grafika](https://github.com/google/grafika/blob/master/app/src/main/java/com/android/grafika/gles/EglCore.java) a porté sur le cycle de vie EGL. Aucun code externe n’est embarqué.

Le contrat portable d’[initialisation EGL](https://raw.githubusercontent.com/KhronosGroup/EGL-Registry/main/sdk/docs/man/eglInitialize.xml) ne promet pas un compteur pour chaque initialisation répétée. [La terminaison d’une connexion](https://raw.githubusercontent.com/KhronosGroup/EGL-Registry/main/sdk/docs/man/eglTerminate.xml) affecte ses ressources. L’implémentation [Android 13, initialisation](https://android.googlesource.com/platform/frameworks/native/+/refs/tags/android-13.0.0_r1/opengl/libs/EGL/egl_display.cpp#236) et [terminaison](https://android.googlesource.com/platform/frameworks/native/+/refs/tags/android-13.0.0_r1/opengl/libs/EGL/egl_display.cpp#395) compte aussi les références système. Les deux sorties de ce module ne dépendent pas de deux initialisations séparées.

## Contrat des pixels

Chaque rectangle occupe dix entiers signés, dans l’ordre `srcX, srcY, srcW, srcH, fromX, fromY, toX, toY, dstWidth, dstHeight`. Toutes les origines sont en haut à gauche. La source est entièrement dans l’atlas. Les coordonnées de destination sont en pixels physiques et peuvent être négatives. La taille de destination reste fixe pendant le déplacement. Le rapport est exact si `srcW × dstHeight = srcH × dstWidth`. Un étirement est rejeté.

1. Pour chaque axe, calculer en 64 bits `⌊(début × (65 536 − q) + fin × q + 32 768) / 65 536⌋`, avec `q` entre 0 et 65 536 inclus. Les égalités à un demi-pixel s’arrondissent vers la valeur supérieure, y compris pour les nombres négatifs. Le mouvement est arrondi une seule fois.
2. Préparer une instance par rectangle visible, en conservant l’ordre. Un tampon Java direct et un tampon GPU de 8 192 octets chacun contiennent 256 jeux de huit entiers. [Le dessin instancié](https://raw.githubusercontent.com/KhronosGroup/OpenGL-Refpages/main/es3.0/glDrawArraysInstanced.xml) produit quatre sommets par rectangle dans un seul appel pour un lot visible. Le shader reconstruit les quatre coins avec l’indice du sommet.
3. Pour chaque pixel couvert, le shader retrouve le centre du pixel dans le rectangle initial, même après découpage à l’écran. Sur chaque axe, l’indice source vaut `origine + ⌊(2 × cellule + 1) × tailleSource / (2 × tailleDestination)⌋`. La taille maximale de destination est de 65 535 pixels par axe. Une source d’au plus 16 384 pixels conserve le numérateur dans un entier signé de 32 bits. Les dimensions de sortie et d’atlas respectent aussi les limites du pilote.
4. Le filtre est `GL_NEAREST`. [texelFetch](https://raw.githubusercontent.com/KhronosGroup/OpenGL-Refpages/main/es3.0/texelFetch.xml) lit un seul texel au niveau zéro. Le tampon direct en petit-boutiste présente les octets B, V, R, A à la texture RGBA8. Le shader échange rouge et bleu. Le contrat exige une transparence binaire, sans prémultiplication. L’alpha nul laisse voir la couche précédente et l’alpha 255 la recouvre. Le mélange, le tramage et le test de profondeur sont désactivés. Le moteur ne parcourt pas le tableau pour valider l’alpha à chaque envoi. Le pilote de comparaison le vérifie.
5. Le même objet de texture est réutilisé. À dimensions stables, `glTexSubImage2D` actualise les pixels. Une nouvelle taille redéfinit le stockage. La zone directe de transfert grandit seulement si nécessaire. L’atlas est borné à 16 777 216 texels, soit 64 Mio de données utiles au maximum, hors mémoire du pilote, du tableau source et du tampon de transfert. Il n’y a pas d’allocation Java explicite par rectangle ou par image en régime stable.

## Construire le DEX séparé

Depuis la racine du dépôt sous PowerShell. Le fichier `common.ps1` fournit les chemins SDK et JDK du même environnement que le lecteur. Le DEX est un programme de diagnostic indépendant sans activité, manifeste, clé de signature ou installation d’application.

```powershell
. ./tools/android/common.ps1
$egl=Join-Path $root 'target/evidence/egl'
$work=Join-Path $egl "replay"
$null=New-Item -ItemType Directory -Force -Path "$work/classes","$work/dex"
Invoke-SkyCommand "$jdk/javac.exe" @('-Xlint:all','-Werror','-encoding','UTF-8',
    '-source','8','-target','8','-bootclasspath',"$androidJar;$buildTools/core-lambda-stubs.jar",
    '-d',"$work/classes",'apps/android-player/src/PlayerTarget.java','apps/android-player/src/PlayerGl.java','tools/android/tests/PlayerGlCheck.java')
Invoke-SkyCommand "$jdk/jar.exe" @('cf',"$work/classes.jar",'-C',"$work/classes",'.')
Invoke-SkyCommand "$buildTools/d8.bat" @('--release','--min-api','26','--lib',$androidJar,
    '--output',"$work/dex","$work/classes.jar")
```

Le contrôle local utilise le JDK 17.0.21, `android.jar` de l’API 36 et les Build Tools 36.0.0. La compilation stricte des sept sources du lecteur au moment du test réussit, sans `PlayerGlCheck.class` dans leur sortie. Le DEX de contrôle reconstruit depuis le chemin du dépôt est identique octet pour octet à celui exécuté sur la console.

## Rejouer sans fenêtre

Utiliser seulement l’appareil de test autorisé et au repos avec sa variable `$serial` déjà configurée. Aucun réveil d’écran ni lancement d’activité. Le programme écrit ses résultats sur le flux standard. Ne conserver dans les rapports publics que les comptes et verdicts.

```powershell
Assert-SkyDevice $serial
$remote='/data/local/tmp/sky-gl-check-' + [guid]::NewGuid().ToString('N') + '.dex'
Invoke-SkyCommand $adb @('-s',$serial,'push',"$work/dex/classes.dex",$remote)
$entry="CLASSPATH=$remote app_process /system/bin org.skyfoundation.player.PlayerGlCheck"
Invoke-SkyCommand $adb @('-s',$serial,'shell',$entry)
```

Le programme construit son propre atlas de 8 × 6, avec une fin de tableau excédentaire, des couleurs dissymétriques et des texels transparents portant aussi des composantes de couleur. Le premier lot comprend dix rectangles et une cible de 27 × 21. Les phases 0, 32 768 et 65 536 correspondent au début, au milieu et à la fin. Un calcul scalaire CPU utilise des nombres doubles pour les positions et les centres de pixels. La sortie [glReadPixels](https://raw.githubusercontent.com/KhronosGroup/OpenGL-Refpages/main/es3.0/glReadPixels.xml) est retournée verticalement puis comparée sur les quatre composantes. Pour un [pbuffer, l’échange EGL](https://raw.githubusercontent.com/KhronosGroup/EGL-Registry/main/sdk/docs/man/eglSwapBuffers.xml) ne change pas la surface lue.

| Vérification sur Thor | Résultat |
| --- | --- |
| Cible principale, y compris relecture après rejet du deuxième rectangle, nouvel envoi, changement de dimensions d’atlas, 256 rectangles puis lot vide | 16 lectures de 567 pixels conformes |
| Seconde cible créée puis détruite sur un autre fil pendant que la première reste active | 3 lectures de 63 pixels conformes, première cible toujours utilisable |
| Nouvelle ouverture après fermeture répétée | 3 lectures de 117 pixels conformes |
| Erreurs de taille, de phase, de rapport, de bornes, de propriétaire et d’état | Les refus attendus ont eu lieu. Le lot invalide a préservé l’image précédente. |
| Comparaison Windows et Thor des trois premières images | 3 sur 3 empreintes calculées concordent |

Le verdict final attendu est `PASS windows=0 phases=3 rectangles=256 owners=2`. Le témoin couvre notamment les déplacements négatifs, les extrémités signées, les agrandissements, la réduction, le rapport non entier, le découpage et des superpositions de plusieurs couches au même pixel.

En complément sur le PC, un pilote local a confronté la fonction entière `interpolate` à `Math.round(a + (b − a) × q / 65 536)` avec différence calculée en double. Un million de cas concordent. Pour reconstruire la série, initialiser `s = 134213` et faire `s = 6364136223846793005 × s + 1` modulo 2⁶⁴ avant chaque essai. Utiliser les moitiés haute et basse comme coordonnées signées 32 bits et `q = indice modulo 65537`, indice commençant à zéro.

### Comparaison optionnelle d’un lot local

Le même point d’entrée accepte `compare W H AW AH N`. Les quatre tailles indiquent la sortie puis l’atlas. Les surfaces du pilote sont chacune bornées à 16 777 216 pixels. Fournir au programme par **entrée standard binaire** exactement `AW × AH` entiers d’atlas puis `10 × N` entiers de commandes, tous sur 32 bits en petit-boutiste. Aucune longueur interne ni marge. Fermer le flux pour signaler la fin. Utiliser une canalisation binaire conservant les octets, sans conversion de texte. Ce mode n’ouvre aucun fichier.

Il compare d’abord chaque pixel sur les trois phases puis émet seulement trois empreintes SHA-256, dans cet ordre. Chaque entrée du calcul est la succession des octets R, V, B, A de gauche à droite et du haut vers le bas, sans en-tête. Une entrée tronquée, excédentaire ou mal formée, ou une différence de pixels, échoue sans imprimer le contenu. Aucun atlas de jeu n’a servi à l’essai synthétique. Garder les données et les empreintes locales hors du dépôt.

## Comparaison complémentaire avec les scènes locales

Dix lots de rectangles produits par notre moteur sur Windows ont traversé un tube local jusqu’à la Thor. Les données restent en mémoire sur l’appareil. Sous Windows, la sortie texte de certains pilotes ADB s’arrête sur l’octet `0x1a`. Le transport qualifié envoie une chaîne Base64 sur `adb shell -T` et la décode directement dans le flux d’entrée de la sonde. Aucun fichier de jeu dans le stockage partagé ou le dépôt.

| Cible en pixels | Lots | Vérifications par lot |
| --- | ---: | --- |
| 1 920 × 1 080 | 4 | Début, moitié, arrivée |
| 3 840 × 2 160 | 1 | Les trois phases |
| 5 120 × 2 160 | 2 | Les trois phases |
| 3 440 × 1 440 | 1 | Les trois phases |
| 3 840 × 1 080 | 1 | Les trois phases |
| 7 680 × 2 160 | 1 | Les trois phases |

Chaque pixel de ces 30 lectures concorde avec le calcul scalaire Java, soit 193 190 400 positions. Les dix arrivées concordent aussi avec le dessin de référence Rust sur PC, ainsi que le début et le milieu d’un déplacement hors donjon et d’un déplacement en donjon. Le format physique de comparaison est RGBA de haut en bas. La lecture native des sources `u32` est BGRA sur ces deux processeurs, il faut permuter les octets bleu et rouge avant de comparer.

Quatre mouvements donnent trois empreintes distinctes chacun. Les six états statiques donnent chacun une seule empreinte. Les tests à très haute définition qualifient les tampons, y compris les limites physiques des petites cartes. Ils ne mesurent ni un moniteur externe, ni un taux de rafraîchissement. Les données dérivées et leurs empreintes sont privées.

## Ce qui reste à mesurer

Le pbuffer ne fait intervenir ni file d’une vraie fenêtre ni présentation par le compositeur. Il ne valide pas les pertes de fenêtre en pleine soumission, le délai de `eglSwapBuffers`, le débit d’envoi de grands atlas ou le maintien de 120 images distinctes par seconde. Le rendu conserve les tailles et l’ordre demandés. Une mauvaise correspondance de sprites, un changement de scène ou un élément qui ne doit pas bouger relèvent du producteur des rectangles.

Comparer sur appareil les délais par sortie et les images réellement présentées avec les [mesures double écran](EXP-0004-thor.md). Mesurer séparément envoi de texture, calcul des commandes, dessin et attente. Un compteur de lots ou le seul succès de l’échange ne suffit pas pour qualifier la cadence.

---

## TLDR

- Le moteur GLES 3 dessine les rectangles en un lot, avec des pixels nets et une transparence binaire.
- La Thor et le PC concordent sur les trois phases de référence. Les 22 lectures hors écran réussissent.
- La cadence visible à 120 Hz reste à vérifier avec les fenêtres du lecteur.
