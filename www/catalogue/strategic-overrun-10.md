---
id: strategic-overrun-10
kind: game
title: Strategic Overrun 1.0
summary: >-
  Classic 68K Macintosh color hex-grid tactical wargame by Eric Anderson and
  Erik Chen (Pfoo Productions) where two players maneuver infantry, armor,
  artillery, and helicopters across varied terrain to overrun the enemy.
developer: Eric Anderson and Erik Chen
publisher: Pfoo Productions
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 7fe75dc57
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Strategic Overrun 1.0
      BinHex archive (Strategic Overrun 1.0 ƒ/Strategic Overrun 1.0) on 68K.
      Boots cleanly, starts a new game via File -> New Game... using the
      bundled Medley scenario, renders the color hexagonal battlefield map and
      unit panel, selects the Infantry unit via (N)ext Piece (displaying
      Strength/Experience/Fatigue/Entrench bars and enabling Move/Entrench),
      and switches to Player Two's turn via End(T)urn across 365 frontend ticks
      (912 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8782
runtime:
  executable_path: Strategic Overrun 1.0 ƒ/Strategic Overrun 1.0
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/strategic-overrun-10.hqx
    expected_sha256: c853fda860de1467cc04dd05dcb038721c1cdce861f3293da2ee7c96453dd167
    expected_size: 779380
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/strategic-overrun-10.hqx
    - https://github.com/benletchford/systemless/issues/8782
    license: Shareware
    rights_holder: Pfoo Productions
    permission: >-
      Freely redistributable classic Macintosh shareware game ("This game is
      SHAREWARE. If you like this, please send us $5 or whatever you can
      spare.") distributed in the Info-Mac archives (/info-mac/game/brd/).
    notes: >-
      Original BinHex archive containing Strategic Overrun 1.0 and bundled
      scenarios (779,380 bytes, SHA-256
      c853fda860de1467cc04dd05dcb038721c1cdce861f3293da2ee7c96453dd167).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/strategic-overrun-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8782
    rights_holder: Pfoo Productions
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Strategic Overrun 1.0 classic Macintosh application.
    notes: >-
      Content-only 794x555 gameplay capture of Strategic Overrun 1.0 on 68K
      showing the Medley scenario battlefield with the green Infantry unit
      selected and its status panel active, with no Classic Mac menu bar or
      window title bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/strategic-overrun-10.hqx
- https://github.com/benletchford/systemless/issues/8782
---

![Strategic Overrun 1.0 gameplay](incoming/strategic-overrun-10/screenshot.png)

Command infantry, tanks, artillery, and helicopters across a hexagonal
battlefield in **Strategic Overrun 1.0**, a 1996 68K Macintosh turn-based
strategy wargame by **Eric Anderson** and **Erik Chen** (**Pfoo Productions**).

## Getting Started

- Choose **File → New Game…** (`⌘N`) and select a bundled scenario (**Medley**
  or **Lumberjack**) to open the battlefield.
- Click a unit or press **(N)ext Piece** to select it, then use **(M)ove**,
  **(A)ttack**, and **(E)ntrench** to issue orders before clicking
  **End(T)urn**.
