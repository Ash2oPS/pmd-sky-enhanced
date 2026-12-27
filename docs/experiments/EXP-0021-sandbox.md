# EXP-0021 · Sauvegardes dans le stockage privé Android

**VERIFIED · APK ARM64 exécuté sur la Thor · 27 décembre 2026.** Les neuf passages dans le stockage privé du paquet publient, restaurent et relisent les générations attendues. Aucune sauvegarde de joueur n’est requise.

**Question.** Les contrôles et les durées de [la sonde du shell](EXP-0003-saves.md) restent-ils valables quand le code est exécuté sous l’identité de l’application et dans son dossier privé hors sauvegarde ? Cet essai passe par l’APK de laboratoire avec une bibliothèque Rust ARM64. Il ne lance aucune activité ni surface.

## Portée et protections

- Le [manifeste](../../apps/android-lab/AndroidManifest.xml) impose `android.permission.DUMP` à l’émetteur selon le [contrat des récepteurs](https://developer.android.com/guide/topics/manifest/receiver-element). L’application ne demande aucune permission et garde `allowBackup=false`. Le composant ne déclare aucun filtre d’intention. Le [récepteur](../../apps/android-lab/java/SaveProbeReceiver.java) exige une diffusion ordonnée et son nom explicite. Il ignore les autres champs. Aucun argument de chemin, profil, URI ou sauvegarde n’est accepté.
- Java obtient [le dossier privé exclu des sauvegardes automatiques](https://developer.android.com/reference/android/content/Context#getNoBackupFilesDir()) auprès du contexte d’application. Le [contrat JNI](../architecture/FFI.md) prévoit cette seule entrée et trois compteurs en sortie. Un dossier différent de celui attendu pour le paquet de laboratoire est refusé. Ce choix volontairement strict reste à qualifier sur d’autres installations Android.
- Le [test Rust](../../apps/android-lab/src/sandbox.rs) crée exclusivement un répertoire temporaire inédit sous cette racine. Il travaille sur deux images brutes artificielles de 131 072 octets chacune, remplies de `0x51` et `0x52`. Aucune sélection de partie ni recherche de sauvegardes existantes. Seul l’objet `TempDir` créé par cet essai peut être fermé. Le succès exige une fermeture explicite et un contrôle d’absence par `NotFound`.
- Aucun sous-processus, verrou de réveil, lancement de fenêtre ou arrêt d’application dans le récepteur. La bibliothèque est chargée sur le fil de travail. Un autre appel concurrent est refusé. Il n’y a ni boucle de relance, ni récupération automatique des dossiers d’un essai interrompu.

## Parcours vérifié en cas de succès

1. Ouvrir un emplacement neuf pour le profil A. Un deuxième accès au même emplacement doit renvoyer `Busy` tant que le premier verrou est détenu.
2. Publier la première image en génération 1 et la seconde en génération 2. Relire les deux versions et comparer tous les octets. Libérer le verrou.
3. Rouvrir le même emplacement avec une autre identité de compatibilité. Exiger `IncompatibleContext` pour la lecture courante, l’ajout et la restauration. Confirmer l’historique inchangé.
4. Écrire la seconde image dans le profil B. Depuis le profil A correct, restaurer la génération 1 sous la forme d’une génération 3. Fermer puis rouvrir A. Vérifier les trois versions, l’ordre de l’historique et l’isolation du profil B.
5. Libérer les emplacements et fermer le répertoire temporaire, y compris si un contrôle échoue. Transmettre les durées uniquement si l’ensemble du parcours et le nettoyage ont réussi.

## Durées et cas de refus

Le récepteur utilise [`goAsync`](https://developer.android.com/reference/android/content/BroadcastReceiver#goAsync()) sans prolonger le délai accordé par Android. Un seul fil peut fixer le résultat puis terminer le [`PendingResult`](https://developer.android.com/reference/android/content/BroadcastReceiver.PendingResult), grâce à une prise atomique. La tâche de surveillance n’utilise aucun réveil matériel. Le [délai du gestionnaire](https://developer.android.com/reference/android/os/Handler#postDelayed(java.lang.Runnable,long)) peut être prolongé par la veille. Le contrôle final emploie le temps réel écoulé, veille comprise.

Trois bornes de laboratoire s’appliquent. Au-delà d’une seconde pour la préparation Java, le traitement natif ne démarre pas. Rust vérifie un budget de trois secondes entre ses phases. À cinq secondes au total, la réponse positive est refusée. Une écriture synchrone déjà engagée ne peut pas être interrompue de façon sûre. Une réponse tardive est ignorée. La seconde demande reste exclue tant que le fil travaille. Une interruption brutale du processus peut laisser des données synthétiques dans son répertoire privé.

| Résultat de diffusion | Interprétation |
|---|---|
| `2101` et les quatre valeurs strictement positives | Contrôles fonctionnels réalisés et répertoire supprimé. La somme des trois opérations ne doit pas dépasser le temps total. |
| Résultat absent, `0` ou format inattendu | Essai non établi. Vérifier paquet, protection de l’émetteur, utilisateur Android, disponibilité du stockage et installation du binaire attendu. |
| `2102`, `2103`, `2104`, `2105` | Composant invalide, travail déjà actif, délai dépassé ou préparation et résultat Java non valides. |
| `2220` à `2224` | Contrat JNI, exception, racine, temps natif ou création temporaire. Une exception encore active peut être rapportée par Java comme `2105`. |
| `2225` à `2229` | Préparation des images ou du premier emplacement, verrou, publication chronométrée, relecture ou refus de contexte. |
| `2230`, `2231`, `2232`, `2299` | Profil B, contrôle final, nettoyage ou panique Rust récupérée. |

Le code rapporté par [`am broadcast` sous Android 13](https://github.com/aosp-mirror/platform_frameworks_base/blob/android-13.0.0_r1/services/core/java/com/android/server/am/ActivityManagerShellCommand.java#L743-L744) est distinct du statut de sortie de la commande. Le résultat attendu contient `Broadcast completed: result=2101, data="sky_saves_v1 initial_us=N update_us=N restore_us=N total_us=N"`. Les quatre `N` désignent des entiers en microsecondes.

## Contrôle de l’APK avant installation

Le [script de construction](../../tools/android/build.ps1) inclut les deux classes Java et la bibliothèque Rust. Sur l’APK de laboratoire de 4 764 124 octets, les contrôles suivants ont été effectués sans démarrer l’application.

- L’inspection du manifeste compilé avec `aapt dump xmltree` montre l’activité et le récepteur, chacun protégé par `android.permission.DUMP`, sans déclaration de permission demandée. La sauvegarde automatique de l’application reste désactivée.
- La table des méthodes de `classes.dex` contient exactement une déclaration `SaveProbeReceiver.probe` de descripteur `(Ljava/lang/String;[J)I`. Les drapeaux `0x10A` indiquent une méthode privée, statique et native. L’emplacement de code DEX est nul comme attendu. L’outil `dexdump` du poste a échoué à mapper le DEX de l’archive. La vérification a donc lu les tables en mémoire selon le [format DEX d’Android](https://source.android.com/docs/core/runtime/dex-format), sans extraire de copie de l’APK.
- `llvm-nm --dynamic --defined-only` sur la bibliothèque ARM64 produite par Cargo retrouve l’export JNI du récepteur et les quatre exports de `LabActivity`. La vérification porte sur les types déclarés, les noms et la présence des symboles. Les neuf appels ci-dessous confirment la résolution de la méthode du récepteur par la VM.
- `Cargo.lock` référence directement `sky-saves` et `tempfile` depuis le laboratoire Android. Les deux paquets étaient déjà verrouillés dans le projet. Aucun paquet externe supplémentaire.

## Reproduction sur la Thor

Appliquer les [prérequis du dépôt](../BUILD.md). Choisir l’identifiant de la Thor autorisée localement dans `$serial`. Attendre l’accueil ou, pour ce test sans fenêtre, la mise en veille. Le [script de diagnostic](../../tools/android/display.ps1) vérifie la disponibilité avant installation puis avant chaque appel même sans `-IfIdle`. Ne pas interrompre une session active.

```powershell
cargo xtask build-android
./tools/android/display.ps1 -Serial $serial -IfIdle -Storage -Install -Repeat 9
```

Le mode `-Storage` est distinct du mode graphique `-Run`. Le lanceur confirme l’identité, la signature locale et l’empreinte du paquet installé. La commande Android envoyée à chaque passage est `am broadcast --user current --include-stopped-packages -n org.skyfoundation.probe/.SaveProbeReceiver`. Aucun chemin ou contenu ne circule dans les paramètres. Exiger une réponse valide pour chaque appel et interrompre la série sur le premier refus. Garder les sorties brutes en local.

Distinguer le premier passage des huit suivants. Le processus et les caches peuvent rester en mémoire entre deux diffusions. Chaque passage crée toutefois un nouveau dossier. Rapporter minimum, médiane et maximum des huit passages, avec le premier à part. Calculer la médiane en prenant la moyenne des deux valeurs centrales une fois les durées triées. Conserver l’état de l’alimentation et les relevés thermiques accessibles. Huit valeurs ne permettent pas de quantifier les longues pauses.

| Compteur | Périmètre exact |
|---|---|
| `initial_us` | Premier `Slot::commit` du profil A après ouverture et test du verrou. |
| `update_us` | Deuxième `commit` de A, avec vérification de la tête précédente. |
| `restore_us` | `Slot::restore(1)` de A, avec vérification et publication d’une nouvelle génération. |
| `total_us` | Temps entre la création du travail Java et le retour JNI. Comprend le démarrage du fil, les contrôles du dossier, le chargement de la bibliothèque, le profil B, les refus, les relectures et le nettoyage. Exclut le démarrage initial du processus par Android, le transport ADB et l’envoi final du résultat. |

## Résultats matériels

**VERIFIED.** La réinstallation a vérifié l’identité et l’empreinte du paquet. Neuf diffusions ordonnées ont renvoyé le résultat 2101. La console signale la veille avant et après la série. Elle reste sur secteur à 100 %, batterie 25 °C et statut thermique Android 0 au relevé de contrôle après la campagne. Aucun écran ouvert, aucune action sur la session du joueur. Les mesures sont en millisecondes.

| Phase | Passage 1 | Minimum 2–9 | Médiane 2–9 | Maximum 2–9 | Médiane des 9 |
|---|---:|---:|---:|---:|---:|
| Publication initiale | 16,911 | 13,014 | 17,770 | 25,149 | 17,485 |
| Mise à jour | 16,554 | 14,576 | 16,4515 | 19,884 | 16,554 |
| Restauration | 15,524 | 14,813 | 17,7265 | 22,100 | 17,069 |
| Travail total | 135,330 | 94,041 | 121,8535 | 131,648 | 124,950 |

**Décision.** Garder la synchronisation durable sur un fil d’écriture avec un seul ordre de publication. À 60 Hz, une seule publication peut dépasser les 16,667 ms. Le moteur doit distinguer demande reçue et engagement confirmé. La sortie du jeu ou un nouveau chargement ne doit jamais présumer la réussite.

Les trois médianes de [la sonde précédente](EXP-0003-saves.md) étaient 13,750 ms, 13,774 ms et 14,542 ms dans le shell de la Thor. Les chronomètres couvrent les mêmes opérations principales. Le code entourant ces opérations, le cycle du processus, les caches et l’identité Android diffèrent. Comparer les ordres de grandeur et les plages avant d’attribuer une différence au stockage.

La validation de cette sonde ne couvre pas une coupure d’alimentation, le sélecteur de documents, l’interopérabilité avec un émulateur, une partie réelle ou les sauvegardes pendant le rendu. Le refus d’un appelant dépourvu de permission n’a pas été testé par une seconde application.

---

## TLDR

- Le paquet ARM64 contient le récepteur protégé et la méthode native attendue.
- Le test utilise exclusivement des fichiers artificiels dans un répertoire privé neuf. Le succès exige une relecture exacte et la suppression du répertoire.
- Sur neuf passages, la publication initiale prend 17,485 ms en médiane. Le cycle avec une partie réelle reste ouvert.
