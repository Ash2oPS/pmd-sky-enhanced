# UI-004 · Commandes et cycle de vie des options sur PC

**VERIFIED sur PC · Windows x86-64, JDK 17, compilation API 36, Robolectric 4.16 et Android API 35.** Les treize tests JVM et le contrôle autonome du modèle passent après correction. Le [banc d'activité](../../tools/android/tests/OptionsActivityCheck.java) appelle les méthodes du lecteur Java sans afficher de fenêtre. La création du contrôleur précède `onCreate`. Le test signale l'arrêt au fil du moteur avant son démarrage et contrôle sa terminaison avant d'autoriser les transitions de l'activité. Aucune session de joueur, bibliothèque de jeu, cartouche ou piste audio n'est ouverte.

## Ce qui est exercé

- Le [test du modèle](../../tools/android/tests/PlayerOptionsCheck.java) complète les limites tactiles de chaque rangée et des boutons. Il vérifie les valeurs exactes et les flottants immédiatement inférieurs aux seuils.
- Le banc distribue des événements clavier et manette Android à [PlayerActivity](../../apps/android-player/src/PlayerActivity.java). Les deux ordres de L3 et R3, le recouvrement entre deux manettes et les raccourcis isolés vérifient la séparation des commandes. Un premier clic interrompu par une perte de focus ne doit pas former de combinaison au retour.
- Les trois profils sont appliqués par A. Les changements temporaires des quatre options sont annulés par B, Retour et le bouton tactile. Une validation tactile vérifie les préférences d'affichage, la fréquence demandée et le profil. Le banc contrôle les fréquences logiques 32 768 et 48 000 Hz. Les [essais du mélangeur](M00-profiles.md) restent distincts.
- Les contacts sont adressés à la [vue d'options](../../apps/android-player/src/PlayerOptionsView.java) à l'échelle 1 et à demi-échelle avec marges. Un déplacement vers un autre bouton puis un retour sur le premier, une annulation de contact et une abscisse en dehors des boutons ne doivent rien appliquer.
- La disponibilité de surface est injectée par les méthodes de rappel. Une seconde vue de surface attachée à un conteneur de test permet de vérifier le déplacement du menu vers le panneau secondaire puis le retour vers le principal. La perte de la surface principale interdit une reprise tant qu'elle n'est pas revenue. La suspension et la réactivation changent la génération de la file et refusent les images périmées, en conservant la même instance Java du moteur arrêté.

## Reproductions avant correction

Sur les onze essais JVM, cinq ont réussi et six ont signalé un défaut. Le modèle autonome a réussi aux limites finies. Les cas suivants injectent volontairement les messages tardifs dans les méthodes de l'application. Leur livraison sur une console physique n'est pas établie.

| Événement injecté | Défaut observé |
|---|---|
| Appuyer sur Appliquer, perdre puis retrouver le focus, relâcher | La pression antérieure validait encore les choix. |
| Appuyer sur Appliquer, suspendre puis reprendre l'activité, relâcher | Le menu acceptait le contact de l'ancienne période active. |
| Appuyer sur le panneau secondaire, le retirer puis adresser le relâchement à l'ancienne vue | L'ancienne vue fermait le menu de remplacement. |
| Déplacer le choix audio, retirer le focus puis adresser A | Le profil actif passait de 1 à 2. |
| Retirer le focus puis adresser une direction de stick | La sélection passait de la première à la deuxième ligne. |
| Fournir une abscisse non numérique dans la zone des actions | La détection renvoyait Annuler. |

## Recontrôle

Les six contre-exemples passent avec les contrôles d'activité, d'identité de vue et d'annulation. Le profil temporaire est conservé pendant les interruptions. Seule une nouvelle validation dans la vue courante le publie. Le [modèle](../../apps/android-player/src/PlayerOptions.java) refuse les coordonnées non finies.

Deux tests supplémentaires contrôlent la continuité d'un geste. Un redimensionnement de 1 240 × 1 080 à 960 × 540 annule la pression en cours même lorsque le relâchement correspond au même point logique. Un changement de périphérique ou d'identifiant de contact l'annule également. Un relâchement tardif de l'ancien contact ne peut pas réactiver cette validation. Une nouvelle pression complète réussit ensuite.

## Rejouer

Le [script de contrôle](../../tools/android/tests/options-host.ps1) réutilise le classpath préparé des tests d'import, avec deux processeurs JVM au maximum et des sorties de compilation sous `target/options-host`. Il n'exécute ni compilation Android du paquet ni commande de périphérique.

```powershell
./tools/android/tests/options-host.ps1
```

Le focus est simulé dans Robolectric. Les surfaces sont des objets Java et leur présentation sur des écrans physiques n'est pas testée. L'essai ne vérifie pas la conservation d'une machine native en cours de jeu, la cadence réellement présentée, la continuité audible ou l'identité visuelle de la maquette. La [qualification sur Thor](EXP-0081-options.md) demeure nécessaire.

---

## TLDR

- Les commandes de l'activité sont contrôlées sans démarrer le joueur.
- Les six cas de régression et les contrôles du changement de taille ou de contact passent sur PC. La validation sur Thor reste ouverte.
