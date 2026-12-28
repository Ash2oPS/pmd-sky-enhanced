# Frontières entre Rust, C et Android

Les [appels Windows](../experiments/M03-displays.md) sont isolés dans l’hôte. La procédure de fenêtre ne conserve pas de référence à la session. La [sortie WinMM](../experiments/M03-windows-audio.md) conserve les données empruntées jusqu’à restitution de chaque tampon par le pilote.

**Contrat d’isolation · [ADR-0001](../decisions/ADR-0001-rust.md).** Une interface entre langages, ou FFI, doit préciser les représentations binaires, le propriétaire des objets, la durée de l’emprunt, le fil autorisé et les sorties d’erreur. Le projet garde ces obligations dans les adaptateurs concernés.

Deux familles d’interfaces sont étudiées ici. Les bancs synthétiques comparent du C à du Rust. Le laboratoire Android appelle Rust depuis Java via JNI. Les bancs ne sont pas requis pour faire fonctionner l’application. Le [cœur](../../crates/sky-core/src/lib.rs) n’appelle aucun de ces adaptateurs.

## Essai Rust et C vérifié

[EXP-0002](../experiments/EXP-0002-execution.md) utilise [un script de génération](../../experiments/exec-probe/build.rs) et [un préambule C11](../../experiments/exec-probe/src/native.c) originaux. [Le manifeste](../../experiments/exec-probe/Cargo.toml) limite `cc` à la construction. Le compilateur C produit une bibliothèque statique locale pour la cible choisie. Le [module Rust](../../experiments/exec-probe/src/backends.rs) concentre les déclarations, l’appel non sûr et la conversion des statuts dans `backends::native`.

| Élément contrôlé | Contrat actuel |
|---|---|
| `State` | `#[repr(C)]`, alignement de 4 octets, taille de 100 octets. Huit registres `u32` à l’octet 0, drapeaux à l’octet 32, seize mots de mémoire à l’octet 36. Assertions de taille, d’alignement et d’offsets côté Rust et C. |
| `probe_control` | Un `u32` en entrée et en sortie. Calcul pur défini pour toute valeur. Déclaré appelable en Rust sûr. La définition exacte du symbole reste à la charge de l’adaptateur. |
| `probe_run` | Emprunt exclusif de l’état, indice de bloc et taille du lot en `u32`, pointeur vers un `u32` de diagnostic distinct. Quatre blocs connus. Une à 64 répétitions par appel. |
| Rétention | Appel synchrone. Aucun pointeur conservé, aucun rappel vers Rust, transfert de propriété, allocation partagée ou déroulement de pile au travers de la frontière. |
| Données invitées | L’adresse calculée reste un entier. Le C vérifie alignement et bornes avant d’indexer les mots. Les registres sont choisis parmi des indices validés à la génération. |

**Justification des opérations non sûres.** Le bloc `unsafe extern "C"` engage l’exactitude des deux signatures. Avant `probe_run`, la référence Rust exclusive à l’état et la variable locale de diagnostic garantissent deux destinations initialisées, valides, alignées et disjointes pendant l’appel. Le C n’y accède que pendant cette période. Les opérations sur les données invitées utilisent des entiers non signés. Les vérifications de nullité côté C ne valident pas un pointeur arbitraire. Seul l’adaptateur peut établir la durée de vie et l’exclusivité.

| Statut C | Effet dans le banc |
|---:|---|
| 0 | Lot terminé. Le diagnostic d’adresse est ignoré. |
| 1 | `Address` avec la première adresse fautive. Les instructions précédentes ont pu modifier l’état. |
| 2 | `Batch`. Taille hors plage ou argument pointeur nul côté C. Aucun effet sur l’état. L’adaptateur Rust fournit toujours les deux pointeurs. |
| 3 | `InvalidBank`. Bloc absent. Aucun effet sur l’état. |
| Autre | Rupture du contrat local. Le programme de mesure échoue côté Rust après le retour du C. |

