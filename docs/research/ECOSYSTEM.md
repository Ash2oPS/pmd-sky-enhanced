# Ce que les projets existants changent pour le nôtre

**Synthèse du 27 décembre 2026.** Les projets publics apportent des exemples crédibles de portages spécialisés, de gestion de la seconde dalle, d’édition des données et de génération de code. Aucun des parcours examinés ne certifie l’ensemble demandé sur la Thor. Les [références](REFERENCES.md) indiquent où retrouver la révision, le langage, la licence observée, la plateforme, la source de chaque conclusion et les limites d’accès.

## Vérifier séparément les cinq paris du projet

| Pari | Ce que montre l’existant | Résultat propre et portée |
|---|---|---|
| Le profil EU est identifiable | [pret et pmdsky-debug](DECOMPILATION.md) exposent plusieurs régions. Des écarts d’adresse différents au sein d’un seul module excluent une translation constante depuis les USA. | **VERIFIED.** La [cartouche personnelle](../experiments/EXP-0001-cartridge.md) correspond au manifeste EU, à la révision 0 et à la structure des cinq tables de langues. Le français affiché, les pointeurs de fonction et le comportement complet ne sont pas prouvés. |
| Il est possible de recompiler | [SkyRecompiled](RECOMPILATION.md) prévoit C2SP. Le port exige des services et des révisions associées. [pmd-space et les autres chaînes](EXISTING_PROJECTS.md) font des choix de région et d’hôtes différents. | **VERIFIED.** Cinq blocs produits en Rust et un repli interprété reproduisent les effets des témoins synthétiques dans [EXP-0020](../experiments/EXP-0020-generated.md). La première lecture de contrôle du jeu dépend déjà d’un état initial non observé. |
| Rust est viable sur les deux hôtes | [DSRecomp et MKDSrust](RECOMPILATION.md) montrent des aspects différents de la génération et du déploiement. [Rust sur Android](RUST_TOOLCHAIN.md) exige encore l’outillage natif. | **VERIFIED.** Calculs, génération, fichiers, options et rendu exécutés en ARM64. Les [comparaisons de langage](RUST_FEASIBILITY.md) justifient un cœur Rust et des exceptions réduites. La couverture d’un jeu entier reste **UNKNOWN**. |
| Les deux écrans sont utilisables | [WatermelonDS, melonDS Android et Eden DS](AYN_THOR.md) fournissent des cas d’utilisation et de repli. [Les API](ANDROID.md) documentent la destination, pas l’ergonomie. | **VERIFIED.** Deux couches Vulkan détectées, cadences distinctes et recréation de l’activité dans [EXP-0004](../experiments/EXP-0004-thor.md). La synchronisation à 120 Hz et l’autonomie en jeu restent **UNKNOWN**. |
| Les contenus peuvent évoluer | [SkyTemple](SKYTEMPLE.md) modifie des ressources et aussi des structures ou fonctions. [Les émulateurs](SAVE_FORMATS.md) n’utilisent pas tous la même enveloppe. | **VERIFIED.** Les couches de test refusent les rôles inconnus. La publication privée a fonctionné sur données artificielles. [Les cinq niveaux](MOD_COMPATIBILITY.md) et le retour effectif dans WatermelonDS restent à qualifier. |

## Quatre pièges vérifiés

1. **Compter les modules.** Les 36 entrées ARM9 utilisent six adresses de base distinctes. Quatre entrées vides expliquent pourquoi une chaîne peut n’en traiter que 32. L’identité région, mode, contenu et génération doit accompagner chaque décision de réutilisation. [Justification](DECOMPILATION.md).
2. **Confondre méthode et artefact.** Une technique de génération, les services attendus par sa sortie, les banques produites et l’exécutable lié peuvent avoir des provenances différentes. Les [notices](LICENSES.md) motivent le choix d’une génération indépendante.
3. **Déduire les performances du PC.** Le coût du changement de ressources et des appels de dessin diffère entre la RTX 4070 et l’Adreno 740. Retenir les mesures de la [cible réelle](../experiments/EXP-0018-atlas.md) pour le budget mobile. Les [outils de profilage](OPTIMIZATION.md) ne voient pas toujours les mêmes étapes d’une image.
4. **Prendre la fin du calcul pour une preuve suffisante.** Un même état final peut cacher une écriture répétée. L’observation détaillée peut aussi inverser le classement des moteurs. Conserver un mode de vérification des effets et une exécution chronométrée distincte. [Frontières](../experiments/EXP-0011-boundaries.md), [génération](../experiments/EXP-0020-generated.md).

## Ce qui reste à prouver

**HYPOTHESIS.** Le premier parcours crédible part de l’état remis aux deux processeurs, avance le bus et la vidéo, produit les images et entrées d’origine et passe le menu en français. Une fois la partie et la sauvegarde normales établies, mesurer le même parcours sur Thor. Toute correction doit nommer son domaine et son premier contre-exemple. [Prochaines tâches](../../TODO.md).

**UNKNOWN.** Durées et ordre réels des premiers accès, répartition des fonctions découvertes dynamiquement, obligations des appels ARM7, progression complète, règles particulières des hacks, couverture des transferts et durée soutenue en jeu. Les résultats d’un projet tiers ne comblent aucune de ces lacunes. Les [risques](../RISKS.md) donnent les validations qui peuvent changer la décision.

---

## TLDR

- Le choix de Rust est étayé sur le matériel cible. La recompilation complète est un problème plus large.
- L’édition européenne, les couches de contenu et les sauvegardes demandent des vérifications propres à leur version.
- Le prochain gain de connaissance vient d’un démarrage observable et reproductible avec les deux processeurs.
