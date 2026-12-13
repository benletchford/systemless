---
id: jigsaw-deluxe-demo
kind: game
title: Jigsaw Deluxe Demo
summary: >-
  Classic Macintosh jigsaw puzzle game by Captain's Software and LandWare, Inc. —
  the creators of Apple's System 7.5 Jigsaw Puzzle desk accessory — featuring
  customizable piece sizes, complexity, optional piece rotation, and full-screen play.
developer: Captain's Software
publisher: LandWare, Inc.
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 5a9d1ed8f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Jigsaw Deluxe Demo BinHex
      archive (Jigsaw Deluxe Demo folder/Jigsaw Deluxe Demo) on classic 68K. Dismisses the
      timed startup splash screen, loads the included demo picture, selects Create ->
      Start New Puzzle, generates full-screen 800x600 jigsaw pieces, drags a corner piece
      into the puzzle frame, and runs 895 frontend ticks (1,452 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7504
runtime:
  executable_path: Jigsaw Deluxe Demo folder/Jigsaw Deluxe Demo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: edc75285fc03c60a547537a972c4612e57bd69ac31e1987c0689202d2dfbd4f8
    size_bytes: 198531
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/jigsaw-deluxe-demo.hqx
    - https://github.com/benletchford/systemless/issues/7504
    license: Demo
    rights_holder: LandWare, Inc. / Captain's Software
    permission: >-
      Freely redistributable commercial demo submitted directly to Info-Mac on 22
      March 1995 by Kenneth R. Landau (LandWare, Inc.) with explicit redistribution
      permission ("Feel free to distribute on CD.").
    notes: >-
      Original BinHex archive containing the classic 68K Jigsaw Deluxe Demo
      application (198,531 bytes, SHA-256
      edc75285fc03c60a547537a972c4612e57bd69ac31e1987c0689202d2dfbd4f8).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 788367b08f16ddd09b04ae118524f60ecac652a41ea671a7fd8ad1fedf3c60d1
    size_bytes: 207781
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7504
    rights_holder: LandWare, Inc. / Captain's Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Jigsaw Deluxe Demo
      Macintosh application.
    notes: >-
      800-by-600 content-only gameplay capture of Jigsaw Deluxe Demo in full-screen
      puzzle mode showing scattered 3D-shaded jigsaw pieces and a corner piece dragged
      into the puzzle frame, with no Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/jigsaw-deluxe-demo.hqx
- https://github.com/benletchford/systemless/issues/7504
---

![Jigsaw Deluxe Demo gameplay](https://assets.systemless.org/catalogue/media/sha256/78/788367b08f16ddd09b04ae118524f60ecac652a41ea671a7fd8ad1fedf3c60d1.png)

Play **Jigsaw Deluxe Demo** (1995), a classic Macintosh jigsaw puzzle game
written by **Margie Benedict Kaptanoglu** and **Sinan Kaptanoglu** of
**Captain's Software** and published by **LandWare, Inc.** — the same team
behind the Jigsaw Puzzle desk accessory shipped with System 7.5.

Start a new puzzle from the **Create** menu (`Command-P`) to break the included
photograph into interlocking pieces, adjust piece size and complexity, or enable
rotated pieces for an extra challenge.

## Controls

- **Click** — Dismiss the startup splash screen after the brief intro delay
- **Command-P** (`Create → Start New Puzzle`) — Scramble the picture into pieces
- **Drag** — Move and snap puzzle pieces into place
- **Command-D / Command-F / Command-R** — Adjust piece size, complexity, and rotation
