# EXP-0079 — Continuer la partie d’essai comme partie principale

**VERIFIED · Thor ARM64 et Windows, 27 décembre 2026.** Demande explicite du joueur. Conserver la progression de l’emplacement `trial`, y compris les enregistrements faits depuis l’import. Ne jamais substituer le fichier initial à la progression. Ce transfert est distinct de la simple sélection de `main`.

## Opération

Le [moteur](../../crates/sky-nds/src/storage/promotion.rs) prend les deux verrous. Il contrôle le contexte de la cartouche, la génération demandée, la graine conservée, le sélecteur et la validité des deux enregistrements, de l’interruption éventuelle et de la page de contrôle. Sous Android le sélecteur doit être un lien physique sur la graine. Aucune copie de données personnelles ne passe par le stockage partagé.

La tête validée devient la première génération de `main`. La seule reprise admise est une première génération déjà identique. Toute autre destination occupée reste intacte. La relecture et la synchronisation du répertoire précèdent le retrait du seul sélecteur. L’historique d’essai et l’original subsistent. Après publication, la [sélection normale](../../crates/sky-nds/src/storage.rs) doit recharger exactement les 131 072 octets. La machine n’exécute aucun pas, ce qui évite de consommer une interruption.

Le [pont de maintenance](../../apps/android-player/examples/save_promotion.rs) et sa [commande](../../tools/android/tests/PlayerAdoption.java) sont compilés à part. Aucune interface Android exportée, aucune inclusion du pont dans l’APK. Le [script](../../tools/android/adopt.ps1) refuse une partie en cours. Sans `-Adopt`, il vérifie uniquement le résultat immédiat du transfert, avant la prochaine sauvegarde de jeu. `-Rehearsal` cible exclusivement le répertoire privé de répétition préalablement préparé.

## Preuves

- Trois tests ciblés sur Windows couvrent la priorité à la progression, la poursuite dans `main`, les verrous, le mauvais contexte, les générations périmées, la corruption et la reprise après publication. Douze tests de stockage en release.
- Sur Thor, les quatre générations ont été exportées séparément en zone privée et vérifiées. La quatrième a été créée avant la fermeture du jeu. L’emplacement principal ne contenait que son verrou.
- Un premier passage sur une copie de ces générations en cache, puis le passage sur la partie active, ont chacun produit deux ouvertures à froid identiques. Les quatre images de départ gardent leurs empreintes, la graine reste en place et la nouvelle tête est identique à la quatrième génération. Aucun contenu, nom, chemin personnel ou identifiant de cartouche n’est publié.

Les enregistrements ultérieurs créent de nouvelles générations dans `main`. Une désinstallation peut effacer les données privées de l’application. Une mise à jour conserve le paquet et sa signature. Voir [EXP-0033](EXP-0033-saves.md) pour les limites de l’import et de la reprise.
