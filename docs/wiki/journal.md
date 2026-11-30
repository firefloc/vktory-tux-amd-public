# Journal du projet

## 2026-11-30

- **Création.** Dépôt local `vktory-tux-amd` issu de `530037a`, sur la base amont `1867bc2`. Le wiki est le point d’entrée obligatoire dans [les consignes agents](../../AGENTS.md).
- **Priorité.** Réduire les attentes de compilation déjà observées en jeu et mesurer le coût du préchauffage au démarrage. [Précompilation](precompilation.md)
- **Décision.** Conserver 3 threads d’enregistrement Vulkan pour le moment. Les deux fenêtres à 4 threads ne montrent pas un gain répétable au p99. [Benchmark](port-whiplash.md)
- **Décision.** Garder les correctifs D3D12 de BVH et de formats HDR comme référence. Le scénario Vulkan testé justifie uniquement un test de fraîcheur des textures. [Port Whiplash](port-whiplash.md)
- **Incidents.** Attente de libération des remaps et crash `SEGV_ACCERR` observés sur deux diagnostics distincts. [Remappages](remappages.md) · [Stabilité](stabilite.md)
- **Observé hors arbre.** Runtime cousin RAZDA4A XEN `d0bbec9` sous Proton Experimental 11.0-100 : sans `dxgi` de DXVK, Wine charge `wined3d` puis l’ancien `libvkd3d-1` et le titre meurt en 2 s ; la bibliothèque de pipelines de l’hôte n’a jamais survécu sous Wine (0 chargement réussi sur 39 runs de l’arbre parent). Un préchauffage complet coûte 158 s pour 25 790 shaders et 510 s pour 88 584 pipelines. [Environnement Proton](environnement-proton.md)
- **Observé.** La trace de la cellule sur RX 7900 XTX attribue 1,27 s d’attentes à 29 clés absentes au premier passage. Au rejeu avec les caches enrichis, ce cumul tombe à 18,4 ms. Les deux essais passent par `vktory.sh`, qui conserve les réglages et isole les profils. [Précompilation](precompilation.md) · [Lanceur](../../README.md#running)
- **Observé.** Les cores des PID 2093202, 2319149 et 2364466 retracent trois fautes d’écriture dans la même VMA anonyme en lecture seule. Pour `20261130-220511`, le contexte du signal et la pile situent la faute au retour d’une attente NTSYNC dont le champ de sortie et le TLS sont dans cette VMA. [Stabilité](stabilite.md)
- **Décision.** Héberger la branche du projet dans le dépôt GitHub privé. Le remote `upstream` désigne VKtory et fournit l’historique de référence.
- **Décision.** Le [lanceur racine](../../README.md#running) démarre en manuel par défaut. Les essais automatisés utilisent `./vktory.sh play --auto`.
- **Décision.** Le [fork public](https://github.com/firefloc/vktory-tux-amd-public) est rattaché à VKtory. Les sorties de runs, les réglages privés et l’état local des agents restent hors Git. Les consignes partagées `AGENTS.md` et `CLAUDE.md` restent versionnées. [Politique des données](../asset-policy.md)
