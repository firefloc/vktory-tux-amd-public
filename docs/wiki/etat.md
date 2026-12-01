# État actif

Dernière mise à jour le 1 décembre 2026. Base du projet `530037a`, issue de VKtory `1867bc2` avec le port Whiplash.

| Sujet | État | Prochaine preuve |
| --- | --- | --- |
| [Précompilation](precompilation.md) | Le diagnostic de la cellule attribue l’essentiel des attentes aux clés absentes du catalogue. Le rejeu avec les caches enrichis les réduit fortement. | Isoler l’apport du catalogue avec des essais intercalés depuis des instantanés de cache. |
| [Clavier-souris et benchmark](port-whiplash.md) | Le port et le test texture sont intégrés. Cellule jouable sur RX 7900 XTX. | Gâchettes en jeu et suite de validation sur RX 9070 XT. |
| [Remappages](remappages.md) | Attentes avant libération localisées côté soumission sur deux traces. | Mesurer séparément le verrou, les binds, `vkQueueSubmit` et `vkQueuePresentKHR`. |
| [Stabilité](stabilite.md) | Transition capturée sur `20261201-201632`. Le repli bloc par bloc de `live_protect` passe en lecture seule deux piles Wine. Avec le filtre `is_view`, les piles restent inscriptibles après les refus de garde. `20261201-212437` sur sauvegarde neuve dépasse le point du crash et se termine avec `EXIT 0` après 23 min 56 s. [Validation du filtre](stabilite.md#2026-12-01--validation-du-filtre-sur-cf1e3bb-sauvegarde-neuve) | Vérifier que les vues légitimes gardent toutes la surveillance nécessaire et traiter le chevauchement entre les piles Wine et la fenêtre titre. |

La RX 7900 XTX sous RADV est la machine de travail mesurée. La RX 9070 XT RDNA4 reste le matériel de référence VKtory. Voir les [décisions déjà prises](journal.md) avant de rouvrir un réglage ou de transposer une modification D3D12.

Le [lanceur racine](../../README.md#running) conserve les réglages et sélectionne les profils de sauvegarde. Les expériences peuvent utiliser un état séparé via `VKTORY_CONTROL_DIR`.
