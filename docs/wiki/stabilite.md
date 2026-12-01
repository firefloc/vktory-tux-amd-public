# Stabilité et crash de la session visuelle

**Observé le 30 novembre 2026** sur `530037a`, RX 7900 XTX et GE-Proton 11-14, session visuelle `20261130-211946` lancée sur sauvegarde vierge. À 21 h 29 min 56 s, après environ 10 min, `title-main` quitte sur `SIGSEGV` / `SEGV_ACCERR`. La fenêtre se fige pendant la production du core, puis le jeu sort avec `EXIT 1`.

Le contexte du signal dans le core du PID 2093202 situe la première faute dans `ntdll.so!__wine_syscall_dispatcher+0x9`, lors d’une écriture à `0x1001fe3f0`. Pendant le traitement de cette exception, `libc.so.6!__close+0xd4` tente à son tour d’écrire dans le TLS à `0x1001ff670`. Les deux adresses appartiennent à la même zone en lecture seule.

**Reproduction à vérifier.** Dernier checkpoint confirmé `SARC0015` à 21 h 27 min 32 s dans le profil isolé. Reprendre ce point avec une trace ciblée de la protection de la page concernée. Le core et la sauvegarde restent des données locales hors dépôt.

## 2026-11-30 · profil visuel, build f26505c

**Observé.** RX 7900 XTX (RADV), GE-Proton 11-14 et build étiqueté `f26505c + diagnostic pipeline local`. Les runs visuelles `20261130-215355` et `20261130-220511` se terminent environ 16 s et 25 s après l’entrée en jeu. Les cores locaux, PID 2319149 et 2364466, contiennent le même premier signal `SEGV_ACCERR` sur `title-main`. Dans les deux cas, la VMA `0x100001000–0x100200000` est anonyme et en lecture seule. La faute de fin `SI_KERNEL` survient pendant le traitement de l’exception par Wine.

