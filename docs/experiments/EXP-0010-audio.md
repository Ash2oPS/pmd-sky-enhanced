# EXP-0010 · Retour à ×1 avec une file de sortie bornée

**VERIFIED · Windows x64 et Thor ARM64, 27 décembre 2026.** Sur 20 retours à ×1, la régulation du débit associée au rejet des générations anciennes donne un premier rappel contenant des données fraîches en **4 ms simulées au maximum**, sans retard résiduel. Cette méthode laisse jusqu’à **3 ms de données manquantes** à la transition. Le résultat ne mesure aucune latence acoustique.

[La sonde Rust](../../experiments/audio-probe/src/main.rs) ne génère que des numéros de séquence. Aucune synthèse sonore, aucune ouverture d’un périphérique, aucune ressource du jeu. Les objets Android ARM64 ont été compilés et leur en-tête vérifié. Les mesures Windows ont ensuite été reproduites sur la console.

## Question et témoin

[EXP-0005](EXP-0005-time.md) borne un compteur de remplissage. Ce compteur ne révèle pas si des données obsolètes seraient transmises après un changement de régime. L’essai sépare donc deux mécanismes, à capacité identique. Le rythme de 48 000 marqueurs par seconde à ×1 est un choix de laboratoire indépendant de l’horloge sonore DS.

- `pace` régule le nombre de marqueurs soumis à la cadence de la sortie. À chaque milliseconde simulée, la source logique avance de 48 numéros à ×1, 72 à ×1,5 et jusqu’à 384 à ×8. La variante régulée sélectionne un sous-ensemble croissant de ces numéros jusqu’au dernier, selon la demande du périphérique fictif. Elle ne modélise ni filtre ni conservation de hauteur. Le témoin envoie tous les numéros.
- `invalidate` change de génération, retire les anciens marqueurs à une frontière où la production est arrêtée, puis contrôle aussi la génération à la réception. Le témoin conserve ce qui attendait dans la file et le compte comme périmé si la sortie le reçoit.

