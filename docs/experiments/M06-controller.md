# INPUT-003 · Déconnexion et partage des commandes Android

**Contrôle partiel sur PC · JDK 17, Robolectric 4.16, Android API 35.** Le [banc de commandes](../../tools/android/tests/ControllerCheck.java) réutilise la [préparation des options](M00-options-host.md). Le moteur est arrêté avant le démarrage de l'activité simulée. Aucun écran visible, session de jeu, appel JNI du joueur, appareil ou paquet Android.

Le gestionnaire simulé conserve les observateurs que l'activité enregistre réellement. Le test appelle les notifications de retrait puis d'ajout avec le même identifiant et vérifie leur désinscription en fin d'activité. Les commandes sont adressées au lecteur Java par les méthodes de distribution Android. Les entrées du jeu sont lues au point d'échantillonnage, sans injecter de touche dans le système hôte.

## Cas reproduits avant correction

| Événements | Effet observé sur le lecteur initial |
|---|---|
| Enfoncer L3, retirer la manette, réutiliser son identifiant, enfoncer R3 | L'ancien L3 ouvrait le menu avec le nouveau R3. |
| Dans les options, maintenir la direction bas, envoyer un état neutre depuis une autre manette puis répéter le maintien | La sélection avançait deux fois. |
| Dans les options, déplacer la sélection, retirer la manette puis réutiliser son identifiant | Le premier mouvement de la nouvelle manette était perdu. |
| Appuyer sur Appliquer, retirer le périphérique tactile, réutiliser son identifiant puis relâcher | L'ancien contact validait le menu. |

## Contrôles complémentaires

**VERIFIED sur PC.** Les huit tests passent après correction. La reconnexion avec le même identifiant ne récupère plus le clic, le contact ou le maintien précédents. Une manette étrangère ne réarme plus l'axe maintenu. Son retrait préserve la combinaison et le contact de l'appareil resté connecté.

Les douze boutons sont vérifiés séparément, y compris les pressions terminées avant l'échantillonnage et les relâchements annulés. Le stick et la croix analogique s'engagent à 0,55 et restent actifs à 0,35 jusqu'au retour sous ce seuil. La diagonale entre deux périphériques est conservée. Deux directions opposées se neutralisent. L'annulation d'un axe et le retrait d'un appareil préservent la commande de l'autre. La perte de focus purge les boutons et une répétition seule ne suffit pas à réactiver une pression.

Le [script JVM](../../tools/android/tests/controller-host.ps1) réutilise le classpath préparé sur le poste, limite la JVM à deux processeurs et place les sorties dans le dossier de test ignoré.

```powershell
./tools/android/tests/controller-host.ps1
```

Cette simulation ne qualifie pas le comportement physique des contrôleurs, les délais de notification Android, les commandes supplémentaires ou une interface de réaffectation. La validation humaine sur le matériel prévu reste ouverte.

---

## TLDR

- Les quatre conflits de déconnexion ou de maintien ont été reproduits puis corrigés. Les huit contrôles passent.
- Le contrôle se limite aux événements Java du lecteur.
