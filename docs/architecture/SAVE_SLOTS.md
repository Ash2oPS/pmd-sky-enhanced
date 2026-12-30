# Emplacements et historique de sauvegarde

## Un point automatique par partie

Le [lecteur](../experiments/SLOT-006-auto.md) garde la manuelle et l’auto sous le même verrou. Le dossier privé `profiles/local/automatic` contient au plus deux fichiers publiés par partie. Ils alternent à chaque publication. La lecture ne propose qu’un seul point automatique vérifié. Chaque fichier contient l’image native de 131 072 octets et un enregistrement borné lié au profil, à la partie, au contexte, au numéro d’auto et à la génération manuelle parente. L’empreinte porte aussi sur les informations d’équipe et de lieu. Le fichier provisoire est synchronisé et relu avant le remplacement. Une erreur laisse la copie valide précédente en place.

L’ordre est déterminé par les générations. Une auto sans manuelle initiale réserve son numéro et suffit à rendre la partie visible. La dernière manuelle confirmée rend caduques les autos du parent précédent, même si l’horloge a reculé. Après une interruption volontaire consommée, le choix manuel peut reprendre la dernière génération normale vérifiée. Aucune interruption ne peut être dupliquée.

La [file d’écriture](../../crates/sky-nds/src/storage/writer.rs) peut préparer un point et en attendre un autre. Une nouvelle auto peut remplacer la demande en attente. Une manuelle annule la demande obsolète et passe dans la même file, dans l’ordre des écritures. La suspension et la fermeture attendent les reçus. Le message de succès dépend de la confirmation du stockage. Une panne de l’auto est signalée sans retirer la possibilité de sauvegarder manuellement.

Les nouveaux enregistrements manuels peuvent contenir une annexe facultative `details.json`. Elle décrit l’équipe présente au moment de l’écriture. L’historique antérieur reste lisible. Le [lecteur des membres](../../crates/sky-nds/src/summary/details.rs) recoupe les fiches de l’équipe active avec le registre des recrues. Une composition non vérifiable conserve le repli sur le duo connu.

## Catalogue du lecteur

Le [sélecteur](../../crates/sky-nds/src/selection.rs) consulte le [catalogue](../../crates/sky-nds/src/storage/catalog.rs) de la cartouche vérifiée avant le premier pas. Sur le profil local, `main` conserve le numéro 1 et toutes ses générations. Chaque nouvelle partie reçoit un identifiant `adventure-N`. La liste montre trois lignes à la fois et garde l’ordre des numéros. Les libellés identiques affichent un numéro supplémentaire. Le nombre de parties dépend du stockage disponible.

Le catalogue ne déplace aucune ancienne sauvegarde. Un répertoire vide réservé à une partie abandonnée avant sa première sauvegarde reste invisible et réutilisable. Le mode de laboratoire activé par une graine explicite `trial.sav` reste isolé. Le retrait du sélecteur d’essai après [adoption](../experiments/EXP-0079-adoption.md) laisse son historique privé hors de la liste.

Le [répertoire du profil](../../crates/sky-saves/src/store/directory.rs) conserve le libellé, l’archivage, la filiation, l’ordre des ouvertures et la dernière utilisation dans `profiles/local/catalog/<id>.json`. L’absence de libellé laisse le nom d’équipe vérifié ou « Partie » suivi du numéro. Les libellés de 1 à 24 caractères n’entrent jamais dans les chemins. Un verrou court sérialise les réservations et les changements du catalogue. La publication remplace le libellé après synchronisation et relecture d’un fichier temporaire privé. Un numéro d’ordre croissant trie les ouvertures, même si l’horloge recule.

Chaque opération vérifie la fiche présentée, sa révision, le contexte et les identités des générations sous le verrou de la partie. Le lecteur transmet ce même verrou à l’unique rédacteur. Une modification concurrente impose une nouvelle lecture et un nouveau choix. L’inventaire et le dessin ne lancent aucune simulation. La [lecture de la progression](../experiments/SLOT-005-lecture.md) ne consomme donc pas une interruption.

**Dupliquer** et **Historique** publient une génération normale vérifiée sous un nouvel identifiant. Une interruption active ou consommée ne peut devenir une nouvelle partie. Si le dernier contenu est abîmé, une déclaration reconnue et compatible permet de rechercher une version normale antérieure. La récupération exige une confirmation et préserve même les octets endommagés. Sans identité vérifiable, aucune récupération automatique. L’archivage masque la partie et son historique. Les archives permettent de la réafficher. Le sélecteur ne propose aucun effacement définitif.

Le [parcours de deux sauvegardes](../experiments/M04-normal.md) conserve le même emplacement entre sept processus. La première génération survit à un refus de partage Windows avant publication de la seconde. Après nouvelle tentative, les deux restent lisibles et les deux reprises retrouvent la plus récente.

La [vérification interprocessus](../experiments/M04-slot-isolation.md) ouvre deux slots de même nom dans deux profils. Sur Windows, un échec juste avant publication laisse la première génération intacte. Une reprise fraîche retrouve chaque profil séparément.

