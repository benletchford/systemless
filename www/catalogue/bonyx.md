---
id: bonyx
kind: game
title: bonYx
summary: >-
  Classic 1999 68K Macintosh color-matching puzzle game by René Bauer (Imp89)
  where you click shaded stones to shift and align matching colors across
  progressively trickier levels.
developer: René Bauer (Imp89)
publisher: René Bauer (Imp89)
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 2c5cfcb9d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bonYx 2.02 BinHex archive
      (bonYx 2.02/bonYx2.02) on Classic 68K at 800x600 in 8-bit color. Boots cleanly to the
      bonYx 2 title screen and main menu, opens the Info screen, starts Level 1 via
      play, and responds to mouse clicks to shift and drop colored stones across 670
      frontend ticks (1,270 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7554
runtime:
  executable_path: bonYx 2.02/bonYx2.02
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: c08fac9c95ef3d9d139cddf3aa89a51fcf08810ca7fb37a39db84aaa30abfa2b
    size_bytes: 1010768
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bonyx-202.hqx
    - https://github.com/benletchford/systemless/issues/7554
    license: Shareware
    rights_holder: René Bauer (Imp89)
    permission: >-
      Freely redistributable 4-level shareware demo of bonYx 2.02 submitted directly
      by author René Bauer (imp89@kagi.com) to the Info-Mac archives on 19 August 1999.
    notes: >-
      Original BinHex 68K archive containing bonYx 2.02/bonYx2.02 (1,010,768 bytes,
      SHA-256 c08fac9c95ef3d9d139cddf3aa89a51fcf08810ca7fb37a39db84aaa30abfa2b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d76a0bb7a54eb1e489cc04d966ce947281ad6a3b8845c02607dce65d2780757e
    size_bytes: 41084
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7554
    rights_holder: René Bauer (Imp89)
    permission: >-
      Fresh Systemless capture from the freely redistributable bonYx 2.02 Macintosh
      application.
    notes: >-
      640-by-330 content-only gameplay capture of bonYx 2.02 Level 1 on Classic 68K
      showing the colored stone stack, glowing hand cursor, golden background artwork,
      and bottom bar with no menu bar, window frame, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bonyx-202.hqx
- https://github.com/benletchford/systemless/issues/7554
---

![bonYx gameplay](https://assets.systemless.org/catalogue/media/sha256/d7/d76a0bb7a54eb1e489cc04d966ce947281ad6a3b8845c02607dce65d2780757e.png)

Play **bonYx** (1999), the classic 68K Macintosh color-matching stone puzzle
game by **René Bauer (Imp89)**. Click shaded stones in the stack to slide and
drop them until you line up all the stones of each color to advance through the
levels.

## Getting Started

- Click **play** on the title screen to start Level 1 of the 4-level shareware
  demo.
- Click stones with the mouse to shift them out of the stack and align matching
  colors.
- Press **Space** or **Esc** during gameplay to pause or return to the menu.
