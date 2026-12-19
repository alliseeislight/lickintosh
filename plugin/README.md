# lickintosh-plugin

Plugin Hyprland (0.57+) qui expose à des clients autorisés la scène rendue **derrière** un niveau de
layer-shell (`bottom`, `top` ou `overlay`), sous forme de dmabuf, via un protocole Wayland maison
(`lickintosh_blur_v1`). Le client applique ses propres shaders (flou, verre…). Le plugin est utilisable tel quel dans n'importe quel projet.

Ce dossier fait partie du dépôt Lickintosh mais n'en dépend pas.

| Dossier | Contenu |
|---|---|
| `src/` | le plugin (C++, `lickintosh_blur.so`) |
| `protocol/` | le protocole Wayland (`lickintosh-blur-v1.xml`), source unique |
| `client/` | `blurdump` (import EGL, statistiques, PNG) |
| `qml/` | module QML `Lickintosh.Blur` : client prêt à l'emploi pour Quickshell/Qt (voir `qml/README.md`) |
| `docs/` | voir ci-dessous |

## Documentation

| Document | Contenu |
|---|---|
| `docs/ARCHITECTURE.md` | fonctionnement interne : points de capture, buffers, synchronisation, cycle de vie |
| `docs/PROTOCOLE.md` | le contrat du protocole (événements, niveaux, formats, sécurité) |
| `docs/CLIENT.md` | écrire un client : les règles à respecter |
| `docs/exemple.md` | un programme C qui demande la scène au plugin |
| `docs/exemple-quickshell.md` | un rectangle de verre dans Quickshell (QML) |
| `docs/exemple-rust.md` | le même exemple que le C, en Rust |
| `docs/exemples/` | les sources des exemples (C, QML, Rust) |
| `docs/SHADERS-EAU.md` | utiliser les shaders Poséidon (verre d'eau) sans le shell : récupération, uniforms, intégration |
| `docs/CONFIGURATION.md` | compilation, chargement, liste des clients, journaux, dépannage |

## Compiler (fish)

Il faut les en-têtes de la version de Hyprland utilisée : le plugin est lié à sa version (ABI) et se
recompile après chaque mise à jour de Hyprland.

```fish
cd plugin
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release
cmake --build build
hyprctl plugin load (realpath build/lickintosh_blur.so)
```

Ou, dans une config Hyprland en Lua : `hl.plugin.load("/chemin/vers/lickintosh_blur.so")`.

## Utilisation

- Clients autorisés : par défaut les processus nommés `quickshell` ; variable d'environnement
  `LICKINTOSH_BLUR_ALLOW=nom1,nom2` ou, en Lua, `hl.plugin.lickintosh_blur.allow("nom")` / `deny` / `status`.
- Les messages du plugin n'apparaissent dans le journal de Hyprland que si `debug:disable_logs = false`.
- Synchronisation : `glFlush` + synchronisation implicite des dmabuf ; `LICKINTOSH_BLUR_SYNC=finish`
  (ou `hl.plugin.lickintosh_blur.sync("finish")`) force un `glFinish` pour les pilotes qui l'exigent.
- Trois buffers sont annoncés ; un client en accepte de 2 à 4 et doit les rendre dès qu'il les a lus.

Le contrat complet (événements, buffers, formats, `y_inverted`) est dans `docs/PROTOCOLE.md`.

## Exemple

Un programme C qui reçoit le framebuffer : `docs/exemple.md` (code : `docs/exemples/c/capture.c`).
