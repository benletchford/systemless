---
id: bunny-killer-ii
kind: game
title: Bunny Killer II 2.1.1
summary: >-
  Classic 68K Macintosh point-and-click arcade shooting gallery by Jonathan Sweet
  (Modified Environments) where you aim and click to shoot hopping bunnies.
developer: Jonathan Sweet
publisher: Modified Environments
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 668a54544
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged Bunny Killer II 2.1.1 BinHex archive (BK 2.1.1/Bunny Killer 2.1.1) on Classic 68K at 8-bit color depth (screen_depth: 8). Boots cleanly to the title screen, starts gameplay on mouse click, animates bunnies hopping across the 500x310 playfield, and responds to mouse aim and click shots with bullet impact rendering across 220 frontend ticks (820 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7986
runtime:
  executable_path: BK 2.1.1/Bunny Killer 2.1.1
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: f054b9b742cde6bb6307295d54c8f3315eea8a23e02e00d2e5cf953d6e7d0246
    size_bytes: 50653
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bunny-killer-111.hqx
    - https://github.com/benletchford/systemless/issues/7986
    license: Freeware
    rights_holder: Jonathan Sweet / Modified Environments
    permission: >-
      Freely redistributable Info-Mac emailware ("E-mail me if you can"-ware)
      archive, February 1995.
    notes: >-
      Original BinHex-encoded Macintosh emailware archive containing BK 2.1.1/Bunny
      Killer 2.1.1 (50,653 bytes, SHA-256
      f054b9b742cde6bb6307295d54c8f3315eea8a23e02e00d2e5cf953d6e7d0246).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e22888ef56b702010f5c3d3dc932a4c6411eedc030b513f8866c6a312ce2eb27
    size_bytes: 1297
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7986
    rights_holder: Jonathan Sweet / Modified Environments
    permission: >-
      Fresh Systemless capture from the freely redistributable Bunny Killer II 2.1.1
      distribution.
    notes: >-
      500-by-310 content-only 68K 8-bit gameplay capture showing a pink bunny hopping
      across the playfield and a bullet impact marker from a player click, excluding
      emulator letterboxing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bunny-killer-111.hqx
- https://github.com/benletchford/systemless/issues/7986
---

Bunny Killer II is a 1994 classic 68K Macintosh point-and-click arcade shooting
gallery by Jonathan Sweet (Modified Environments).

![Bunny Killer II 2.1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/e2/e22888ef56b702010f5c3d3dc932a4c6411eedc030b513f8866c6a312ce2eb27.png)

Click anywhere on the title screen to start, then aim and click to shoot as
many of the 20 hopping bunnies as possible before they cross the screen.