Cette interface interne est construite en une fois. Elle n’a ni symbole de négociation de version, ni format de sauvegarde stable. Les [tests différentiels](../../experiments/exec-probe/src/checks.rs) contrôlent valeurs et erreurs sur les deux hôtes. Ils n’établissent pas l’absence générale de comportement indéfini en C. La disposition de `State` ne décrit pas celle de la DS.

**Mesure.** Le témoin arithmétique isole un appel simple. La durée d’un bloc généré inclut aussi sa sélection, le calcul, les validations et les optimisations que chaque compilateur peut effectuer. Une soustraction des deux durées ne mesure pas à elle seule le coût d’une FFI. Les mesures de ce banc ne renseignent pas sur le coût Java ou GPU.

## Conventions des objets générés séparément

[EXP-0008](../experiments/EXP-0008-scale.md) isole une autre surface d’appel. [Le générateur et son pilote](../../experiments/exec-probe/src/bin/scale/units.rs) échangent un indice et un paramètre de 32 bits, puis un état de 64 bits, avec un résultat de 64 bits. Chaque valeur binaire est représentable. Aucun pointeur ni transfert d’allocation. Le pilote déclare le symbole externe appelable en Rust sûr sous ce contrat. Les déclarations exportées sans modification de nom imposent un seul objet généré par exécutable. Les deux objets concurrents utilisent volontairement les mêmes symboles.

Le [contrôle des objets](../../experiments/exec-probe/src/bin/scale/tools.rs) vérifie les symboles attendus et l’absence de dépendances non résolues dans la série complète. Chaque objet Windows est lié et exécuté. Les objets Android sont inspectés avant liaison. Cela n’établit pas l’interopérabilité à l’exécution de cette seconde interface sur Android.

## Laboratoire Java et Rust vérifié par lecture du code

Les [déclarations Java](../../apps/android-lab/java/LabActivity.java) et [exports Rust](../../apps/android-lab/src/lib.rs) se correspondent par nom, paramètres et type de retour. La convention `extern "system"` suit la plateforme. L’attribut `unsafe(no_mangle)` impose un nom externe unique et une signature conforme à l’appelant. Les quatre méthodes sont statiques. Le passage par JNI n’expose aucune structure du processeur invité.

| Appel | Propriété, fil et cas d’erreur |
|---|---|
| `attach` | Le fil de rendu de la sortie reçoit une surface Java vivante. L’adaptateur vérifie les valeurs nulles et les dimensions positives. `NativeWindow::from_surface` obtient une référence native conservée par l’objet de surface puis libérée à sa destruction. Le type et la validité de l’objet Java dépendent de la déclaration appelante. |
| `frame` | Le même fil emprunte sa sortie locale. La valeur positive indique une soumission. Zéro signale notamment une image non soumise. Une erreur négative doit être traitée par le propriétaire. Une soumission ne garantit pas une présentation physique. |
| `detach` | Retire l’objet local, attend la fin du travail GPU et libère la sortie. Le propriétaire Java synchronise l’arrêt avec la destruction de la surface. Une sortie déjà absente ne doit pas être libérée deux fois. |
| `advance` | Le fil de l’activité transmet l’intervalle en nanosecondes. L’horloge est distincte des sorties. Une valeur négative la réinitialise dans le laboratoire. |

L’adaptateur ne stocke ni `JNIEnv` ni référence locale Java entre les appels. Il protège les opérations partagées de configuration et de soumission. Le garde `catch_unwind` renvoie `-99` pour une panique Rust récupérable. Il ne couvre ni l’abandon du processus, ni une erreur mémoire native, ni une exception étrangère. Une erreur de cette catégorie doit rendre la session concernée indisponible jusqu’à sa reconstruction. Le risque de blocage si le pilote tarde pendant le détachement reste à mesurer.

### Récepteur de stockage privé

