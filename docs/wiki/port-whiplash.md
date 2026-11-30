# Port Whiplash et benchmark initial

**Révision de départ.** `1867bc2` pour VKtory. Le port clavier-souris est `0fad599`, le garde-fou du mode multi-manette `881f560`, et le test Vulkan `fc5bba8` avec correction `530037a`.

- **Entrées observées.** Les 10 tests GameInput passent sous Wine. En jeu, F1 libère puis reconfine le curseur côté Wine et la caméra réagit à des déplacements opposés. `VICTORY_PC_CONTROLS=1` active la capture en mode une manette. Les gâchettes restent à vérifier en scène.
- **Textures observées.** Sur RX 7900 XTX/RADV, le test strict lit le motif neuf sur une texture tuilée surveillée par `TexWatch`, en accès direct et via alias. Deux contrôles négatifs échouent aux assertions attendues quand la notification concernée est supprimée. Les 6 contrôles de politique passent. La suite vkback a un échec `selfread` reproduit sur la base intacte.
- **Benchmark observé.** Cellule A3, GE-Proton 11-14 sous KWin/Xwayland, RX 7900 XTX, Ryzen 7 7800X3D, fenêtre 3 440 × 1 412. Sur 65 s et 1 554 images sans nouvelle compilation, **25,08 i/s** et **p99 80,5 ms**. Deux autres images ont cumulé environ 3 s de compilation. MangoHud et `lgb analyze --target 30` donnent **24,3 i/s** sur leur fenêtre mixte.
- **Décision.** Garder `VKB_REC_THREADS=3`. Les fenêtres à 4 threads font 26,45 puis 20,22 i/s, avec une compilation dans la seconde. La preuve reste locale à RDNA3. Le rendu Vulkan de production est celui de la base.

[Protocole des scènes](../SCENES.md) · [Outils de profilage](../tools.md) · [Priorité précompilation](precompilation.md)
