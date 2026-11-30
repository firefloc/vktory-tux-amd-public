# État actif

Dernière mise à jour le 30 novembre 2026. Base du projet `530037a`, issue de VKtory `1867bc2` avec le port Whiplash.

| Sujet | État | Prochaine preuve |
| --- | --- | --- |
| [Précompilation](precompilation.md) | Le diagnostic de la cellule attribue l’essentiel des attentes aux clés absentes du catalogue. Le rejeu avec les caches enrichis les réduit fortement. | Isoler l’apport du catalogue avec des essais intercalés depuis des instantanés de cache. |
| [Clavier-souris et benchmark](port-whiplash.md) | Le port et le test texture sont intégrés. Cellule jouable sur RX 7900 XTX. | Gâchettes en jeu et suite de validation sur RX 9070 XT. |
| [Remappages](remappages.md) | Attentes avant libération localisées côté soumission sur deux traces. | Mesurer séparément le verrou, les binds, `vkQueueSubmit` et `vkQueuePresentKHR`. |
| [Stabilité](stabilite.md) | Crash CPU sur une page en lecture seule. Cause ouverte. | Reproduire depuis le checkpoint avec une trace de la protection de page. |

La RX 7900 XTX sous RADV est la machine de travail mesurée. La RX 9070 XT RDNA4 reste le matériel de référence VKtory. Voir les [décisions déjà prises](journal.md) avant de rouvrir un réglage ou de transposer une modification D3D12.

Le [lanceur racine](../../README.md#running) conserve les réglages et sélectionne les profils de sauvegarde. Les expériences peuvent utiliser un état séparé via `VKTORY_CONTROL_DIR`.
