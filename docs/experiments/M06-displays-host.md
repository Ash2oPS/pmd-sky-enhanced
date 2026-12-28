# DISPLAY-003 · Deux sorties du lecteur Android sur hôte

**VERIFIED, Windows x64, 28 décembre 2026.** Les trois parcours de 28 276 trames du [banc JNI](../../tools/android/tests/DisplaysHostCheck.java) donnent les mêmes deux panneaux natifs, le même PCM et les mêmes échéances invitées à chaque trame. Le [banc de contacts](../../tools/android/tests/DisplaysTouchCheck.java) reproduisait une commande tactile périmée après redimensionnement. Les sept contrôles passent avec la correction. La qualification physique de J10 reste à faire.

## Contrôle tactile

Un contact bref sur la surface secondaire est relâché après la dernière lecture du jeu. Avant la lecture suivante, la surface passe de 1 240 × 1 080 à 1 080 × 1 240. La référence du doigt a déjà été effacée. Le premier essai transmettait encore ce point à la simulation après le changement de géométrie. Le contact encore enfoncé, lui, était bien annulé.

La [surface](../../apps/android-player/src/PlayerSurface.java) invalide désormais son propre contact dans le [collecteur](../../apps/android-player/src/PlayerInput.java), même après relâchement. Le retrait d’une ancienne vue ne doit pas annuler un contact de sa remplaçante ou de l’autre panneau.

- Les tests passent par les rappels tactiles réels de la vue. La dernière présentation réussie est simulée. Contact maintenu, bref ou virtuel, le changement de géométrie laisse le prochain échantillon neutre.
- Le contact de l’autre panneau reste lisible une fois, même avec le même identifiant de périphérique. Le déplacement ou la libération d’une ancienne vue n’altère pas la vue courante.
- Les touches virtuelles A, B et X et les impulsions courtes de manette sont vérifiées avec et sans déconnexion avant la lecture suivante. La perte de focus est simulée par la remise à zéro du collecteur.
- Avec des affichages simulés sous Robolectric API 35, le [sélecteur de l’activité](../../apps/android-player/src/PlayerActivity.java) exige un hôte Thor et une seule cible de présentation admissible. Deux candidates identiques ou le retrait de la cible donnent le repli sans seconde sortie. Le lancement sur le petit panneau conserve les deux rôles sur sa surface unique. Le grand écran n’est pas choisi comme écran inférieur.

## J10 · Comparaison sans fenêtre

Le lecteur Rust est compilé pour Windows et ouvert par les véritables méthodes Java JNI. Trois fils exécutent chacun une session neuve, sans sauvegarde existante. Le banc utilise une paire de fichiers temporaires validée par [le service d’import](M06-import.md). Les répertoires isolés partagent cette paire temporaire en lecture seule par liens physiques. Aucun lien vers le fichier d’origine. Les sorties de laboratoire sont sous `target/displays-host`. Le banc nettoie ses répertoires à la fin.

Les entrées natives proviennent du même journal privé. Les trois parcours utilisent les publications de [PlayerFeed](../../apps/android-player/src/PlayerFeed.java), les transformations de [PlayerBlitter](../../apps/android-player/src/PlayerBlitter.java) et une cible de contrôle sans pilote graphique. Les événements du second panneau empruntent la dernière trame disponible, sans piloter le jeu. Les horloges utilisent des ticks entiers à 120 Hz, dont un sur deux à 60 Hz. La vérification à chaque appel compare le nombre de pas aux 33 513 982 horloges par seconde et aux 560 190 périodes par trame. Le retrait de l’écran inférieur désactive la demande de déport de la carte.

Deux références fixes utilisent chacune un panneau physique simulé, pour les deux rôles DS ensemble. La grande surface fonctionne à 60 Hz, la petite à 120 Hz. Le troisième parcours simule les changements suivants. Chaque ligne représente une nouvelle configuration avant le prochain pas du jeu.

