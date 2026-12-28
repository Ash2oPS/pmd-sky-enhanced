# ANDROID-003 · Première génération et deux reprises par JNI sur Windows

**Contrôle partiel de TEST-005, hôte Windows x64.** Le [banc Java](../../tools/android/tests/EngineResumeCheck.java) appelle les méthodes natives utilisées par l’application. La [bibliothèque du lecteur](../../apps/android-player/src/lib.rs) est compilée pour Windows. Les trois invocations de Java sont séquentielles, avec une seule machine de jeu à la fois. Aucun paquet, appareil, émulateur mobile, haut-parleur ou écran n’intervient.

**VERIFIED, 28 décembre 2026.** La première partie atteint l’invite et produit une seule génération conforme. Les deux reprises la conservent. Les 3 050 comparaisons entre reprises sont identiques malgré les pauses de durées différentes.

## Protocole

Le [lanceur](../../tools/android/tests/engine-resume.ps1) crée un dossier neuf sous le répertoire ignoré `target/engine-resume`. Il vérifie l’empreinte saisie séparément et importe l’image autorisée par le [service de copie](M06-import.md). La première JVM ouvre l’application sur sa racine temporaire vide. Le jeu reste seul responsable des commandes de sauvegarde. Aucun fichier de partie préexistant n’est installé dans la racine.

- Le chemin initial reprend les entrées privées du [prologue](M04-story.md) pour 70 050 pas, du menu à la première sauvegarde normale et au réveil. Les points vérifiés couvrent le questionnaire, le choix du partenaire, les quatre étages, le combat, le retour en scène et le choix de sauvegarder.
- Après fermeture du moteur et arrêt de la JVM, deux nouvelles JVM réouvrent successivement la même racine. Le moteur sélectionne lui-même la génération active. Chacune reçoit les mêmes commandes de reprise sur 3 050 pas.
- Les deux sorties de 256 × 192 pixels sont comparées aux captures BMP natives par le [lecteur des essais d’affichage](../../tools/android/tests/DisplaysHostCheck.java). À chaque pas, la méthode de réservation doit accorder exactement une trame à l’échéance entière. Le moteur prépare sa vue étendue de 1 920 × 1 080 avec lecture des fenêtres et déport de la carte. Le paquet de présentation est validé avant publication. Aucun rendu OpenGL n’est demandé au poste hôte.
- Les échantillons stéréo sont tous comparés par empreinte ordonnée au rapport de la ligne de commande. Pour les deux panneaux natifs, le rapport de référence échantillonne chaque soixantième trame. Entre les deux reprises, le banc confronte en plus les pixels complets, le PCM, le nombre d’échantillons et l’échéance corrigée de la pause à chaque trame. Seules des empreintes temporaires passent de la deuxième à la troisième JVM.

## Intégrité et interruptions

Le [contrôle de génération](../../tools/android/tests/EngineResumeGeneration.java) compare les 131 072 octets à la première génération issue du parcours de référence sous Windows. Il recalcule les sommes des deux enregistrements normaux, celles de la région d’interruption si elle est renseignée et de la page de contrôle. Les deux enregistrements doivent être identiques. La déclaration complète doit correspondre au format brut, au profil, au nom du slot, à la génération, au contexte de l’image et à l’empreinte du contenu. La différence de nom entre le slot du pilote et celui de l’application est explicite.

Le [témoin synthétique](../../tools/android/tests/EngineResumeIntegrityCheck.java) accepte un vecteur avec débordement de somme et refuse sept altérations. Les cas couvrent la troncature, une image entièrement vide, chacune des quatre sommes et deux enregistrements individuellement valides mais divergents.

Le banc appelle la suspension à la trame 68 680 avant le choix et à 68 955 après publication. Il vérifie également l’absence de première génération à 68 740 et 68 820 pendant l’écriture invitée. Les reprises interrompent leur horloge à 1 588. Les pauses simulées durent neuf secondes, sauf celle de la dernière JVM qui dure 31 secondes. À chaque réveil, la génération doit être inchangée, une publication précédente doit être refusée et aucun rattrapage ne doit être dû. Après la fermeture, l’ancien identifiant du moteur doit être refusé.

## Résultats

| JVM | Pas | Captures doubles exactes | Contrôles vidéo périodiques | Échantillons stéréo | Ouverture | Parcours |
|---|---:|---:|---:|---:|---:|---:|
| Création | 70 050 | 52 | 1 167 | 56 202 896 | 259 ms | 606,544 s |
| Première reprise | 3 050 | 10 | 50 | 2 447 092 | 264 ms | 22,431 s |
| Deuxième reprise | 3 050 | 10 | 50 | 2 447 092 | 253 ms | 22,258 s |

Les trois passages retrouvent le PCM et les pixels de leur journal respectif. La première génération est identique sur les 131 072 octets après les trois fermetures. Aucune deuxième génération. Les quatre pauses et le refus des trois anciens identifiants passent. Les sept corruptions synthétiques sont refusées. L’image, les commandes, les métadonnées et les rapports d’origine conservent leurs empreintes.

| Durée du pas JNI avec validation et publication Java | Médiane | p95 | p99 |
|---|---:|---:|---:|
| Création | 8,331 ms | 13,098 ms | 17,254 ms |
| Première reprise | 6,759 ms | 12,633 ms | 16,363 ms |
| Deuxième reprise | 6,628 ms | 13,065 ms | 16,843 ms |

Les parcours comprennent les observations et les contrôles à la fermeture de l’écriture. L’ouverture mesure seulement l’appel JNI après l’import et les vérifications préalables. Les pauses avancent l’horloge d’essai, sans imposer leur durée réelle au processus. Une série sous charge partagée ne qualifie aucun objectif de cadence sur Thor.

## Reproduction

Utiliser PowerShell 7, JDK 17, SDK 36 pour les signatures Java et Rust 1.100.1 MSVC. Les deux journaux d’entrées et le répertoire de résultats privés doivent correspondre à la même image autorisée. La référence contient `result.log`, `resume.log`, les captures natives et la première génération du slot de laboratoire `normal1`. Le script ne modifie pas cette référence.

```powershell
pwsh -NoProfile -File tools/android/tests/engine-resume.ps1 -Image $image -ExpectedSha256 $sha256 -FirstInputs $normal -ResumeInputs $initial -Reference $evidence
```

La commande compile la bibliothèque hors ligne avec deux travaux au maximum. L’option `-ReuseHostLibrary` réemploie le binaire du [banc des deux panneaux](M06-displays-host.md) si ses sources de production correspondent. Le dossier temporaire de session est supprimé à la fin. Les empreintes de l’image source, des entrées, des rapports, de la référence et de ses métadonnées sont relues.

## Limites

L’API JNI n’expose pas le contenu complet de la RAM ni les registres des deux processeurs. La comparaison porte sur les sorties observables et la persistance. Le [contrôle de reprise sur PC](M04-resume.md) traite les propriétés de l’équipe, l’inventaire et les drapeaux. Le test ne couvre pas une coupure physique en pleine écriture, le pilote audio, les fenêtres Android, les pages mémoire d’un appareil ARM64, la consommation ou la température. La qualification physique ANDROID-003 reste ouverte.

---

## TLDR

- Sur Windows, le chemin JNI crée une génération et la reprend deux fois dans des processus neufs.
- Les trois passages retrouvent leurs observations de référence. La validation Android reste ouverte.
