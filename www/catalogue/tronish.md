---
id: tronish
kind: game
title: Tronish
summary: >-
  Classic 68K Mac Tron light-cycle arcade game by Sam Easterby-Smith (Fishie
  Software) featuring one- or two-player matches, a computer opponent, customisable
  keys, speed settings, and quirky aquatic backgrounds.
developer: Sam Easterby-Smith (Fishie Software)
publisher: Fishie Software
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 3a0ec4658
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Tronish 1.3.3 BinHex archive
      (Tronish 1.3.3/Tronish Folder/Tronish 1.3.3) on Classic 68K at 800x600 in 8-bit
      color. Boots cleanly to the splash window, clicks through to Tronish Controls,
      selects Medium speed, clicks Start Game, and steers Player 1 with q/p/a against the
      computer opponent across 386 frontend ticks (974 guest ticks) with zero
      budget-exhausted frames; collision detection and end-of-round scoring also verified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7548
runtime:
  executable_path: Tronish 1.3.3/Tronish Folder/Tronish 1.3.3
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8a6b0baae9793adb857a09b9667f40e400c97064d96ede956f59f5244cebfc26
    size_bytes: 324828
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/tronish-133.hqx
    - https://github.com/benletchford/systemless/issues/7548
    license: Freeware
    rights_holder: Sam Easterby-Smith
    permission: >-
      Freely redistributable release of Tronish 1.3.3 submitted directly by author
      Sam Easterby-Smith to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing Tronish 1.3.3/Tronish Folder/Tronish 1.3.3
      (324,828 bytes, SHA-256
      8a6b0baae9793adb857a09b9667f40e400c97064d96ede956f59f5244cebfc26).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 888b09902d9263891c1794a0b8337e342bc3ff2d59bfcbe39edf9bb8f31fbd66
    size_bytes: 8765
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7548
    rights_holder: Sam Easterby-Smith
    permission: >-
      Fresh Systemless capture from the freely redistributable Tronish 1.3.3
      Macintosh application.
    notes: >-
      778-by-558 content-only gameplay capture of Tronish 1.3.3 on Classic 68K
      showing Player 1 and computer light-cycle trails over the aquatic background with no
      menu bar, window frame, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/tronish-133.hqx
- https://github.com/benletchford/systemless/issues/7548
---

![Tronish gameplay](https://assets.systemless.org/catalogue/media/sha256/88/888b09902d9263891c1794a0b8337e342bc3ff2d59bfcbe39edf9bb8f31fbd66.png)

Play **Tronish** (1999), the classic 68K Macintosh Tron light-cycle game by
**Sam Easterby-Smith (Fishie Software)**. Guide your coloured line around the
arena against the computer or a second player, tweak speed and display options,
or doodle in Etch a sketch! mode.

## Getting Started

- Click the opening splash window to open **Tronish Controls**.
- Choose **Fast**, **Medium**, or **Slow** speed and **One Player** or **Two
  Players**, then click **Start Game**.
- Default Player 1 keys are **Q** (Up), **A** (Down), **O** (Left), and **P**
  (Right); click **Change keys** in Tronish Controls to customise them.
