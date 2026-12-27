# Inventaire, favoris et utilisation rapide

**Spécification fonctionnelle · §§8, 10, 11, 18 à 20.** Depuis l’exploration, le joueur veut retrouver un objet, comprendre son effet et son coût, puis agir ou revenir au même endroit. Cette spécification couvre le sac, les consultations depuis une boutique et le retour à l’écran appelant. La lecture fiable du sac et les commandes de jeu restent à établir.

## Accès et sortie

- **Écran d’information.** L’inventaire s’ouvre depuis la commande dédiée, le menu de jeu ou un raccourci réaffectable. Sur la Thor, autoriser la consultation et les actions au tactile sur la dalle du bas avant inversion. La vue principale garde l’acteur, la direction et les alertes essentielles. Une commande de jeu a toujours une seule destination active.
- **Manette et clavier.** Prévoir les actions ouvrir, naviguer, changer de catégorie, parcourir une page, trier, marquer, comparer, préparer l’utilisation, choisir une cible, confirmer et revenir. Le remappage et l’ordre des priorités suivent [INPUT](../architecture/INPUT.md). Les boutons d’une décision ne déclenchent aucune capacité rapide.
- **Tactile et souris.** Le premier contact désigne un élément. Un glissement de liste annule l’activation potentielle. Un relâchement sur la cible encore valide permet de la consulter. Une commande distincte prépare son utilisation. Un contact perdu, un défilement inertiel ou deux pressions rapprochées ne valent pas consentement.
- **Retour.** Revenir de la cible à l’action, puis au détail, à la liste et au contexte de départ. Conserver catégorie, tri, élément et ancre de défilement. En [écran unique ou inversé](../architecture/DISPLAYS.md), proposer les mêmes actions dans une suite consultable et permettre de relire le coût avant confirmation.

## Représentation du sac

**DOCUMENTED.** Les [annotations communautaires ARM9](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L1758-L1793) distinguent quantité encodée et quantité selon la nature de l’objet. Elles décrivent aussi des [relations avec le porteur](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L2698-L2708). Il faut les vérifier sur la révision européenne et chaque modification concernée. Interpréter le champ brut comme une quantité universelle serait insuffisant.

| Situation | Comportement proposé |
|---|---|
| Sac vide ou catégorie sans résultat | Distinguer les deux situations. Permettre de retirer le filtre et de revenir. Ne proposer aucune utilisation. |
| Objet connu | Afficher nom français disponible, quantité pertinente, catégorie, description, restrictions et état du porteur si ce renseignement est autorisé. Conserver les particularités de chaque exemplaire. |
| Objet non identifié ou mod inconnu | Montrer seulement le libellé et les propriétés déjà divulgués. Éviter les classements, comparaisons ou icônes qui dévoileraient un effet caché. Si la nature ou la commande est incertaine, revenir au parcours d’origine. |
| Sac plein, achat, échange ou récompense | Afficher capacité, montant, quantité et conséquence connus. Ne jamais jeter, remplacer, vendre ou accepter automatiquement. En boutique, relire prix, fonds, place, propriété et autorisation avant validation. |
| Liste longue, deux noms identiques ou piles séparées | Fournir navigation par page et retour à la sélection. Les actions visent l’exemplaire ou la pile d’origine. Une ligne visible n’est jamais une identité persistante. |

### Trier et comparer

Le tri rapide change la **vue**. Conserver l’ordre natif comme option. Autoriser un ordre configurable des catégories, puis des critères connus comme nom affiché, quantité pertinente ou marque de favori. À égalité, conserver l’ordre d’origine. Classer les catégories inconnues ensemble à la fin, sans masquer leurs entrées. Un changement de langue peut réordonner les noms. Retrouver la sélection par identité.

Le tri de présentation ne réordonne ni ne fusionne le contenu du sac. Une commande de rangement native éventuellement proposée passe par les règles du moteur. La comparaison fixe une référence et affiche côte à côte, ou successivement sur petit écran, les seules caractéristiques compatibles de l’objet courant et de la référence. Indiquer unités, porteur et effet certain ou conditionnel. Ne jamais présenter une grandeur absente comme nulle. Libérer une référence disparue.

### Favoris et raccourcis

