# EXP-0016 · Reconfigurer sans changement partiel

**VERIFIED · Windows et Thor ARM64, 27 décembre 2026.** Les six tests du module de réglages passent sur les deux cibles. Ils vérifient les politiques d’activation en mémoire. Aucun effet de jeu ou écran de réglage n’est nécessaire au test.

## Hypothèse et protocole

Un registre typé, une validation à froid et une publication en une seule affectation doivent empêcher toute combinaison partiellement appliquée. [Implémentation](../../crates/sky-core/src/config.rs), [tests](../../crates/sky-core/src/config/tests.rs), [document v1](../examples/custom.json).

```powershell
cargo test --locked -p sky-core --lib config::
cargo test --release --locked -p sky-core --lib config::
cargo xtask flags
./tools/android/probes.ps1 -Serial $serial -Mode Test
```

| Entrée et résultat attendu | Observation |
|---|---|
| Activer toutes les dépendances d’une option puis la désactiver | Les 53 identifiants sont uniques, réversibles sur un contexte libre et stables après export puis lecture. Aucun cycle. |
| Explorer tous les couples ordonnés | 2 809 couples, diagonale incluse. Acceptation suivie d’une relecture identique ou refus explicite pour doublon, conflit ou dépendance. Le test ne prouve pas les combinaisons à trois options et plus. |
| Charger un document ambigu | Champs inconnus, double champ, version future, option inconnue, préréglage modifié, limite dépassée, vitesse supérieure au plafond ou vibration à 101 % refusés. |
| Changer une règle avec un slot lié ou installer un outil privé côté joueur | Refus dans les deux sens pour les règles, configuration antérieure préservée. Aucun accès au stockage. |
| Demander ×8 puis désactiver l’aide sans vider la dette | Après 1 seconde à ×1 puis 1 seconde à ×8, la dette correspond à 9 secondes nominales. À la publication du profil Vanilla la vitesse demandée revient à ×1. Les pas déjà dus conservent leur valeur. |
| Déclencher le rechargement trop tôt | Le candidat entier reste en attente côté appelant. Aucune autre option du lot n’a changé. |

**Décision.** Garder les chaînes uniquement à la frontière des documents. L’identifiant numérique interne ne doit pas survivre au processus. Une vue immuable préparée à l’avance suffit au prototype. L’écriture réelle d’un profil, la transition avec vidéo ou audio en vol et le coût comparatif sur une scène chargée restent à tester. À ce stade un seul propriétaire peut modifier la configuration.