| Génération | Première trame visée | Sortie principale | Sortie secondaire | Événement |
|---|---:|---|---|---|
| 1 | 1 | 1 920 × 1 080 à 60 Hz | 1 240 × 1 080 à 60 Hz | Démarrage |
| 2 | 1 180 | 1 920 × 1 080 à 120 Hz | 60 Hz | Menu français |
| 3 | 1 240 | 120 Hz | Absente | Deux rôles sur le panneau principal |
| 4 | 1 330 | 120 Hz | 60 Hz | Rattachement |
| 5 | 4 418 | 120 Hz | Absente | Dialogue et pause simulée de neuf secondes |
| 6 | 4 948 | 60 Hz | 60 Hz | Rattachement pendant les questions |
| 7 | 27 251 | 120 Hz | 60 Hz | Entrée dans le donjon |
| 8 | 27 950 | 120 Hz | Absente | Marche |
| 9 | 28 100 | 120 Hz | 60 Hz | Rattachement pendant la marche |

Le banc appelle la suspension JNI et change la génération de publication. Il vérifie qu’une ancienne trame encore empruntée ne peut pas être republiée, que la file est vide et qu’aucun rattrapage n’est proposé à la reprise. La fermeture invalide le handle de session. Les vérifications des états portent sur les résultats observables, sans accès direct aux registres CPU internes par JNI.

## Mesures

La comparaison en mémoire porte sur les 98 304 pixels natifs de chaque paire, les échantillons stéréo, leur nombre et l’instant de publication corrigé du temps de pause. Dix paires de captures locales par parcours recoupent les menus, les dialogues et le premier étage. Les tests de [projection](../../tools/android/tests/PlayerProjectionCheck.java) et de [routage](../../tools/android/tests/PlayerRouteCheck.java) complètent le contrôle avec dix tailles, douze routes et vingt reprises de cible.

| Sortie | Dessins principaux | Emprunts secondaires | Phases intermédiaires | Médiane / p95 / p99, ms | Dépassements |
|---|---:|---:|---:|---:|---:|
| Grande seule | 28 276 | 0 | 0 | 9,522 / 18,356 / 27,917 | 2 130 |
| Petite seule | 28 275 | 0 | 0 | 8,730 / 17,446 / 27,044 | 16 685 |
| Variable | 28 580 | 27 585 | 304 | 9,500 / 18,261 / 27,734 | 5 373 |

Le chronomètre mesure le calcul JNI, la finalisation et la publication Java. Il exclut l’affichage, le calcul des empreintes et le temps de vérification des captures. Les dépassements comparent ce coût au budget théorique du panneau principal courant. Les trois sessions se partagent la machine. Un même échantillon affichable peut rester en attente pendant une phase du lecteur. Les 28 275 dessins du petit panneau correspondent bien à 28 276 pas simulés. Ces chiffres ne mesurent pas la cadence du compositeur Android.

## Reproduction et limites

PowerShell 7, JDK 17.0.21, Android SDK 36 pour la compilation, Robolectric 4.16 hors ligne pour les rappels Android, Rust 1.100.1 MSVC. Le [lanceur](../../tools/android/tests/displays-host.ps1) réemploie le [cache du banc JVM](M06-flow.md) et limite la compilation hôte à deux travaux. Le journal est celui de la création française jusqu’à la marche et le dossier de référence contient les captures natives numérotées.

```powershell
pwsh -NoProfile -File tools/android/tests/displays-host.ps1 -TouchOnly
pwsh -NoProfile -File tools/android/tests/displays-host.ps1 -Image $image -ExpectedSha256 $sha256 -InputPath $inputs -ReferencePath $frames
```

Aucun paquet, appareil, service, fenêtre de bureau ou haut-parleur. Les écrans, leur retrait et les rappels de commande sont modélisés. Les fenêtres physiques, le retour de focus réel, le capot, les bascules de périphérique audio, les fréquences acceptées, le rendu du panneau secondaire et les temps de présentation restent à vérifier sur Thor. Voir aussi la [précédente campagne EGL](EXP-0045-display-clock.md).

---

## TLDR

- Le redimensionnement annule la commande périmée et conserve le contact de l’autre panneau.
- Les trois parcours donnent les mêmes sorties natives jusqu’à la première marche.
- Les mesures hôte ne qualifient pas les écrans physiques.
