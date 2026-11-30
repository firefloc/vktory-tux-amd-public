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

[État du projet](etat.md) · [Stabilité et autres signatures amont](../ROADMAP.md)
