# Précompilation des shaders et pipelines

**Objectif.** Sur un trajet rejoué, atteindre zéro attente de compilation pour les pipelines déjà rencontrés et mesurer la durée ajoutée au démarrage.

**Observé le 30 novembre 2026.** A3 sur RX 7900 XTX, `530037a`. VKtory a préchauffé 2 328 pipelines connus en 3,3 s. Une image ultérieure attend 7,86 s pour 102 créations. La trace cellule compte 2 traductions PE, 2 traductions vkback et 2 créations qui perturbent environ 3 s d’images. La trace ne ventile pas les 102 créations par cause.

Avant le lancement, [`store-warm.sh`](../../tools/store-warm.sh) prépare les traductions du magasin. Le [magasin Vulkan](../../greenfield/vkback/src/shaderstore.rs) réutilise le périphérique et le constructeur de la session et démarre les jobs connus par tranches aux `Present`. Le [cache PE et le cache Vulkan](../ROADMAP.md#one-translation) ont des clés distinctes. Les pipelines temporaires alimentent les caches du pilote, puis sont détruits. Les combinaisons jamais rencontrées nécessitent encore une collecte d’état graphique. La persistance de la bibliothèque de pipelines du chemin D3D12 ne fonctionne pas sous Wine : voir [Environnement Proton](environnement-proton.md) avant de s’en inspirer.

## Premier passage et rejeu de la cellule

**Observé le 30 novembre 2026.** Révision `f26505c` avec instrumentation locale de `vkback-unix`, RX 7900 XTX sous RADV. Deux lancements Proton par [le lanceur racine](../../README.md#running), copies du même checkpoint, même séquence `Enter 10` à l’entrée dans le monde. Le rejeu réutilise les caches enrichis par le premier passage. Les deux essais ont atteint leur limite programmée (150 s et 120 s).

| Mesure | Premier passage `20261130-215543` | Rejeu `20261130-215815` |
| --- | ---: | ---: |
| Pipelines du préchauffage réalisés | 2 976 / 2 976 en 2,4 s | 3 005 / 3 005 en 1,1 s |
| Attentes au premier usage, de l’intro à +60 s | 35, cumul 1 404,7 ms | 31, cumul 24,0 ms |
| Attentes de clés absentes du catalogue, même fenêtre | 29, cumul 1 269,6 ms | 23, cumul 18,4 ms |
| Traductions à la demande PE / vkback, de 0 à +55 s | 36 / 36 | 0 / 0 |
| p99 des images, compilation incluse, de 0 à +55 s | 134,6 ms | 119,8 ms |

Les quatre plus longues attentes du premier passage, de 168 à 225 ms chacune, concernent des clés absentes au démarrage. La traduction Vulkan et les appels `vkCreate*Pipelines` se partagent l’essentiel du coût de ces quatre attentes. Une clé déjà connue attend aussi 127 ms en file avant le traitement, pendant l’intro. Au rejeu, une seule des 29 clés nouvelles du premier passage réapparaît parmi les attentes. Les clés prêtes et celles que le rejeu ne demande pas sont absentes de ce décompte. Le rejeu garde des images à plus de 300 ms, dont des attentes de remappage et du travail de textures.

**Reproduction.** Dans un état dédié du lanceur, régler `VKB_LAT` sur un fichier absolu distinct pour chaque passe et démarrer avec `./vktory.sh play --auto` pour retrouver le repère automatique d’entrée en jeu. Ce réglage active aussi le journal des images. Relier la trace à `<run>/lat.txt` et lire `python3 greenfield/tools/frec/frames.py <run> 0 55 --no-perf`. Consulter [la référence de la trace](../tools.md#performance) pour l’attribution des attentes. Le temps de préchauffage est la durée remontée par vkback. Le coût ajouté au démarrage reste à mesurer.

**Suite.** Tester d’abord la couverture du catalogue sur plusieurs trajets, puis évaluer un démarrage plus précoce des jobs connus qui attendent encore en file. Pour isoler le gain, reprendre un instantané initial de chaque cache par condition, alterner quatre passes au même checkpoint et comparer les captures, le délai de prise en main, les attentes et le p99. La comparaison ci-dessus mesure un rejeu avec plusieurs caches enrichis simultanément et une séquence de jeu approximativement reproduite. Le préchauffage actuel reste en service.

[Benchmark de départ](port-whiplash.md) · [Trace `VKB_LAT`](../tools.md#performance)
