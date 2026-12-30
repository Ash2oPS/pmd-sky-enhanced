# Versions du lecteur

## Depuis le jeu

Au choix de partie, **START** ou **F1** sur Windows ouvre les options. Une pastille accompagne **Mise à jour** quand une version plus récente est disponible. La page affiche la version installée, les nouveautés et la progression. **A** lance le téléchargement, puis une seconde confirmation propose l’installation. **B** revient en arrière. Un transfert interrompu peut reprendre si le serveur accepte la plage demandée.

La vérification lit en arrière-plan la [dernière publication stable](https://api.github.com/repos/Ash2oPS/pmd-sky-enhanced/releases/latest). GitHub reçoit une requête HTTPS sans identifiant de compte, ROM, partie ou profil de jeu. Comme pour toute connexion, le serveur voit notamment l’adresse IP. Une absence de release (404) ne crée aucune pastille. Les erreurs réseau laissent le sélecteur utilisable.

Les deux lecteurs exigent un tag stable `vX.Y.Z`, comparent les trois nombres et ignorent les brouillons, préversions et publications incomplètes. Ils vérifient taille et SHA-256 du binaire. La confiance repose sur GitHub et le contrôle du compte de publication. Windows ne dispose pas d’une signature de code indépendante.

- **Windows x64** utilise un dossier accessible en écriture. Conserver le nom `sky-desktop.exe`. La nouvelle version vérifiée remplace le programme après confirmation et le relance. Le dossier `private` reste en place.
- **Sky Player sur Android ARM64** garde l’identité `org.skyfoundation.player.preview` et la clé d’origine. Ce suffixe interne préserve les sauvegardes et les mises à jour de la même application. Android peut demander l’autorisation d’installer depuis cette application. Revenir au lecteur et confirmer à nouveau. Le lecteur contrôle aussi le paquet, la version, le code interne et le certificat. Ne jamais désinstaller pour contourner un refus. Une compilation signée par une autre personne ne peut pas remplacer cette installation.

La première installation contenant le vérificateur doit être effectuée manuellement. Les anciennes Preview ne savent pas encore télécharger leur successeur.

## Publication réservée au responsable

La référence initiale est inscrite dans [release.json](../release.json). Le code Android démarre à 17 pour succéder aux Preview de codes 1 à 16. La version des bibliothèques Cargo est indépendante. Aucun hook de commit, push de branche ou tag ne produit de release.

Uniquement après une demande **push X.Y.Z**, préparer une ou deux lignes courtes de nouveautés et utiliser PowerShell 7 sur le poste de signature. Le script [push.ps1](../tools/release/push.ps1) exige une branche main propre et l’accès GitHub du responsable. Il faut la paire de signature initiale, les [outils de compilation](BUILD.md) et cargo-ndk dans le PATH. Exemple de simulation, sans écriture, réseau, build ou publication :

```powershell
./tools/release/push.ps1 -Version 0.1.1 -Notes 'Exemple de changement'
```

Pour la commande de livraison autorisée, ajouter `-Publish` et remplacer l’exemple par la version demandée et ses vraies notes.

1. Refuser toute version égale ou antérieure, tout tag en conflit et tout brouillon existant pour cette version. Incrémenter le code Android une seule fois.
2. Contrôler les sources, compiler les deux lecteurs et produire les notices depuis les dépendances verrouillées. Garder les clés sur le poste.
3. Créer le commit de version. Envoyer au brouillon GitHub seulement `sky-player.apk`, `sky-desktop.exe` et `THIRD-PARTY-NOTICES.txt`. Comparer les tailles et empreintes de chaque fichier avec les [métadonnées GitHub](https://docs.github.com/en/rest/releases/assets).
4. Pousser ensemble main et le tag exact du commit. Rendre ensuite la release stable visible. Contrôler le lien de téléchargement et la détection depuis la version précédente.

En cas d’erreur, inspecter le commit, le tag et le brouillon. Une publication terminée ne doit jamais être réécrite. Si le commit existe déjà, reprendre avec `-Resume` pour la même version depuis ce commit, après résolution de tout brouillon incomplet. Aucune réécriture automatique de l’historique.

## Contrôles

[Les tests de publication](../tools/release/test.ps1) simulent GitHub hors ligne. Ils vérifient le refus des mauvaises versions, le changement de code, l’ordre des opérations et l’arrêt en cas de fichier différent. Les essais du lecteur couvrent la navigation, la pastille, les erreurs, les interruptions et le remplacement Windows sur un exécutable de test. L’installation Android et le parcours de bout en bout avec deux releases réelles restent à qualifier.
