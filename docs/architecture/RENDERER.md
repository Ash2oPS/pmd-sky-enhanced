# Rendu de référence et composition sur deux surfaces

Le [balayage natif](../../crates/sky-nds/src/video.rs) réutilise la ligne déjà présente dans le panneau du moteur B uniquement en mode texte actif, avec les mêmes registres et le même routage. Une modification de sa mémoire vidéo, de sa palette, de ses attributs de sprites ou de ses banques invalide les lignes. Les compteurs affines continuent à avancer. Le moteur A conserve à chaque ligne ses calculs de capture, de géométrie et de provenance.

Les [fonds](../../crates/sky-nds/src/video/background.rs) et [sprites](../../crates/sky-nds/src/video/objects.rs) lisent par groupes de huit pixels quand le format le permet. Une palette étendue à plusieurs banques conserve la combinaison de leurs valeurs. Le compositeur traite chaque priorité susceptible de contenir un sprite, dans l'ordre habituel.

Le [menu EU à trois instants](../experiments/M03-video.md) vérifie séparément les deux surfaces complètes, le curseur, la couche de géométrie et les priorités. La prédiction scalaire part des polygones projetés. La projection initiale n’est pas validée par ce test.

**Orientation de travail · [ADR-0003](../decisions/ADR-0003-rendering.md).** Partager un moteur Rust avec wgpu 31.0.1 et le backend Vulkan sur les deux cibles de la fondation. Préserver une référence native indépendante des options graphiques. Les [alternatives et leurs limites](../research/RENDERING.md) restent documentées pour réexaminer cette décision si la compatibilité ou la latence l’impose.

**M01.** Le [contrôle intégral hors écran](../experiments/M01-graphics.md) compare les deux images de 256 × 192 au témoin scalaire après rendu CPU, transfert ou composition Vulkan. La cadence de présentation relève d’un essai distinct.

**État vérifié.** [EXP-0007](../experiments/EXP-0007-gpu.md) compare une mire opaque instanciée dans deux textures hors écran. La validation porte sur des points choisis. Le [laboratoire de surfaces](../../apps/android-lab/src/lib.rs) partage l’appareil graphique, avec une surface et un pipeline par fil de rendu. [EXP-0004](../experiments/EXP-0004-thor.md) traite les essais sur console. [EXP-0018](../experiments/EXP-0018-atlas.md) vérifie intégralement les pixels de cinq variantes d’atlas transparent censées être équivalentes. Sur Thor, le regroupement de 108 appels en deux économise environ 193 µs de temps GPU sur ce cas. La fidélité des pixels du jeu et l’efficacité des effets avancés restent ouvertes.

## La frontière avec la simulation

