# EXP-0003 · Préserver une sauvegarde pendant une interruption

**VERIFIED · 27 décembre 2026 · Windows 11 x64, NTFS, données synthétiques.** Le prototype conserve les octets et protège la version précédente lors des arrêts de processus testés. Aucune sauvegarde de joueur n’a été ouverte.

**Hypothèse.** Une seule publication par renommage d’un dossier de génération suffit à éviter les mélanges entre données, métadonnées et conteneur après un arrêt logiciel. Une écriture doit échouer sans remplacer la dernière version validée. Après publication, une erreur doit inviter à relire avant de réessayer.

## Reproduire

Rust 1.100.1, dépendances du verrou Cargo disponibles localement. Depuis la racine du dépôt, ces commandes n’ont besoin ni du jeu ni d’un émulateur.

```powershell
cargo +1.100.1 test -p sky-saves --offline --locked
cargo +1.100.1 clippy -p sky-saves --all-targets --offline --locked -- -D warnings
cargo +1.100.1 run -p sky-saves --bin save-probe --offline --locked --release
```

Le [programme de démonstration](../../crates/sky-saves/src/bin/save-probe.rs) refuse les arguments, crée son propre dossier temporaire, ouvre deux profils, contrôle le verrou, écrit, restaure, ferme, rouvre, compare et supprime le dossier. Il renvoie une erreur en cas de divergence. Sur Android, utiliser un `TMPDIR` privé accessible en écriture. Les tests qui lancent des sous-processus nécessitent aussi un exécutable relançable.

## Ce qui a été observé

Douze tests Windows réussis, aucune erreur Clippy. Le [protocole de stockage](../../crates/sky-saves/src/store.rs) est exercé par des [tests reproductibles](../../crates/sky-saves/src/store/tests.rs). Le cas Unix sur les liens symboliques n’est pas compilé sous Windows.

| Risque | Manipulation et résultat |
|---|---|
| Conteneur altéré | Les 131 072 octets bruts restent identiques. Les deux enveloppes DSV v0 synthétiques de 131 194 et 262 266 octets ressortent à l’identique après stockage. Versions, longueurs, marqueurs ou remplissages ambigus sont rejetés dans les cas testés. |
| Arrêt brutal | 14 points de coupure, chacun au premier enregistrement puis avec une version existante. Les 28 processus quittent sans exécuter les destructeurs Rust. Avant renommage, aucune nouvelle version visible. Après, la nouvelle est complète. L’ancienne reste lisible et le verrou peut être repris dans chaque cas. |
| Disque plein | 14 injections de `StorageFull` aux mêmes points. 12 erreurs ordinaires avant publication et 2 erreurs `PublishedUnconfirmed` après. L’ancienne version est relue intacte. Aucune saturation réelle du disque. |
| Fichier tronqué ou altéré | Une troncature avant publication bloque le renommage. Une modification de même longueur après publication bloque la lecture et l’écriture ordinaires. Restaurer une ancienne version crée une nouvelle génération sans effacer celle endommagée. |
| Mauvais profil | Un second écrivain reçoit `Busy`. Les slots et profils voisins restent indépendants. Une autre empreinte de compatibilité bloque lecture, copie, écriture et restauration. Un schéma plus récent bloque la restauration. |
| Chemin ambigu | Tentatives de traversée, noms réservés, chemins absolus, séparateurs et composant de type incorrect sont rejetés. Aucun chemin hôte ne provient d’un fichier de sauvegarde. |

Les 14 points couvrent la création du dossier, puis la création, l’écriture et la synchronisation de chacun des trois fichiers. Suivent la relecture, la préparation du dossier, le renommage et la confirmation finale. Les essais utilisent un DSV avec remplissage. Les dossiers provisoires laissés par l’arrêt sont ignorés à la reprise.

## Coût initial

Ryzen 7 7745HX, Windows build 26300, MSVC, binaire release de 363 520 octets. Une exécution de chauffe puis sept processus indépendants sur des dossiers temporaires neufs. Chaque durée provient de `Instant` autour de l’appel indiqué. Ni compilation, ni démarrage du processus, ni ouverture initiale du slot ne sont inclus. Unité en millisecondes.

