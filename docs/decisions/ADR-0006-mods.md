# ADR-0006 · Isoler les profils et les couches par rôle vérifié

**Accepted · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Des changements SkyTemple peuvent toucher des images, des tables, des scripts, la structure ou du code. Un nom de fichier ou un suffixe ne suffit pas pour autoriser le chargement. Les composants de mods ne doivent jamais obtenir de capacités système.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Modifier la base en place | Lecture directe | Retour en arrière et traçabilité fragiles |
| Superposer selon le dernier fichier | Simple pour les images | Masque conflits, changements de rôle et code embarqué |
| Monter des couches déclaratives vérifiées | Profil isolé, identité stable et refus avant publication | Inventaire fiable requis et coût du montage |

## Décision et justification

Accepter le montage immuable et l’identité de contexte, avec base indépendante. Le prototype accepte des substitutions graphiques et de données de rôle déjà connu. Refuser ce qu’il ne sait pas interpréter. Le profil suivant est intégralement préparé avant publication.

**Application du 30 décembre 2026.** Le [pack de visuels](../experiments/GFX-026-visuels.md) possède quatre flux de types fixes et des crédits. Le chemin des fichiers, le programme et la simulation restent sous le contrôle du lecteur. Un transfert HTTPS explicite peut alimenter le stockage privé. Seule une génération vérifiée est publiée et récupérée par le rendu entre deux images. Le [navigateur de SkyTemple](https://wiki.skytemple.org/index.php?title=SpriteCollab_Browser) illustre la consultation par espèce. Le besoin de bascule réversible correspond au modèle des [packs de Luanti](https://docs.luanti.org/for-players/texture-packs/). Le choix et la validation locale par forme évitent de réécrire la source.

## Conséquences et risques

Déterminer les rôles depuis l’inventaire validé de la base. Vérifier format, dépendances, conflits, version, ordre, limites et budget avant allocation coûteuse. Une modification de structure ou de code impose une nouvelle analyse locale. Ne jamais lancer un installateur ou un patch Python depuis le jeu.

Les rôles de test proviennent de l’appelant. Une dépendance implicite ou une entrée exécutable mal classée peut contourner la logique de remplacement. Le pic mémoire est mesuré sans archive compressée ni décodage graphique.

## Réévaluation

Compléter les contrôles par type et tester des profils fournis séparément aux cinq niveaux. Revoir la représentation si les tailles, les invalidations ou les reprises à chaud dépassent le budget. Aucune compatibilité universelle.

## Sources et expériences

[SkyTemple](../research/SKYTEMPLE.md), [matrice des cinq niveaux](../research/MOD_COMPATIBILITY.md), [résolution](../architecture/MODS.md) et [VFS](../architecture/VIRTUAL_FILESYSTEM.md).

[EXP-0001](../experiments/EXP-0001-cartridge.md) · [EXP-0006](../experiments/EXP-0006-vfs.md) · [EXP-0014](../experiments/EXP-0014-vfs-scale.md) · [EXP-0016](../experiments/EXP-0016-options.md)