**Contrat de stockage · [ADR-0007](../decisions/ADR-0007-saves.md).** Un slot est une partie indépendante dans un profil du joueur. Une génération est une version immuable de ce slot. L’identité de compatibilité fixe les conditions de lecture de la partie. Le nom affiché au joueur peut changer sans changer aucune de ces identités.

**M01.** La [campagne de coupures](../experiments/M01-save.md) vérifie la génération rouverte dans une nouvelle machine. Dans les 42 cas la première génération reste lisible et identique, y compris après publication de la seconde.

Le [transport](SAVES.md) décide si une image externe peut entrer dans une session. Cette page décrit le stockage local une fois le contexte établi.

## Disposition vérifiée du prototype

**VERIFIED.** [Slot::open](../../crates/sky-saves/src/store.rs) reçoit une racine privée existante, un identifiant de profil, un identifiant de slot et 32 octets de contexte. Pour une racine appelée `userdata`, deux enregistrements successifs peuvent donner l’arborescence suivante.

```text
userdata/profiles/local/saves/run-01/
  .slot.lock
  g00000000000000000001/
    save.sav
    container.tail
    metadata.json
  g00000000000000000002/
    save.sav
    metadata.json
```

- `save.sav` contient toujours la mémoire native brute. `container.tail` n’existe que si la génération provient d’une des enveloppes DSV admises. Il conserve tous les octets au-delà de la vue native.
- `metadata.json` est limité à 2 048 octets dans le schéma 1. Les champs sont `schema`, `profile`, `slot`, `context_sha256`, `generation`, `format` et `sha256`. Ce dernier porte sur le conteneur entier, suffixe compris. L’empreinte détecte une divergence de contenu. Elle ne certifie ni l’origine ni la validité des données du jeu.
- Les identifiants techniques comportent 1 à 64 caractères parmi `a-z`, `0-9`, `-` et `_`, à l’exclusion de `con`, `aux`, `prn`, `nul`, `com0` à `com9` et `lpt0` à `lpt9`. Le chemin n’est jamais obtenu en concaténant un nom d’affichage ou un nom d’import.
- Les entrées de nom provisoire `.pending-*` sont ignorées par l’historique. Toute autre entrée imprévue au niveau du slot provoque un refus. Le prototype ne permet donc pas d’ajouter directement `backups/` à cet endroit.

Les générations remplacent la paire « partie active et copie de secours » constituée de fichiers indépendants. Une publication unique rend visible un ensemble cohérent, et la version précédente reste disponible automatiquement. Chaque génération brute ajoute au moins 128 Kio et ses métadonnées. Le stockage DSV avec remplissage peut dépasser 256 Kio par génération. Compter aussi les dossiers et les blocs réellement alloués.

## Publication et accès exclusif

**VERIFIED sur arrêts logiciels.** Les [tests de stockage](../../crates/sky-saves/src/store/tests.rs) et [EXP-0003](../experiments/EXP-0003-saves.md) détaillent le protocole et ses résultats sur Windows et Thor. Les neuf passages d’[EXP-0021](../experiments/EXP-0021-sandbox.md) confirment la publication et la restauration dans le stockage privé Android. Les injections d’arrêt ont eu lieu dans le banc en ligne de commande.

