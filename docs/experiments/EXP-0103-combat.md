# EXP-0103 · Recrutement, résistances et portée en combat

## Le débit des PP attend la fin du recrutement

**Windows, Rust release, C2SP, banc hors écran.** Quatre attaques de [la première campagne](EXP-0100-balance.md) réduisaient la cible à zéro PV sans débiter les PP avant la fin des 600 pas. Avec le même exemplaire, la même batterie, les mêmes boutons et les mêmes profils, le témoin et les quatre écarts ont été reproduits. Le niveau du meneur peut modifier les [chances de recrutement](https://bulbapedia.bulbagarden.net/wiki/Recruitment). Ce constat a orienté la vérification.

Au pas 600 après le début du test de frappe, une capture locale du premier échec montre la proposition de recrutement et les choix Oui et Non. Dans les quatre cas, le dialogue et une liste binaire active restent présents. Attendre davantage ou envoyer B ne suffit pas. Le [banc](../../crates/sky-nds/src/machine/tests/balance.rs) utilise le lecteur de fenêtres du projet. Après les 600 pas initiaux, seulement si le K.O. est observé et le dialogue attendu actif, il envoie Bas si nécessaire, puis A sur la deuxième ligne. Ces touches sont réservées à ce parcours fixe. La détection ne lit pas le texte et ne doit pas servir de règle générale pour d’autres menus.

Le jeu retire alors un PP dans chacun des quatre cas. Le banc vérifie que le compteur reste stable pendant trois pas supplémentaires. Il ne corrige jamais le compteur après l’attaque. Une frappe sans K.O. et deux K.O. sans dialogue terminent leur action sans touche supplémentaire. Le diagnostic concerne le refus de recrutement. Accepter une recrue, changer de donjon et reprendre sur Android restent hors de cet essai.

Relancer la commande de [l’expérience initiale](EXP-0100-balance.md) avec la cible à 35 PV. Le test automatique `machine::tests::balance::decline_only_after_ko` contrôle les conditions d’entrée. Les détails et captures restent privés.

## Comparer les cibles

Dans le même [banc Windows](../../crates/sky-nds/src/machine/tests/balance.rs), définir SKY_BALANCE_CASE comme pour [le premier tour](EXP-0100-balance.md). Pour une cible modifiée, fournir les variables suivantes.

| Variable | Contenu |
| --- | --- |
| SKY_BALANCE_DATA | Dossier de progressions.csv, export privé de la ROM, distinct de Progression.csv des profils candidats |
| SKY_BALANCE_FOE | Trois entiers séparés par des points-virgules, dans l’ordre fiche interne, niveau et distance en cases. Exemple `7;20;2` |
| SKY_BALANCE_TARGET | `native` pour les PV du profil ou `999` pour lever le plafond de la première frappe |

Le [montage](../../crates/sky-nds/src/machine/tests/balance/opponent.rs) confronte le numéro national de la progression à la fiche du support vérifié. Il reprend les deux types et les deux emplacements de talents de cette fiche, puis les statistiques naturelles du niveau demandé. L’identité de la cible, ses capacités, ses objets, son QI et son IA restent ceux de la rencontre originale. Un résultat représente les défenses d’un adversaire pendant une action. Il ne couvre ni sa riposte ni son comportement de recrutement propre.

Pour le déplacement expérimental, le banc contrôle la case initiale et le couloir vers la droite. Il exige un sol libre sans autre entité à chaque étape. Il met à jour les deux cases, les coordonnées de l’acteur et sa position en pixels. Les distances autorisées vont de une à quatre cases. Si la cible est hors de portée, le test conserve la consommation des PP et indique une absence d’impact. Il ne déduit pas la cause d’une absence d’impact à partir de la seule perte de PV.

### Contrôles sur PC

Les cinq profils initiaux attaquent chacun trois profils défensifs aux niveaux 13, 20 et 30, à niveau égal. La capacité choisie par profil est identique entre adversaires à chaque niveau, mais peut changer entre niveaux. Deux et quatre cases sont testées au niveau 20 pour une cible déjà mesurée au contact. Cinq comparaisons supplémentaires utilisent des capacités communes avec des profils d’origine. Un contrôle de portée intermédiaire sépare le contact et le tir en ligne.

Les 55 actions principales et les huit contrôles ont chacun consommé un PP, y compris les essais hors de portée. Les 539 tests automatiques de la bibliothèque ont réussi en mode release. Le banc privé est exécuté séparément.

Les résultats chiffrés et les journaux restent privés. Chaque condition n’emploie qu’un tirage. Comparer les niveaux sans isoler le changement d’attaque ou extrapoler une fréquence de critique serait trompeur. Les prochains essais doivent faire varier les tirages, puis couvrir plusieurs tours et le comportement du partenaire.

---

## TLDR

- Le débit des PP est vérifié après la réponse à la demande de recrutement.
- Le banc compare les effets des résistances et de la distance sur une action. Les résultats ne mesurent pas encore un combat entier.
