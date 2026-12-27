# EXP-0032 · De la cartouche européenne à la Guilde

**VERIFIED, 27 décembre 2026.** La [machine Rust](../../crates/sky-nds/src/machine.rs) a exécuté un parcours privé de 78 088 étapes, des deux points d’entrée au premier donjon puis à une sauvegarde normale au début du chapitre suivant. Même parcours avec le même fichier local en ligne de commande sur Windows x64 et sur la Thor ARM64. L’application Android a été essayée séparément en situation réelle. Ces deux campagnes ne constituent pas une partie complète jouée à la manette.

## Ce que le moteur exécute

Le [chargeur](../../crates/sky-nds/src/boot.rs) vérifie avant exécution l’empreinte saisie séparément, la taille et la structure, les limites des programmes ARM9 et ARM7 et le catalogue des 36 entrées ARM9, dont quatre vides. Les contenus restent locaux et les chargements ultérieurs sont effectués par le programme. La présence d’une entrée ne certifie pas du code. Un titre, un nom de fichier ou un code de région ne remplace jamais l’empreinte de confiance.

[Comparaison du contexte initial](EXP-0029-trace.md). Le démarrage direct de la machine est une **hypothèse explicite**. Le modèle prend c1 à `0x52078` et les piles du profil de démarrage direct étudié. Il installe en RAM le passage de relais décrit par [GBATEK](https://mgba-emu.github.io/gbatek/) et des [réglages français synthétiques](EXP-0024-spi.md). Le [témoin initial](EXP-0015-entry.md) reste strict. Nous ne possédons pas de mesure sur la console NTR d’origine avant la première instruction.

Les deux cœurs utilisent notre [traduction dynamique en opérations spécialisées](EXP-0025-recomp.md) et notre [interpréteur](EXP-0022-cpu.md) pour les cas restants. Aucun cœur DS externe, réassemblage du jeu dans le paquet, BIOS externe, compilation de code hôte à la volée ou reconstruction statique intégrale. Le bus commun avance par tranches de 32 périodes au plus, deux unités de calcul ARM9 pour une ARM7. Les [tests du bus](EXP-0030-bus.md) identifient les limites du modèle. La gestion des services système reste partielle.

Le chemin visible comprend les [plans vidéo](EXP-0023-video.md), le [rendu des polygones](EXP-0027-geometry.md) et les [commandes géométriques](EXP-0028-gx.md). Le passage en 3D est nécessaire aux cadres et aux informations de jeu. Le [mixeur](EXP-0026-sound.md) traite les canaux commandés par le programme. L’horloge est indépendante du nombre d’écrans. Une étape dure 560 190 périodes à 33 513 982 Hz.

## Protocole reproductible

```powershell
cargo test --locked --release -p sky-nds
cargo build --locked --release -p sky-nds --bin sky-run
$env:SKY_VERIFY = '60'
$env:SKY_PERIOD = '5000'
$env:SKY_INPUT = (55..887 | Where-Object { ($_ - 55) % 52 -eq 0 } | ForEach-Object { "$_,$($_+4),1" }) -join ' '
$env:SKY_SHOTS = '608 836 1024 1180'
./target/release/sky-run.exe $image $sha256 1250
```

Fournir le chemin privé et la valeur SHA-256 indépendante. Images de diagnostic et comptes sous `target/evidence`. La [sonde](../../crates/sky-nds/src/bin/sky-run.rs) accepte des intervalles inclusifs `début,fin,masque` ou `début,fin,masque,x,y`. Bits 0 à 11 dans l’ordre A, B, Select, Start, droite, gauche, haut, bas, R, L, X, Y. Un fichier texte local `SKY_REPLAY` remplace la liste. `SKY_SLOT` sélectionne un slot de test local, distinct du téléphone. Un nom neuf est nécessaire pour une nouvelle partie. `SKY_RECOMPILE=0` sélectionne le témoin interprété. Laisser `SKY_VIDEO` à 1 pour inclure le coût intégral. À 0, seules les captures nécessaires à la machine, aux points de vérification et aux sorties demandées sont conservées.

Le parcours long est un jeu d’entrées privé, 1 937 intervalles. Répondre aux questions en français, maintenir le stylet sur la zone demandée, choisir les partenaires et les noms, avancer les dialogues, parcourir les quatre étages et le combat de la Grotte Littorale, rejoindre la Guilde, accepter la sauvegarde et attendre sa confirmation. Repartir avec une machine neuve sur le même slot. Aucune injection de progression ou de scène. Les positions exactes et les données de capture restent hors Git. Sans les entrées privées, les métriques du trajet long sont historiques, le protocole synthétique reste exécutable seul.

## Observations

| Hôte, release | Temps total | Médiane par étape | P95 | P99 | Max. | Plus de 16,667 ms |
|---|---:|---:|---:|---:|---:|---:|
| Ryzen 7 7745HX, traduction | 320,733 s | 3,692 ms | 7,492 ms | 11,654 ms | 53,020 ms | 232 |
| Même PC, interprétation | 382,864 s | 4,088 ms | 9,209 ms | 13,611 ms | 105,693 ms | 363 |
| Thor Base, traduction | 309,567 s | 3,838 ms | 5,423 ms | 7,258 ms | 20,583 ms | 3 |

Une exécution par ligne, machine partagée et cœurs sans affinité imposée. L’application a également été ouverte pendant la fin du premier essai Android. Durées par étape du moteur avec surveillance de la sauvegarde, sans le hachage des résultats, l’écran physique ou le haut-parleur. Les durées cumulées incluent l’instrumentation. Les écarts ne constituent pas une preuve de gain statistique ni une mesure d’autonomie.

- Les trois passages reproduisent les quatre empreintes agrégées. 1 301 couples d’images complètes et états des cœurs espacés de 60 étapes, 42 770 423 paires audio et image EEPROM finale. Les états incluent registres, interruptions, compteurs, cycles et lectures de cartouche. La RAM entière ne fait pas partie de cette preuve.
- 9 828 434 323 instructions ARM9 et 1 074 330 735 ARM7. Respectivement 9 512 569 955 et 967 747 843 opérations spécialisées, le reste emprunte notre décodeur ordinaire. Le cache retenu après six essais courts a deux voies, 16 384 entrées ARM9 et 8 192 ARM7. La différence de taille n’est pas un optimum démontré.
- Les deux redémarrages de 3 050 étapes retrouvent la première génération, le lendemain à la Guilde et 50 comparaisons concordantes. Voir [sauvegardes et isolation](EXP-0033-saves.md).
- Sur l’APK initial, la première session a livré 10 200 étapes en 170,494 s sur les fenêtres complètes du journal, soit 59,826 étapes/s. Les canevas ont accepté 9 884 et 10 163 images, soit 57,97 et 59,61 soumissions/s. Les deux surfaces ont repris après la veille. Le joueur a confirmé que le jeu fonctionnait. Le PSS ponctuel au retour était de 251 800 Kio. Les soumissions ne mesurent pas la cadence physique.

## Limites

Ces tests départagent des implémentations qui partagent le bus et les périphériques. Ils ne prouvent ni l’exactitude temporelle du matériel, ni les autres langues, les ROM modifiées, la campagne entière, le réseau, le microphone, la perception audio ou l’endurance. Le temps simulé peut ralentir sous charge. L’accès à un service non géré peut arrêter le moteur. Il reste à comparer des références indépendantes en situation réelle.

---

## TLDR

- Le premier donjon et la reprise passent avec notre moteur Rust sur PC et Thor.
- L’application fonctionne en double écran. Une campagne complète, le rendement prolongé et les modes enrichis demandent d’autres validations.
