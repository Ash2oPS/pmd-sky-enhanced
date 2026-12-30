# Sauvegarde native et transport

## Sauvegarde automatique du lecteur

Le [suivi des entrées jouables](../../crates/sky-nds/src/machine/autosave.rs) confie les données nécessaires aux routines d’écriture du programme européen. Le [bus de sérialisation](../../crates/sky-nds/src/machine/autosave/serializer.rs) travaille sur le fil du stockage. Il dispose d’une pile privée, de pages bornées et d’une destination locale distincte de la mémoire persistante de la session. Aucun registre de processeur, état graphique, périphérique ou état instantané du moteur ne peut être rechargé depuis le point publié.

L’auto en donjon réutilise la représentation native de l’étage. Seule la session ouverte consomme sa copie de la page de contrôle. Le fichier automatique reste réutilisable. La commande volontaire d’interruption passe toujours par le flux natif à usage unique. Les deux chaînes sont [vérifiées séparément](../experiments/SLOT-006-auto.md). L’export d’une manuelle n’inclut pas les fichiers de l’auto.

Les deux lecteurs [choisissent une partie avant la session](SAVE_SLOTS.md#catalogue-du-lecteur). Le jeu conserve ses propres commandes et ses points de sauvegarde. L’identité de la partie demeure fixe tant que la session possède son verrou. Une nouvelle partie utilise une mémoire vierge. L’aperçu animé de l’équipe utilise les ressources déjà vérifiées sans faire progresser le jeu.

Lors des [deux sauvegardes normales](../experiments/M04-normal.md), un contrôle valide en mémoire peut encore précéder un échec de stockage. Attendre la confirmation du rédacteur avant de déclarer la génération disponible. Vérifier la réouverture dans un processus neuf.

Le [contrôle de copie native](../experiments/M07-native-copy.md) compare chaque octet après deux lectures indépendantes et réexport vers une destination neuve. Seules des générations créées par le lecteur ont été vérifiées. La provenance WatermelonDS reste à confirmer.

**Contrat proposé · [ADR-0007](../decisions/ADR-0007-saves.md).** La sauvegarde échangeable est l’image de la mémoire persistante de la cartouche. La reprise charge la dernière partie normale validée. Les états instantanés du processeur, de la mémoire et des services du moteur sont exclus. Un enregistrement rapide produit par le jeu reste dans l’image et suit les règles du jeu, y compris si sa lecture le consomme.

**M01.** La [vérification de bout en bout](../experiments/EXP-0048-save-cuts.md) distingue la fin du transfert SPI de la publication durable. Une somme valide seule ne suffit pas à autoriser cette publication.

Les [formats et preuves d’interopérabilité](../research/SAVE_FORMATS.md) font autorité pour les conteneurs. Les [slots](SAVE_SLOTS.md) définissent la publication, la restauration et l’historique. Cette page définit qui peut remettre quels octets au jeu, et à quel moment.

## Frontières

```mermaid
flowchart LR
    Source[Document fourni] --> Platform[Adaptateur de plateforme]
    Platform --> Parser[Transport borné]
    Parser --> Gate[Validation du jeu et du contexte]
    Manifest[Profil résolu] --> Gate
    Gate --> Slot[Slot privé verrouillé]
    Slot -->|Génération vérifiée| Native[Mémoire native de la session]
    Native -->|Écriture terminée| Barrier[Point de sauvegarde cohérent]
    Events[Succès et statistiques du slot] --> Barrier
    Barrier -->|Image et annexes séparées| Writer[Service de persistance]
    Writer --> Slot
    Slot --> Export[Export explicite]
    Export --> Platform
```

- **Plateforme.** Ouvre le document choisi, borne le flux avant allocation et ne confie au domaine ni autorisation Android, ni objet JNI, ni chemin issu du fichier. Ne jamais modifier, déplacer ou partager automatiquement l’original.
- **Transport.** Reconnaît une enveloppe, préserve ses octets et fournit une vue native. Une erreur de conteneur termine l’opération sans création de partie.
- **Validation métier.** Confronte édition, schéma, blocs, intégrité, profil et version. L’empreinte de contexte vient du [profil résolu](MODS.md). Un fichier externe ne porte pas nécessairement cette identité. Une provenance inconnue reste en attente hors des slots jouables. Une correspondance de taille ou de somme interne ne suffit pas.
- **Session.** Possède la mémoire native modifiable. La logique du jeu décide du moment et des octets de la sauvegarde. Le transport ne corrige jamais de champ, de somme ou de copie secondaire.
- **Persistance.** Possède le verrou du slot. Le service traite une image figée à la fois, sans emprunter la mémoire de simulation. Il rend le numéro de génération ou une erreur exploitable. Les annexes modernes restent séparées.

## Contrat déjà exercé

**VERIFIED.** [sky-saves](../../crates/sky-saves/src/lib.rs) interdit `unsafe` et n’a pas de dépendance au rendu, à Android ou au jeu. `SaveImage::parse(&[u8])` contrôle la structure avant de copier les octets. `format()` donne `Raw`, `DsvV0` ou `DsvV0Padded`. `raw()` expose les 131 072 octets natifs. `original()` restitue l’entrée exacte, remplissage et suffixe compris. Les deux vues sont immuables.

Un appelant qui lit un flux doit s’arrêter à **262 267 octets lus**, soit la plus grande entrée admise plus un octet témoin, même sans taille déclarée. Rejeter le dépassement avant `parse`. Prévoir le coût du tampon source et de la copie possédée. Une nouvelle famille de mémoire exigera son propre descripteur et de nouveaux tests.

**Limite.** `Slot::commit` peut archiver une image externe sans contexte d’origine. Le service au-dessus du prototype doit en interdire l’activation tant que le contexte et la validité métier ne sont pas établis. Les essais [EXP-0003](../experiments/EXP-0003-saves.md) couvrent le transport et la publication. Le moteur ne sait encore ni reprendre une partie, ni produire une nouvelle sauvegarde normale.

## Importer puis réexporter

1. **Lire dans un espace isolé.** S’assurer que le producteur a fermé la partie. Relever en privé longueur constatée, format candidat, empreinte et provenance déclarée. Arrêter en cas de lecture instable ou interrompue.
2. **Qualifier le contenu.** Distinguer une enveloppe inconnue, un remplissage ambigu, une mémoire vierge et une partie illisible. Pour le jeu reconnu, comparer chaque bloc avec un validateur éprouvé sur sa révision. Conserver les octets inconnus. Le validateur européen et la sélection du bloc valide restent à développer.
3. **Associer.** Comparer le profil avec le contexte attesté ou restituer un diagnostic précis des informations manquantes. Créer par défaut un nouveau slot. Ne pas convertir silencieusement une partie existante vers un autre ensemble de règles.
4. **Exporter sans changement.** Proposer la vue native ou l’original exact de la génération choisie. Pour WatermelonDS, exporter la vue native sous le suffixe effectivement configuré. Comparer longueur et octets après relecture de la destination si elle est permise.
5. **Exporter après progression.** Partir de la génération nouvellement confirmée. Garder l’ancien conteneur dans son historique. Exporter le brut validé. La fabrication ou l’actualisation d’une enveloppe DSV exige une preuve séparée sur le producteur visé. Recoller un ancien suffixe sans validation est exclu.

L’export de la partie seule n’emporte ni statistiques, ni succès, ni liste de mods. Un éventuel export de profil conserve ses réglages et références séparément. Un fichier fourni comme entrée ne devient jamais la cible automatique des écritures de session.

## Sauvegarder pendant une session

**INFERRED.** Les mesures d’[EXP-0003](../experiments/EXP-0003-saves.md) justifient un service d’écriture hors de la boucle graphique. Dans un premier essai, limiter la file à une transaction en cours et une en attente par slot. Mesurer ensuite le pic de mémoire et le temps jusqu’à confirmation avant de maintenir ce choix.

1. Identifier la fin d’une écriture native complète dans le protocole du jeu. Une succession d’écritures partielles ne constitue pas un nouveau point de reprise. Vérifier ce signal sur la variante exacte.
2. À cette limite de simulation, figer les octets natifs et le dernier identifiant d’événement inclus. Joindre seulement les annexes correspondant à cette même limite. Associer une requête unique au slot et à sa génération de départ.
3. Traiter les requêtes dans l’ordre. Si la file est pleine, suspendre l’avancement à une limite sûre en gardant la présentation réactive. Conserver chaque demande de sauvegarde normale séparément. La vitesse simulée ne raccourcit aucun délai réel de stockage.
4. Rendre à la session le résultat de **sa** requête. Une publication confirmée peut mettre à jour le dernier slot valide. Une erreur avant publication laisse la précédente utilisable. Une publication incertaine exige réouverture et comparaison avant toute nouvelle tentative.
5. Avant changement de profil, fermeture volontaire ou export de la dernière progression, attendre le résultat. En veille, arrêter les nouvelles requêtes et tenter de terminer la transaction. Un arrêt brutal doit rester récupérable même sans notification de fermeture. Ne pas annoncer une sauvegarde réussie sur simple mise en file.

Comparer les entrées, événements et octets natifs à vitesse normale puis accélérée. Une attente d’écriture ne doit ni ajouter de cycles simulés ni consommer de hasard. La [sonde temporelle](../experiments/EXP-0005-time.md) utilise une marque fictive. Le raccordement au stockage réel reste à éprouver.

## Limites de plateforme et diagnostics

**DOCUMENTED.** Android permet l’accès à un document choisi via [ACTION_OPEN_DOCUMENT et ACTION_CREATE_DOCUMENT](https://developer.android.com/training/data-storage/shared/documents-files). Le second peut ajouter un numéro au nom demandé. Le [stockage interne privé](https://developer.android.com/training/data-storage/app-specific) évite de dépendre d’un volume amovible. [Auto Backup](https://developer.android.com/identity/data/autobackup) inclut par défaut plusieurs dossiers applicatifs et exclut `getNoBackupFilesDir()`.

**Proposition.** Réserver un répertoire interne privé exclu des sauvegardes système automatiques aux données locales du joueur. Documenter la perte possible à la désinstallation et proposer l’export avant toute opération destructrice. Utiliser le sélecteur de documents pour des copies ponctuelles. Traiter un fournisseur comme un flux susceptible d’être interrompu, sans lui demander un renommage atomique de répertoire. Afficher le nom effectivement attribué. Sur desktop, ouvrir une destination neuve et distincte de l’entrée.

| Incident à éprouver | Résultat requis |
|---|---|
| Sélection annulée, autorisation révoquée, fournisseur absent ou lecture courte | Interrompre la copie sans toucher au dernier slot valide. Autoriser une nouvelle sélection. |
| Fournisseur ayant reçu une partie des octets, fermeture en erreur ou lecture de contrôle interdite | Distinguer export échoué et export non vérifiable. Conserver la génération locale. Signaler une éventuelle destination incomplète. |
| Espace insuffisant, veille, changement de profil ou demande concurrente pendant l’écriture | Protéger l’historique, rendre l’état de publication et proposer la récupération adaptée. |
| Version inconnue, profil absent ou somme invalide | Refuser l’activation. Distinguer le besoin du bon profil, la nécessité d’une autre version et une corruption établie. |

Les diagnostics exportables contiennent catégorie, phase, nombre d’octets, version du format et code d’erreur. Exclure chemins, URI, données de partie, noms du joueur et empreintes personnelles. [EXP-0021](../experiments/EXP-0021-sandbox.md) valide le chemin privé sous l’identité de l’application sur la Thor. Les échanges avec un fournisseur de documents restent à tester. Le critère d’interopérabilité reste le [protocole WatermelonDS](../research/SAVE_FORMATS.md#protocole-dacceptation-watermelonds).
