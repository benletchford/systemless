---
id: chirac-attack
kind: game
title: Chirac Attack 3.00
summary: >-
  Classic Macintosh 68K maze chase arcade game by Michael Doyle where you
  navigate a green brick labyrinth while evading a pursuing red chaser.
developer: Michael Doyle
publisher: Michael Doyle
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
aliases:
- /chirac-attack-300
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: fa7549b11
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Chirac Attack BinHex archive
      (Chirak Attack folder/Chirak Attack ƒ/Chirac Attack vs 3.00) on Classic 68K at
      800x600. Boots to the colour monitor prompt, loads Devil Layout into the title screen
      after pressing y, starts active maze gameplay in Big Maze Layout1 via New Game,
      and responds to keyboard movement while the red RIP enemy patrols across 368
      frontend ticks (968 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7737
  - date: "2026-10-02"
    tester: Catalogue maintainer
    systemless_version: 0.73.0 + release browser build
    architecture: 68k
    environment: >-
      The unchanged Info-Mac package opened its 68K application. Answering Y to the
      colour prompt and choosing New Game reached a live maze. At the same guest tick,
      holding the documented D key moved the green player marker right from the start
      while the idle replay left it in place. The release browser fetched the same
      archive once, answered the colour prompt, entered the maze, and visibly moved the
      marker right with D.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3839
runtime:
  executable_path: Chirak Attack folder/Chirak Attack ƒ/Chirac Attack vs 3.00
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 864f0c1608fd187f74c51ccb24db078cb8d87e5e6ac3c8090b406d12643f1a8e
    size_bytes: 45566
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/chirak-attack.hqx
    - https://github.com/benletchford/systemless/issues/7737
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/chirak-attack.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/00arc-abstracts.txt
    license: Freeware
    rights_holder: Michael Doyle
    permission: Freeware with explicit redistribution permission in the Info-Mac submission header
      ("It is Freeware so feel free to distribute it. When passing this game around make sure
      that all files (including this Read Me) are included.").
    notes: Original BinHex-encoded StuffIt archive containing Chirac Attack vs 3.00 and its maze
      layout files (45,566 bytes, SHA-256 864f0c1608fd187f74c51ccb24db078cb8d87e5e6ac3c8090b406d12643f1a8e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8d227045820d6b90ff944b72a62bbaa5b7cbe424489232ff9ff1364b9ab31a0f
    size_bytes: 1835
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7737
    rights_holder: Michael Doyle
    permission: >-
      Fresh Systemless capture from the freely redistributable Chirac Attack 3.00
      Macintosh freeware distribution.
    notes: >-
      680-by-455 content-only Classic 68K gameplay capture showing the green brick
      maze, player sprite in the upper corridor, and pursuing red RIP enemy along the
      lower corridor, excluding the Classic Mac menu bar and window frame.
- id: capture-chirac-attack-300
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b2b2c3e2ff025f4ad3071de9a65bb4878067618bf92f3c6335559e1017ee1bb8
    size_bytes: 5586
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/3839
    permission: Fresh Systemless gameplay capture from the unchanged shareable package. Underlying
      artwork remains its owner's property.
    notes: Content-only active-maze crop; emulator framing is excluded.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/chirak-attack.hqx
- https://github.com/benletchford/systemless/issues/7737
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/chirak-attack.hqx
---

![Chirac Attack 3.00 gameplay](https://assets.systemless.org/catalogue/media/sha256/8d/8d227045820d6b90ff944b72a62bbaa5b7cbe424489232ff9ff1364b9ab31a0f.png)

Chirac Attack 3.00 is a classic 68K Macintosh maze chase arcade game by Michael
Doyle. Confirm colour display at startup, click **New Game** from the title
screen, and steer your character through the green brick labyrinth while
avoiding the pursuing red enemy.