La file [`sync_channel` de la bibliothèque standard](https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html) contient au plus 960 marqueurs en ordre d’arrivée, soit 20 ms de demande à 48 kHz. Une émission refusée à saturation est comptée sans écraser un élément en attente. Un rappel consulte au plus 960 éléments avec [`try_recv`](https://doc.rust-lang.org/std/sync/mpsc/struct.Receiver.html#method.try_recv). Cette borne porte sur le nombre d’opérations. Cette bibliothèque ne garantit pas de délai temps réel.

**Réfutation.** Chacun de ces défauts suffit à écarter la politique candidate sur les cas couverts. Un marqueur périmé est livré, une saturation survient en régime nominal, la séquence cesse de croître, la progression logique diffère du calcul direct, une dette subsiste ou l’attente dépasse le rappel suivant. Compter aussi le manque de données, même quand les autres critères passent.

## Reproduction hors appareil

Prérequis de la mesure initiale, Rust 1.100.1, hôte `x86_64-pc-windows-msvc` et bibliothèque standard `aarch64-linux-android` installée pour les deux dernières commandes. Exécuter depuis la racine dans PowerShell. Le programme échoue sur violation des invariants. Le répertoire de résultats se trouve sous `target`.

```powershell
$src = 'experiments/audio-probe/src/main.rs'
$out = 'target/worker-audio'
$null = New-Item -ItemType Directory -Force -Path $out
$flags = @('--edition=2024', '--crate-name', 'audio_probe', '-Dwarnings', '-Funsafe_code', $src)
rustfmt --edition 2024 --check $src
rustc @flags --test -o "$out/unit.exe"
& "$out/unit.exe"
rustc @flags -O -o "$out/probe.exe"
& "$out/probe.exe"
rustc @flags -O --target aarch64-linux-android --emit=obj -o "$out/android-probe.o"
rustc @flags --test --target aarch64-linux-android --emit=obj -o "$out/android-tests.o"
```

**Vérifications.** Six tests réussis, contrôle de formatage et analyse Clippy directe sans avertissement pour le binaire et les tests. Cinq exécutions optimisées consécutives donnent le même rapport. Les deux fichiers objets portent la signature ELF64, ordre des octets petit-boutiste et champ machine 183 (AArch64). Après intégration dans Cargo, la liaison ARM64 et les six tests physiques ont réussi sur Thor. Le rapport du binaire est identique ligne par ligne au rapport PC. Reproduire avec `cargo run -p audio-probe --release --locked` puis `./tools/android/probes.ps1 -Serial $serial -Mode Audio`. Les durées ci-dessous sont définies par les événements injectés, sans mesure de temps CPU.

## Vingt retours à ×1 par variante

Producteur toutes les millisecondes virtuelles et consommateur toutes les 4 ms à 48 kHz, soit 192 marqueurs demandés par rappel. Pour chacun des facteurs ×1,5, ×2, ×3, ×4 et ×8, maintenir le régime accéléré pendant 80, 81, 82 puis 83 ms. Continuer à ×1 jusqu’à 120 ms au total. Une bascule de vitesse conserve la taille du rappel déjà prévu. La première lecture fraîche est la date du premier rappel contenant au moins un marqueur de la nouvelle génération.

| Débit régulé | Ancienne génération écartée | Pire délai simulé | Pic en file | Dette finale maximale | Anciens livrés | Refus à saturation | Retirés | Places manquantes |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Non | Non | 23 ms | 960 | 768 | 17 928 | 195 888 | 0 | 0 |
| Non | Oui | 4 ms | 960 | 0 | 0 | 194 760 | 17 928 | 1 440 |
| Oui | Non | 4 ms | 192 | 0 | 1 440 | 0 | 0 | 0 |
| Oui | Oui | 4 ms | 192 | 0 | 0 | 0 | 1 440 | 1 440 |

Les quatre dernières colonnes totalisent les vingt parcours. Le pic et la dette sont en marqueurs. À la dernière échéance de chaque parcours, le programme vérifie que la différence entre le dernier numéro source et le dernier livré égale la profondeur restante. Le témoin sans protections conserve ainsi jusqu’à 768 / 48 000 = **16 ms** de décalage à ×1. Ramener deux débits à égalité ne résorbe pas automatiquement un excès déjà accumulé.

La seule régulation donne un délai court mais peut encore livrer une partie de l’ancien lot. La seule purge transmet uniquement des données fraîches au prix de nombreux refus pendant l’accélération. Avec les deux protections, une bascule après 3 ms retire 144 marqueurs sur les 192 attendus au prochain rappel. Les 48 nouveaux suffisent à dater la reprise. Ils ne remplissent pas le tampon. Les 1 440 places manquantes correspondent à cinq répétitions de `0 + 48 + 96 + 144`, soit 1,5 ms de manque en moyenne par transition.

## Interruptions, défauts et concurrence

| Scénario | Observation vérifiée |
|---|---|
| Bascules répétées à 44,1 kHz | 600 intervalles de 17 ms répètent les six régimes de ×1 à ×8. Rappels après 2, 5 puis 3 ms en boucle. En 10,2 s simulées, la source avance de 1 591 200 numéros. La sortie demande 449 820 places. Elle reçoit 412 860 marqueurs, avec 36 960 retirés et autant de places manquantes, soit environ 8,22 %. Au plus 176 manquent dans un seul rappel. Pic de file 220. Aucun rejet ou ancien marqueur livré. |
| Pause et reprise | Une pause de 10 s virtuelles interrompt la production logique, vide la sortie puis reprend sans rattrapage. Une fenêtre de 7 ms laisse trois millisecondes en attente avant l’interruption. |
| Perte de focus audio uniquement | La sortie se tait pendant 500 ms. La source logique avance encore de 24 000 numéros. La reprise repart de la position courante. Une perte de focus de toute l’application est un autre cas de la [plateforme](../architecture/PLATFORM.md). |
| Changement de route | 48 → 44,1 → 48 kHz. Une seconde à 44,1 kHz produit exactement 44 100 marqueurs livrés en conservant la fraction entre les lots. Pause, focus et route retirent ensemble 432 marqueurs sur le scénario complet. Aucun manque ou ancien marqueur transmis. |
| Consommateur indisponible puis producteur suspendu | Pendant 32 ms sans consommation, 960 marqueurs tiennent dans la file et 576 sont refusés. Une réinitialisation explicite retire les 960. Les 4 ms suivantes sans publication laissent 192 places vides. Le rappel suivant récupère les 192 nouveaux marqueurs, sans dette. |
| Deux fils réels | Préremplir les 960 places d’une ancienne génération. Le consommateur les écarte, puis un signal autorise le producteur à publier un ancien marqueur tardif suivi de 96 000 marqueurs courants. Les 961 anciens sont rejetés et les 96 000 autres reçus dans l’ordre exact. Le pilote de charge peut bloquer à l’émission pour que tous les identifiants soient testés. Aucun délai d’ordonnancement n’en est déduit. |

**Contrôle indépendant.** Les quatre variantes ont été recalculées en comptant les tailles de lots, sans canal ni identifiant individuel. À chaque milliseconde, plafonner la profondeur à 960 et compter l’excès. Toutes les quatre millisecondes, retirer jusqu’à 192 places, en commençant par l’éventuel reliquat ancien. Les totaux et maxima du tableau concordent. Les 36 960 places manquantes de la série à 44,1 kHz peuvent aussi se retrouver à partir des seules dates. Poser `D(t) = floor(44 100 × t / 1 000)` avec `t` en millisecondes. Pour chaque rappel couvrant `[a,b[`, prendre `c = 17 × floor((b−1)/17)`, dernière bascule avant la fin. La somme de `max(0, D(c) − D(a))` redonne 36 960, avec un maximum de 176 pour un rappel.

## Décision et limite

**INFERRED.** Conserver la séparation entre temps logique, débit de sortie et génération. Le contrôle à la réception protège d’une publication tardive après la purge. Ne pas adopter la sélection de marqueurs comme procédé de conversion audio. Ne pas intégrer ce canal de test au rappel temps réel.

**HYPOTHESIS.** Comparer une courte rampe vers le silence suivie d’un réamorçage et une conversion à débit contrôlé sur les [chemins audio](../architecture/AUDIO.md). Mesurer séparément les places complétées intentionnellement, les véritables ruptures signalées par le pilote, le délai de conversion, les trames déjà remises au matériel et le premier son correct. Le [travail sur l’accélération](../research/FAST_FORWARD.md) précise les options à comparer. Le présent essai ne démontre ni l’absence de craquement, ni la qualité du son, ni la latence sur la Thor.

---

## TLDR

- Le témoin garde jusqu’à 16 ms de retard simulé après le retour à ×1. Réguler le débit et filtrer les anciennes générations supprime cette dette dans les vingt cas testés.
- Le premier rappel frais arrive en 4 ms simulées au maximum. Il peut lui manquer 3 ms de contenu, un défaut à traiter avant toute sortie sonore.
- Les six tests passent sous Windows et sur Thor. La file utilise uniquement des marqueurs.
