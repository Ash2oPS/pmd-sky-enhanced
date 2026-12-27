# EXP-0009 · Comparer les sommes de trois zones natives sans les modifier

**VERIFIED · Windows 11 x64, 27 décembre 2026, vecteurs synthétiques.** Le diagnostic Rust facultatif distingue les trois zones dans le modèle retenu, sans sélectionner la partie à charger. Il ne rend aucun verdict de jouabilité. Aucune sauvegarde de joueur n’a été ouverte ou modifiée.

**Hypothèse.** La littérature permet de définir un test arithmétique reproductible pour le profil original européen C2SP, révision 0, si le contexte est établi séparément. Une incertitude sur le contexte doit empêcher la comparaison. Une divergence dans une zone ne décide rien pour les deux autres.

## Justification des bornes

- **DOCUMENTED.** [Project Pokémon](https://projectpokemon.org/home/docs/mystery-dungeon-nds/explorers-of-sky-save-structure-r62/) décrit une somme de mots de quatre octets ramenée à 32 bits. La borne `0xB65A` ne correspond pas à une longueur divisible par quatre depuis `0x4`.
- **VERIFIED.** [SkyEditor.SaveEditor, b351a596](https://github.com/evandixon/SkyEditor.SaveEditor/blob/b351a5964deb61fffc129600d7cb034b521a554a/SkyEditor.SaveEditor/MysteryDungeon/Explorers/SkySave.cs#L16-L21), C#, 25 mai 2019, [MIT](https://github.com/evandixon/SkyEditor.SaveEditor/blob/b351a5964deb61fffc129600d7cb034b521a554a/LICENSE), utilise [une boucle inclusive sur le début de chaque mot](https://github.com/evandixon/SkyEditor.SaveEditor/blob/b351a5964deb61fffc129600d7cb034b521a554a/SkyEditor.SaveEditor/Checksums.cs#L13-L30). Le dernier mot commence à `0xB658` et se termine à `0xB65B` inclus. L’éditeur [déclare les variantes américaine et européenne](https://github.com/evandixon/SkyEditor.SaveEditor/blob/b351a5964deb61fffc129600d7cb034b521a554a/SkyEditor.SaveEditor/MysteryDungeon/Explorers/SkySave.cs#L701-L716), [compare trois sommes](https://github.com/evandixon/SkyEditor.SaveEditor/blob/b351a5964deb61fffc129600d7cb034b521a554a/SkyEditor.SaveEditor/MysteryDungeon/Explorers/SkySave.cs#L110-L156) et [préfère la première zone si les deux échouent à l’initialisation](https://github.com/evandixon/SkyEditor.SaveEditor/blob/b351a5964deb61fffc129600d7cb034b521a554a/SkyEditor.SaveEditor/MysteryDungeon/Explorers/SkySave.cs#L657-L669).
- **VERIFIED.** [AregevDev/sky-save 0.0.1](https://github.com/AregevDev/sky-save/blob/18169b037c15848766bbc43f040283c372110ed9/sky-save/Cargo.toml#L1-L14), 18169b03 du 30 septembre 2024, Rust 2021, Apache-2.0 déclaré dans le manifeste, utilise [des bornes exclusives explicites](https://github.com/AregevDev/sky-save/blob/18169b037c15848766bbc43f040283c372110ed9/sky-save/src/offsets/save.rs#L5-L15) et [des mots en petit-boutiste](https://github.com/AregevDev/sky-save/blob/18169b037c15848766bbc43f040283c372110ed9/sky-save/src/save.rs#L17-L25). [Son lecteur](https://github.com/AregevDev/sky-save/blob/18169b037c15848766bbc43f040283c372110ed9/sky-save/src/save.rs#L170-L213) refuse l’entrée quand les deux premières sommes divergent. Ce comportement est différent de l’initialisation de SkyEditor. Les deux projets ont été examinés comme références, sans dépendance de production.
- **DOCUMENTED.** [pmdsky-debug, bc253325](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L9300-L9320) identifie un calcul et une comparaison prenant une taille en argument, avec adresses régionales. Ces descriptions ne donnent pas toutes les tailles effectivement passées par le jeu.

**INFERRED.** Les deux éditeurs convergent sur le calcul et les intervalles. Ils peuvent partager la même source historique. Leur convergence justifie une sonde facultative. La sélection des blocs et la validité métier restent à démontrer indépendamment.

| Zone | Début du mot stocké | Octets additionnés, fin exclue | Nombre de mots additionnés |
|---|---|---|---:|
| Première | `0x00000` | `[0x00004, 0x0B65C)` | 11 670 |
| Seconde | `0x0C800` | `[0x0C804, 0x17E5C)` | 11 670 |
| Sauvegarde rapide | `0x19000` | `[0x19004, 0x1E800)` | 5 631 |

Chaque passage complet compare trois sommes après lecture de 28 971 mots de données et de trois mots stockés. Sur la vue de 131 072 octets, **15 176 octets** restent hors des trois intervalles. Ils sont conservés sans interprétation. L’éventuelle enveloppe DSV reste également hors du calcul.

## Contrat et reproduction

[SaveImage::compare_checksums](../../crates/sky-saves/src/integrity.rs) emprunte une image immuable reconnue par le [transport](../architecture/SAVES.md). L’appel est indépendant du montage, de l’import et des écritures de slot. Le calcul ne crée aucun fichier et n’alloue pas de tampon supplémentaire.

- `ChecksumProfile::Unknown` est la valeur par défaut pour une provenance absente, une autre région ou révision et tout profil modifié sans preuve de schéma. Le résultat est `Undetermined`.
- `EuropeanBaseRev0` exige une identité de contexte passée par l’appelant. Une divergence avec le contexte d’une image issue d’un slot rend `Undetermined`. Une image externe n’a pas ce contexte enregistré. La responsabilité de l’association initiale reste à l’appelant. La sonde ne devine jamais la région d’après les octets.
- `Compared` donne pour chaque zone `Matches`, `Differs` ou `Blank`. La dernière valeur signifie uniquement que tous les octets de la zone, premier mot inclus, valent `00` ou tous `FF`. Une somme nulle sur une zone non uniforme reste comparable.

Rust 1.100.1, dépendances du verrou Cargo disponibles localement. Les [tests du diagnostic](../../crates/sky-saves/src/integrity/tests.rs) utilisent des constantes calculées à la main. Aucun test ne reçoit de chemin externe.

```powershell
$env:CARGO_TARGET_DIR = 'target/worker-save'
cargo +1.100.1 test -p sky-saves --offline --locked --lib integrity::
cargo +1.100.1 test -p sky-saves --offline --locked
cargo +1.100.1 test -p sky-saves --offline --locked --release
cargo +1.100.1 clippy -p sky-saves --all-targets --offline --locked -- -D warnings
rustfmt +1.100.1 --edition 2024 --check crates/sky-saves/src/lib.rs
```

## Résultats et limites

**VERIFIED.** Les cinq tests ciblés et les dix-sept tests Windows du paquet complet passent, en développement et en release pour le paquet. Clippy strict et contrôle de formatage réussis.

| Cas | Observation |
|---|---|
| Ordre des octets et retenues | Les trois sommes attendues valent `0x100`, `0` après dépassement et `0x10` après dépassement. Les huit combinaisons de concordance et de divergence sont distinguées. |
| Bornes | 48 mutations unitaires couvrent les quatre octets du mot stocké, du premier mot de données, d’un mot intérieur et du dernier mot dans chacune des trois zones. Seule la zone touchée diverge. Modifier simultanément les trois intervalles exclus conserve les résultats. |
| Zones uniformes | Les six cas, deux remplissages par zone, sont marqués `Blank` sans effet sur les zones voisines. |
| Profil inconnu ou étranger | Aucune comparaison. Sur le slot temporaire, la génération et les octets demeurent identiques. |
| Conteneurs | Les deux tailles DSV admises et deux valeurs de métadonnée donnent les mêmes comparaisons. Une mutation du dernier octet couvert de la sauvegarde rapide reste détectée. Le conteneur ressort identique à l’entrée de chaque essai. |

**Décision.** Garder ce diagnostic explicite en lecture seule. Ne jamais en déduire une réparation, une suppression, un choix automatique de génération, l’existence d’une reprise rapide ou la compatibilité d’un mod. Le contrôle arithmétique complète le [contrôle de transport et de publication](EXP-0003-saves.md). Une égalité n’atteste ni la source ni le sens des champs.

**UNKNOWN.** La sélection réelle entre les zones, les règles de consommation de la sauvegarde rapide et la fidélité au jeu européen restent à vérifier dans une campagne séparée. Le [protocole WatermelonDS](../research/SAVE_FORMATS.md#protocole-dacceptation-watermelonds) précise ce qu’il faudrait comparer. La présence de patchs comme [UncapHp](../research/MOD_COMPATIBILITY.md) invalide toute extrapolation automatique.
