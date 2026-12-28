# Import Android · Premier lancement sur hôte

**VERIFIED, 28 décembre 2026, Windows x64.** Les dix contrôles passent deux fois avec l’image européenne fournie, en 9,621 et 10,292 secondes de tests. La source conserve son SHA-256 et la copie publiée dans le stockage de test concorde octet par octet. Aucune image importée ne subsiste dans le dossier du banc après la sortie de la JVM.

## Portée

Le [test d’intégration](../../tools/android/tests/ImportFlowCheck.java) utilise la véritable [activité d’import](../../apps/android-player/src/ImportActivity.java), sa [vue](../../apps/android-player/src/ImportView.java), le [service de copie](../../apps/android-player/src/CartridgeImport.java) et la validation JNI du lecteur compilée pour Windows. Chaque essai dispose d’un répertoire privé temporaire. Un fichier témoin de sauvegarde y est vérifié après chaque scénario. Les ouvertures du fournisseur ont lieu en lecture seule, hors du fil principal.

Le sélecteur système est représenté par une réponse à la [demande de document Android](https://developer.android.com/training/data-storage/shared/documents-files) et un fournisseur de contenu local. La remise au joueur est vérifiée jusqu’à l’intention explicite visant PlayerActivity. La session native du jeu, le mélangeur et les surfaces de l’activité suivante ne sont pas démarrés. Le [cycle de vie](https://developer.android.com/guide/components/activities/activity-lifecycle) est piloté par Robolectric sans écran, sans paquet installé et sans appareil.

| Contrôles | Résultat observé |
|---|---|
| Choix manuel et annulation | A ouvre une seule demande de document local avec droit de lecture. Les résultats étrangers ou répétés sont écartés. Le choix reste en attente après recréation. B quitte depuis l’accueil. |
| Toucher | Le décalage d’une surface de 1 200 × 540 est pris en compte. Un geste sorti de sa cible est annulé. Les deux boutons répondent. |
| Provenance | L’URI du lancement n’ouvre aucun fichier. Les réponses sans document, non `content:`, multiples ou contradictoires sont refusées avant lecture. Un seul document dans ClipData emprunte le contrôle normal. |
| Erreurs et reprise | Un fournisseur indisponible puis un document tronqué donnent les deux refus attendus. La recréation conserve chacun des messages. Un nouvel essai reste possible. |
| Deux interruptions de l’ouverture | B pendant une ouverture suspendue, puis destruction et recréation dans un essai distinct. Aucun résultat périmé, aucune publication. |
| Trois situations de stockage | Une paire temporaire abandonnée est retirée. Une installation historique partielle et une image de bonne taille avec une empreinte erronée restent intactes et empêchent le lancement. |
| Réussite privée et deuxième démarrage | La validation peut finir pendant la pause. La remise au joueur attend la reprise, transmet le profil audio reconnu et laisse de côté l’URI. Le deuxième démarrage revalide les fichiers sans rouvrir le fournisseur et écarte le profil inconnu. |

## Reproduire

PowerShell 7, JDK 17.0.21, SDK Android 36 pour la compilation, JUnit 4.13.2, [Robolectric 4.16 hors ligne](https://robolectric.org/configuring/) avec Android 15 API 35 au moment de l’exécution. Le [lanceur](../../tools/android/tests/import-flow.ps1) lit les versions énumérées dans les caches Gradle et Maven locaux. Le JAR de plateforme instrumenté est `15-robolectric-13954326-i7`. Les fichiers temporaires et la bibliothèque Windows restent sous `target/import-flow`. Le moteur de test demande l’ouverture du module Java `java.io` pour la fermeture des descripteurs Android. Cette option ne concerne que sa JVM.

```powershell
# Neuf scénarios synthétiques, essai privé exclu
pwsh -NoProfile -File tools/android/tests/import-flow.ps1
# Contrôle complet, mêmes variables privées que dans le protocole local
pwsh -NoProfile -File tools/android/tests/import-flow.ps1 -Image $image -ExpectedSha256 $sha256
```

Le [contrôle du service](M06-import.md) couvre les écritures et les refus sous verrou. Le [contrôle visuel](M06-paint.md) traite les maquettes. La présente preuve ne mesure ni les délais d’un vrai fournisseur Android, ni les droits de fichiers sur console, ni l’intégration physique de la Thor.

---

## TLDR

- Les dix contrôles sur hôte passent, y compris la copie privée par le fournisseur de test.
- La remise au joueur intervient uniquement après validation et reprise de l’activité.
