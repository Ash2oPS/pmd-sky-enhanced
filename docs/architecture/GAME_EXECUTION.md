# Contrat d’exécution du programme invité

Avec les deux processeurs au repos, le [cœur](../../crates/sky-nds/src/machine.rs) peut regrouper les tranches de 32 horloges. Il s'arrête à la même fin de tranche que le premier débordement de minuteur, au plus tard à la prochaine échéance vidéo. Le son avance sur toute la durée. Une dette, un réveil en attente, une transaction active de carte ou de port série, une faute ou le mode précis conservent le pas précédent. Les [tests différentiels](../../crates/sky-nds/src/machine/tests/busproof_registers.rs) contrôlent les interruptions, les accès et le son face au pas fixe.

Les [contrôles de tranches courtes](../experiments/M05-dispatch.md) imposent le retour à l’ordonnanceur quand une interruption devient exécutable. Après remplacement d’une page, une entrée de cache périmée ne peut pas reprendre le bloc précédent.

Le [contrôle d’inventaire et de sortie](../experiments/M05-progress.md) relie les objets à la case occupée, à l’entité et au sac. Une fiche périmée ne suffit pas à compter un objet visible. Après une défaite, comparer les indicateurs quand la confirmation de sauvegarde est refermée.

Lors du [combat à plusieurs acteurs](../experiments/M05-turns.md), l’impact final et la dépense de PP ne se produisent pas à la même trame. Poursuivre la simulation jusqu’au retour en scène et vérifier séparément que le tour n’est pas débité deux fois.

Le [contrôle de génération](../experiments/M05-floor.md) observe deux origines avant la première action. Il sépare le terrain, les acteurs, les objets, la visibilité et les données des cases encore inconnues. Les comparaisons restent internes au test.

Lors de la [reprise normale](../experiments/M04-resume.md), confronter les indicateurs du scénario, les lieux, les deux membres, le sac et les soldes aux points de progression. Isoler les indicateurs qui changent au redémarrage. Le [rejeu d’une interruption](../experiments/M04-isolated-replay.md) consomme la reprise dans la mémoire de travail uniquement.

Au [premier choix de sauvegarde](../experiments/M04-story.md), le lecteur rejoue deux séquences identiques à un délai de confirmation près. L’attente doit conserver le menu et l’état du scénario. Les commandes suivantes, l’état de la mémoire persistante et les sorties sont comparés à la référence propre à chaque séquence.

Le [début de partie](../experiments/M04-start.md) vérifie les choix aux points du scénario, puis les recoupe avec les personnages et les cases de l’étage actif. Le HUD peut ne pas être encore rempli au changement de carte.

Le [menu interactif](../experiments/M03-game.md) a été rejoué sans slot en fenêtres Win32 masquées. Chaque démarrage vérifie les échantillons de commandes, les registres et interruptions des deux processeurs, les écrans et le flux audio logique.

Pour les [modules EU](../experiments/M02-modules.md), contrôler la transformation avant de publier les plages. Le programme invité effectue les vrais chargements. Les [transferts](../experiments/M02-transfers.md) ne peuvent plus annoncer une fin réussie après une erreur de lecture ou d’écriture.

La [première initialisation ARM9](../experiments/M02-blocks.md) est comparée instruction par instruction jusqu’au premier remplissage de 16 Kio. Les lectures de ligne dépendent du calendrier du bus. Le témoin s’arrête avant l’écriture suivante.

Le [contrôle ARM9](../experiments/M01-control.md) refuse un contexte étranger avant l’accès CP15. La [représentation intermédiaire v1](../experiments/M01-ir.md) du banc partage le décodage entre deux chemins et conserve un témoin indépendant. Le [mode à un cycle](../experiments/M01-registers.md) borne l’instant des accès aux ports.

**Proposition · [ADR-0002](../decisions/ADR-0002-execution.md).** Commencer par une référence interprétée en Rust. Ajouter des blocs générés ou des remplacements fonctionnels uniquement sur des entrées reconnues et vérifiées. Garder les mêmes règles de mémoire, de temps et d’erreur pour chaque chemin.

