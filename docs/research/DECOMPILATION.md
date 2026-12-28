# Décompilation et identification des fonctions européennes

Le [contrôle des descriptions](../experiments/M03-language.md) associe les adresses actives aux chaînes réellement lues par ARM9 avant de vérifier les points de la police. Les conclusions portent sur trois états de menu.

Le [contrôle des ressources](../experiments/M02-resource-reader.md) recoupe les numéros de fichiers par un second parcours des répertoires. Il exclut les 36 entrées de modules du catalogue des fichiers nommés.

Le [corpus de mutations](../experiments/M01-mutations.md) distingue les identifiants de fichiers et de répertoires même à la limite supérieure. Un inventaire structurel réussi ne qualifie ni une routine ni son adresse.

**Le décalage d’adresse entre les éditions américaine et européenne varie à l’intérieur même d’un module.** Une table américaine simplement décalée sélectionnerait de mauvaises fonctions. La décompilation aide à comprendre les comportements à tester. Le projet garde son code indépendant des reconstitutions externes.

**M01.** Le [manifeste EU](../experiments/M01-memory.md) délimite les programmes et leurs modules. Une adresse commune à plusieurs modules ne suffit pas à identifier une fonction. Les [vecteurs ARM et Thumb](../experiments/M01-cpu.md) contrôlent le décodage séparément.

Audit du 27 décembre 2026. Pour les dates, les licences et la portée des différents outils, voir aussi l’[inventaire des projets](EXISTING_PROJECTS.md). Le [relevé de la cartouche](../experiments/EXP-0001-cartridge.md) représente les observations locales. Les mesures sur les sources publiques ci-dessous ne nécessitent aucune ROM.

## Trois résultats à distinguer

| Résultat | Ce qu’on peut en tirer | Preuve supplémentaire nécessaire |
|---|---|---|
| Désassemblage | Une lecture de certains octets comme instructions, avec un mode et une adresse donnés. | Distinguer le code, les tables et les constantes. Confirmer les destinations indirectes et le mode au moment de l’appel. |
| Décompilation avec reproduction binaire | Le chemin de construction d’un binaire précis à partir de C, d’assembleur et de données. | Vérifier le binaire produit, les parties encore écrites en assembleur et les besoins matériels. Un binaire DS reconstruit cible encore une DS. |
| Remplacement indépendant en Rust | Une nouvelle fonction capable de fournir les mêmes résultats sur un domaine défini. | Couvrir les entrées, sorties, zones modifiées, erreurs, événements, temps et appels secondaires. Maintenir une référence indépendante. |

## Projet pret et spécificités EU

