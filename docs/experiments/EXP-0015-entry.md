# EXP-0015 · Franchir la première attente du vrai programme européen

**VERIFIED · Windows x64, C2SP révision 0, 27 décembre 2026.** La [sonde](../../experiments/entry-probe/src/main.rs) lit et interprète les instructions de la fenêtre d’entrée ARM9 fournie localement. Elle arrive jusqu’à une lecture CP15, sans l’exécuter. Cette preuve ne couvre ni le démarrage complet ni un menu.

## Hypothèse testée

Une petite boucle CPU peut rester bloquée si la vidéo est réduite à des présentations à 60 Hz. Il faut distinguer avancement de la machine, valeur du compteur de ligne vidéo et fréquence de dessin. Vérifier la toute première dépendance sur le code européen au lieu de choisir le calendrier sur un exemple inventé.

**DOCUMENTED.** [GBATEK, VCOUNT](https://problemkaputt.de/gbatek.htm#dsvideostuff) décrit les lignes 0 à 262 et l’écriture possible du compteur. Le registre IME contrôle l’autorisation globale des interruptions. Le [manuel ARM946E-S](https://documentation-service.arm.com/static/5e8e3ee588295d1e18d3aa82#page=24) décrit le coprocesseur de contrôle. [LLVM objdump](https://llvm.org/docs/CommandGuide/llvm-objdump.html) sert ici de seconde lecture du décodage, sans reprendre de routine d’un autre jeu ou port.

## Protocole reproductible

1. Sur le PC, suivre [l’inventaire](EXP-0001-cartridge.md). Garder chemin et empreinte en privé. Compiler `cargo build --locked --release -p entry-probe`. Appeler `./target/release/entry-probe.exe "$image" "$sha256"` sous PowerShell. Le programme exige le SHA-256 vérifié séparément, la révision 0, le code C2SP, le marqueur et la cohérence structurelle des tables européennes. Une empreinte tout à zéro a été refusée.
2. Examiner en mémoire 4 096 octets à partir de l’entrée déclarée, dans les limites du programme. Une entrée non alignée, en dehors de la plage ou qui précède le premier décalage accepté est refusée. Aucun transfert sur l’appareil, aucun fichier extrait ou journal de code. Lors du recoupement initial, le désassembleur du NDK a lu sur son entrée standard un petit objet ELF ARM construit en mémoire à l’adresse d’entrée. Son décodage de l’attente, de la cible d’appel et de la première opération système concorde avec le [modèle Rust](../../experiments/entry-probe/src/machine.rs).
3. Interpréter sans génération native, mémoire hôte accessible à l’invité ni effet système. Seuls le déplacement immédiat avec rotation, la comparaison utile à Z, les branches directes et avec retour et deux formes d’accès mémoire sont couverts. Les lectures de registres inconnus, adresses absentes, conditions non prises en charge et sorties de la fenêtre interrompent le parcours. La première lecture CP15 est un arrêt explicite avant effet. Limite de 12 000 instructions par cas.
4. Injecter une ligne fixe nulle, puis une ligne fixe non nulle. Balayer les 263 positions initiales en maintenant chaque ligne durant 1, 3 ou 11 lectures. Si la position initiale vaut L et la durée H, attendre `1 + ((263 - L) mod 263) × H` lectures. La lecture initiale appartient déjà à la ligne L. Une lecture supplémentaire coûte trois instructions dans cette boucle. Contrôler aussi les effets IME, l’adresse de retour, l’adresse d’arrêt et la catégorie d’accès système.
5. Les quatre tests de `cargo test --locked -p entry-probe` utilisent exclusivement du code synthétique. Le témoin attend la ligne 7 et emploie d’autres registres et conditions. Sa réponse à une ligne nulle fixe doit atteindre le plafond. La version Android de ces tests n’embarque aucune donnée du jeu.

## Résultat

| Maintien H | Départs | Instructions minimum / maximum | Instructions cumulées |
|---:|---:|---:|---:|
| 1 | 263 | 6 / 792 | 104 937 |
| 3 | 263 | 6 / 2 364 | 311 655 |
| 11 | 263 | 6 / 8 652 | 1 138 527 |

Sur les 789 essais, la première écriture IME désactive les interruptions. Le compteur VCOUNT est attendu à zéro. L’arrêt est toujours une lecture CP15 de c1 à 0x02000AB0, retour prévu à 0x02000818. Une ligne figée à 1 déclenche le plafond. Une ligne figée à 0 passe cette attente sans prouver qu’une trame a avancé. Le SHA-256 physique est identique après ces essais.

**Décision.** Intercaler des événements de bus et de balayage dans l’exécution des blocs. Aucune attente active ne doit dépendre d’un rafraîchissement Android ou d’un affichage attaché. Ne jamais rendre artificiellement zéro pour sortir d’une boucle.

**UNKNOWN.** Campagne sans modèle de durée d’instruction, CP15, configuration des mémoires locales, démarrage de l’ARM7 ou réponse du BIOS. Le nombre d’instructions observé dépend de la stimulation et ne prédit pas le temps de démarrage. La prochaine expérience doit expliciter l’état initial attendu de CP15, vérifier sa première configuration et confronter une trace ordonnée à une seconde source. Voir [les interruptions synthétiques](EXP-0011-boundaries.md) et [l’horloge nominale](EXP-0005-time.md).