**M01.** La [trace commune](../experiments/M01-timing.md) compare les effets dans leur ordre d’exécution. Les [sondes séparées](../experiments/M01-cpu.md) bornent le diagnostic à la première écriture IME sur ARM7 et à la lecture de CP15 sur ARM9.

Le programme invité désigne ce qui s’exécute dans le modèle de la DS. L’hôte est le PC ou la console Android. Le mode ARM ou Thumb de l’invité reste indépendant de l’architecture x64 ou ARM64 de l’hôte. L’[audit de recompilation](../research/RECOMPILATION.md) expose les alternatives et leurs dépendances.

## État vérifié

- [EXP-0001](../experiments/EXP-0001-cartridge.md) relève une image européenne C2SP, deux programmes et 36 entrées de modules ARM9. Plusieurs partagent une adresse. Les tables des cinq langues dans les scripts sont vérifiées structurellement. La langue affichée reste à confirmer. L’inspecteur ne lance aucun programme.
- [EXP-0002](../experiments/EXP-0002-execution.md) compare une interprétation, une génération Rust et une génération C de quatre blocs synthétiques sur Windows et Android ARM64. [Le résolveur expérimental](../../experiments/exec-probe/src/dispatch.rs) gère une seule zone rechargeable et une entrée par variante. Il refuse les instructions inconnues. Le C reste limité aux [comparaisons de laboratoire](FFI.md).
- [EXP-0005](../experiments/EXP-0005-time.md) vérifie séparément une horloge et une transition fictive. [Le cœur actuel](../../crates/sky-core/src/lib.rs) expose le temps, les entrées et le système de fichiers virtuel.
- [EXP-0008](../experiments/EXP-0008-scale.md) compare la compilation de 32 à 1 024 blocs originaux. Les tailles de code ARM64 sont égales pour ces corpus. Seuls les objets Windows de cette expérience ont été exécutés.
- [EXP-0011](../experiments/EXP-0011-boundaries.md) vérifie sur les deux hôtes une règle synthétique d’interruption avec changement de module et de mode de processeur. Ses blocs sont écrits à la main. Aucun de ces parcours ne relie encore les deux processeurs, les périphériques et le jeu.
- [EXP-0015](../experiments/EXP-0015-entry.md) franchit sur PC la première attente vidéo de l’entrée ARM9 européenne jusqu’à la lecture CP15. [EXP-0017](../experiments/EXP-0017-control.md) ne fait que projeter les opérations suivantes sur des bits inconnus. Le modèle d’amorçage reste à établir.
- [EXP-0020](../experiments/EXP-0020-generated.md) vérifie séparément le repli de cinq blocs générés avec modification externe et échéances. Ces blocs synthétiques n’exécutent aucun code de la ROM.

## Flux proposé

`Machine` représenterait l’unique état modifiable d’une session. Il contiendrait les deux états de processeur, le [bus mémoire](MEMORY.md), l’ordonnanceur et les périphériques. La simulation en aurait la propriété exclusive. Le moteur d’exécution emprunterait seulement l’état du processeur sélectionné et les services nécessaires pendant une tranche de temps.

```mermaid
flowchart TD
    Profile[Profil et source vérifiés] --> Session[Session de simulation]
    Session --> Scheduler[Prochaine échéance dans le temps invité]
    Scheduler --> Core[Processeur prêt]
    Core --> Resolve{Entrée valide dans la vue active}
    Resolve -->|Remplacement qualifié| Service[Service Rust]
    Resolve -->|Bloc qualifié| Aot[Bloc généré]
    Resolve -->|Octets lisibles et instruction reconnue| Ref[Interpréteur Rust]
    Resolve -->|Aucun chemin défini| Stop[Arrêt diagnostiqué]
    Service --> Exit[État et motif de sortie]
    Aot --> Exit
    Ref --> Exit
    Exit -->|Événement ou transfert| Scheduler
    Exit -->|Fin de tranche| Session
    Exit -->|Situation non gérée| Stop
    Exit --> Events[Effets ordonnés et compteurs]
```

