# BAL-004 · Reconstituer les profils de combat

**Résultat sur PC, 29 décembre 2026.** [Les cinq fiches de famille](../features/FAMILLES.md) couvrent quinze formes. Les trois tables peuvent désormais être recréées à partir des [choix de conception](../../tools/balance/families.json) et du support local vérifié. Les exports restent des tableaux de travail. Le [profil Familles](BAL-005-familles.md) exploite maintenant les données de conception à la compilation.

## Ce que les indices permettent de retrouver

**INFERRED.** Les [premiers essais](EXP-0100-balance.md) citent cinq formes de départ, quinze au total et des branches ayant le même numéro national. Le [lecteur de profils](../../crates/sky-nds/src/machine/tests/balance.rs) accepte huit types, cinq talents actifs et vingt attaques. Les [identifiants documentés](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/enums.h#L2219-L2967) et les propriétés de la version européenne permettent de vérifier la cohérence du groupe.

| Hypothèse | Indices qui se recoupent | Choix qui reste ouvert |
|---|---|---|
| [Brindibou](https://bulbapedia.bulbagarden.net/wiki/Rowlet_%28Pok%C3%A9mon%29) | Engrais, Vol puis Spectre, Picpic, Tranch'Herbe, Ombre Portée, Lame-Feuille | Retenir Archéduc d'Alola. Le type Combat de la variante de Hisui sort du banc. |
| [Feunnec](https://bulbapedia.bulbagarden.net/wiki/Fennekin_%28Pok%C3%A9mon%29) | Brasier, Feu et Psy, Griffe, Flammèche, Lance-Flamme | Aucune attaque Psy ne fait partie des vingt. Leur calendrier est proposé. |
| [Grenousse](https://bulbapedia.bulbagarden.net/wiki/Froakie_%28Pok%C3%A9mon%29) | Torrent, Eau et Ténèbres, Écras'Face, Écume, Vive-Attaque, Vibraqua | [Aqua-Jet](https://pokemondb.net/pokedex/froakie/moves/6) est une adaptation de portée. Les seuls coups Eau ne suffisent pas à établir l'espèce. |
| [Rocabot](https://www.pokepedia.fr/Lougaroc) | Roche, Regard Vif, Esprit Vital, Morsure, Éboulement et numéro partagé | Les trois Lougaroc expliquent quatre places. L'objet de chaque branche est une proposition. |
| [Zorua](https://bulbapedia.bulbagarden.net/wiki/Zorua_%28Pok%C3%A9mon%29) | Ténèbres, Feinte, Tranche-Nuit, Vibrobscur et un talent sans équivalent direct | Deux places restantes. D'autres espèces Ténèbres restent possibles. |

**UNKNOWN.** Aucun nom n'était conservé avec ces contraintes. Une concordance complète des ensembles ne démontre ni les associations d'origine ni les valeurs perdues. La mention « Adaptation » du banc neutralise le talent. Elle ne désigne pas le talent Adaptabilité.

## Décisions

| Piste examinée | Fidélité au scénario | Utilité avant évolution | Vérification immédiate | Coût et risque |
|---|---|---|---|---|
| Recrues optionnelles avec les capacités du support | Verrous de la Source conservés | Quatre coups utilisables dès le premier tiers | Propriétés locales et vingt attaques admises par le banc | Retenue pour la conception. Il reste à qualifier les rencontres et les sauvegardes. |
| Élargir le choix de départ comme [Explorers Remixed](https://hacks.skytemple.org/h/eosremixed) | Modifie le choix du duo et potentiellement les verrous | Permet de suivre une famille dès le début | La réalisation documentée vise une version américaine | Reporter le questionnaire, les scènes, les portraits et le sommeil. Retenir son principe de révision des listes de coups. |
| Donner d'emblée les signatures récentes | Exige de nouveaux effets de combat | Les formes finales en bénéficient tard | Aucun de ces effets n'est mesuré par le banc | Garder les règles sur les fiches et tester les substituts d'abord. |

La [documentation de SkyTemple](https://wiki.skytemple.org/index.php/Pok%C3%A9mon_Data) distingue croissance, propriétés, groupes et coups. On conserve cette séparation et quatre apprentissages au maximum au même niveau. Les quinze fiches principales 537 à 551 du support contrôlé ont un numéro national nul. Cette observation ne garantit aucune disponibilité en donjon. Aucun emplacement n'est attribué. Les [lecteurs de portraits](../../crates/sky-nds/src/world/portrait.rs) refusent entre autres les numéros nationaux au-delà de 492. Les identifiants nationaux de la proposition ne sont jamais des adresses ou des identifiants internes.

## Reproduire les tables privées

PowerShell 7.2 ou ultérieur, à la racine du dépôt. Préparer les deux fichiers privés du [lecteur Windows](../BUILD.md). Le nom du lot doit être neuf. La commande refuse un répertoire existant et vérifie l'empreinte, la région et la révision avant de consulter les tables.

```powershell
./tools/balance/export.ps1 -SetName etude
$env:SKY_BALANCE_DIR = (Resolve-Path private/balance-etude).Path
Import-Csv "$env:SKY_BALANCE_DIR/Apprentissage.csv" -Delimiter ';' |
    Where-Object { $_.Forme -eq 'Brindibou' -and [int]$_.Niveau -le 20 }
```

Le [générateur](../../tools/balance/export.ps1) ne modifie ni la cartouche ni les sauvegardes. Les libellés français, propriétés et PP des coups sont lus sur place. Les trois sorties restent ignorées par Git. Les noms de colonnes hors contrat sont nouveaux. Les positions utilisées par le banc sont conservées.

| Table | Colonnes | Règles |
|---|---:|---|
| Formes.csv | 9 | Clé complète, numéro national, types, talent proposé, groupe de QI, parent, seuil minimal, objet, talent du banc. |
| Progression.csv | 21 | Clé, numéro, niveau et EXP cumulée. Cinq statistiques de base à ce niveau, leurs cinq gains, nombre d'évolutions, seuil atteint et cinq statistiques finales. Ordre PV, attaque, attaque spéciale, défense, défense spéciale. |
| Apprentissage.csv | 10 | Clé, niveau, identifiant, nom, type, catégorie, portée, PP, puissance brute et admissibilité au banc. La portée décrit la sélection initiale. Un coup en plusieurs temps peut commencer sur soi. |

Dans le JSON, chaque paire d'apprentissage indique le niveau et l'identifiant de capacité. Une forme hérite du stade précédent, sauf les trois branches à objet qui héritent uniquement de Rocabot. Les gains sont interpolés linéairement entre repères avec arrondi au plus proche. L'EXP cumulée suit une interpolation géométrique entre les repères positifs. Les bonus d'évolution figurent exclusivement dans les cinq colonnes finales. Une ligne avec Accessible à zéro est théorique. Le seuil seul ne débloque ni la Source ni un objet.

## Vérification et limites

**VERIFIED, Windows, C2SP révision 0.** Relecture indépendante avec le module CSV de Python. Les 15 clés de forme, 1 500 couples forme et niveau et 206 couples forme et attaque sont uniques. Les 72 capacités distinctes concordent avec les noms français, puissances de base et PP du support. Les vingt identifiants admis par le banc sont représentés. Toute forme dispose d'un coup admissible au plus tard au niveau 13 ou à son seuil si celui-ci est supérieur. Les colonnes de bonus, les gains cumulés, les seuils et l'héritage des branches ont été recoupés. Une seconde écriture sous le même nom a été refusée.

**Calibrage.** Pour chacun des [21 candidats au duo](https://bulbapedia.bulbagarden.net/wiki/Partner_Pok%C3%A9mon_%28Mystery_Dungeon%29), associer la fiche principale au numéro national, puis cumuler les [gains par niveau](https://projectpokemon.org/home/docs/mystery-dungeon-nds/m_levelbin-file-format-r55/) sur les [valeurs initiales](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/common.h#L1179-L1185). Comparer séparément les cinq statistiques et l'EXP de chaque forme de base aux extrema du même niveau. Aucun bonus externe. Aucun chiffre issu des tables du support n'est exporté dans le dépôt.

La première passe dépassait entre autres le maximum d'attaque spéciale de référence de deux points pour Feunnec au niveau 3. Rocabot descendait quatre points sous le minimum de cette statistique au niveau 50. Après correction des repères, les 3 000 comparaisons sont dans les intervalles. Ce contrôle n'évalue pas la puissance cumulée d'une combinaison, les affinités ou la fréquence des K.O.

**Régression sur le poste.** `cargo xtask validate` et `cargo xtask test --release` ont chacun donné 866 réussites, 34 exclusions et aucun échec sur le dossier de travail. Les trois tests de promotion de sauvegarde exigent des liens physiques dans le répertoire temporaire, refusés dans le bac à sable initial. Les deux campagnes complètes ont été exécutées hors de ce bac. Elles ne lisent pas les trois tableaux privés.

**Non exécuté.** La séquence privée `loaded.replay` du [banc historique](EXP-0103-combat.md) manque dans cet environnement. Les mesures de décembre ne concernent pas ces nouveaux chiffres. Aucun combat rejoué, aucun essai d'IA, de recrutement ou de rappel et aucun test Android pour ces profils. Pas de modification des profils Vanilla, Enhanced ou Custom, ni de coût ajouté en jeu.

**Suite.** Rétablir ou réenregistrer le parcours par les entrées normales. Commencer par le témoin natif, puis les cinq bases à 13, 20 et 30, aux distances 1, 2 et 4. Séparer cible faible, neutre et résistante. Comparer à capacité constante avant de comparer les quatre coups choisis. Mesurer tours jusqu'au K.O., PV perdus, PP par ennemi et tours sans action du partenaire sur plusieurs tirages. Revoir une famille qui surpasse les autres à la fois au contact et à distance sans payer en survie ou en PP. Tester ensuite l'évolution tardive et le rappel au niveau 100.