[Cataclysm: DDA 0.H](https://github.com/CleverRaven/Cataclysm-DDA/blob/0.H/src/inventory_ui.cpp#L1198-L1267) traite la marque de favori sur une pile et invalide les listes concernées. Son [tri stable](https://github.com/CleverRaven/Cataclysm-DDA/blob/0.H/src/inventory_ui.cpp#L1488-L1508) donne une piste pour conserver la sélection. Observation de comportement uniquement, sans reprise de code ni de ressources sous [licence du projet](https://github.com/CleverRaven/Cataclysm-DDA/blob/0.H/LICENSE.txt).

**Choix proposé.** Distinguer la préférence pour un type connu et la sélection ponctuelle d’un exemplaire. Une préférence durable désigne un type dans un catalogue et un profil de contenu déterminés. Une commande rapide recherche les exemplaires autorisés au moment de la demande. S’ils diffèrent par quantité, propriétaire, état ou effet, le joueur choisit. Une pile épuisée ne fait jamais basculer une dépense sur l’objet voisin.

L’ordre de présentation appartient aux préférences d’interface. Les favoris et associations d’utilisation personnels restent séparés par partie et profil de contenu. Leur conservation entre sessions requiert une annexe versionnée et restaurable du [slot](../architecture/SAVE_SLOTS.md). Le format actuel n’ajoute pas cette annexe. Un export natif garde uniquement la sauvegarde du jeu. Après import ou migration incertaine, demander une nouvelle association sans réinterpréter un ancien identifiant. Désactiver les favoris conserve les préférences et masque leurs raccourcis dépendants.

## Dépenses et annulation

1. **Préparer.** La demande d’utilisation rapide rejoint le même parcours que la commande du détail. Associer l’acteur, la révision du sac, l’identité attendue de l’exemplaire, sa quantité, son porteur, l’action, la quantité demandée et la cible si nécessaire. Si le jeu n’offre aucune identité durable, limiter la sélection à la révision observée.
2. **Vérifier.** Demander les actions autorisées au moteur. Relire lieu, phase du tour, état, propriété, cible, portée et disponibilité. Montrer les confirmations obligatoires et tout coût connu en tour, objet ou argent. Ne pas promettre un effet aléatoire. Une mutation du sac, une fusion de piles ou la disparition du porteur invalident la proposition.
3. **Annuler.** Avant engagement, annuler rend le focus et ne consomme aucun tour, objet ni argent. Si une demande a déjà été soumise, suivre son résultat par le [contrat commun](../architecture/UI.md). En cas de perte d’écran ou de manette, ne jamais renvoyer automatiquement une demande.
4. **Résoudre.** Appliquer une seule commande d’origine. Une tentative échouée peut avoir un coût si la référence le prévoit. Relire le contenu, le tour, les fonds, les effets et les événements. Restaurer la sélection encore présente ou un voisin consultable. Ne pas répéter l’usage à partir d’une pression maintenue.

## Activation et recette

**Vanilla** conserve intégralement le sac d’origine. **Enhanced** demande `ui.inventory` et sa dépendance `ui.modern`. **Custom** permet de choisir le sac sans activer la carte et évalue les extensions par [profil de mods](MODDING.md). Le [registre actuel](../architecture/FEATURE_FLAGS.md) prévoit l’activation à une frontière de scène, hors décision ou transaction. Le réglage séparé du tri, des favoris, de la comparaison et de l’utilisation rapide reste à introduire. Une vue limitée à la consultation peut déléguer l’utilisation au menu d’origine. Une option inactive ne doit pas entretenir d’index superflu ou produire de statistique d’usage.

| Essai à mener | Critère de réussite |
|---|---|
| Liste vide, une ligne, une page, une ligne supplémentaire, dernière page, texte français long, noms identiques et filtre vide | Navigation et retour possibles au tactile et à la manette. Aucun choix inaccessible ou élément sélectionné à tort après tri. |
| Tri, favori, comparaison et utilisation rapide seuls puis combinés | Aucune mutation native, dépense, modification de l’état aléatoire ou progression de succès par simple consultation. Désactiver la carte ou les raccourcis de capacité conserve le sac utilisable. |
| Dernier exemplaire, porteur modifié, pile scindée, sac saturé, fonds devenus insuffisants, échec et annulation | Revalidation de la demande. Pour un choix identique, comparer au parcours normal le sac, son ordre natif, les quantités, acteurs, argent, tours, effets et événements. |
| Pression maintenue, deux sources simultanées, changement de langue ou de dalle, suspension juste avant et après envoi, accélération | Au plus une action engagée. Retour sans perte du focus utile. Confirmation en temps réel. |
| Mod d’icônes, de traduction ou d’objet, récompense scriptée, catégories étendues, règle exécutable modifiée | Tester chaque [niveau](../research/MOD_COMPATIBILITY.md) séparément. Aucun héritage d’une marque sur un type remappé, aucune propriété cachée révélée, repli sûr si la règle manque. |

Mesurer l’ouverture à froid et à chaud, le tri, la recomposition des détails, les allocations par défilement et le délai jusqu’à l’image visible. Tester des inventaires de taille réelle puis étendue sur PC et Thor. La limite de fichiers du VFS ne donne aucune capacité de sac.

---

## TLDR

- Le joueur peut retrouver, comparer et marquer un objet sans modifier l’ordre réel du sac.
- Une utilisation rapide respecte l’objet exact, le porteur, les coûts et les décisions du parcours d’origine.
- Les favoris persistants et le traitement des objets modifiés demandent encore une validation par profil.