Les trois chemins emploient le même bus. Un événement déjà consommé reste inscrit dans l’état officiel. Un rendu, une notification ou un observateur de succès ne peut rappeler l’exécuteur directement. Les communications avec la plateforme passent par des entrées horodatées ou des sorties typées. Le cœur n’ouvre ni fenêtre, ni fichier hôte et ne connaît ni JNI, ni GPU.

### Ouverture et durée de vie

1. Recevoir une [source identifiée](RESOURCES.md), le [profil résolu](MODS.md), les paramètres déterministes et le contexte d’une [partie compatible](SAVES.md). Distinguer une source reconnue, une source modifiée et une source inconnue. Une erreur de préparation conserve la session active.
2. Préparer en privé les espaces mémoire et les capacités vérifiées du profil. Définir explicitement l’état initial de chaque processeur et service. Toute valeur de démarrage supposée, notamment la langue de la machine, exige une trace de validation. Tester la sélection française au premier démarrage puis à la reprise.
3. Activer à une transition sûre, sans appel natif en cours. Un nouveau module chargé à la même adresse change l’identité du code. Un basculement de profil exécutable exige une nouvelle session. Un remplacement visuel validé ne change jamais les instructions.
4. En arrière-plan, arrêter aux frontières d’instruction prévues et suspendre le temps simulé. Après perte de surface, restaurer uniquement les services concernés. Après destruction du processus, repartir du dernier enregistrement natif validé. Les traces de développement ne constituent pas une sauvegarde.

## Entrées, sorties et temps

Les noms du tableau décrivent un contrat à expérimenter. Aucune API publique ni nouvelle crate n’est imposée.

| Contrat envisagé | Données et invariant |
|---|---|
| `ExecutionProfile` | Identité du contenu, révision, capacités par processeur, langue, version des règles de temps et des services. Immuable pendant l’exécution. |
| `EntryKey` | Session, processeur, mode, adresse invitée, vue mémoire, segment et générations pertinentes. Une entrée est résolue de nouveau si une dépendance change. |
| `run_until` | Reçoit une échéance invitée absolue et des emprunts exclusifs courts. Aucun accès à l’horloge murale. Aucun choix selon le nombre d’images effectivement présentées. |
| `RunExit` | Position de reprise, temps réellement consommé, nombre d’instructions achevées et motif. Distinguer transfert, événement dû, attente, limite du demandeur et erreur. Les écritures et événements précédents restent dans l’ordre d’exécution. |
| `Fault` | Problème de source, de modèle, d’entrée, de mémoire, d’instruction ou de budget. Conserver processeur, mode, adresse, module et étape. Aucun octet de jeu ou chemin privé dans un rapport public. |

