# EXP-0006 · Remplacer une ressource sans contaminer le profil de base

**VERIFIED · Windows et Thor ARM64 · 27 décembre 2026.** Le prototype monte des tableaux d’octets synthétiques empruntés. Il ne traite aucun répertoire du joueur.

**Hypothèse.** La résolution ordonnée, un rôle établi par l’inventaire de confiance et un montage indivisible doivent empêcher le mélange de profils, même si deux mods emploient des casses différentes.

**Protocole.** `cargo test -p sky-core --locked vfs::`. Sur la console, la commande de tests Android inclut les cas du module. Charger une base, une première substitution puis une seconde. Varier dépendance exacte, version, ordre, type, budget, nom et identité. Garder la première vue vivante pendant l’essai. Chercher une collision après normalisation.

| Situation | Résultat observé |
|---|---|
| Dépendance exacte de la seconde couche | La seconde valeur est visible, la base reste lisible séparément. |
| Collision sans intention explicite, dépendance absente, version incorrecte, ordre inversé | Montage rejeté. Aucun résultat partiel publié. |
| Changement de version sans changement des octets | Clé de cache différente. |
| Chemin absolu, traversée, doublon de casse, séparateur secondaire, octet nul, budget dépassé | Échec contrôlé. |
| Fichier inédit, script, structure ou code présenté comme données | Échec contrôlé. |
| Affichage de diagnostic, y compris détaillé | Seuls les comptes, le type et la taille sont visibles. Un test empêche les fuites de noms, valeurs sentinelles et clé de profil. |

La clé inclut l’ordre, les identifiants, les versions, les dépendances, les chemins normalisés, les rôles et les octets. L’ordre des déclarations peut invalider un cache même si le contenu résolu est identique. Ce surcoût conservateur est acceptable à ce stade. Une empreinte de cache graphique n’est pas à utiliser telle quelle comme contexte de sauvegarde.

**Limites.** Le prototype ne reconnaît aucun type SkyTemple. Il suppose un inventaire de confiance, des couches déjà en mémoire et des noms ASCII restreints. Les remplacements de données et de graphismes ne valident pas leur contenu. Les plafonds du test protègent le montage, sans établir les limites produit. L’entrée de disque, les archives, le cache persistant, les scripts, les tables étendues et l’invalidation d’exécutables restent à tester.

**Décision.** Ne pas déduire le rôle d’un fichier de son extension. SkyTemple Files peut notamment déplacer des instructions vers des fichiers de données. Le test suivant doit recouper manifeste, profil de l’exécutable et validateur spécifique, puis refuser toute classification incertaine.