**VERIFIED · inspection de [pret/pmd-sky, 0952645c](https://github.com/pret/pmd-sky/tree/0952645cc9ef21b19945f9c1fd36499704dabd81).** La [fusion n° 311](https://github.com/pret/pmd-sky/pull/311) du 5 décembre 2026 synchronise des informations de `pmdsky-debug`. Deux références qui reprennent le même nom ne constituent donc pas deux observations indépendantes.

- [La configuration régionale](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/config.mk#L8-L24) construit les variantes C2SE, C2SP et C2SJ. La sélection par défaut est nord-américaine. [La cible européenne](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/Makefile#L61-L74) sélectionne explicitement `EUROPE`. La [liste des fichiers par région](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/filesystem.mk#L1-L18) varie également. Les différences concernent aussi les données.
- [L’intégration continue](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/.github/workflows/build.yml#L33-L56) prévoit des constructions pour les trois régions et [le manifeste EU](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/pmdsky.eu/rom.sha1) donne une identité de comparaison. L’égalité observée dans EXP-0001 confirme cette correspondance pour le matériel fourni. Elle ne confirme pas l’équivalence d’un futur exécutable Windows.
- [Les prérequis publiés](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/INSTALL.md#L7-L16) incluent un compilateur Metrowerks et des outils du Nitro SDK. [Les options de compilation](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/common.mk#L139-L149) montrent entre autres des tailles d’énumérations distinctes selon les sources. Aucune hypothèse de disposition mémoire C ne doit passer telle quelle dans une structure hôte 64 bits. Ces outils ne font pas partie du build du projet.
- [Le plan de liaison ARM9](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/main.lsf#L511-L546) sépare des chargements automatiques vers les mémoires locales du processeur, puis des modules superposables. [Le sous-projet ARM7](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/sub/Makefile#L6-L13) cible ARM7TDMI. Les deux programmes ont des responsabilités et des cartes mémoire distinctes.
- Sur `main.lsf` à cette révision, le comptage textuel des lignes commençant par `Overlay ` donne **36**. Les lignes correspondant à `^\s*Object\s+asm/` et `^\s*Object\s+src/` donnent **387** et **585**. Ces nombres comptent des directives. Ils ne mesurent ni la quantité d’octets, ni la proportion de C terminé. Ils écartent néanmoins l’hypothèse d’une simple compilation de tout le projet C sur Android.

**UNKNOWN.** Aucune licence générale de réutilisation n’a été identifiée à la racine examinée. Les dépendances de construction et les éventuelles notices locales ont leur propre périmètre. Aucun fichier de cette réalisation n’entre dans les sources, les tests ou le build.

## Pourquoi 36 entrées peuvent donner 32 modules traités

**VERIFIED.** Quatre blocs `Overlay OVY_n` de `main.lsf` n’ont aucune directive `Object`. Les fiches [12](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay12.yml#L10-L15), [32](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay32.yml#L10-L15), [33](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay33.yml#L10-L15) et [35](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay35.yml#L10-L15) indiquent chacune une longueur de 32 octets et décrivent un emplacement inutilisé rempli de zéros. [Le préparateur de SkyRecompiled](https://github.com/DarthMDev/pmd-sky-recomp/blob/df34307b31fff0e6552ece32b0e395a1ff7460e7/translator/prepare_rom.py#L1052-L1096) saute les blocs d’au plus 32 octets entièrement nuls après avoir vérifié leur taille. [Sa présentation](https://github.com/DarthMDev/pmd-sky-recomp/blob/df34307b31fff0e6552ece32b0e395a1ff7460e7/README.md#L32-L38) annonce 32 modules actifs.

**INFERRED.** Les décomptes sont cohérents pour une image d’origine. Un inventaire des entrées conserve les 36. La décision de générer un bloc exécutable dépend du contenu et de l’usage observé. Un mod peut utiliser un de ces emplacements, agrandir une table ou ajouter un identifiant. Aucune liste fixe de numéros à ignorer.

## Expérience de correspondance des adresses

**Hypothèse testée.** Un décalage constant par module permettrait de convertir toutes ses adresses de fonctions américaines en adresses européennes. On la rejette dès qu’un module donne deux écarts distincts pour des associations déclarées par une même source.

**VERIFIED · données publiques.** Révision [bc253325 de pmdsky-debug](https://github.com/UsernameFodder/pmdsky-debug/tree/bc253325e1803e543df1049ff6c0f08d24cc901e). Deux parcours indépendants du texte, l’un découpant les entrées, l’autre suivant les lignes et l’indentation, donnent les mêmes résultats. Pour les sous-ensembles retenus, les écarts sont calculés en octets, `EU − NA`. Les lignes à adresses multiples ou non scalaires et les versions qualifiées comme `EU-ITCM` ne participent pas aux paires.

| Fichier racine | Entrées de fonction locales | Paires retenues | Écarts distincts | Écart le plus fréquent | Paires couvertes par celui-ci |
|---|---:|---:|---:|---:|---:|
| [ARM9](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml) | 1 353 | 1 343 | 25 | +824 | 273 |
| [Module 11](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay11.yml) | 184 | 183 | 5 | +2 464 | 93 |
| [Module 29](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay29.yml) | 1 056 | 1 035 | 24 | +2 480 | 180 |
| [Module 31](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay31.yml) | 23 | 22 | 2 | +3 072 | 17 |

La meilleure constante du module 29 échoue donc pour **855 des 1 035 paires** de ce fichier. Ces observations suffisent à rejeter la règle de conversion. Elles ne prouvent pas que chaque symbole a été correctement identifié. Une fonction absente d’un fichier local peut être décrite dans une sous-région.

### Reproduire sans le jeu

Avec PowerShell 7, les quatre demandes HTTPS portent exclusivement sur les fichiers publics de symboles. Aucun fichier local n’est envoyé ou créé. Le relevé est délibérément lié à cette révision et à sa mise en forme. Un changement de format impose de revoir le comptage.

```powershell
$base='https://raw.githubusercontent.com/UsernameFodder/pmdsky-debug/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols'
foreach($module in 'arm9','overlay11','overlay29','overlay31'){
 $items=[Collections.Generic.List[int]]::new()
 $inside=$false
 $address=$false
 $n=0
 foreach($line in ((Invoke-WebRequest "$base/$module.yml").Content -split '\r?\n')){
  if ($line -eq '  functions:') { $inside=$true; continue }
  if (!$inside) { continue }
  if ($line -match '^  data:') { break }
  if ($line.StartsWith('    - name: ')) { $n++ }
  if ($line -eq '      address:') { $address=$true; $values=@{}; continue }
  if (!$line.StartsWith('        ')) { $address=$false }
  if ($address -and $line -cmatch '^        (EU|NA): (0x[\dA-Fa-f]+)$') {
    $values[$Matches[1]]=[int]$Matches[2]
    if ($values.Count -eq 2) { $items.Add($values.EU-$values.NA); $address=$false }
  }
 }
 $groups=$items|Group-Object|Sort-Object Count -Descending
 "$module $n $($items.Count) $($groups.Count) $($groups[0].Name) $($groups[0].Count)"
}
```

## Utiliser les symboles avec discernement

**VERIFIED.** Les [en-têtes C](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/pmdsky.h#L6-L38) choisissent NA par défaut et attendent une largeur de pointeur de quatre octets. Les tables distinguent l’[adresse d’origine et celle de l’ITCM](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9/itcm.yml#L9-L19) et des [vues de l’ARM7](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm7.yml#L12-L30). L’ITCM est la mémoire locale où l’ARM9 peut exécuter des instructions copiées depuis une autre adresse. Une seule fonction peut donc avoir plusieurs coordonnées. À l’inverse, les modules 11, 29 et [34](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/overlay34.yml#L6-L19) revendiquent la même base européenne.

Le générateur Rust [resymgen 0.6.1](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/Cargo.toml) sait vérifier les versions, les bornes et les recouvrements à l’intérieur d’un bloc. Le [code des contrôles](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/src/checks.rs#L158-L177) et la [configuration d’intégration](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/.github/workflows/check-symbols.yml) confirment l’existence de ces vérifications. Le [rapprochement entre versions](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/tools/symbols_vfill.py#L343-L415) utilise aussi des recherches de correspondances. Aucun de ces contrôles statiques ne détermine seul la signification d’un champ. La [discussion de la modification n° 440](https://github.com/UsernameFodder/pmdsky-debug/pull/440) explicite l’incertitude de l’auteur sur un indicateur associé au recrutement. Le lire pour décerner un succès durable exige d’abord une preuve de comportement, notamment après changement de scène et reprise.

**INFERRED · procédure de qualification.**

1. Identifier localement l’image, la révision, le processeur, le module et l’instant du chargement. Distinguer position dans le fichier, destination de copie et adresse exécutée.
2. En présence de plusieurs hypothèses, garder le champ indisponible. Essayer de réfuter chaque signification par une action témoin positive et une négative, puis une transition et un rechargement.
3. Vérifier la largeur du champ, son alignement, sa durée de vie et le contexte d’appel. Une valeur plausible une seule fois ne suffit pas. Une modification du code ou du schéma invalide ce rapprochement.
4. Si les observations convergent, exposer au reste du projet une valeur typée et sa validité. L’interface ne détient aucune adresse brute. Les succès ne transforment jamais une lecture incertaine en progression attestée.

## Choisir un outil d’analyse

| Outil inspecté | Ce qu’il apporte | Limite et expérience discriminante |
|---|---|---|
| [Ghidra](https://github.com/NationalSecurityAgency/ghidra/blob/c5dfd33d93f7368e8a8b569c18a5d33af834e4f8/Ghidra/Processors/ARM/data/languages/ARM.ldefs#L303-L318) et [NTRGhidra](https://github.com/pedro-javierf/NTRGhidra/blob/9e0674c0b36ef9b816dbe7833a68b17327edc1b9/src/main/java/ntrghidra/NTRGhidraLoader.java#L62-L68) | Analyse interactive, choix ARM7 ou ARM9, gestion des modules. | [Ghidra 12.2](https://github.com/NationalSecurityAgency/ghidra/releases/tag/Ghidra_12.2_build) et [l’extension 1.5.1 prévue pour 12.0.4](https://github.com/pedro-javierf/NTRGhidra/releases/tag/v1.5.1) ne constituent pas une paire validée. Vérifier les adresses et le changement de module sur une entrée synthétique avant de retenir un flux de travail local. |
| [unarm](https://github.com/AetiasHax/unarm/blob/e0a06b3049925c37d0d6f71c89df89efab118602/disasm/src/parser.rs) | Décodage Rust des modes ARM, Thumb et données, choix du compteur d’instruction. | Comparer des séquences originales à un assembleur indépendant et à des réponses connues. Un décodeur ne définit pas la sémantique du bus. |
| [ds-decomp](https://github.com/AetiasHax/ds-decomp/blob/3b2df91c530ad144cbda0031abb7ce0eec3b1d83/lib/src/analysis/functions.rs) | Exploration des fonctions, chargements de données et [tables de sauts](https://github.com/AetiasHax/ds-decomp/blob/3b2df91c530ad144cbda0031abb7ce0eec3b1d83/lib/src/analysis/jump_table.rs). | Mesurer séparément faux positifs et cibles manquées sur des blocs annotés, mélangés à des données. Ne pas prendre la sortie comme liste complète des entrées exécutables. |
| [ds-rom](https://github.com/AetiasHax/ds-rom/blob/417eefa0c5c55fda993d624eac8e7fc4cb298489/lib/src/rom/raw/overlay.rs) | Description des identifiants, tailles initialisées et non initialisées et constructeurs des modules. | Comparer les inventaires sur jeux d’essai indépendants. Son rôle de reconstruction est hors du besoin du lecteur de la mission. |

**HYPOTHESIS.** Le premier remplacement fonctionnel devrait porter sur une opération à entrées et sorties bornées, sans appel externe implicite. Écarter d’abord l’IA, l’écriture d’une partie et les transitions, qui combinent trop d’effets pour isoler rapidement une divergence. La [stratégie de recompilation](RECOMPILATION.md) décrit le retour au moteur de référence.

---

## TLDR

- Une constante de conversion USA vers Europe échoue dans les quatre fichiers étudiés. Le projet doit valider ses propres coordonnées européennes.
- Un module peut occuper l’adresse d’un autre. Il faut vérifier lequel est chargé et quand.
- Les symboles orientent les tests. Un remplacement en Rust reste conditionné à des résultats concordants sur des cas indépendants.
