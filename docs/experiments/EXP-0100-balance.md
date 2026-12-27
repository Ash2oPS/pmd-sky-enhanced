# EXP-0100 · Mesurer une action du meneur sur PC

Le [test Rust](../../crates/sky-nds/src/machine/tests/balance.rs) est exclu des compilations du lecteur. Sur Windows, il lance la machine C2SP depuis le démarrage, charge la batterie de laboratoire en mémoire, puis rejoue les boutons jusqu’au pas 6 078. Aucun état de machine restauré, aucun gestionnaire de sauvegarde ouvert. Chaque essai recommence depuis le début.

## Entrées privées

Depuis la racine, fournir les variables suivantes au processus de test.

| Variable | Contenu |
| --- | --- |
| SKY_BALANCE_ROM | Chemin absolu du support original |
| SKY_BALANCE_SHA | Empreinte SHA-256 locale attendue |
| SKY_BALANCE_RUN | Répertoire absolu avec la batterie native-probe.sav et les entrées loaded.replay du parcours de découverte |
| SKY_BALANCE_DIR | Répertoire absolu des trois tables de conception |
| SKY_BALANCE_TARGET | 35 pour la cible originale (défaut) ou 999 pour augmenter uniquement ses PV actuels et maximum avant la frappe |
| SKY_BALANCE_CASE | Facultatif. Nom exact de forme, niveau et identifiant numérique de capacité séparés par des points-virgules. Omettre pour le témoin. |

```powershell
cargo test --locked --release -p sky-nds --lib machine::tests::balance::bounds
cargo test --locked --release -p sky-nds --lib machine::tests::balance::battle_turn -- --exact --ignored --nocapture
```

Les tables UTF-8 utilisent le point-virgule sans échappement, une ligne de titres et des champs sans séparateur interne. Formes.csv comporte neuf champs, Progression.csv vingt et un et Apprentissage.csv dix. La clé de forme est le libellé complet, distinct pour les branches ayant le même numéro national. Le test exige une seule ligne par clé demandée et une capacité naturelle apprise au niveau choisi. Une clé de capacité expérimentale est refusée. Les PP sont recoupés avec la table active du jeu.

## Mesure et limites

Le test exige les deux pointeurs identiques du donjon, le bon groupe de modules, les deux entités attendues sur des cases voisines, leurs fiches, leurs PV et le raccourci du meneur. Il remplace seulement le niveau, les PV, les quatre statistiques, les types, les talents et la première capacité avec ses PP dans la RAM privée. Le profil utilise les statistiques après les évolutions supposées par la fiche. Les talents sans effet natif sont neutralisés. Le test garde l’espèce hôte, ses autres capacités, ses aptitudes, ses objets, son expérience et les paramètres du donjon. Les [contrôles de l’équipe](../../crates/sky-nds/src/world/dungeon/party.rs) et la [lecture des attaques](../../crates/sky-nds/src/world/dungeon/emission.rs) servent de repères.

Le raccourci L+A demande une seule capacité. Vérifier la commande du meneur, le premier emplacement, le minimum de PV de la cible et la consommation d’un PP. Le témoin doit reproduire la perte de PV attendue. Une sortie avant observation du K.O. est refusée. La baisse de PV est plafonnée par les PV disponibles et ne donne pas les dégâts excédentaires. Le pas de l’impact et celui du débit de PP peuvent différer.

Les sorties détaillées restent locales. Avec la cible à 35 PV, les cinq premières formes et le témoin dépensent un PP. Sur quatre évolutions, le K.O. est observé mais le débit reste absent pendant les 600 pas de mesure. La [campagne suivante](EXP-0103-combat.md) a identifié la demande de recrutement et vérifié la dépense après refus. Avec les PV portés à 999, les quinze formes et le témoin produisent un impact puis dépensent un PP. Le témoin inflige les mêmes dégâts dans les deux conditions. Les niveaux des formes évoluées varient avec leurs seuils, ce qui exclut un classement direct. Le contrôle automatique ordinaire refuse une séquence de boutons invalide, une scène absente et une clé ambiguë. La campagne hors écran sur Windows vérifie le témoin et les cinq profils initiaux. Les essais ne couvrent ni la création d’espèces, ni les effets inédits, ni l’évolution en jeu, ni les CT, ni le QI, ni Android. Pour mesurer l’équilibre, varier les résistances, les distances, le niveau de la cible et les tirages, puis contrôler le partenaire et l’adversaire avant toute utilisation persistante.

---

## TLDR

- Le banc mesure une action réelle du meneur dans un donjon sur PC.
- Il conserve les fichiers d’origine et ne crée aucune partie jouable.
