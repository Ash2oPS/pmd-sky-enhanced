# Glossaire de reprise

| Terme | Sens dans ce projet |
|---|---|
| Hôte et invité | L’hôte est Windows ou Android. L’invité est la machine DS que le moteur doit représenter. |
| ARM9, ARM7, ARM64 | Les deux premiers sont les processeurs invités. ARM64 est l’architecture native de la Thor. |
| C2SP | Code de la version européenne étudiée. La révision et l’empreinte complètent l’identification. |
| CP15 et VCOUNT | Le premier donne accès à des registres de contrôle ARM9. Le second permet de connaître la ligne vidéo courante. |
| Bus et E/S | Ensemble des accès ordonnés à la mémoire et aux périphériques, y compris les effets de lecture et d’écriture. |
| Overlay | Module chargé à une adresse parfois réutilisée par un autre module. Une adresse seule n’identifie donc pas le code. |
| Bloc, interprétation, IR | Une suite d’instructions peut être exécutée pas à pas ou convertie en code compilé. Une représentation intermédiaire décrit les opérations à traiter. |
| FFI, ABI, JNI | Appels entre langages, contrat binaire qui régit ces appels et interface particulière de la machine virtuelle Java. |
| VFS | Vue logique de fichiers résultant de la base et des couches admises dans un ordre défini. |
| SSB, STR | Formats rencontrés pour les scripts et les textes. Les tables valides ne garantissent pas le bon déroulement des scènes. |
| Slot, génération et profil | Un emplacement de partie, une version publiée de cet emplacement et le contexte qui rend la partie compatible. |
| RNG et rejeu | Générateur pseudo-aléatoire et reproduction d’un parcours à partir de la même origine et d’entrées horodatées. |
| Cadence et latence | Fréquence des présentations et délai entre une action et sa réponse observable. L’une ne suffit pas à déduire l’autre. |
| P95, P99 et P99,9 | Durées sous lesquelles se trouvent respectivement 95 %, 99 % et 99,9 % des observations, selon le calcul du banc. |
| RSS et PSS | Mémoire résidente d’un processus et estimation répartissant les pages partagées entre utilisateurs. Ne pas les additionner. |
| APK et ADB | Paquet Android installable et outil de liaison à un appareil de test autorisé. |
| ADR et EXP | Décision d’architecture datée et compte rendu d’une expérience reproductible. Voir les [degrés de preuve](research/REFERENCES.md). |
