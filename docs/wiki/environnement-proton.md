# Environnement Proton et vkd3d-proton

**Périmètre.** Faits de plateforme pour tout runtime D3D12 lancé sous Proton sur cette machine. Observés sur le runtime cousin RAZDA4A XEN (`d0bbec9`, wave 15, binaire précompilé) et **non** sur notre build vkback : ce sont des points de comparaison, à revérifier sur le trajet vkback avant de servir de preuve. Voir les [écarts connus du chemin D3D12](../learnings/d3d12-path-gaps.md).

**Contexte des mesures.** 30 novembre 2026. RX 7900 XTX (RADV NAVI31, Mesa 26.3), Ryzen 7 7800X3D, 31 Go, Proton Experimental 11.0-100 (vkd3d-proton `vkd3d-1.1-5783`), préfixe créé par Proton, 1920x1080, profil `balanced`, génération d'images désactivée. La variance d'un lancement à l'autre atteint 10-20 % : aucun chiffre de cette page n'est une référence de performance pour vkback.

## 1. `dxgi` doit venir de DXVK

**Observé.** Avec les seuls remplacements `d3d12,d3d12core=n`, Wine charge son `dxgi` intégré, qui importe `wined3d.dll`, qui importe `libvkd3d-1.dll` — l'ancien vkd3d de Wine, pas vkd3d-proton. Le titre meurt en 2 s sur `0xc0000005 à libvkd3d-1.dll+0x3fbd0`. La trace `WINEDEBUG=+loaddll` montre les trois modules chargés `builtin`.

**Correctif observé.** Mettre le répertoire DXVK de Proton en tête de `WINEDLLPATH` et ajouter `dxgi` aux remplacements natifs :

```bash
export WINEDLLPATH="$PROTON/files/lib/wine/dxvk/x86_64-windows:\
$PROTON/files/lib/wine/vkd3d-proton/x86_64-windows:\
$PROTON/files/lib/wine/x86_64-windows"
export WINEDLLOVERRIDES="dxgi,d3d12,d3d12core=n"
```

`wined3d` et `libvkd3d-1` ne sont alors jamais mappés et le titre tient une session complète. **Hypothèse** non testée : vkback, qui parle Vulkan directement, n'emprunte pas ce chemin ; le contrôle coûte une ligne `WINEDEBUG=+loaddll` dans une trace de démarrage.

## 2. Un shell sans display produit un faux « pas de GPU »

**Observé.** Lancé depuis un shell sans `DISPLAY` ni `XAUTHORITY`, Wine ne crée aucune fenêtre (`winediag:nodrv_CreateWindow`), `wined3d` n'obtient aucun contexte, DXGI n'énumère aucun adaptateur et le runtime écrit `no host GPU` puis `D3D12 device error=0x887A0004`. Le cookie de Xwayland de la session se lit dans la ligne de commande du serveur : `Xwayland :0 -auth /run/user/1000/xauth_*`. Deux runs ont été perdus à lire ce message comme un défaut de pilote.

## 3. La bibliothèque de pipelines de l'hôte ne survit jamais sous Wine

**Observé.** `ID3D12Device1::CreatePipelineLibrary` ne rend pas d'objet exploitable sous vkd3d-proton : `library.rs` appelle `make(&[]).ok()?`, jette l'erreur et journalise `no host pipeline library: pipelines are not kept`. Aucun `host-pipelines.bin` n'est écrit ni relu (le fichier de 388 Ko trouvé dans un préfixe n'a jamais servi). Sur l'arbre parent, l'avertissement apparaît 29 fois dans les journaux des 39 runs enregistrés et `host pipeline library loaded` n'apparaît **aucune** fois : ce n'est pas la régression d'un fork, la persistance n'a jamais fonctionné sous Linux.

**Conséquence pour le préchauffage.** Le seul préchauffage réel passe par le cache disque du pilote, que vkd3d-proton fusionne au démarrage (1 667 entrées neuves observées). C'est une raison de ne pas recopier la stratégie de persistance du chemin D3D12, seulement son ordonnancement. Voir [Précompilation](precompilation.md).

## 4. Ce que coûte un préchauffage complet (runtime cousin)

**Observé, même machine.**

| Étape | Commande | Résultat | Coût |
| --- | --- | --- | --- |
| Traduction des shaders | `shaders --jobs 6` | 25 790 traduits, 195 non traduisibles | 158 s, 1,1 Go |
| Pipelines de l'hôte | `warm --jobs 6` | 88 584 faits, 0 en échec | 510 s, 245 Mo |

Débit utile : environ 174 pipelines par seconde à 6 jobs ; médiane 2,8 ms par pipeline, p90 57 ms, p99 320 ms, le plus lent 5,3 s. Le mode `warm --used` ne fait rien quand la bibliothèque ne se souvient de rien : il ne réchauffe que ce qu'un run a réellement **dessiné**.

## 5. Profil mesuré du runtime cousin, pour situer vkback

**Observé**, scène de dialogue après chargement du monde, 6 500 à 8 500 draws par image :

```text
image 266,8 ms   soumission 219,7 ms   GPU 46,4 ms (17 %)
CPU 78 %   RAM 23,0/31,0 Go   VRAM 15,9/21,0 Go
préparation 65 ms par image   copies 31-46 ms pour 30-80 Mo   textures 3 ms   retour 18-39 ms
```

Le GPU reste inactif 83 % du temps : le coût est côté CPU, dans les copies et la préparation. Le réglage `VICTORY_MAP_THREADS` de 1 à 4 n'a montré aucun effet démontrable — le chargement du monde domine la fenêtre de mesure — et a été retiré. À ne pas reprendre comme réglage.

**Limites.** Runtime cousin précompilé et non notre code ; scène choisie à la main, ni le trajet standard de la barque ni la cellule ; un seul pilote, une seule carte ; aucun run intercalé A/B/B/A. Ces chiffres donnent un ordre de grandeur, ils ne qualifient pas vkback.

## Suites

1. Vérifier, sur une trace de démarrage vkback, qu'aucun `libvkd3d-1.dll` ni `wined3d.dll` n'est chargé.
2. Comparer notre étape de préchauffage à ces 174 pipelines par seconde sur le même nombre de clés.
3. Si le chemin D3D12 doit rester utilisable sous Linux, les deux défauts (points 1 et 3) sont remontés dans [l'issue RAZDA4A XEN #116](https://github.com/crossducking/RAZDA4A-XEN/issues/116).

[État actif](etat.md) · [Précompilation](precompilation.md) · [Schéma du wiki](schema.md)
