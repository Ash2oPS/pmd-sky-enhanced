# Import Android · Contrôle des trois maquettes

**Vérification finale Preview 0.3.7.** Les six couples ont été contrôlés à nouveau. L’écart par rapport aux rendus 0.3.6 se limite aux pixels du dernier chiffre de version. Les décalages de libellés restent dans les mêmes limites. La moyenne maximale par canal atteint 2,166 face aux maquettes.

**Nouvelle vérification Preview 0.3.6.** Les trois états en 1 920 × 1 080 et 960 × 540 ont été comparés côte à côte, à taille égale, avec les maquettes approuvées. Le texte en bas à droite affiche désormais la version livrée. L’écart maximal de position des libellés atteint deux pixels en grand et un en petit. Pour les six couples, l’écart moyen par canal reste inférieur à 2,17. Les deux tests passent. Ces rendus Canvas ne sont pas des captures physiques de la Thor.

**VERIFIED · Windows x86-64, JDK 17, Robolectric 4.16, Android API 35.** Le [dessin de l’import](../../apps/android-player/src/ImportPaint.java) est exécuté sur un `Canvas` Android avec le moteur graphique natif de Robolectric. Les deux tests passent. Les références et les résultats comparatifs restent privés.

## Comparaison visuelle

Le [banc](../../tools/android/tests/ImportPaintCheck.java) crée un bitmap Android ARGB 8888 et fournit au dessin une surface logique de 960 × 540. Il calcule les deux tailles séparément. Chaque paire conserve la maquette à gauche et le rendu Android à droite, avec les mêmes dimensions et sans redimensionnement de la capture. L’export en PNG n’intervient qu’après lecture des pixels Android.

Les trois états validés ont été contrôlés côte à côte aux deux tailles. La barre de copie montre 62 %. La version fournie au banc est v0.3.5-local. Le dessin utilise la police système et ajuste les largeurs de ligne. Le dessin de la cartouche, les couleurs des boutons, les libellés, les marges et la position de la version sont conservés. Une première comparaison a montré un halo trop clair. Des points intermédiaires dans le dégradé corrigent la différence d’interpolation.

| État | Taille | Écart absolu moyen par composante RVB sur 255 | Pixels avec une composante décalée de plus de 32 | Décalage maximal des bords de texte mesurés |
|---|---|---:|---:|---:|
| Choix du fichier | 1 920 × 1 080 | 1,636 | 23 488 | 2 px |
| Copie | 1 920 × 1 080 | 1,048 | 14 318 | 2 px |
| Incompatibilité | 1 920 × 1 080 | 2,055 | 31 059 | 2 px |
| Choix du fichier | 960 × 540 | 1,759 | 7 039 | 1 px |
| Copie | 960 × 540 | 1,196 | 4 363 | 1 px |
| Incompatibilité | 960 × 540 | 2,160 | 9 369 | 1 px |

Les écarts restants tiennent surtout aux formes des glyphes, à l’anticrénelage et aux arrondis des dégradés. Les contrôles portent sur tous les pixels et sur les bords visibles de six groupes de texte par état. Le banc signale une moyenne atteignant 3, une proportion de différences fortes atteignant 2 % ou un décalage de texte dépassant 3 pixels.

## États complémentaires et limites

Les erreurs d’accès au fichier et d’emplacement occupé reprennent la disposition d’erreur. Leurs textes distincts permettent de réessayer ou de quitter. Ces deux états ont été examinés séparément. La progression a été contrôlée à 0, 1, 62 et 100 %, en dessous et au-dessus des bornes puis au retour à zéro. Un état non reconnu est refusé.

Ce contrôle du dessin statique est indépendant des commandes, du sélecteur système et des animations. Il n’établit pas le rendu du pilote graphique de la Thor, ses polices ni l’alignement après changement d’échelle par la fenêtre. Aucun paquet, appareil ou fichier de jeu n’est nécessaire à ce banc.

## Rejouer

Le [script de contrôle](../../tools/android/tests/import-paint.ps1) réutilise la [préparation JVM hors ligne](../../tools/android/tests/import-flow.ps1) et ses caches locaux. Le dossier de référence contient les trois PNG `ready`, `busy`, `invalid` et leurs variantes préfixées `small-`. Choisir un chemin de sortie privé neuf.

```powershell
./tools/android/tests/import-paint.ps1 -Reference $references -Output $nouveauDossier
```

---

## TLDR

- Les trois états d’import concordent visuellement avec les maquettes aux deux tailles.
- Les tests portent sur le dessin Android exécuté sur PC.
