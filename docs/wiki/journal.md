# Journal du projet

## 2026-11-30

- **Création.** Dépôt local `vktory-tux-amd` issu de `530037a`, sur la base amont `1867bc2`. Le wiki est le point d’entrée obligatoire dans [les consignes agents](../../AGENTS.md).
- **Priorité.** Réduire les attentes de compilation déjà observées en jeu et mesurer le coût du préchauffage au démarrage. [Précompilation](precompilation.md)
- **Décision.** Conserver 3 threads d’enregistrement Vulkan pour le moment. Les deux fenêtres à 4 threads ne montrent pas un gain répétable au p99. [Benchmark](port-whiplash.md)
- **Décision.** Garder les correctifs D3D12 de BVH et de formats HDR comme référence. Le scénario Vulkan testé justifie uniquement un test de fraîcheur des textures. [Port Whiplash](port-whiplash.md)
- **Incidents.** Attente de libération des remaps et crash `SEGV_ACCERR` observés sur deux diagnostics distincts. [Remappages](remappages.md) · [Stabilité](stabilite.md)
