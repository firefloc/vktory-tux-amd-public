# Précompilation des shaders et pipelines

**Objectif.** Sur un trajet rejoué, atteindre zéro attente de compilation pour les pipelines déjà rencontrés et mesurer la durée ajoutée au démarrage.

**Observé le 30 novembre 2026.** A3 sur RX 7900 XTX, `530037a`. VKtory a préchauffé 2 328 pipelines connus en 3,3 s. Une image ultérieure attend 7,86 s pour 102 créations. La trace cellule compte 2 traductions PE, 2 traductions vkback et 2 créations qui perturbent environ 3 s d’images. La trace ne ventile pas les 102 créations par cause.

Avant le lancement, [`store-warm.sh`](../../tools/store-warm.sh) prépare les traductions du magasin. Le [magasin Vulkan](../../greenfield/vkback/src/shaderstore.rs) réutilise le périphérique et le constructeur de la session et démarre les jobs connus par tranches aux `Present`. Le [cache PE et le cache Vulkan](../ROADMAP.md#one-translation) ont des clés distinctes. Les pipelines temporaires alimentent les caches du pilote, puis sont détruits. Les combinaisons jamais rencontrées nécessitent encore une collecte d’état graphique. La persistance de la bibliothèque de pipelines du chemin D3D12 ne fonctionne pas sous Wine : voir [Environnement Proton](environnement-proton.md) avant de s’en inspirer.

1. **Attribuer les attentes.** Journaliser clé connue au chargement, traduction PE, traduction vkback, attente en file et temps de création Vulkan.
2. **Cibler la modification selon la mesure.** Avancer les jobs connus pendant le chargement avec le même constructeur si l’attente est dans la file. Enrichir le trajet de collecte si la clé manque. Examiner la création réelle si la clé est connue mais que le pilote passe du temps à la recréer.
3. **Mesurer sur le même trajet.** Même sauvegarde, actions et caches initiaux clonés, quatre passes intercalées. Relever délai avant prise en main, ratés par étape, attentes cumulées et p99 des images avec compilation. Vérifier les captures aux mêmes points.

[Benchmark de départ](port-whiplash.md) · [Trace `VKB_LAT`](../tools.md#performance)