**Échéances.** Prendre comme limite le premier événement susceptible d’affecter le résultat, y compris interruption, transfert mémoire, synchronisation entre processeurs ou demande de suspension. Convertir les horloges dans une unité entière commune avec restes conservés. Une trame nominale ne définit pas un nombre fixe d’instructions. Les [temporisations du bus DS](https://problemkaputt.de/gbatek.htm#dsmemorytimings) dépendent des accès.

**Ordre.** Commencer avec un seul fil de simulation pour les deux processeurs. Choisir l’agent prêt le moins avancé dans le temps simulé, traiter explicitement les conflits du bus et les événements de même date. Versionner les règles de départage et les vérifier sur traces. Si une instruction commence avant une échéance et peut avoir un effet après celle-ci, revenir au chemin précis avant de l’entreprendre. Décomposer les accès si une observation intermédiaire est possible. Tant que ce cas n’est pas défini, ne pas annoncer un mode fidèle.

**Progrès.** Un processeur en attente ne doit ni avancer arbitrairement ni bloquer l’autre. Si tous attendent, passer au prochain événement planifié. Une tranche n’ayant ni consommé de temps, ni modifié d’état, ni identifié une attente explicite est une erreur du moteur. Une attente sans événement futur doit signaler sa cause. Atteindre une limite de travail de l’hôte rend le contrôle avec la dette intacte.

**Visibilité.** Matérialiser les registres et drapeaux nécessaires avant une sortie, une exception ou un appel de service. Conserver séparément le compteur courant et la valeur visible lors d’une lecture du registre PC. Un changement de mode, un retour indirect ou une reprise après interruption peut sélectionner une autre entrée. La pile d’appels de l’hôte ne sert pas de pile invitée.

## Résolution et reprise sans double effet

| Situation | Conduite proposée |
|---|---|
| Bloc connu, toutes dépendances valides et échéance compatible | Utiliser le chemin qualifié. Toute écriture pouvant invalider la suite provoque un retour au résolveur avant sa prochaine utilisation. |
| Entrée intérieure, module ambigu, contenu différent ou bloc absent | Ne pas forcer une entrée voisine. Lire l’instruction réellement visible si le mode, la vue et sa sémantique sont connus. Sinon arrêter avec la raison. |
| Instruction inconnue du moteur ou service manquant | Signaler la limite du modèle. Ne pas simuler une fin de trame, une réussite, une valeur nulle ou une exception invitée inventée. |
| Exception matérielle connue et prise en charge | Appliquer les changements d’état documentés et transférer le contrôle selon le modèle du processeur concerné. |
| Échec après une lecture à effet de bord ou une écriture | Ne jamais rejouer le bloc depuis le début. Continuer seulement depuis un point exact de reprise. Sinon mettre la session en erreur et conserver la dernière sauvegarde valide. |
| Divergence entre références lors d’un essai | Geler la première différence et désactiver le candidat pour le domaine étudié. Une comparaison isolée ne publie ni sauvegarde, ni succès, ni événement externe. |

## Remplacement progressif

**Hypothèse à tester.** Une petite opération déterministe, sans entrée implicite, constitue le premier candidat. Établir une fiche versionnée par fonction ou service. Préciser le profil, les entrées valides, le mode de retour, les registres à préserver, les zones lues et modifiées, les événements possibles, les erreurs, les appels secondaires et le coût temporel. Une correspondance de nom issue d’une [table publique](../research/DECOMPILATION.md) ne suffit pas.

1. Tester les cas déterminés à la main et une source indépendante du décodeur. Comparer les erreurs et effets intermédiaires, y compris une condition fausse qui doit éviter un accès fautif.
2. Rejouer les mêmes entrées depuis le même état initial dans deux sessions de test isolées. Relier chaque opération à son processeur et à son instant. Comparer états, ordre des écritures, événements, temps et compteurs pseudo-aléatoires. Localiser la première divergence en réduisant la tranche.
3. Mesurer sur les deux hôtes la durée, la fréquence d’appel, les changements de moteur, les pages invalidées et le coût à fonctionnalité désactivée. N’accepter que le domaine couvert à résultat concordant et intérêt mesuré. Conserver l’interpréteur comme témoin. En cas d’incertitude avant tout effet, l’utiliser directement.
4. Retirer la qualification dès qu’une dépendance de contenu, d’interruption, de convention d’appel ou de temps change. Rejouer les essais du profil. Une modification de règles de jeu voulue doit être testée comme une variante distincte.

## Prochaine expérience décisive

Étendre EXP-0020 à deux vues d’une même page. Faire écrire le programme par une vue pendant qu’il exécute l’autre. Ajouter plusieurs demandes d’interruption et des masques. Comparer la première divergence avec la référence puis vérifier les hypothèses de visibilité sur une source indépendante. L’essai échoue si une ancienne entrée reste utilisable, si un effet est rejoué, si le temps diverge ou si une opération inconnue réussit.

Le chemin fréquent vise zéro allocation évitable, aucune attente d’E/S de l’hôte et aucune traversée d’interface native par instruction. Le nombre d’instructions groupées reste borné par les événements réels. Le lot de 64 de l’expérience n’est pas un budget de production.

---

## TLDR

- Le programme européen atteint la première lecture de contrôle dans une sonde limitée sur PC. Le jeu ne démarre pas encore.
- L’interpréteur servirait de témoin sur chaque opération prise en charge. Les blocs générés seraient activés après comparaison.
- Les interruptions synthétiques passent aussi sur cinq blocs générés. Les effets des alias mémoire et les délais du matériel restent à établir.
