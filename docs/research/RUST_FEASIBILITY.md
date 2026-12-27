# Jusqu’où aller en Rust ?

**Décision pour la fondation.** Garder en Rust stable le code de l’application qui décide des règles, de l’état, des conversions, du rendu et des outils. Le banc de génération Rust fonctionne sur les deux cibles. La couverture d’une cartouche entière reste inconnue. La [matrice générale](../TECHNICAL_DECISIONS.md) évalue la stratégie de portage indépendamment de la langue de sortie. [ADR-0001](../decisions/ADR-0001-rust.md) et [ADR-0002](../decisions/ADR-0002-execution.md) séparent ces décisions.

## Quatre options sur les mêmes critères

**INFERRED · 27 décembre 2026.** Le format intermédiaire et la stratégie progressive peuvent se combiner. Le terme « intégral » s’applique au code applicatif et à la chaîne que l’on écrit. Un compilateur, les services d’un système et son pilote restent des dépendances natives.

| Question | Rust intégral statique | Rust et sortie C | Représentation intermédiaire, ou IR | Hybride progressive retenue pour les essais |
|---|---|---|---|---|
| Outil, sortie et runtime | Analyse Rust, source Rust locale, blocs compilés avec rustc et services Rust | Même analyse, C11 compilé par MSVC ou Clang, ABI explicite vers Rust | Analyse Rust, opérations typées, interpréteur, Rust ou objets produits hors appareil | Référence interprétée Rust, blocs vérifiés compilés et services remplaçables séparément |
| Android et portabilité | Chaîne x64 et ARM64 vérifiée sur corpus réduit, intégration OS toujours requise | Deux compilateurs et mêmes services de plateforme, ABI et options par cible | Dépend du format objet et des relocalisations du backend choisi | Un seul cœur portable. Laboratoire Java et JNI pour les événements et les fenêtres |
| Maturité et effort | Rust stable mûr, découverte de tous les blocs très incertaine | Écosystème C mûr, génération et validation supplémentaires | Modèle interne à établir, avantage si plusieurs sorties restent nécessaires | Petit domaine observable dès les premiers essais, coût permanent de validation des deux voies |
| Sûreté et code non sûr | Indices contrôlés, entiers explicites et arithmétique enveloppante. Aucun pointeur hôte invité | Représentation C, alias et largeur signée à vérifier. Interface non sûre limitée aux appels | Interprétation sûre possible, code objet à traiter comme une nouvelle frontière native | Aucun accès non sûr dans le cœur. JNI, fenêtres, compilateur de test et dépendances isolés |
| Construction, taille et édition de liens | Peut produire beaucoup d’unités et de symboles. Distinguer source, code et exécutable | Deux chaînes à reproduire. Variations de tables de déroulement et de métadonnées | Compilation directe prometteuse si la traduction écrite devient le frein. Débogage à maintenir | Compiler les seuls blocs admissibles. Coexistence du chemin général et des variantes spécialisées |
| Débogage et maintenance par Codex | Rust lisible si les unités ont des bornes et diagnostics stables. Ne jamais corriger les sorties à la main | Examiner le générateur, le C produit en privé et les contrats de liaison | Comparer les opérations avant émission et versionner la sémantique. Tests supplémentaires par backend | Réduire une première divergence à un cas synthétique. Un seul contrat de bus et de temps |
| Fidélité, déterminisme et profils | Les branches imprévues, écritures de code et services manquants peuvent bloquer le démarrage | Mêmes limites de couverture, avec risques supplémentaires liés aux optimisations C | Vérifier les effets et l’ordre de chaque forme IR. Le format seul ne garantit rien | Repli explicite si une génération change. Arrêt si l’interpréteur ignore l’opération ou la région |
| CPU, FFI et énergie | Lots favorables en calcul pur, sorties obligatoires aux événements | Coût de frontière à isoler des différences de compilation | Coût de dispatch variable. Mesurer aussi la mémoire à chaud | Chronométrer séparément les transferts, les cas mixtes et la collecte de trace. Autonomie inconnue |

## Ce qui a fait évoluer la préférence

