# REPLAY-001 · Journal local v1

**VERIFIED · Windows x64, 28 décembre 2026.** Les six entrées synthétiques de la [sonde](../../experiments/trace-probe/src/bin/replay-probe.rs) et leur fin au temps 12 occupent 374 octets. Depuis une partie neuve fictive, les sept observations attendues sont retrouvées. Inverser deux actions simultanées donne le premier écart au temps 4, phase avant, rang 2, malgré une fin identique.

## Contrat binaire

Le [lecteur](../../crates/sky-core/src/replay.rs) emprunte les octets et vérifie tout le journal avant de permettre une relecture. Le contexte attendu vient de l’appelant et doit être établi indépendamment. Aucun fichier, slot, chemin hôte ou état restaurable dans l’API. Le [codage](../../crates/sky-core/src/replay/wire.rs) emploie exclusivement des entiers non signés en petit-boutiste. Les positions commencent à zéro.

| Octets inclus | Champ obligatoire |
|---|---|
| 0–5 | Signature ASCII `SKYRPL` |
| 6–15 | Cinq versions sur 16 bits, format, actions, temps, hasard et observations, toutes à 1 |
| 16–19 | Version logique du moteur, non nulle |
| 20–51 | Identité du profil résolu, des paramètres, de l’ordre des mods et du démarrage |
| 52–83 | Identité du contenu, de sa région et de sa langue |
| 84–123 | Génération sur 64 bits puis empreinte native de 32 octets. Tout à zéro pour un départ neuf. Pour une sauvegarde normale isolée, génération et empreinte doivent toutes deux être non nulles. |
| 124–131 | Graine initiale du modèle |

Chaque ligne mesure 30 octets. Le temps invité sur 64 bits est suivi de la phase sur 8 bits (0 avant, 1 après), du rang global sur 32 bits, du type sur 8 bits, des deux paramètres A et B sur 32 bits chacun et d’une observation sur 64 bits. Au départ, le temps vaut zéro et les rangs contigus commencent à zéro. L’ordre est strict sur le triplet temps, phase et rang. La chronologie du fichier ne peut pas inverser deux admissions simultanées.

| Type | Action | A | B |
|---|---|---|---|
| 1 | Boutons résolus, relâchements compris | Masque complet sur 12 bits | 0 |
| 2 | Contact logique | X de 0 à 255 | Y de 0 à 191 |
| 3 / 4 | Lever / annuler | 0 | 0 |
| 5 | Décision | Cible non nulle | Choix sur 16 bits |
| 6 | Réglage de répétition synthétique | Période de 1 à 255 étapes | 0 |
| 7 / 8 / 9 | Horloge civile / aléa externe / échec de stockage | Requête séquentielle à partir de 1 | Secondes / valeur / 0 |
| 255 | Fin unique en phase après, son rang compte les admissions | 0 | 0 |

La fin est suivie du SHA-256 des octets précédents, utilisé pour détecter les altérations. Il n’authentifie pas l’auteur. La capacité choisie à la création ne dépasse pas 65 536 admissions, soit 1 966 274 octets avec en-tête, fin et contrôle. Un refus rend la capture incomplète et empêche sa publication. Le lecteur ne trie rien et refuse les autres valeurs de version, type, phase et remplissage.

## Contrôles indépendants

- La sonde part de la graine 70 019. Elle avance aux instants logiques et exige la première réponse d’aléa au temps 4. Le tirage interne est recalculé modulo 2³² par `1 664 525 × graine + 1 013 904 223 + réponse`. Avec la réponse 19, ses quatre bits hauts donnent cinq. Les quatre points initiaux et les deux répétitions de deux points aux temps 6 et 9 donnent un total de treize. Les observations fixées à la main regroupent score, période et boutons. Elles ne sont jamais fournies au modèle.
- Les deux journaux inversant annulation et changement de période réussissent chacun leur relecture. Leur comparaison s’arrête au rang 2. Une observation faussée diverge également à ce rang. Une réponse manquante échoue au rang 1. Signature étrangère, autre profil et autre version du moteur échouent avant création du modèle.
- Les [tests du format](../../crates/sky-core/src/replay/tests.rs) couvrent toutes les actions, un vecteur construit indépendamment avec Python `struct.pack`, chaque troncature et chaque altération d’un octet d’un journal de 254 octets. Ils rejettent aussi les en-têtes incompatibles et les lignes mal formées après recalcul du contrôle, une double fin, une réponse répétée, une phase inversée et le premier octet au-delà du maximum. Changer de génération native invalide l’identité.

## Reproduction et coût

Windows build 26200, Ryzen 7 5800X, Rust 1.100.1 MSVC. Les 52 tests des deux paquets passent en debug et release, dont sept tests dédiés. Clippy strict passe.

```powershell
cargo test --locked -p sky-core -p trace-probe
cargo test --locked --release -p sky-core -p trace-probe
cargo clippy --locked -p sky-core -p trace-probe --all-targets -- -D warnings
cargo build --locked --release -p trace-probe --bin replay-probe
1..5 | ForEach-Object { & target/release/replay-probe.exe }
```

Après une chauffe, neuf lots de 10 000 journaux par processus, ordre alterné. Médiane des cinq médianes par journal, sous charge variable du poste. L’enregistrement prend 452,74 ns avec allocation et clôture. La vérification hors ligne prend 542,96 ns avec précontrôle et recalcul des effets. Aucune entrée-sortie de disque.

La v1 qualifie une enveloppe et un modèle synthétique. Le consommateur vérifie les demandes réellement attendues, leurs échéances et ses propres limites de simulation. Le chargement isolé d’une sauvegarde réelle relève de REPLAY-002. L’identité complète d’une partie, les sources de hasard du jeu, le parcours J01 prolongé et les échanges entre PC et Android restent à qualifier. Aucun essai sur appareil dans cette série.
