# EXP-0101 · Le débit des PP attend la fin du recrutement

**Windows, Rust release, C2SP, banc hors écran.** Quatre attaques de [la première campagne](EXP-0100-balance.md) réduisaient la cible à zéro PV sans débiter les PP avant la fin des 600 pas. Avec le même exemplaire, la même batterie, les mêmes boutons et les mêmes profils, le témoin et les quatre écarts ont été reproduits. Le niveau du meneur peut modifier les [chances de recrutement](https://bulbapedia.bulbagarden.net/wiki/Recruitment). Ce constat a orienté la vérification.

Au pas 600 après le début du test de frappe, une capture locale du premier échec montre la proposition de recrutement et les choix Oui et Non. Dans les quatre cas, le dialogue et une liste binaire active restent présents. Attendre davantage ou envoyer B ne suffit pas. Le [banc](../../crates/sky-nds/src/machine/tests/balance.rs) utilise le lecteur de fenêtres du projet. Après les 600 pas initiaux, seulement si le K.O. est observé et le dialogue attendu actif, il envoie Bas si nécessaire, puis A sur la deuxième ligne. Ces touches sont réservées à ce parcours fixe. La détection ne lit pas le texte et ne doit pas servir de règle générale pour d’autres menus.

Le jeu retire alors un PP dans chacun des quatre cas. Le banc vérifie que le compteur reste stable pendant trois pas supplémentaires. Il ne corrige jamais le compteur après l’attaque. Une frappe sans K.O. et deux K.O. sans dialogue terminent leur action sans touche supplémentaire. Le diagnostic concerne le refus de recrutement. Accepter une recrue, changer de donjon et reprendre sur Android restent hors de cet essai.

Relancer la commande de [l’expérience initiale](EXP-0100-balance.md) avec la cible à 35 PV. Le test automatique `machine::tests::balance::decline_only_after_ko` contrôle les conditions d’entrée. Les détails et captures restent privés.

---

## TLDR

- Le jeu attendait une réponse à la demande de recrutement.
- Le banc refuse cette demande dans le parcours de test et vérifie le débit natif.