1. **VERIFIED.** Quatre blocs de huit instructions, 8 192 comparaisons par passage. Sur la Thor, en nanosecondes par bloc, l’interpréteur, Rust généré et C généré prennent 18,578, 3,950 et 4,523 avec un seul bloc par appel. Par lots de 64, ils prennent 17,081, 2,032 et 2,042. Les témoins sans accès à l’état prennent 2,368 et 2,319. La différence de débit entre sorties ne s’attribue donc pas entièrement au passage d’une ABI. [EXP-0002](../experiments/EXP-0002-execution.md).
2. **VERIFIED.** À 1 024 blocs, chaque objet ARM64 contient 90 124 octets de code. Les médianes de construction sont de 4 564,2 ms en Rust et 3 643,3 ms en C, avec des plages qui se recouvrent. Les objets totaux de 324 800 et 262 104 octets diffèrent notamment par leurs métadonnées. Avec tables de déroulement, le C atteint 332 000 octets. Il faut comparer le binaire lié et les symboles séparément. [EXP-0008](../experiments/EXP-0008-scale.md).
3. **VERIFIED.** Les interruptions et réaffectations de code rendent les blocs écrits à la main plus coûteux que l’avancement unitaire dans le premier banc tracé. L’état final ne suffit pas à déceler des erreurs de répétition. [EXP-0011](../experiments/EXP-0011-boundaries.md).
4. **VERIFIED.** Sur 565 056 parcours avec vraie génération de cinq blocs Rust et reprise interprétée, les trois chemins coïncident et six fautes injectées sont identifiées. Sur la Thor le coût médian du cas mixte passe de 113,907 à 84,089 ns sans trace, mais de 243,766 à 301,774 ns avec trace. Les chemins et les coûts diffèrent sur PC. C’est une raison mesurée de dissocier le contrôle détaillé du chronométrage. [EXP-0020](../experiments/EXP-0020-generated.md).
5. **VERIFIED.** À l’entrée réelle EU, une valeur figée non nulle de VCOUNT bloque déjà le programme. La projection symbolique suivante dépend du contexte reçu du micrologiciel. Aucun choix de langage ne fournit par lui-même ces services. [EXP-0015](../experiments/EXP-0015-entry.md) et [EXP-0017](../experiments/EXP-0017-control.md).

## Conditions de changement

- **Garder l’interprétation seule** pour tout domaine où elle satisfait les budgets. Le prix d’un second chemin inclut les régressions, la taille et la validation à chaque modification.
- **Promouvoir un bloc Rust** seulement sur une identité complète et après comparaison des effets ordonnés. Tester les échéances internes, écritures par miroir, remplacements successifs et reprise au milieu d’un bloc. L’activation est réversible par profil.
- **Rouvrir la génération C** si l’écart de construction ou de débit persiste à compiler, lier et lancer le même parcours sur ARM64, avec un coût de maintenance compatible avec les [règles FFI](../architecture/FFI.md). Une victoire sur un seul lot ne suffit pas.
- **Tester les objets directs** uniquement si l’IR présente une sémantique stable et si l’émission de source ou sa compilation domine les itérations. Garder la génération sur le PC. Aucune exécution native de code fourni par un profil.
- **Réserver les réécritures fonctionnelles** aux systèmes dont les états, entrées et effets sont connus. Les comparer en mode d’observation avec publication unique des événements. Un changement de règles relève d’une option explicite.

Les [exemples inspectés](RECOMPILATION.md) apportent des preuves distinctes. [DSRecomp](https://github.com/Yzdraall/DSRecomp/tree/66a941cbeaf72cd397245619f4169bb642dec479) montre une sortie Rust sur ses propres cas. [MKDSrust](https://github.com/CameronStorer/MKDSrust/tree/7b1eb28aeb19e486dc736f5309a92188f04ac6a4) montre une intégration ARM64 pour un autre titre. Aucun ne donne la couverture nécessaire pour notre édition européenne. Les contrôles d’[indépendance](LICENSES.md) restent applicables à toutes les options.

---

## TLDR

- Le cœur Rust et la génération de blocs fonctionnent sur Windows et sur la Thor.
- L’interprétation et la génération peuvent coexister, si leurs effets sont contrôlés au même instant.
- Le passage à l’échelle du jeu, le budget CPU et l’autonomie restent à démontrer.
