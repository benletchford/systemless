---
id: mazeworld-103
kind: game
title: Mazeworld 1.0.3
summary: >-
  Realtime 3D first-person adventure game for Classic Macintosh by Michael R.
  Howard, featuring flat-shaded polygon worlds, mouse-driven exploration, and
  creatures lurking beyond the forest archway.
developer: Michael R. Howard
publisher: Michael R. Howard
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 68d4f8ff8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Mazeworld 1.0.3 BinHex StuffIt
      archive on Classic 68K at 800x600. Launches into the shareware title screen,
      dismisses on click into the 3D polygon forest and archway scene, navigates forward
      and turns right with mouse input while updating the 3D viewport and HUD status
      bars, and completes 411 frontend ticks (1,011 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7862
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: d07bb0aa49622766464a76e174f4f253afdda92a47c523ee2e916dc119992894
    size_bytes: 586185
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mazeworld-103.hqx
    - https://github.com/benletchford/systemless/issues/7862
    license: Shareware
    rights_holder: Michael R. Howard
    permission: >-
      Shareware released in its entirety by Michael R. Howard; the in-game title
      screen expressly states "Mazeworld is SHAREWARE. Distribute it freely".
    notes: "Original BinHex-encoded StuffIt archive containing Mazeworld: The Ghost of Mordaine v1.0.3 for Classic 68K Macintosh (586,185 bytes, SHA-256 d07bb0aa49622766464a76e174f4f253afdda92a47c523ee2e916dc119992894)."
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: cd90ead1c04e46953d133114bd06b58413faf99810ec916478ae1e1f756e2816
    size_bytes: 6124
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7862
    rights_holder: Michael R. Howard
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Mazeworld
      1.0.3 Macintosh Info-Mac distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing the realtime 3D
      polygon forest, stone archway, and HUD in Mazeworld 1.0.3, with no Classic Mac menu
      bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mazeworld-103.hqx
- https://github.com/benletchford/systemless/issues/7862
---

Mazeworld: The Ghost of Mordaine (v1.0.3) is a realtime 3D first-person
adventure game for Classic Macintosh by Michael R. Howard. Explore a flat-shaded
polygon world using mouse-driven movement, pass through stone archways, and
navigate past creatures lurking in the forest.

![Mazeworld 1.0.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/cd/cd90ead1c04e46953d133114bd06b58413faf99810ec916478ae1e1f756e2816.png)
