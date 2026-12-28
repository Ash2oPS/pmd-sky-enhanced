# Mémoire invitée, bus et validité du code

[MEM-006](../experiments/M02-transfers.md) contrôle chaque mot prêt, le retrait de commande et la fin du DMA. Un défaut de transfert préserve le préfixe réussi sans l’annoncer comme un transfert terminé.

En [mode de référence](../experiments/M01-registers.md), les ports sont observés au cycle de bus d’émission. Le lecteur garde le regroupement par 32 cycles au maximum. Le premier compteur ignore la sélection de cascade. La vérification contrôle aussi les [fenêtres locales ARM9](../experiments/M01-control.md) avant et après le transfert de contrôle.

**Proposition.** Le bus traduit une adresse invitée selon le processeur, le type d’accès et la configuration active. La simulation possède les mémoires physiques. Les lecteurs, les périphériques et les blocs générés n’obtiennent aucun pointeur durable dans ces mémoires.

**M01.** Le [catalogue et les tests du bus](../experiments/M01-memory.md) distinguent les destinations alternatives des modules et les miroirs d’une page physique. La vue stricte est réservée aux tests. Les [écritures simultanées](../experiments/M01-timing.md) sur deux miroirs du même mot exigent un arbitrage.

## Pourquoi l’adresse seule échoue

**VERIFIED · observation locale.** [EXP-0001](../experiments/EXP-0001-cartridge.md) relève 36 entrées de modules pour six adresses de base. Les modules 11, 29 et 34 partagent la même base. Dix-sept autres en partagent une deuxième. Les quatre entrées de 32 octets nuls existent réellement. Le fait de pouvoir les ignorer pour une image ne justifie pas de les réserver définitivement.

