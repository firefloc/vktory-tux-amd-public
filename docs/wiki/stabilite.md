# Stabilité et crash de la session visuelle

**Observé le 30 novembre 2026** sur `530037a`, RX 7900 XTX et GE-Proton 11-14, session visuelle `20261130-211946` lancée sur sauvegarde vierge. À 21 h 29 min 56 s, après environ 10 min, `title-main` quitte sur `SIGSEGV` / `SEGV_ACCERR`. La fenêtre se fige pendant la production du core, puis le jeu sort avec `EXIT 1`.

Les notes ELF donnent une adresse fautive `0x1001ff670`, dans une zone en lecture seule. Le module du pointeur d’instruction reste anonyme. La cause exacte est ouverte. Les traces ne relient pas cette faute à la compilation ou au chemin lent des remappages.

**Reproduction à vérifier.** Dernier checkpoint confirmé `SARC0015` à 21 h 27 min 32 s dans le profil isolé. Reprendre ce point avec une trace ciblée de la protection de la page concernée. Le core et la sauvegarde restent des données locales hors dépôt.

[État du projet](etat.md) · [Stabilité et autres signatures amont](../ROADMAP.md)