| Opération sur 128 Kio bruts | Minimum | Médiane | Maximum |
|---|---:|---:|---:|
| Première publication | 11,513 | 13,724 | 15,337 |
| Mise à jour avec vérification de la précédente | 10,933 | 12,489 | 13,887 |
| Restauration explicite | 12,936 | 13,486 | 17,645 |

Sept observations ne suffisent pas à caractériser les percentiles élevés. Le maximum de restauration dépasse déjà une image à 60 Hz. Le coût inclut écritures, synchronisations de fichiers, lecture et calculs d’empreintes. L’isolation de chaque coût, l’influence du cache et l’endurance restent à mesurer.

## Vérification physique Android

**VERIFIED · Thor, Android 13 ARM64, 27 décembre 2026.** Les treize tests dont celui des liens symboliques passent sur l’appareil en release. Le même protocole de 28 arrêts et 14 erreurs injectées est exécuté sous le compte ADB shell, dans un répertoire temporaire dédié sur la partition de données. Le test utilise des fichiers synthétiques. Le stockage privé a depuis fait l’objet d’[EXP-0021](EXP-0021-sandbox.md). Le sélecteur de documents et les contraintes propres aux émulateurs restent à vérifier.

**Révision de sûreté du 27 décembre.** Trois nouveaux tests portent le total de ce paquet à 21 sous Windows. Ils provoquent une erreur de dossier temporaire, une confirmation impossible après publication et une interruption de synchronisation à chacun des quatre niveaux de la hiérarchie. Les messages, le débogage et la chaîne d’erreurs n’exposent plus le chemin sentinelle. La réouverture valide puis synchronise également les parents déjà présents sous Unix, conformément au [contrat de synchronisation des répertoires](https://man7.org/linux/man-pages/man2/fsync.2.html). L’ouverture précède le début des chronométrages. Les 14 erreurs historiques sont injectées aux frontières logiques. Elles ne simulent ni toutes les écritures courtes possibles, ni une coupure électrique.

Après une chauffe, sept processus successifs donnent les durées suivantes, en millisecondes.

| Opération | Minimum | Médiane | Maximum |
|---|---:|---:|---:|
| Première publication | 12,743 | 13,750 | 15,067 |
| Mise à jour | 13,034 | 13,774 | 15,266 |
| Restauration | 14,173 | 14,542 | 15,709 |

Reproduire avec `./tools/android/probes.ps1 -Serial $serial -Mode Test` puis `./tools/android/probes.ps1 -Serial $serial -Mode Saves -Repeat 8`. La console était alimentée, sans contrôle de la fréquence du processeur.

## Contre-exemple trouvé à la relecture

**VERIFIED.** La première version autorisait une restauration explicite après toute erreur de corruption. Une tête de version 2 avec un champ de 3 000 octets dépassait la limite de lecture avant la détection de version. Le test a reproduit la publication indue d’une version 1 plus récente, même si les octets antérieurs restaient intacts.

La restauration exige maintenant de lire le schéma et de vérifier profil, slot, génération et contexte de la tête avant de tolérer une anomalie du contenu. Le test de non-régression couvre aussi métadonnées tronquées, absentes ou liées à une autre identité. Les deux générations restent en place sans troisième publication. Si le contenu seul est abîmé, une restauration explicite depuis une génération valide reste possible.

## Décision et limites

**INFERRED.** Conserver une file d’écriture bornée hors de la boucle graphique. Ne confirmer la sauvegarde qu’après succès. Prévoir une relecture si la publication est incertaine. Mesurer le délai réel avec sauvegardes courtes et longues, accélération, veille et stockage chargé.

**UNKNOWN.** Un arrêt de processus ne reproduit ni une coupure électrique ni un fournisseur de documents Android. Les fichiers sont synchronisés avec [File::sync_all](https://doc.rust-lang.org/stable/std/fs/struct.File.html#method.sync_all). Les répertoires sont aussi synchronisés sous Unix. La bibliothèque standard ne fournit pas cette dernière garantie portable sous Windows. Les [verrous de fichier](https://doc.rust-lang.org/stable/std/fs/struct.File.html#method.try_lock) visent les clients coopératifs dans un répertoire privé.

La reconnaissance du conteneur ne prouve ni la région, ni la validité des blocs internes du jeu, ni une reprise dans WatermelonDS. La sélection du contexte est une entrée du prototype. Le contrôle par empreinte ne certifie pas l’association initiale d’un fichier inconnu à un profil. Aucun état instantané du moteur n’est capturé.