Le [récepteur de diagnostic](../../apps/android-lab/java/SaveProbeReceiver.java) et son [adaptateur JNI](../../apps/android-lab/src/sandbox_jni.rs) empruntent un chemin distinct. La [sonde de stockage](../../apps/android-lab/src/sandbox.rs) ne dépend d’aucun type Java et interdit le code Rust non sûr. [EXP-0021](../experiments/EXP-0021-sandbox.md) décrit les contrôles, les résultats et les cas de refus.

| Frontière | Contrat de la sonde |
|---|---|
| Déclenchement | Diffusion ordonnée et explicite, composant protégé côté appelant par `android.permission.DUMP`. Aucune permission demandée par l’application. Le récepteur lit seulement l’identité du composant dans l’Intent. |
| Appel | Méthode privée statique `int probe(String privateRoot, long[] outputUs)`. Descripteur JVM `(Ljava/lang/String;[J)I`. Symbole `Java_org_skyfoundation_probe_SaveProbeReceiver_probe`. Les deux premiers arguments natifs sont l’environnement JNI du fil courant et la classe. |
| Provenance | Le contexte de l’application fournit son propre dossier privé hors sauvegarde. Java vérifie son parent canonique. Rust vérifie le chemin absolu, l’identité du paquet de laboratoire, la terminaison attendue et l’absence de redirection. Aucun autre chemin ne peut être demandé au récepteur. |
| Emprunt | Java possède la chaîne et alloue exclusivement pour cet appel un tableau de trois `long`. Rust vérifie les références, les fonctions de la table et les longueurs. `GetStringRegion` copie au plus 1 024 unités UTF-16 dans un tableau local. La conversion refuse les séquences invalides. Aucun pointeur de la VM ne survit à la fonction. |
| Sortie | Après réussite du nettoyage, `SetLongArrayRegion` copie trois entiers `i64` en µs. Le statut JNI `1` indique le succès natif. Tout statut négatif, exception en attente ou résultat incohérent empêche une réponse positive. La chaîne de résultat ne contient ni chemin, ni contenu de fichier. |
| Durée | L’appel JNI de cette sonde est synchrone sur un fil de travail unique. Aucun appel JNI sur le fil de rendu ou depuis une tâche native différée. Le contrôle de temps côté Java peut conclure à l’échec avant le retour d’une entrée-sortie bloquée. Le verrou de travail reste alors pris jusqu’au retour. |

