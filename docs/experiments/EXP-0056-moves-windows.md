# EXP-0056 · Retrouver les fenêtres de Capacités

**VERIFIED, C2SP révision 0, lecture locale sous Windows x86-64, 27 décembre 2026.** Les fenêtres de l’écran A manquaient dans le menu Capacités en donjon. Les 42 états établis de cette série donnent désormais le panneau de capacités, sa description et, quatre fois, une liste d’actions au premier plan. La lecture reste indépendante de la mise en page Android.

## Origine et bornes

Au pas 3 588, le menu précédent utilise une liste et deux panneaux de texte que le [lecteur initial](EXP-0038-windows.md) reconnaît. Aux pas 3 638 et 3 687, les mêmes registres vidéo et le même groupe 14 accompagnent deux styles jusque-là refusés. Une seule fiche inconnue suffisait à rendre A indéterminé.

| Rôle | Type et style | Contenu en pixels | Cadre en pixels | Profondeur |
|---|---|---|---|---:|
| Description | `Dialogue` −1 | [16,128,224,32] | [8,120,240,48] | 25 |
| Capacités | `AdvancedText` −2 | [16,16,144,96] | [8,8,160,112] | 23 |
| Cinq actions | `ParentMenu` −1 | [176,16,64,72] | [168,8,80,88] | 21 |
| Six actions | `ParentMenu` −1 | [176,16,64,88] | [168,8,80,104] | 21 |

Le [lecteur](../../crates/sky-nds/src/world/windows.rs) limite les deux nouveaux styles à cette combinaison sur A. Les deux premières fenêtres sont indissociables. Une sélection mise en attente exige la liste d’actions active devant elle. Le premier choix de cette liste commence à y = 17 pour cinq actions et 18 pour six. Le pas est de 14 pixels. Les adresses de contenu, les profondeurs, les cartes de tuiles entières et l’absence de conflit restent obligatoires. La liste active d’actions suit les contrôles ordinaires, y compris les bornes de ligne et de page.

**DOCUMENTED.** Les symboles européens identifient la [routine de mise à jour](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9.yml#L8323-L8331). La [structure de 456 octets](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L593-L635) documente plusieurs usages de ce même type de fenêtre. Son [contexte de saisie](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/common/window.h#L263-L280) précise les compteurs. Ces descriptions ont guidé une implémentation indépendante.

**VERIFIED sur la série.** L’identité européenne `0x02030DDC` apparaît dans la fiche et dans son contexte. Le rappel en `+0x1A4` vaut `0x020404A4`, le second rappel est nul et les attributs en `+0x104` valent `0x00409823`. Le numéro de fenêtre en `+0x1A0` doit correspondre. L’état en `+0x1BC` vaut 3 pour le panneau actif et 7 sous une liste d’actions. Ces valeurs sont des conditions observées. Aucune routine invitée n’est appelée.

## Pages, ancre et curseur visible

Le contexte livre une entrée par page, sélection interne 0, première ligne relative 41 et pas de 14 pixels. Ces chiffres ne suivent pas le déplacement vertical. Aux pas 6 606, 6 638 et 6 670, la fiche donne les ancres [16,36], [16,52] et [16,68]. Aux pas 6 704, 6 746 et 6 775, elle donne [16,36], [16,52] et [16,36]. Les trois pages sont observées 14 fois chacune. Le lecteur publie `cursor` et `focus` et laisse `menu = None` pour ce panneau. Il n’invente ni nombre de capacités disponibles ni index sélectionné.

Le nombre de pages doit correspondre au total déclaré et l’index doit rester dans ses bornes. Le lecteur accepte de une à quatre pages, selon la [capacité de l’équipe](../../crates/sky-nds/src/world/dungeon/party.rs). Une quatrième ancre à y = 84 est prévue dans les limites des [quatre emplacements de capacités](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/headers/types/dungeon_mode/dungeon_mode.h#L400-L406). **INFERRED.** Cette dernière ancre et les effectifs autres que trois sont seulement bornés ou testés en synthétique.

Sur les 42 vues établies, le sprite de curseur de la fenêtre principale correspond à 33 ancres. Il est absent sur sept vues. Aux pas 6 696 et 6 761, la table est déjà revenue à y = 36 tandis que l’objet affiché reste à y = 68 puis 52 respectivement. Il rejoint l’ancre au pas suivant dans les deux cas. Trois des quatre listes d’actions ont aussi leur objet visible. Le curseur doit donc rester dans les pixels du plan courant. L’ancre seule ne donne pas sa position visible à chaque pas.

## Contrôle différentiel

Deux versions compilées du lecteur traitent les mêmes 209 observations à partir des registres, des descripteurs de fenêtres et des cartes des deux moteurs. Les comptes incluent les états cohérents sans fenêtre. Aucun texte n’est nécessaire à ce contrôle.

| Version | États A cohérents | Fenêtres A | Listes ordinaires | Ancres |
|---|---:|---:|---:|---:|
| Avant | 157 | 122 | 26 | 26 |
| Après | 199 | 210 | 30 | 72 |

Pour les 42 observations supplémentaires, les 14 080 cases des cartes concordent. Les 901 120 octets de caractères comparés entre mémoire de travail et mémoire vidéo sont identiques. Ce contrôle vérifie la provenance des tuiles. Il ne valide pas la transcription de texte, la séparation des plans ni la présentation physique.

Le pas 6 585 reste refusé. Les deux fiches annoncent leur présence, mais aucune des 328 cases de la carte n’est prête. Au pas 6 590 les 328 cases concordent. Au pas 3 754, trois fenêtres du menu précédent sont en transition, avec 0 des 290 cases en place. Le comportement de B reste inchangé. Son panneau de texte de style −1 ne relève pas de cette correction.

Les 525 témoins antérieurs redonnent les mêmes totaux de fenêtres, de listes et d’ancres. Ils rassemblent les 390 observations initiales, 48 du trajet aller et 87 du retour. Les [tests synthétiques](../../crates/sky-nds/src/world/windows/tests.rs) retirent tour à tour chacune des 328 cases, chaque composant, la cohérence du focus, des rappels, des pages et des profondeurs. Une incohérence sur A laisse B indépendant.

Les 23 tests autonomes du module passent en modes normal et optimisé, avec le formatage et Clippy strict. Les commandes de [reproduction d’EXP-0038](EXP-0038-windows.md#reproduction-publique) s’appliquent sans ressource de jeu.

---

## TLDR

- Les 42 vues établies de Capacités retrouvent leurs panneaux. Les deux formes du sous-menu sont couvertes.
- Le curseur affiché peut avoir une image de retard sur son ancre. Les pixels courants restent la référence.
- Le lecteur refuse les ouvertures incomplètes. Le rendu Android demande une vérification séparée.
