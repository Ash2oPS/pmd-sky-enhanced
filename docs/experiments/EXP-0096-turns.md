# EXP-0096 · Escalier et virage en fin de marche

La suite du [passage sur escalier](EXP-0092-stairs.md) expose cinq pas supplémentaires. Sur ces cinq pas, le plan affiché sur B n’a changé sur aucun des 28 672 octets de la carte. La carte en attente correspond exactement à la prochaine mise à jour, à un ou deux pas. Sur les 245 760 pixels de B, 49 ont changé. Ils appartiennent tous aux PV d’un équipier et coïncident déjà avec le pas suivant.

Le [lecteur](../../crates/sky-nds/src/world/secondary/party.rs) vérifie séparément le soin pendant la traversée, le départ du chef en deux phases et le virage avec un seul échange de marqueurs. Le témoin du départ expire dès la seconde phase. Une incohérence d’étage, de texte, d’entité, de curseur ou d’empreinte sur la carte invalide le transfert. Le lecteur ne dessine jamais le plan suivant par anticipation.

Les [tests](../../crates/sky-nds/src/world/secondary/party/tests/stairs.rs) incluent des perturbations d’un octet. Sur PC, les 25 relevés de jeu sont acceptés, dont cinq grâce au témoin. Les 20 relevés de changement d’étage refusent tous les fiches. Les 138 autres relevés précédents passent également. Sur le trajet complet de 4 400 pas, la disposition B avec carte et quatre fiches tient sur les 3 370 pas de jeu des deux étages. Trois images de la reprise du décor A restent à traiter séparément.

---

## TLDR

- Le panneau d’équipe garde sa place pendant le virage et le soin observés sur un escalier.
- Les contrôles portent sur le trajet PC. Le changement d’étage conserve ses vues propres.