Les [appels par région](https://developer.android.com/ndk/guides/jni-tips) évitent une référence épinglée et une opération de libération manuelle. L’adaptateur vérifie `ExceptionCheck` après chaque appel susceptible de laisser une exception. Il revient immédiatement dans Java si elle est présente. La VM et la signature appelante restent nécessaires pour garantir les types concrets des références, qu’un simple test de nullité ne peut établir.

## Conditions d’extension proposées

- **Nécessité.** N’ajouter une frontière que pour un service imposé par la plateforme ou pour un gain mesuré avec un coût de maintenance acceptable. Un résultat sur quatre blocs ne justifie pas une dépendance native du cœur.
- **Portée du code non sûr.** Garder `forbid(unsafe_code)` dans les modules de domaine. Pour chaque exception, documenter au point d’appel la validité des données, l’alignement, les longueurs, la concurrence et les conditions du retour. Présenter une fonction Rust sûre lorsque ces obligations sont satisfaites en interne.
- **Version.** Si deux composants peuvent évoluer séparément, vérifier version de l’interface, taille des structures, alignement et capacités avant le premier appel. Refuser toute incompatibilité avant modification. Ne charger aucune bibliothèque fournie par un mod.
- **Types.** Employer des entiers de largeur définie, des tailles contrôlées et des identifiants opaques associés à une génération. Éviter les références Rust, objets de trait, `Vec`, `String` et énumérations à valeurs non validées dans une interface C. Pour un tableau, associer adresse, nombre d’éléments, capacité en octets et règles de validité explicites.
- **Allocation.** L’entité qui alloue libère. L’emprunt synchrone borné est le cas normal. Pour un travail asynchrone, définir le transfert et l’accusé de fin, annuler les rappels puis attendre le dernier avant destruction. Un ancien identifiant ne doit pas viser une nouvelle surface.
- **Erreurs.** Aucun déroulement de pile, saut non local ou exception ne doit franchir la frontière. Convertir le résultat dans le langage d’origine. Conserver l’effet des opérations déjà achevées. En production, un statut inconnu invalide le composant et doit être remonté explicitement.
- **Coût.** Regrouper les opérations uniquement jusqu’à la prochaine [échéance observable](GAME_EXECUTION.md). Éviter un appel JNI par sprite ou un appel C par mot mémoire. Comparer les lots, la durée de traversée, les copies et l’attente de synchronisation sur les appareils cibles.

### Vérifications avant promotion

1. Contrôler les symboles exportés et les assertions de disposition sur x64 et ARM64. Tester les indices invalides, tailles nulles, tailles maximales et erreurs tardives avec des pointeurs toujours valides.
2. Exercer des séquences répétées de création, redimensionnement, détachement et reprise. Injecter une sortie absente, une préparation échouée et une génération périmée. Vérifier l’absence de rappel après destruction.
3. Vérifier séparément le Rust pur et l’intégration réelle avec le compilateur natif. Prévoir des essais instrumentés pour les dépassements, fuites et usages après libération, puis vérifier les erreurs sur Android avec les diagnostics JNI adaptés. Aucune couverture par ces instruments n’est revendiquée ici.
4. Si l’interface C grandit, comparer génération d’en-têtes par `cbindgen` et import d’un en-tête C par `bindgen`. Choisir une seule définition de référence et vérifier les différences en intégration. Pour deux fonctions privées, les signatures et assertions actuelles évitent une chaîne supplémentaire.

## Lecteur de jeu

[Le lecteur de développement](../../apps/android-player/src/lib.rs) possède son propre adaptateur. Seul le fil du moteur reçoit un identifiant numérique valable sur ce fil. Le démarrage lit un dossier privé et vérifie l’image avant de sélectionner un historique de sauvegarde. La [planification](../experiments/EXP-0036-pacing.md) réserve les pas. Chaque appel de jeu écrit les images, le son et les métadonnées dans des tableaux Java préalloués. Les contrôles de taille et d’état précèdent l’exécution. Les exceptions et erreurs sont vérifiées après chaque copie. Un arrêt après mutation invalide la session. Une fermeture périmée ne libère jamais une session plus récente.

[EXP-0045](../experiments/EXP-0045-display-clock.md) décrit le contrat de propriété des tampons, les tests de rejet, les mesures sur le GPU et les limites de la preuve. Aucune adresse de la machine ou de la VM ne traverse les files entre fils. Le code de rendu ne détient pas l’état de jeu.

## Références techniques

Consultées le 27 décembre 2026. La [représentation des types Rust](https://doc.rust-lang.org/reference/type-layout.html) décrit `repr(C)`. Le [guide de l’édition 2024](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-extern.html) précise la responsabilité des signatures externes. Le [Rustonomicon](https://doc.rust-lang.org/nomicon/ffi.html#ffi-and-unwinding) détaille les risques du déroulement de pile. Les [conseils JNI Android](https://developer.android.com/ndk/guides/jni-tips), le [cycle de vie de SurfaceHolder](https://developer.android.com/reference/android/view/SurfaceHolder.Callback) et les [ABI du NDK](https://developer.android.com/ndk/guides/abis) encadrent la partie mobile.

---

## TLDR

- Le C sert à une mesure isolée. L’application Android passe par JNI pour ses surfaces, son horloge et l’essai de stockage privé.
- Chaque appel garantit qui possède les données et combien de temps elles restent valides.
- La frontière du lecteur est testée sur ARM64 avec les deux panneaux et la sortie audio en mémoire. La qualification des fenêtres et du son physiques est séparée.