1. Sous Unix, chaque ouverture synchronise les parents des quatre répertoires vérifiés, y compris après une création interrompue. Un verrou exclusif non bloquant sur `.slot.lock` protège toute la durée de vie de `Slot`, lecteurs compris. La présence du fichier seul n’indique pas un verrou actif. Le système libère le verrou à la fermeture ou à la mort du processus. Les autres slots restent indépendants.
2. `history()` trie les numéros de génération par ordre décroissant. Il ne valide pas les contenus. `latest()` charge la tête exacte. `load(n)` vérifie schéma, contexte, profil, slot, génération, tailles, empreinte et format.
3. `commit(image)` refuse une image déjà associée à un autre contexte. Il relit la tête existante, vérifie l’absence de dépassement du numéro, puis réserve un répertoire provisoire dans le même slot.
4. Chaque fichier est créé exclusivement, écrit et synchronisé. Une relecture reconstitue le conteneur et le compare à l’original. Le dossier provisoire est synchronisé sous Unix.
5. Le [renommage](https://doc.rust-lang.org/stable/std/fs/fn.rename.html) vers `g` suivi du numéro sur 20 chiffres est le seul point de publication. Les deux noms sont sur le même système de fichiers. Le répertoire parent est ensuite synchronisé sous Unix.
6. `restore(n)` valide la source sélectionnée, puis en publie une nouvelle génération. Cette opération explicite peut dépasser une tête corrompue. Elle refuse une incompatibilité de contexte ou un schéma inconnu identifié à la lecture. La génération endommagée reste disponible pour diagnostic.

**Limites.** La racine doit être privée et tenue par des clients coopératifs. Le contrôle de type, des liens symboliques et des points de réanalyse Windows ne protège pas contre un autre processus hostile capable de changer l’arbre entre deux accès. Le prototype ne synchronise pas les dossiers sous Windows. Une coupure électrique ou une défaillance du support exige des essais distincts. Un historique sur le même support ne protège pas de sa perte.

## Décisions de reprise

| État remonté | Action du futur gestionnaire |
|---|---|
| `Missing` | Distinguer slot neuf et génération demandée absente. Ne pas initialiser automatiquement une partie supposée existante. |
| `Busy` | Présenter le slot comme occupé, conserver son verrou et attendre la fin de l’autre session. |
| `Corrupt` | Bloquer la reprise automatique. Examiner les générations antérieures, valider leur contenu et leur contexte puis proposer une restauration explicite. |
| `IncompatibleContext` ou `UnsupportedSchema` | Demander le profil, la version ou le chemin de migration adapté. Interdire la réécriture automatique. |
| `InvalidId` ou `UnsafePath` | Refuser l’accès. Isoler l’erreur au slot concerné et ne suivre aucun lien. |
| `Io` avant publication | Conserver la tête, distinguer espace, permission, volume absent et interruption. Réessayer seulement après résolution. |
| `PublishedUnconfirmed` | Reprendre le verrou, relire la génération indiquée et comparer son contenu à la demande. Signaler que la résistance à une coupure reste incertaine. Éviter de créer un doublon par répétition aveugle. |
| `GenerationExhausted` | Arrêter l’écriture avant débordement. Prévoir une duplication contrôlée vers un nouvel identifiant. |

Si les noms du répertoire empêchent même l’inventaire, arrêter la récupération automatique. Ne jamais promouvoir un dossier provisoire en se fiant à son horodatage. À terme, proposer le dernier slot confirmé seulement après validation du profil et de la partie. Une fermeture anormale doit aussi indiquer si une demande restait en cours.

## Évolution du schéma et opérations du joueur

**Proposition.** Conserver une génération complète comme unité de cohérence. Introduire par migration versionnée les annexes `achievements.json`, `statistics.json` et `mods.json` dans chaque génération concernée. Leur version, leur empreinte et le dernier identifiant d’événement inclus figurent dans les métadonnées. Un module facultatif désactivé conserve ses données existantes sans émettre d’événement. Modifier la limite des métadonnées uniquement après mesure. Le lecteur actuel refuse les champs inconnus du schéma 1.

Distinguer les données liées à la progression et les informations du catalogue de slots. Le catalogue contient le libellé, la dernière utilisation et une référence au dernier enregistrement confirmé. Les durées réelle et simulée, la progression vérifiable, les versions et les mods proviennent de la génération. Indiquer « inconnu » si un import ne permet pas de les établir. Lister les slots à la demande, par pages, sans plafond produit sur leur nombre. Un index de recherche doit pouvoir être reconstruit.

| Opération prévue | Invariant et test d’acceptation |
|---|---|
| Créer, sélectionner, renommer | Générer un identifiant interne stable, autoriser les libellés localisés. Une collision de nom visible ne fusionne aucune partie. La sélection exige un profil compatible. |
| Dupliquer | Lire une génération validée, ouvrir une destination neuve, publier ses octets avec une nouvelle identité et tracer la filiation. Les événements ultérieurs, statistiques et succès des deux branches évoluent séparément. |
| Importer et exporter | Suivre le [contrat de transport](SAVES.md). Après import, reconstruire uniquement les accomplissements démontrables. Le fichier d’origine doit rester intact. |
| Restaurer | Afficher la progression qui va être remplacée. Revenir aux annexes de la même génération, sans fusion avec l’avenir de la partie ni double attribution. Préserver la version écartée. |
| Supprimer | Exiger une confirmation nommant la partie et la portée sur l’historique. Refuser un slot ouvert. Proposer d’abord un export et une mise à l’écart réversible. L’effacement définitif nécessite une action distincte. |
| Changer de version ou de mods | Comparer les [identités de compatibilité](MODS.md). Tester le chemin de migration sur une nouvelle destination, relire et valider avant sélection. Conserver l’ancienne partie. Sans convertisseur éprouvé, utiliser une nouvelle partie. |

## Rétention à valider

**HYPOTHESIS.** Le prototype n’efface aucune génération. Avant d’ajouter une politique configurable en nombre, durée ou espace, mesurer le coût de `history()`, du tri, des lectures et des synchronisations avec des historiques croissants sur chaque plateforme. Ne pas faire ce travail à chaque image.

- Sous verrou, protéger la plus récente génération jouable, la précédente valide si elle existe, les versions explicitement conservées et les références d’une migration active. Une tête corrompue ne compte jamais comme sauvegarde de secours.
- N’autoriser le nettoyage automatique des générations plus anciennes qu’après publication confirmée et relecture métier. Ne jamais sacrifier l’unique copie valide pour libérer la place de sa remplaçante.
- Prévoir un nettoyage séparé des restes provisoires après reprise, avec contrôle du nom, du type et du propriétaire. Ne pas suivre de lien. Simuler une interruption pendant le nettoyage et pendant chaque migration de schéma.
- Tester au minimum deux sessions concurrentes, une interruption avant et après publication, un manque d’espace réel sur volume de test, une horloge reculant, une désinstallation précédée d’un export et une restauration sur appareil vierge. Les erreurs d’espace d’EXP-0003 sont injectées.
