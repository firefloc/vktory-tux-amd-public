# Libération des remappages Vulkan

**Observé le 30 novembre 2026**, RX 7900 XTX sous RADV, `530037a`. Le renderer envoie le rappel de libération dans la file du thread Vulkan. Les soumissions antérieures doivent partir avant que les anciennes pages soient remplacées.

| Trace | Avant libération | Libération → retrait | Mapping | Indice principal |
| --- | ---: | ---: | ---: | --- |
| A2, image 1462 | 466,85 ms | 0,02 ms | 0,68 ms | Le précédent `qpresent` se termine à 466,16 ms. Le rappel s’exécute après la soumission 17032. |
| A3, image 1278 | 408,10 ms | 0,22 ms | 46,19 ms | La fenêtre de stats cumule 2 185,2 ms sur le verrou d’envoi des binds. Le rappel suit la soumission 4884. |

**Limite.** `qpresent` marque la fin de la séquence verrou de file, blit et `vkQueuePresentKHR`. Le premier pic ne permet pas de trancher entre ces étapes. Le second met en cause la contention côté binds dans sa fenêtre, sans attribuer chaque milliseconde du pic à une seule fonction.

**Prochain diagnostic.** Timers séparés pour prise du verrou, `bind_wait`, `vkQueueSubmit`, `vkQueuePresentKHR` et début du rappel. Garder l’ordre du remappage et contrôler le rendu. L’ancienne piste de soumettre avant que les binds soient envoyés a dégradé la cadence d’affichage dans l’essai amont. [Historique](../learnings/title-waits.md) · [File Vulkan](../../greenfield/vkback/src/submit.rs) · [Ordre des remaps](../../greenfield/vkback/src/maporder.rs)