Séparer le résultat que le programme peut observer et la présentation que le joueur peut personnaliser. Par exemple, la [capture vidéo DS décrite dans GBATEK](https://problemkaputt.de/gbatek.htm#dsvideocaptureandmainmemorydisplaymode) peut écrire en mémoire vidéo depuis le moteur A. Si ce mécanisme intervient, la [machine invitée](GAME_EXECUTION.md) doit obtenir les bonnes données au bon instant, même à ×8, sans surface, avec une interface remplacée ou pendant une perte de GPU. L’usage exact par le programme fourni reste à établir.

```mermaid
flowchart LR
    Exec[Exécution invitée] --> Native[État vidéo de référence]
    Native -->|Lectures et captures observables| Exec
    Native --> Images[Paire de sorties natives]
    Native --> Known[Éléments reconnus et autorisés]
    Data[Catalogue validé] --> Known
    UI[État visible et navigation] --> Compose[Composition de la vue]
    Images --> Compose
    Known --> Compose
    Layout[Rôles et transformations] --> Compose
    Compose --> A[Sortie principale]
    Compose --> B[Sortie complémentaire]
```

**Contrat proposé.** La simulation publie une description immuable `RenderFrameV1` avec numéro d’étape, période de validité, génération de scène, identifiant du profil de ressources et sortie native disponible pour chaque rôle. Les couches optionnelles possèdent une clé stable, un ordre, des paramètres de dessin et des identifiants de [ressources validées](RESOURCES.md). La vue d’[interface](UI.md) expose seulement les données autorisées. Le rendu ne lit aucune adresse invitée et n’écrit aucun changement de caméra dans la simulation.

Conserver au plus les états nécessaires à l’interpolation et les références encore consommées par le GPU. Un panneau lent peut prendre la dernière version complète disponible. Il n’accumule pas une file illimitée d’images. Une image sautée ne doit jamais supprimer une écriture logique. Les entrées, confirmations et transactions suivent des canaux distincts.

## Préparer une vue

1. **Référence.** Produire et tester les deux images de 256 × 192 dans le format logique établi. Respecter bascule des moteurs, priorité, fenêtres, transparence, palettes, luminosité et effets par ligne lorsqu’ils sont présents. Comparer les pixels avant toute transformation de présentation. Valider séparément la conversion vers le format de la surface, y compris les espaces de couleur et l’alpha.
2. **Composition.** Calculer rectangles utiles et matrice inverse avec le [coordinateur d’affichage](DISPLAYS.md). Réutiliser la texture native tant qu’elle reste inchangée. Échantillonner au plus proche pour le mode de référence. Dessiner l’interface moderne à sa définition propre sans la faire passer par la grille native.
3. **Remplacement progressif.** Quand l’identité d’une couche et ses interactions sont prouvées, reconstruire cette couche à partir de ressources typées. Supprimer son équivalent d’origine seulement si l’isolation est exacte. À défaut, conserver sa composition originale en entier. Éviter la double apparition d’un personnage, d’une ombre ou d’un texte.
4. **Regroupement.** Conserver un ordre stable. Former des lots contigus compatibles en pipeline, atlas, palette, transparence et rectangle de découpe. Préserver les chevauchements et les égalités de profondeur. Éprouver rembourrage des atlas, bords de tuiles, changements de palette, rectangles vides, formes retournées et écrêtage. Réutiliser les tampons d’instances après achèvement des soumissions qui les emploient.
5. **Améliorations.** Préparer une liste de passes lors d’un changement de profil. Éviter tout tampon, réveil ou branche par pixel pour les options inactives. Les [améliorations visuelles](../features/VISUAL_ENHANCEMENTS.md) définissent ce que le joueur peut activer et les situations qui imposent le retour à la référence.

## Ressources du GPU et erreurs

Chaque sortie utilise un jeton de surface courant. Vérifier la compatibilité de l’adaptateur avec chaque destination et choisir un format pris en charge. Commencer en FIFO, comparer la profondeur de file et mesurer le délai de chaque acquisition. Le [prototype actuel](../../apps/android-lab/src/lib.rs) sérialise les soumissions et reconfigurations avec un verrou commun. Garder acquisition et préparation CPU hors de ce verrou. Chronométrer la contention et l’arrêt d’un panneau pendant que l’autre reste actif.

| Résultat de wgpu 31 ou événement | Traitement attendu |
|---|---|
| `Success` | Encoder, soumettre et présenter une fois. Retirer les vues et références temporaires. Enregistrer séparément les dates de soumission et de retour. |
| `Suboptimal` | Si la génération reste exploitable, présenter puis reconfigurer après libération des vues et de l’image acquise. |
| `Timeout` ou `Occluded` | Renoncer à cette composition, compter le motif, attendre la prochaine échéance pertinente. Éviter la boucle active. |
| `Outdated` ou changement de taille | Relire paramètres et taille strictement positive. Suspendre les soumissions concurrentes pendant la reconfiguration requise. Conserver la simulation et les ressources communes. |
| `Lost` | Invalider la surface concernée. Recréer depuis la fenêtre encore valide avec une génération neuve. Limiter les tentatives et rabattre sur la sortie restante en cas d’échec. |
| `Validation` | Interrompre la voie fautive et produire un diagnostic reproductible. Éviter les essais répétés avec les mêmes paramètres invalides. |
| Perte de l’appareil graphique | Arrêter les deux sorties, invalider tous les handles de cette génération et réveiller le contrôleur. Recréer les ressources à partir des sources CPU validées. Si aucune vue sûre ne subsiste, suspendre les décisions du joueur. Préserver le stockage. |
| Retrait Android | Bloquer les futures acquisitions, acquitter la fin d’accès au producteur et relâcher la référence native selon le [contrat de plateforme](PLATFORM.md). Aucune opération différée ne peut réutiliser cette fenêtre. |

## Temps de chargement, mémoire et preuves

- **Préparation.** Valider les shaders du moteur et créer les pipelines nécessaires avant la scène. Garder disponible la voie de référence. Mesurer premier appel, coût à froid et coût après réutilisation. La [sonde](../../experiments/gpu-probe/src/lib.rs) ne configure aucun cache de pipeline persistant.
- **Persistance éventuelle.** Commencer par un cache en mémoire. Un cache persistant ne devient admissible qu’avec provenance strictement locale, garantie d’intégrité, contrat de sûreté du backend et gain mesuré. Invalider à tout changement de version wgpu, moteur, pilote, adaptateur, contenu, format ou options de pipeline. Rejeter troncature et échec du pilote. Un mod ne fournit jamais d’octets de cache à l’API native.
- **Mémoire.** Compter séparément images natives, atlas, ressources en vol, cibles temporaires, profondeur de file et copies de transfert. Le [calcul de référence](../research/RENDERING.md) borne le volume brut d’une paire d’images par format. Il ne garantit pas la résidence réelle. Respecter les [budgets](../performance/BUDGETS.md) avant publication d’un remplacement et lors de la coexistence transitoire de deux générations.
- **Qualification.** Sur scènes synthétiques, comparer intégralement les pixels de référence puis le comportement en changement de fenêtre ou perte de périphérique. Sur les données locales compatibles, isoler la première divergence avant de remplacer une couche. Mesurer les deux sorties séparément, médiane et longues pauses, GPU, appels de dessin, transferts, attente de verrou et coût des fonctions désactivées. Le [protocole de profilage](../research/OPTIMIZATION.md) distingue calcul, soumission et contenu réellement visible.

---

## TLDR

- La référence vidéo appartient à l’exécution dès que le programme peut en lire le résultat.
- wgpu 31.0.1 sert aux essais de composition et de présentation. Les lots sont utiles pour la mire synthétique.
- Chaque option graphique doit conserver une voie de retour fidèle, y compris après perte d’une surface ou d’un périphérique.
