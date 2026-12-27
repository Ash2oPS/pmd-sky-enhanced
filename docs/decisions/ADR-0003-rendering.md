# ADR-0003 · Évaluer wgpu sur Vulkan avec des sorties indépendantes

**Proposed · 27 décembre 2026** · [Matrice et registre](../TECHNICAL_DECISIONS.md)

## Contexte, problème et contraintes

Les deux surfaces ont des tailles, durées de vie et cadences distinctes. Les ressources d’origine sont de faible définition. La fidélité de la composition précède les effets, l’élargissement du champ et le remplacement des éléments.

## Options

| Option | Avantage | Inconvénient |
|---|---|---|
| Composition logicielle et copie finale | Référence simple pour comparer les pixels | Bande passante et extensions potentiellement coûteuses |
| wgpu et WGSL sur Vulkan | Même chemin sur le PC et la Thor, contrôles d’usage | Validation, synchronisation et accès aux extensions à mesurer |
| Vulkan direct avec ash | Contrôle des files et des barrières | Plus de code non sûr et de variantes de pilotes |
| GLES via couche de plateforme | Repli matériel envisageable | Second chemin sans preuve de besoin sur la Thor |

## Décision et justification

Prototyper wgpu sur Vulkan avec une référence CPU. Garder un périphérique logique et une génération par sortie. Regrouper les dessins dont l’ordre le permet. Présenter d’abord une image fidèle, à cadence cible de 60 Hz. La réduction des appels a un effet important sur l’Adreno pour les tuiles opaques.

## Conséquences et risques

Rendre la dernière vue complète disponible sans avancer la simulation. À la perte d’une surface, invalider seulement sa génération. Refuser toute vue élargie qui révèle une case cachée. Conserver les ressources du profil précédent jusqu’à la fin des commandes qui les emploient.

Les soumissions de la sonde sont sérialisées. Le retour de présentation peut bloquer les deux panneaux. Le premier banc hors écran vérifie seulement quelques pixels et inclut une relecture synchrone. Les fenêtres Android et les scènes de jeu requièrent des mesures distinctes.

## Réévaluation

Comparer les attentes de file et d’acquisition, les images réellement présentées et les états de perte d’appareil. N’ouvrir une voie directe que si un coût isolé persiste. Exiger égalité des pixels de référence et absence d’information supplémentaire avant les effets.

## Sources et expériences

[Comparaison des backends](../research/RENDERING.md), [contrat de rendu](../architecture/RENDERER.md), [sorties](../architecture/DISPLAYS.md), [améliorations](../features/VISUAL_ENHANCEMENTS.md).

[EXP-0004](../experiments/EXP-0004-thor.md) · [EXP-0007](../experiments/EXP-0007-gpu.md) · [EXP-0013](../experiments/EXP-0013-input.md)
