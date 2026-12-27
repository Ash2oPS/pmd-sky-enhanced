# EXP-0101 – Escaliers visibles en relief

**27 décembre 2026 · GFX-016 · J05 partiel.** Vérification du sens et du raccord des marches sur le support européen fourni. Rendu hors écran sous Windows, sans modifier la simulation. Les captures privées et les outils locaux sont sous `target/evidence/relief-lab`.

## Distinguer une marche visible

Le [relevé des sorties](EXP-0092-stairs.md) décrit le changement d’étage. Pour le dessin, le lecteur part du motif public de la case. Les [indices documentés](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L994-L1014) et les neuf caractères vérifiés sur les vues européennes donnent les accessoires **27 en descente** et **28 en montée** en décimal. Les deux sens peuvent se retrouver sur un même thème. Le numéro de donjon seul ne suffit pas.

Une case invisible, une variante inconnue ou un seul caractère divergent empêchent la construction. Le masque de visée ou un manque de place dans le lot conserve la case peinte sans interrompre le relief environnant. Le lecteur ne retire aucun indicateur de masquage pour déduire une sortie. Les escaliers secrets restent sans qualification.

Chaque volée ajoute 21 faces dans le lot de terrain, soit 1 008 octets. Cinq marches, leurs contremarches et leurs côtés utilisent la palette et les texels de la case courante. Le bord d’une volée descendante passe de 1/16 de pixel sous la lèvre du sol pour fermer les joints. La découpe ne concerne que les 22 × 22 pixels intérieurs. Les pieds et l’ombre suivent la même hauteur interpolée. La géométrie est reconstruite après le terrain mis en cache et retirée dès que l’escalier cesse d’être public.

## Contrôles sur PC

- **Échantillon privé.** Le contrôle des descripteurs sur 993 observations modulaires retrouve 59 montées et 37 descentes découvertes dans le champ. Les sept sorties masquées dans le champ ne déclenchent aucune volée. Fichiers locaux sous `arena-lab/stair-traces` et `forest-atlas/stairs`.
- **Rendu.** Dans les deux séries de relectures `dungeon-review` et `dungeon-lit`, les 94 publications avec marches comptent 66 montées et 28 descentes. Les raccords ont été examinés avec occupation de la case, ombre, fenêtre et case libre. Les 182 phases à 1 280 × 720 ne laissent aucun trou. L’essai inclut les images fractionnaires. Ce décompte est distinct du relevé de descripteurs.
- **Premier écart.** Une phase de la publication 500977 cachait douze pixels d’un personnage derrière une contremarche. L’élargissement du test de profondeur au contact des pieds élimine cette perte sur les cinq phases du cas. Les autres recouvrements observés viennent du terrain ou du feuillage. Aucun corps ne disparaît.
- **Reproduction publique.** `cargo test --locked --release -p sky-relief -p sky-nds` vérifie les deux signes des hauteurs, la fermeture des flancs, le refus sur case masquée, les limites et le retour au sol ordinaire. Les shaders utilisent OpenGL ES 3. Le rendu Android en partie, les transitions réelles vers les étages suivants et la cadence soutenue sur Thor restent à vérifier.

---

## TLDR

- L’escalier public monte ou descend dans le sens du motif dessiné par le jeu.
- Une sortie cachée reste cachée. Une case ambiguë garde son dessin natif.
- Les contrôles portent sur les relectures et le dessin PC. Ils ne valident pas une partie complète sur Thor.
