# EXP-0058 · Indicateurs en haut à gauche et transparence en donjon

**Vérifié en local sur Windows le 27 décembre 2026.** La [course et les changements de page](EXP-0055-scroll.md) restent en donjon étendu pendant les 3 909 images de la série 2 914 à 6 822, en 1 920 × 1 080, facteur 5. Aucun écart sur les pixels de terrain comparés. La première transition de luminosité dure 21 images. Le [lecteur](../../crates/sky-nds/src/video/presentation/layers.rs) isole les indicateurs sur les 3 888 autres images. Il ne montre aucune donnée d’équipe supposée lors des deux changements de membre où les nombres sont momentanément absents.

## Séparation des plans

Dans ce profil européen, les huit premières lignes du moteur A contiennent les indications d’étage, de niveau et de PV. Les [registres DS et règles de composition](https://mgba-emu.github.io/gbatek/#ds-video) donnent les priorités. La hauteur, les trois segments et le contrôle de propriété ont été mesurés sur la partie locale. Les deux lignes suivantes doivent être libres de ce plan. Le décor et les objets visibles sous ces huit lignes sont recalculés. Toute différence extérieure aux pixels qualifiés invalide la séparation. La lecture [d’équipe](EXP-0039-party.md) vérifie séparément le changement de cible.

Le [rendu de référence](../../crates/sky-nds/src/video/presentation.rs) garde les coordonnées originales. Seul le [paquet](../../apps/android-player/src/packet.rs) déplace la bande de 248 × 8 pixels vers le bord supérieur gauche. En 1080p, le premier pixel est à (32, 27) et la réserve finit à la ligne 67. Les listes de [Capacités](EXP-0056-moves-windows.md) et leurs actions utilisent un seul [groupe](../../apps/android-player/src/PlayerProjection.java) sous cette bande. Le message de combat reste en bas.

Une première version du déplacement transportait avec la fenêtre un fantôme du sol antérieur. La seconde banque de l’atlas conserve donc le premier plan en couleur et alpha séparés. Pour chaque pixel candidat, la composition GX sur le fond initial doit reproduire la valeur affichée sur la DS. La projection utilise la nouvelle banque seulement en présence d’alpha validé. Le chemin de référence reste opaque ou transparent et le toucher retrouve toujours le repère original.

## Contrôles

- Les tests Rust couvrent la présence partielle, la modification de la zone voisine, la recomposition et les autres motifs d’abstention. Les 309 tests de la bibliothèque, les quatre tests du lecteur et Clippy strict passent sur le poste.
- [Contrôles JVM](../../tools/android/tests/PlayerProjectionCheck.java) sur dix formats de 256 × 192 à 7 680 × 2 160. Les pages et actions de quatre à six lignes, le coin extrême, un trou transparent, un atlas trop étroit et le retour à la banque de gauche sont contrôlés. Les hit-tests ne confondent pas le décalage graphique de 256 pixels avec une coordonnée DS.
- Les 25 ensembles privés issus de JNI en 1080p ont été rejoués dans deux contextes OpenGL ES 3.2 locaux hors écran, AMD Radeon 610M et NVIDIA RTX 4070 Laptop. Le même programme GLSL que [le lecteur](../../apps/android-player/src/PlayerGl.java) a servi aux phases 32 768 et 65 536. Les 207 360 000 échantillons GPU au total concordent avec le mélange de référence arrondi au plus proche. Les deux GPU donnent les mêmes pixels.
- À la phase finale, le Canvas Android de contrôle sur PC est identique sur les dix vues sans mélange. Les quinze autres donnent 4 445 705 écarts de un au plus par canal RVB avec chaque GPU, uniquement dans les mélanges. Alpha identique. Ce résultat porte sur les pilotes PC. La mesure sur la Thor reste nécessaire.

Les scènes, commandes, captures et textures personnelles restent ignorées par Git. Une absence de données ou de profil laisse en place les pixels natifs.

---

## TLDR

- L’étage, le niveau et les PV restent ancrés en haut à gauche pendant la course et les pages de Capacités testées.
- Les fenêtres transparentes laissent voir le décor à leur nouvelle position.
- Les deux cartes graphiques du poste donnent le même résultat. Les essais physiques sur Thor restent ouverts.
