# EXP-0081 · Menu de pause Options Enhanced

**27 décembre 2026, vérification partielle.** Maquette approuvée pour la Thor. Le lecteur Android ARM64 0.3.0-local, code 5, a été mis à jour avec conservation des données. Signature vérifiée, présence de PlayerOptionsView dans le DEX et de la méthode audio dans la bibliothèque native vérifiée, empreinte SHA-256 du paquet installé identique à la compilation locale. Console en veille, sans lancement ni changement de sauvegarde.

## Comportement

Le [lecteur](../../apps/android-player/src/PlayerActivity.java) interrompt la production des images et le son à l’ouverture. Il place la vue au-dessus de la surface secondaire, ou sur l’écran principal si le second est absent. Le menu emploie la première police reçue pendant la session et une police Android de repli si elle manque. La carte et les commandes du jeu reprennent leur place à la fermeture.

L3 et R3 se combinent dans les deux ordres sur une même manette. Les [choix temporaires](../../apps/android-player/src/PlayerOptions.java) ne modifient les préférences qu’avec A ou Appliquer. B, Annuler ou Retour ferment sans modification. Une nouvelle piste et le mélangeur partagent le même profil avant la reprise. La phase de sortie repart de l’horloge du bus, sans modifier la progression des canaux.

## Contrôles sur Windows

~~~powershell
cargo test --locked --offline -p sky-nds --lib sound::tests
cargo test --locked --offline -p sky-player --lib
. ./tools/android/common.ps1
& "$jdk/javac.exe" --release 8 -encoding UTF-8 -Xlint:all -Werror -d target/options-check apps/android-player/src/PlayerOptions.java tools/android/tests/PlayerOptionsCheck.java
& "$jdk/java.exe" -cp target/options-check org.skyfoundation.player.PlayerOptionsCheck
./tools/android/build.ps1 -BuildPlayer
~~~

Les neuf transitions audio et les refus JNI passent. Le témoin Java couvre les deux ordres, les clics isolés, les annulations, les flèches, les bornes tactiles et le relief indisponible. Un contrôle local Robolectric API 33 avec activité et surfaces simulées a vérifié la destination de la vue, les événements A et B, le toucher, la persistance et le repli sur écran unique, moteur natif arrêté.

Le [dessin](../../apps/android-player/src/PlayerOptionsPaint.java) a été comparé aux trois maquettes à 1 240 × 1 080 par rendu Canvas Android sur hôte. Après correction des ombres, 7 732 pixels sur 1 339 200 diffèrent par état, au niveau des cadres. Les captures et la police de contrôle restent dans le répertoire local ignoré. La vue ne demande un nouveau dessin que sur interaction ou invalidation système.

## À confirmer

Contrôler sur la console éveillée la pause réelle, les boutons physiques et le tactile sur le deuxième écran. Vérifier la reprise sans déplacement, la continuité de la musique, le retour au mode DS puis au mode adaptatif, et la conservation des choix au prochain démarrage. La cadence demandée ne garantit pas la cadence obtenue.
