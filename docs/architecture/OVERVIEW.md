# Modules existants et assemblage cible

## Dépendances locales constatées

**VERIFIED.** Les flèches du premier diagramme indiquent une dépendance Cargo locale directe. Les appels à des programmes externes et les bibliothèques généralistes sont omis. Vérifier le [workspace](../../Cargo.toml) avec `cargo metadata --format-version 1 --no-deps --locked` et les dépendances conditionnelles avec `cargo tree --locked -p android-lab --target aarch64-linux-android`.

```mermaid
flowchart TB
  subgraph Outils
    xt[xtask]
    inspect[sky-inspect]
  end
  subgraph Bibliothèques
    core[sky-core]
    save[sky-saves]
  end
  subgraph Expériences
    entry[entry-probe]
    exec[exec-probe]
    gpu[gpu-probe]
    trace[trace-probe]
    audio[audio-probe]
  end
  apk[android-lab · cible Android]
  xt --> core
  trace --> core
  entry --> inspect
  apk --> gpu
  apk --> core
  apk --> save
```

| Propriétaire | Ce qu’on peut appeler | Limite actuelle |
|---|---|---|
| [sky-core](../../crates/sky-core/src/lib.rs) | Horloge, coordonnées, registre de réglages, index de succès, couches virtuelles en mémoire | Bibliothèque sans fenêtre. Aucun processeur DS intégré. |
| [sky-saves](../../crates/sky-saves/src/lib.rs) | Détection de conteneur, intégrité, historique, verrou et transactions locales | Aucune sémantique complète de partie. Le profil provient de l’appelant. |
| [sky-inspect](../../tools/sky-inspect) et [entry-probe](../../experiments/entry-probe) | Inspection en lecture seule et fenêtre limitée du programme ARM9 | L’image personnelle est facultative et fournie explicitement. Les lectures ne sont pas un chargeur de jeu. |
| [exec-probe](../../experiments/exec-probe) | Émission, exécution différentielle et coût de construction de séquences originales | Aucune dépendance du cœur envers le générateur, un compilateur externe ou le témoin C. |
| [trace-probe](../../experiments/trace-probe) et [audio-probe](../../experiments/audio-probe) | Trajectoires, événements, mémoire des index et marqueurs temporels | Pas de scène jouable ni de sortie sonore. |
| [gpu-probe](../../experiments/gpu-probe) et [android-lab](../../apps/android-lab) | Mires hors écran et sur surfaces Android, essai privé de stockage | Seule l’application de diagnostic peut dépendre directement d’une expérience. |
| [xtask](../../tools/xtask) et [scripts Windows](../../tools/android) | Commandes, campagnes, contrôles et packaging du laboratoire | Outils de développement absents du paquet. |

## Cible de conception

**HYPOTHESIS.** Le second schéma représente des flux de données envisagés. Il ne prescrit ni autant de bibliothèques que de cases ni autant de fils que de services.

```mermaid
flowchart LR
  source[Source locale] --> inventory[Validation et sélection du profil]
  options[Réglages versionnés] --> inventory
  inventory --> files[VFS immuable]
  files --> bus[Bus et services invités]
  host[Plateforme] --> keys[Entrées horodatées]
  keys --> session[Session et ordonnanceur]
  replay[Origine et relecture] --> session
  session --> cpu[ARM9 et ARM7]
  cpu <--> bus
  bus --> session
  session --> facts[Faits ordonnés et suivi]
  session --> view[État de vue versionné]
  view --> frame[Composition de chaque sortie]
  view --> ui[Interface]
  ui --> keys
  ui --> frame
  session --> sound[File audio]
  facts --> frozen[Génération à publier]
  session --> frozen
  frozen --> storage[Service de stockage]
  storage --> result[Résultat de transaction]
  result --> session
```

### Contrats de frontière

Les noms suivants décrivent des rôles à spécifier avant intégration. Les types déjà exposés sont indiqués dans les pages de chaque module.

| Passage | Propriété, unité et invariant | Défaillance |
|---|---|---|
| Source → profil validé | Identité d’image, version de format, couches ordonnées, provenance, paramètres de partie et schéma. Les données restent en lecture seule tant que la génération est empruntée. | Refuser un format inconnu, une plage invalide ou un profil incomplet avant publication. Garder la version active. |
| Hôte → session | Identifiant du périphérique, génération d’affichage, date monotone, ordre et action logique. La session fixe le moment simulé d’application. | Annuler les gestes périmés et relâcher les actions à la déconnexion. |
| Session → exécuteur | État invité exclusif et borne temporelle. À la sortie, quantité exécutée, position de reprise et motif. Tous les chemins passent par les mêmes accès observables. | Arrêter à la première opération non décrite. Une reprise exige de connaître les effets déjà acquis. |
| Session → vues et son | Vue cohérente en lecture seule, moment simulé, génération du profil et de la scène. Les effets audio logiques s’exécutent même si la sortie est coupée. | Omettre une présentation devenue inutile, jamais une décision, un transfert de mémoire ou une consommation de hasard. |
| Session → suivi → stockage | Faits ordonnés par contexte. La publication lie sauvegarde normale, métadonnées et dernier fait pris en compte. Les annexes restent hors du fichier natif. | Distinguer refus avant publication, publication incertaine et succès vérifié. Réouvrir avant une nouvelle tentative ambiguë. |

### Cycle de vie

1. Construire les capacités de l’hôte. Vérifier l’image locale et le contexte de partie. Un import incomplet ne remplace jamais une source valide.
2. Préparer un profil cohérent et sa génération. Ouvrir le slot avec verrou exclusif et valider sa compatibilité avant tout démarrage.
3. Reconstruire la machine depuis l’amorçage et une éventuelle sauvegarde normale. Les données de rejeu servent d’entrées. L’état interne intégral ne se sérialise pas.
4. Livrer les événements à l’ordonnanceur, appliquer le travail dû et publier des vues indépendantes. Suivre la progression logique et les délais de l’hôte séparément.
5. Suspendre avec abandon des entrées périmées, clôture sûre des surfaces et gel du crédit de temps. La [reprise](THREADING.md) réévalue les périphériques et ouvre une nouvelle époque de présentation.
6. Fermer les producteurs avant les consommateurs qui possèdent encore des ressources. Terminer ou qualifier la dernière transaction. À la mort du processus, repartir du dernier enregistrement valide après contrôle de profil.

### Versions et évolutions

- Distinguer le numéro du programme, la révision de la source, le schéma de réglages, la version de conteneur, la génération d’un slot et les versions de faits et de relecture. Une égalité entre deux de ces valeurs ne prouve rien sur les autres.
- Quand une évolution impose une migration, lire et valider l’ancienne génération en entier, produire une nouvelle génération puis la relire. Conserver l’ancienne jusqu’à la fin du protocole de récupération. Toute version plus récente inconnue reste en lecture seule ou refusée.
- Extraire une bibliothèque quand un deuxième utilisateur, un contrat stable, un risque d’isolement ou une mesure de compilation justifie la séparation. Interdire les dépendances circulaires et les références aux API Android dans la simulation. Maintenir les [invariants de sûreté](FFI.md) et le [registre de provenance](../research/LICENSES.md).

---

## TLDR

- Dix paquets existent. Les programmes de mesure n’entrent pas dans un futur produit par défaut.
- Le système proposé donne à la session seule le droit de faire progresser la partie. Les hôtes, les vues et les services conservent leurs propres ressources.
