# Configuration et publication des réglages

Le [pack graphique](../experiments/GFX-026-visuels.md) est désactivé à sa première installation. Les choix `graphics.fill_portraits` et `graphics.portraits` sont exclusifs. Leur absence conserve les portraits de la cartouche. `graphics.sprites` est indépendant. Les deux octets de `visuals/options` indiquent le mode de portrait (0, 1 ou 2) et l’activation des sprites (0 ou 1). Un fichier mal formé garde les originaux. Chaque lecteur reprend ces choix pour toutes les parties du même appareil.

Le [rythme de donjon](../experiments/QOL-005-temps-reel.md), identifiant `dungeon.realtime`, s’applique à la session. Le mode d’origine reste la valeur de tous les profils de départ. Le lecteur Android utilise la préférence locale `gameplay`. Le lecteur Windows publie son choix dans `private/desktop-options.v1`. Une valeur absente ou inconnue conserve le tour par tour. La catégorie Rythme n’autorise ni le remplacement d’un contenu ni le changement des règles permanentes d’un slot.

**Implémenté.** [Config](../../crates/sky-core/src/config.rs) valide un document JSON v1 de 16 Kio maximum. Il compile les choix dans une valeur copiable constituée d’un préréglage, de paramètres et d’un masque local. Les champs privés interdisent la construction d’une valeur incohérente par l’appelant. Voir le [registre généré](FEATURE_FLAGS.md) et les [essais croisés](../experiments/EXP-0016-options.md).

## Format v1 du laboratoire

Le [fichier exemple](../examples/custom.json) active quatre options. Il ne contient ni chemin, ressource, compte, identifiant matériel ou secret. Un import est un remplacement entier du candidat, y compris les valeurs absentes qui retrouvent leur défaut. Il ne modifie aucun fichier. Les documents inconnus restent intacts chez l’appelant.

| Champ | Contrat |
|---|---|
| `version`, `preset` | 1 et une valeur parmi `vanilla`, `enhanced` ou `custom`. Vanilla et Enhanced ont un contenu fixe. |
| `switches` | Liste de couples `feature` et `enabled`. Une seule déclaration par identifiant stable. Le nom du champ Rust ou l’indice du bit ne sont pas un format d’échange. |
| `options.text` | `original`, `slow`, `normal`, `fast`, `very_fast` ou `instant`. Défaut original. Une vitesse n’altère jamais les pauses obligatoires. |
| `options.fast`, `options.cap` | `normal`, `one_and_half`, `double`, `triple`, `quadruple`, `eightfold`. Défaut ×2 pour la demande et le plafond. Demande supérieure au plafond refusée. Le mode illimité reste hors du schéma v1. |
| `options.trigger`, `options.vibration_percent` | Maintien `hold` par défaut ou bascule `toggle`. Intensité entière de 0 à 100, valeur initiale 50, vibration initialement désactivée. |

## Publication

1. **Préparer.** Résoudre les contraintes sur tout le lot, les options privées et l’échéance la plus tardive. Un refus rend l’erreur au propriétaire et laisse la valeur courante intacte. Aucune dépendance n’est activée silencieusement.
2. **Contrôler le contexte.** Le prototype exige le booléen `slot_bound` fourni par le propriétaire. Tant qu’un slot est lié, un changement de règles ou de contenu échoue. Pour le jeu, remplacer ce signal par la vérification d’identité et de version du [slot](SAVE_SLOTS.md). Le chargeur de mods devra porter la même vérification même si le drapeau `mods.profiles` reste actif.
3. **Préparer les services.** Dans la cible, produire les ressources, valider le matériel et les prérequis, demander les confirmations nécessaires, puis préparer les adaptations de la caméra, des entrées et de l’audio. Repli visuel si une sortie disparaît. Refus explicite si une règle active ne peut pas être appliquée.
4. **Publier.** Le propriétaire exclusif appelle `apply` à une frontière sûre. Ordre croissant des échéances, immédiat entre deux actions, scène, rechargement et redémarrage. Cette hiérarchie suppose que le rechargement contient une transition de scène. Seul l’ensemble validé devient visible. Une ressource déjà utilisée vit jusqu’au dernier consommateur.
5. **Suivre.** Dans la cible, journaliser uniquement version, classe de changement et résultat. Émettre un événement de rejeu si un choix affecte le parcours observé. Ne jamais journaliser la liste détaillée des profils sans accord.

## Persistance prévue

Conserver préférences de langue, affectations de touches, affichages et énergie dans le profil global. Le contexte du slot contient édition, règles, modifications ordonnées, graine et version du générateur. L’état transitoire, telle une touche maintenue, est propre à la session. Une préférence de présentation ne réécrit pas le format natif.

L’export à terme transporte des références de versions et les réglages sélectionnés. Il exclut ressources, chemins privés et données de progression. Avant migration, sauvegarder l’original, produire un document candidat, relire et valider sa version puis publier atomiquement. En cas d’échec, conserver la dernière version validée et permettre une réinitialisation des seules préférences. Une version future ne doit jamais être convertie par défaut. Les migrations réelles ne sont pas encore implémentées.