**VERIFIED · inspection publique.** Le [plan de liaison ARM9](https://github.com/pret/pmd-sky/blob/0952645cc9ef21b19945f9c1fd36499704dabd81/main.lsf#L511-L527) indique une destination DTCM à `0x027E0000`. Les [coordonnées ARM7](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm7.yml#L12-L30) emploient la même valeur pour une de leurs vues. La [fiche ITCM européenne](https://github.com/UsernameFodder/pmdsky-debug/blob/bc253325e1803e543df1049ff6c0f08d24cc901e/symbols/arm9/itcm.yml#L9-L22) distingue l’origine `0x020B3CC0` de la destination `0x01FF8000`. Les mémoires locales d’instructions et de données de l’ARM9 sont appelées ITCM et DTCM. **INFERRED.** Deux nombres identiques ne prouvent pas que les mêmes octets sont visibles. Deux adresses distinctes peuvent aussi désigner une même zone physique. La configuration active doit trancher.

**VERIFIED · test synthétique.** [EXP-0002](../experiments/EXP-0002-execution.md) protège une entrée à l’aide du mode, du module et d’une génération de chargement. Les deux blocs ARM partagent leur première instruction. Le [résolveur](../../experiments/exec-probe/src/dispatch.rs) compare l’intégralité du bloc avant de le sélectionner. Les seize mots de sa mémoire de test ne constituent ni un bus, ni un modèle des accès désalignés de la DS.

**VERIFIED · ordre des accès.** [EXP-0011](../experiments/EXP-0011-boundaries.md) injecte un rechargement pendant une écriture de deux unités. Selon la convention du test, l’écriture engagée se termine sous l’ancienne génération et l’instruction suivante utilise la nouvelle. La date d’observation d’un second acteur détermine la valeur qu’il voit. Ces essais n’établissent pas les délais physiques de visibilité sur DS.

## Représentation envisagée

| Objet proposé | Sens et durée |
|---|---|
| `FileRange` | Position et longueur dans la source locale validée en lecture seule. La source et ses limites viennent de l’[inventaire](RESOURCES.md). |
| `GuestAddr` | Entier de 32 bits. Une addition de processeur peut revenir à zéro lorsque sa sémantique le prévoit. Un calcul de plage du chargeur doit au contraire refuser tout débordement. |
| `Access` | Initiateur ARM7, ARM9 ou périphérique, opération, largeur, adresse, état de privilège et instant simulé. Distinguer recherche d’instruction, lecture de données, écriture et observation sans effet. |
| `Mapping` | Configuration de la vue du demandeur, traduction et droits. Les changements de répartition de mémoire partagée, de banques vidéo ou de mémoire locale modifient sa génération. |
| `BackingRange` | Identifiant du stockage physique et intervalle semi-ouvert `[début, fin[`. Une même zone physique n’a qu’un propriétaire. Les miroirs pointent vers elle. |
| `CodeDependency` | Vue, segment chargé, génération et plages physiques dont dépend l’exécution. Inclure les constantes incorporées par le générateur et les cibles liées directement. |

### Mémoire à représenter

**DOCUMENTED · DS en mode NTR, [GBATEK, cartes mémoire](https://problemkaputt.de/gbatek.htm#dsmemorymaps), consulté le 27 décembre 2026.** Les capacités ci-dessous constituent une base de calcul pour les zones retenues. Les fenêtres virtuelles et les miroirs ne s’ajoutent pas aux capacités physiques.

| Stockage | Capacité de référence | Contrainte de conception |
|---|---:|---|
| Mémoire principale | 4 096 Kio | Une allocation commune, visibilité et délais selon le demandeur. |
| Mémoire de travail partagée | 32 Kio | Répartition configurable. Tester les vues de chaque processeur à chaque changement. |
| Mémoire de travail de l’ARM7 | 64 Kio | Séparer la zone privée et les miroirs de la mémoire partagée. |
| ITCM et DTCM de l’ARM9 | 32 et 16 Kio | Distinguer contenu, cartographie et moment où une copie devient exécutable. |
| Mémoire vidéo | 656 Kio | Plusieurs banques réaffectables. Les vues des moteurs graphiques ne sont pas des copies physiques indépendantes. |
| Palettes et attributs de sprites | 2 et 2 Kio | Valider chaque largeur d’accès et marquer uniquement les plages modifiées. |

**INFERRED.** Ces seuls stockages totalisent **4 900 Kio**, soit 5 017 600 octets. Ce chiffre ne représente pas la mémoire totale du processus. Budgéter séparément les périphériques et registres, les files d’événements, la mémoire persistante, les caches de code et de ressources, les copies de présentation, le pilote graphique et les outils de diagnostic. La cartouche se lit par un service dédié. Sa taille ne justifie pas une copie permanente en mémoire vive.

## Résolution d’un accès

```mermaid
flowchart TD
    Request[Accès et instant invité] --> View[Vue du demandeur]
    View --> Check[Largeur, alignement, permissions et bornes]
    Check -->|Mémoire simple| Ram[Stockage physique canonique]
    Check -->|Périphérique| IO[Service avec effets et délais]
    Check -->|Cas non défini par le moteur| Fault[Diagnostic explicite]
    Ram -->|Écriture| Dirty[Suivi des plages modifiées]
    IO -->|Changement de vue ou transfert| Dirty
    Dirty --> Dependencies[Invalider les dépendances concernées]
    Ram --> Result[Valeur et temps consommé]
    IO --> Result
    Dependencies --> Result
```

- **Bornes.** Élargir les entiers avant de calculer la fin exclusive, même pour le dernier octet `0xFFFFFFFF`. Vérifier la longueur contre la région puis contre le stockage, avant toute conversion en indice hôte. Un accès qui traverse une frontière exige une règle documentée pour le demandeur. Ne pas le transformer silencieusement en plusieurs accès de largeur différente.
- **Sémantique.** Lire et écrire les mots avec un ordre des octets explicite. Pour le profil introduit, vérifier le petit-boutiste. Les [accès non alignés](https://problemkaputt.de/gbatek.htm#armcpumemoryalignments) dépendent du processeur, de l’opération et de sa configuration. Le refus uniforme de l’expérience reste une règle de laboratoire.
- **Effets.** Un registre de périphérique peut consommer une valeur à la lecture. Ne jamais le lire deux fois pour afficher une trace. Préférer une copie de la valeur déjà observée. Sans lecture de diagnostic définie, répondre indisponible. Une opération de transfert direct en mémoire, dite DMA, utilise les règles du demandeur concerné.
- **Temps.** Retourner aussi le délai de l’accès et les effets devenus exigibles. Distinguer une exception invitée prise en charge d’une limite du modèle. La [temporisation](https://problemkaputt.de/gbatek.htm#dsmemorytimings) et la visibilité entre caches restent à confronter à des observations indépendantes. Une zone inconnue ne répond pas systématiquement zéro.
- **Voie rapide.** Seulement après preuve et mesure, autoriser l’emprunt borné d’une plage de mémoire ordinaire pendant une opération. Exclure les registres, les zones dont la vue peut changer et les écritures échappant au suivi. Conserver un chemin contrôlé pour les comparaisons.

## Charger, modifier, retirer

Un module superposable, ou overlay, occupe une zone réutilisable. Plusieurs modules peuvent être présents simultanément dans des zones distinctes. Un tableau indexé uniquement par adresse de base manquerait les recouvrements partiels.

1. **Préparer.** Vérifier l’identité du profil, l’identifiant du fichier, les longueurs stockée, initialisée et réservée, la destination, les éventuels constructeurs, la taille après décompression et les recouvrements. Refuser avant allocation un volume non représentable ou supérieur au budget. La mise à zéro d’une zone non initialisée doit suivre le contrat du chargeur.
2. **Distinguer préparation et mutation.** Une validation ratée d’un profil candidat ne touche pas la session courante. Une fois la modification réelle de la mémoire commencée, retirer les anciennes entrées concernées, y compris si le transfert échoue. Un échec ne ressuscite aucun bloc précédent.
3. **Suivre le contenu réellement visible.** Toute écriture de processeur, copie, DMA, remise à zéro ou changement de vue invalide les hypothèses correspondantes. Suivre les dépendances par stockage physique pour couvrir aussi les miroirs. Une invalidation du code hôte ne détermine pas à elle seule ce que voit le cache d’instructions invité.
4. **Publier.** Installer les entrées qualifiées uniquement après vérification des plages nécessaires dans la vue exécutable active. Un appel vers une plage partiellement écrite ou de provenance incertaine retourne au [résolveur d’exécution](GAME_EXECUTION.md). Un changement du prochain octet à exécuter impose une sortie du bloc en cours.
5. **Retirer.** Toute entrée conservée par un rappel différé porte les générations attendues. Un rechargement identique crée une nouvelle génération. Interdire le retour silencieux d’un compteur à zéro. En cas d’épuisement, fermer la session ou renouveler son identité après avoir purgé toutes les références.

**HYPOTHESIS.** Tester d’abord une génération globale invalidant tout code concerné par une modification potentielle. Comparer ensuite des générations par page physique et une liste inverse des dépendances des blocs. Une unité de 4 Kio choisie pour l’essai sur les seuls 4 Mio principaux donnerait 1 024 compteurs de 64 bits, soit 8 Kio hors index. Cette granularité logicielle n’impose aucune taille de page à Android. Mesurer les faux retraits, la reconstruction des tables, le coût d’une écriture et la taille de l’index avant de retenir la version plus complexe.

## Propriété et pression mémoire

- Un seul propriétaire modifie la mémoire de simulation. Une tâche de décodage emprunte une source immuable ou travaille sur une copie bornée. Aucun verrou graphique ne protège un état de processeur.
- Le rendu reçoit des vues immuables ou des changements ordonnés. Il ne maintient pas un emprunt vers la RAM pendant l’attente du GPU. Le service de [sauvegarde](SAVES.md) reçoit une image cohérente au point de publication prévu.
- Construire les tableaux de mémoire de taille connue lors de l’ouverture. Réutiliser les buffers du chemin fréquent. Définir un plafond en octets pour chaque cache et comptabiliser aussi les versions encore référencées. Libérer d’abord les éléments reconstructibles et non utilisés sous pression. Ne jamais évincer la RAM active ou une sauvegarde en cours.
- Relever au chargement, en régime stable et après une série de transitions les allocations, les copies, le pic de mémoire et les objets qui restent vivants. Comparer même scène et même profil après stabilisation. Une tendance de croissance inexpliquée ou une écriture hors limites bloque l’optimisation.

## Cas de vérification avant activation

| Test synthétique à ajouter | Résultat requis |
|---|---|
| Premier et dernier octet d’une banque, plage finissant à 2³², dépassement d’un octet, accès désaligné | Aucun indice hôte invalide. Chaque réponse suit la règle explicite du profil. |
| Deux vues du même stockage, deux stockages à la même adresse, répartition de la mémoire partagée | Les miroirs partagent les écritures. Les zones distinctes restent isolées. Les changements de vue périment les entrées anciennes. |
| Étendre le rechargement de deux modules à préfixe commun à l’échec partiel et au chevauchement en fin de bloc | Aucun appel obsolète, même avec le même identifiant et la même adresse. |
| DMA modifiant la seconde page d’un bloc ou une constante incorporée | Dépendance retirée avant réemploi. Même valeur et même instant sur le chemin précis et le chemin optimisé. |
| Registre consommé à la lecture, observation activée puis désactivée | Même nombre d’accès, mêmes événements et même état final. |
| Alternance répétée de profils et de scènes avec pression mémoire | Respect des plafonds et restitution des éléments libérables, sans corruption des données actives. |

---

## TLDR

- Une adresse peut désigner des contenus différents selon le processeur et le module chargé.
- Le bus proposé vérifie chaque vue et invalide le code qui dépend d’octets modifiés.
- Les essais couvrent un emplacement synthétique et l’ordre des écritures. Il reste à éprouver les miroirs, les transferts matériels et les accès avec effets de bord.