- À 21 h 54 min 59 s, `ntdll.so!__wine_syscall_dispatcher+0x9` écrit dans son contexte de syscall à `0x1001fe3f0`.
- À 22 h 06 min 22 s, `libc.so.6!ioctl+0x69` tente d’écrire `errno=EFAULT` dans le TLS à `0x1001ff670`, au retour d’un `NTSYNC_IOC_WAIT_ANY`. Les arguments de l’appel sont sur la pile native dans la même VMA. Le champ de sortie `index`, à `0x1001fd974`, est donc aussi en lecture seule. Cela explique probablement `EFAULT`, qui précède le `SIGSEGV`. [Interface Linux de ntsync](https://github.com/torvalds/linux/blob/master/Documentation/userspace-api/ntsync.rst#L397-L431)

**Pipelines.** Sur `20261130-220511`, le préchauffage termine ses 3 029 pipelines en 1,4 s, avec zéro échec. Le dernier bilan vkback relève six attentes pour 0,7 s au total et zéro abandon. Les essais `20261130-215543` et `20261130-215815`, portant la même étiquette de build, s’arrêtent à leur limite programmée. Ces essais couvrent un autre profil. [Précompilation](precompilation.md)

**Prochaine preuve.** Depuis une copie du profil visuel, relever les droits de la VMA au démarrage, puis capturer avec une pile le premier appel de protection ou de remplacement qui retire le droit d’écriture. Les cartes mémoire des trois cores placent tous la fin de la VMA à `0x100200000`, au début du bloc XMem adjacent. L’appel responsable reste à identifier. [Placement mémoire](../learnings/memory-placement.md#view-space-census-b1-viewspacers)

## 2026-12-01 · cellule, binaires figés

**Observé.** RX 7900 XTX sous RADV 26.3.1, GE-Proton 11-14, build figé `119ba89` avec le patch communautaire local. A1 `20261201-171042` (sans catalogue, PID 839160) et B1 `20261201-171435` (avec catalogue, PID 866655) sont terminés par `SIGSEGV` selon systemd-coredump et remontent `EXIT 1` dans les journaux du lanceur. La limite `ulimit -c 0` a empêché l’écriture des cores. Les binaires figés ont été vérifiés par empreintes avant la série; l’image du titre chargée porte l’identité `b99f876b74d4a77f`.

**Comparaison à l’ancienne signature.** Les deux journaux confirment `title watchdog hooks applied=2` pour cette image. Le code local appliqué saute l’appel du watchdog et son défaut de repli, puis remplace aussi le défaut volontaire du gestionnaire par des NOP. Ces observations rendent le watchdog du titre improbable comme source de ces deux sorties; elles ne donnent pas l’adresse ni l’instruction de la faute native. Aucun élément disponible ne permet de les rattacher à l’ancienne signature `SEGV_ACCERR` dans `__wine_syscall_dispatcher+9`, à `0x1001fe3f0`, sur la VMA `0x100001000–0x100200000` en lecture seule. La cause reste à établir.

**Interruption de présentation, mesurée séparément.** Dans `lat.txt`, l’écart maximal entre deux événements `present` est de 92,875 s sur A1 (présents 844→845) et de 92,682 s sur B1 (869→870). Aucun autre `present` n’est enregistré dans ces fenêtres. Le journal contient cependant 26 et 24 soumissions, ainsi que 1 350 et 724 événements `pneed`/`pqueue`/`pdone`. L’activité de compilation et de soumission continue donc pendant l’absence de présentation. Les traces ne distinguent pas un blocage du décodage vidéo d’un blocage du chemin de rendu ou d’une attente du titre. Des erreurs de vues de buffers sont enregistrées près des sorties, sans preuve qu’elles causent le signal.

**Amont.** Le diagnostic [VIctory #3624](https://github.com/Marvisak/VIctory/issues/3624) décrit l’écriture volontaire du watchdog au RVA `0x23cf683` pour cette identité du titre. Ce dépôt parent utilise le chemin D3D12/vkd3d-proton; le signalement ne fournit pas de correctif pour vkback sous Vulkan/Wine. Le `upstream/main` VKtory disponible dans ce checkout est `1867bc2`; la recherche dans son historique et dans les changements locaux n’a pas trouvé de correctif pour cette signature de pile/TLS ou pour l’absence de `Present`. Aucun cherry-pick ni adaptation n’est proposé faute de cause et de commit correspondant.

**Essais GDB sur le poste.** L’accès hôte a permis d’utiliser `/dev/dri/card1`, RADV et GDB 18.1. Les runs ont utilisé des snapshots Btrfs distincts de `bench-seed`, un profil de sauvegarde copié, un catalogue de pipelines vide et les binaires vérifiés par le manifeste; les snapshots et sorties restent hors dépôt. Le premier essai `A1GDB/runs/20261201-182428` a atteint l’initialisation D3D12, puis rendu `EXIT 255`: GDB suivait le préchargeur Wine, qui se détachait lors des forks, et le SIGSEGV n’a pas été capturé. Le script GDB temporaire a ensuite été configuré pour suivre le fils Wine.

Sur `A1GDB2/runs/20261201-182808`, le lanceur a rendu `EXIT 124` après 205 s. GDB n’a enregistré aucun SIGSEGV dans l’inférieur suivi. La trace d’un retrait du droit d’écriture sur une page de garde à `0x100100000` appartient au premier essai `A1GDB`, pendant `virtual_alloc_thread_stack`. Le processus du titre a survécu au timeout d’A1GDB2, puis a été arrêté explicitement. Les fichiers du run ont été conservés.

**Perte Vulkan et affichage, observation séparée.** Le journal vkback identifie RX 7900 XTX / RADV NAVI31, une fenêtre X de 3440×1412 et des images du titre présentées; il comptabilise 906 présentations avant `DEVICE LOST`. L’utilisateur a constaté l’absence d’image 3D visible. Les compteurs de présentation ne prouvent pas que des pixels corrects étaient visibles à l’écran; la capture d’écran du bureau n’était pas disponible dans cette session. Entre 18:29:55 et 18:30:11, le journal noyau contient 608 erreurs AMDGPU `Not enough memory for command submission!` (notamment 18:30:07–09), puis vkback échoue à la présentation 906 avec perte du périphérique logique. Cela fournit une piste indépendante pour la disparition de l’affichage, sans établir la cause racine ni un lien avec le SIGSEGV. Le blocage vidéo de 92,7–92,9 s des A1/B1 reste distinct.

**Chevauchement sans verrou du lanceur.** A1GDB3 a terminé avec `EXIT 0` après 912 présentations; le catchpoint GDB a enregistré zéro SIGSEGV. Deux snapshots distincts ont ensuite été lancés en parallèle sans `VKTORY_LOCK` ni verrou GPU: A1GDB5 à 18:42:46, puis A1GDB4 sous GDB à 18:42:49. A1GDB4 a présenté une image du titre, puis le renderer a refusé les événements (`status=-1073741558`) et le processus s’est terminé normalement avec `EXIT 0`; sa trace n’a enregistré aucun SIGSEGV. A1GDB5 a continué jusqu’à `DEVICE LOST` à la présentation 615, avec `EXIT 124` à sa limite de 90 s. Le noyau a émis deux erreurs AMDGPU `Not enough memory for command submission!` à 18:43:17–18. Les essais ont été simultanés pendant environ 49 s. La coïncidence temporelle ne prouve pas que le chevauchement cause la perte Vulkan; un run seul avait déjà perdu son périphérique. Aucun SIGSEGV n’a été observé.

**Correction du résultat A1GDB3.** Le `EXIT 0` et le compteur nul appartiennent à l’inférieur 3 (PID 1107895). GDB avait détaché le PID 1107891 au `vfork`. Le journal systemd-coredump établit que ce dernier a terminé par SIGSEGV, sans core. Les premiers signaux des runs A1, B1 et A1GDB3 restent inconnus.

## 2026-12-01 · première faute du build rebasé

**Observé.** Le run `20261201-191824`, build `cf1e3bb` sur la base VKtory `5930321`, utilise une RX 7900 XTX sous RADV, un Ryzen 7 7800X3D, GE-Proton 11-14 et `VICTORY_VIEW_GUARD=0`. Il tourne seul sur une copie Btrfs du profil `cellule` après validation, en mode Series X. Entre les présentations 1167 et 1168, la pause de 219,67 s comprend 219,33 s d’attente pour 682 pipelines produits à la demande. Le rendu reprend environ 108 s jusqu’à la présentation 1862. Le SIGSEGV rapporté à 19 h 24 min 45 s survient après cette reprise.

**Signature confirmée.** Sur le core du PID 1230415, GDB retrouve le contexte du premier signal de `title-main` (TID 1230435) sous le trampoline de signal Linux. Le `siginfo` sauvegardé indique `SIGSEGV / SEGV_ACCERR` à `0x1001fe3f0`. Dans `ntdll.so!__wine_syscall_dispatcher+9`, `pop 0x70(%rcx)` écrit à cette adresse avec `rcx=0x1001fe380`. Le `PT_LOAD` du core donne `r--` pour la VMA `[0x100001000, 0x100200000)`, qui contient aussi `fs_base=0x1001ff6c0`. La pile d’appel est `WaitOnAddress` → `RtlWaitOnAddress` → `NtWaitForAlertByThreadId` → `__wine_syscall_dispatcher`.

Le core local du PID 2932907 contient la même première faute, la même adresse, les mêmes droits et la même chaîne d’appels. Dans le nouveau core, la tête de la pile terminale `SI_KERNEL` est dans `libc.so.6`, appelée par `ntdll.so!setup_raise_exception` depuis `segv_handler`. L’adresse `+0x44d30` est le retour du gestionnaire vers le contexte de signal. Le défaut terminal vient après la faute de protection. Ni le core ni la chronologie de compilation n’identifient l’appel qui a retiré le droit d’écriture à cette VMA.

## 2026-12-01 · trace GDB du build rebasé, sans capture

**Observé.** Run `20261201-194451`, même build `cf1e3bb`, même matériel et même profil `cellule` copié, sous GDB 18.1 qui suit le parent `victory.exe` (PID 1330663), seul et avec le verrou commun. La limite de l’unité a été prolongée de 8 à 20 min pendant le run par un drop-in runtime. Le titre entre dans le monde à 19 h 53 min 13 s (`autopress`) et s’arrête à 19 h 53 min 27 s avec `EXIT 255`. Il n’y a ni core, ni entrée systemd-coredump, ni message noyau, alors que les sorties par SIGSEGV de A1/B1 figuraient dans systemd-coredump malgré `ulimit -c 0`. La dernière sortie de GDB est `[Switching to thread 40 (Thread 0x1f93ff6c0 (LWP 1331195))]`, puis la fin du script.

**Déduction, non prouvée.** Un arrêt de l’inférieur n’a pas été repris, puis le mode batch de GDB a tué le titre. Dans ce cas, cette fin est un artefact de la sonde et non une reproduction.

**Limite de la trace.** `vma-trace.txt` ne contient que le `mprotect(0x100100000, 0x1000, PROT_READ)` de `virtual_alloc_thread_stack` au démarrage. Le fichier ne contient ni transition vers `r--` ni `SIGSEGV` dans la plage surveillée. Aucune transition couvrant `0x1001fe3f0` ou `0x1001ff6c0` n’est capturée.
- La sonde commençait à `0x100001000`.
- Elle ne suivait que les `mmap` avec `MAP_FIXED`, et ni `munmap` ni `mremap`.
- Elle n’enregistrait que les appels qui retiraient l’écriture à des pages déjà inscriptibles.
- Elle ne voyait pas l’appelant PE au-delà du dispatcher.
- Un autotest sur un programme C montre que des commandes de catchpoint terminées par `continue` peuvent rendre la main à `run` pendant que l’inférieur tourne. C’est le mécanisme probable de l’arrêt silencieux, non prouvé pour ce stop précis.

**Forme mémoire, métadonnées seulement.**
- **Cores 1230415 et 2932907.** `[0x100000000, 0x100001000)` et `[0x100001000, 0x100200000)` sont tous deux `R`. Au-dessus, le dma-buf du titre est découpé en segments `R` de 64 KiB (`0x100210000`, `0x100220000`, …). Cette granularité est celle de `BLOCK = PAGE = 64 KiB` dans `crates/victory-gpu/src/watch.rs:36,481`.
- **En direct, à 6 min de run.** La pile est encore `rw-p`, hors la page `0x100000000` et la garde `0x100100000` qui sont `r--p`. Le dma-buf partagé de 1 GiB commence à `0x100200000`.
- **Dans le dernier bilan vkback.** Le titre nomme une adresse dans cette pile Wine : `buffer view over memory umem does not back (CPU memory, null): SRV 0x100000000 len 320`.

**Chemin de code vérifié sur `cf1e3bb`, non observé en exécution.**
- XMem cherche les allocations 64 bits du titre à partir de `1 << 32` (`crates/victory-hle/src/modules/xmem.rs:93`). La fenêtre titre commence donc à `0x100000000`, où Wine a placé cette pile de thread, et le premier dma-buf du titre se trouve 2 MiB plus haut.
- vkback demande une garde sur `(address, tiled_bytes)` pour toute texture remplie depuis la mémoire titre (`greenfield/vkback/src/refresh.rs:19`). C’est aussi le cas quand sa mémoire n’est pas encore à umem (`Prepared::NotNow`, `greenfield/vkback/src/fill.rs:218-226`), et aucun filtre umem n’intervient avant `OP_LIVE_GUARDS`.

**Hypothèse à confirmer, non attribuée.** Sur `cf1e3bb`, `live_guard` (`crates/victory-gpu/src/watch/live.rs:206`) convertit en blocs de 64 KiB les plages que vkback demande de garder. `set_read_only` (`watch.rs:1541`) et `protect_alias` (`watch.rs:1497`) appliquent alors `VirtualProtect(PAGE_READONLY)`. Ils acceptent tout bloc dont l’ancienne protection vaut `PAGE_READWRITE` ou `PAGE_READONLY`, sans exiger `MEM_MAPPED` comme le fait `readable_view` (`watch.rs:2110`). Une plage nommée sur `[0x100000000, 0x100200000)` rendrait donc la pile privée de Wine non inscriptible par `NtProtectVirtualMemory` → `mprotect`, ce qui produirait exactement la forme des cores. Le correctif ciblé à valider après capture comporte deux volets.
- Refuser de protéger tout bloc qui n’est pas une vue `MEM_MAPPED` d’umem. *Superseded 2026-12-01 :* Windows voit les mappings umem comme de la mémoire privée (`watch.rs:1413`). Le bon prédicat est `is_view`, voir la section suivante.
- Journaliser la plage demandée, son origine vkback et un compteur (règle 9), plutôt que de la garder.

Au sens de la règle 22, la classe dépasse ce garde-fou : des allocations privées de Wine peuvent occuper la fenêtre titre. Il faudra soit réserver le début de la fenêtre avant la création des threads, soit traiter les adresses titre hors umem comme des erreurs partout où elles sont protégées ou écrites.

**Sonde affinée.** Hors dépôt, `trace-vma.py` deuxième version, avec son autotest `selftest/t.c`, dans la copie d’outils `vktory-gdb-refined.762aul` du dossier de travail. Elle reprend le `--trace-vma` de la copie précédente, que ce worktree n’a pas :
- elle surveille `[0x100000000, 0x100200000)` ;
- elle enregistre tout `mprotect`/`pkey_mprotect` sans `PROT_WRITE`, ainsi que `munmap`, `mremap` et les demandes `mmap` qui touchent la plage, avec arguments, droits avant/après et pile native ;
- pour un appel venu du dispatcher, elle relève l’appelant PE depuis le frame de syscall (`%gs:0x378`, `rip` à `+0x70`, `rsp` à `+0x88`, vérifiés au désassemblage de GE-Proton 11-14) et les adresses de retour dans toute image `.exe`/`.dll` mappée, au format `module+décalage`, à symboliser hors ligne ;
- elle pilote chaque arrêt dans une boucle Python, sans commandes de catchpoint, et ne tue plus le titre ;
- elle relivre au titre les signaux que GDB garde pour lui (`SIGTRAP`, `SIGINT`). L’autotest a montré qu’un `int3` arrive comme simple `StopEvent` et n’était pas livré avant cette correction.

Autotest réussi sur un programme C : `mmap` fixe, `mprotect` d’un bloc de 64 KiB, `SEGV_ACCERR` à `…fe3f0` journalisé, faute hors plage ignorée, `SIGTRAP` livré (code de sortie 7, contre 3 s’il est perdu), `munmap`, code de l’enfant transmis par GDB. Le relevé PE a fonctionné sous Wine sur la run suivante.

## 2026-12-01 · transition capturée : gardes live de vkback sur deux piles Wine

**Observé.** Run `20261201-201632`, build `cf1e3bb`, RX 7900 XTX/RADV, Ryzen 7 7800X3D, GE-Proton 11-14, Series X, `VICTORY_VIEW_GUARD=0`. Elle part d’un nouveau snapshot Btrfs de `bench-seed` (profil `cellule`), seule, avec le verrou commun, sous la sonde v2 et un relevé `/proc/maps` indépendant. Le titre est entré dans le monde à 20 h 24 min 35 s. Il est mort par SIGSEGV à 20 h 28 min 24 s (systemd-coredump, core présent, `si_code=SI_KERNEL`), puis le lanceur a rendu `EXIT 255`.

- **Deux piles Wine.** `[0x100000000, 0x100200000)` contient deux piles de 1 MiB : `[0x100000000, 0x100100000)` pour le thread principal (`__wine_main` → `virtual_alloc_thread_stack`) et `[0x100100000, 0x100200000)` créée par `NtCreateThreadEx` depuis `kernelbase` au démarrage. Chacune a sa page de garde `r--` à la base.
- **Transition.** La sonde a enregistré 32 appels `mprotect(0x1000N0000, 0x10000, PROT_READ)`, un par bloc de 64 KiB, de `0x100000000` à `0x1001f0000`. Le premier vient du TID 1447029, les 31 autres du TID 1447046 entre 20 h 28 min 19,6 s et 20 h 28 min 24,7 s. Les deux threads s’appellent `title-main`, mais leurs frames de syscall sont ailleurs (`0x1f92fe380`, `0x1f94fe380`) : ils ne protègent pas leur propre pile. La pile native est `mprotect` ← `set_vprot` ← `set_protection` ← `NtProtectVirtualMemory` ← `__wine_syscall_dispatcher`. Côté PE, le premier retour est `kernelbase.dll+0x73870` (`VirtualProtect`) dans les 32 cas. Le cadre Rust appelant est au-delà des 4 KiB lus.
- **Relevé `maps`.** Il confirme le passage de `rw-p` à `r--p` de toute la zone entre 20 h 28 min 24,5 s et 20 h 28 min 25,1 s.
- **Core.** Le thread fautif a `fs_base=0x1001ff6c0` (LWP 1446781). Il s’arrête dans `segv_handler` avec un signal `SI_KERNEL`, soit la même signature que les cores 1230415 et 2932907. Le catchpoint `SEGV_ACCERR` de la sonde n’a pas journalisé la première faute ; la raison reste inconnue.

**Attribution.** Le motif correspond à `live_protect` (`crates/victory-gpu/src/watch/live.rs:114-152` sur `cf1e3bb`), appelé par `live_guard` pour les plages de textures que vkback demande de garder. `live_protect` tente un `VirtualProtect` sur toute la série de blocs consécutifs. Wine refuse cet appel, qui chevauche deux vues, sans émettre de `mprotect`. La fonction repasse alors bloc par bloc sans regarder ce que contient le bloc, d’où les 32 appels de 64 KiB. La plage provient d’une texture que le titre place à `0x100000000`, sous le premier mapping umem. Le chemin D3D12 `guard()` (`watch.rs:1287`) refuse au contraire toute plage qui n’est pas `is_view`, c’est-à-dire ni umem ni vue. Faute de cadre PE au-delà de `VirtualProtect`, l’attribution repose sur la forme des appels et sur l’absence d’un autre chemin vkback qui garde bloc par bloc.

**Correctif proposé** (worktree de diagnostic, non commité, non testé en jeu). `live_protect` ne garde plus que les blocs `is_view`, comme `guard()`. Les autres restent inscriptibles. Ils sont comptés dans `LIVE_NOT_TITLE`, et les 16 premiers sont journalisés en erreur (règles 5 et 9). La mémoire umem reste gardée, puisque `is_view` la reconnaît par `umem_has`, alimenté par `title_umem_mapped` (`victory-hle` `umem.rs:311` et `xmem.rs:2290`).

**À valider.**
- Une run en jeu doit passer la pause au même endroit sans faute, avec `LIVE_NOT_TITLE` non nul sur la plage `0x1000…`.
- Il faut vérifier qu’aucune texture légitime ne perd sa garde. Une texture placée dans de la mémoire titre privée hors umem ne serait plus surveillée par ce chemin.
- La classe de bug (règle 22) reste ouverte : les piles Wine occupent le début de la fenêtre titre (`xmem.rs:93`), et le titre y nomme des adresses (SRV et texture à `0x100000000`).

## 2026-12-01 · validation du filtre sur `cf1e3bb`, sauvegarde neuve

**Observé.** Run `20261201-212437` sur `cf1e3bb` avec le seul patch `live.rs`, compilé dans un worktree séparé ; seul `victory.exe` diffère des binaires des runs de crash. Elle part d’un nouveau snapshot de `bench-seed` avec un profil vierge `neuve` (`vktory.sh save new`). Réglages des runs de crash, sans GDB, seule, avec le verrou commun. Le titre entre dans le monde à 21 h 30 min 00 s.
- Le filtre refuse `0x100000000` dès 21 h 30 min 26 s, puis la série `0x100000000`, `0x100010000`, … à 21 h 30 min 45 s. Les 16 premiers refus sont journalisés, les suivants comptés.
- Les 35 relevés `/proc/maps` à partir de 21 h 28 montrent les deux piles en `rw-p`, hors leurs pages de garde `r--p`.
- Le run dépasse le point du crash précédent et se termine à 21 h 48 min 33 s avec `EXIT 0`, après 23 min 56 s de session et 18 min 33 s depuis l’entrée dans le monde. La dernière présentation enregistrée par `VKB_LAT` est la 17 323. Aucun core n’a été observé pour ce run.

Le correctif empêche donc la transition capturée. Il reste à vérifier qu’aucune texture légitime ne perd sa garde, et à traiter le chevauchement entre les piles Wine et la fenêtre titre.

[État du projet](etat.md) · [Stabilité et autres signatures amont](../ROADMAP.md)
