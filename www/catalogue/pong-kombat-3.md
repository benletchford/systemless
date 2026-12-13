---
id: pong-kombat-3
kind: game
title: Pong Kombat 3
summary: >-
  Classic Macintosh Pong parody of Mortal Kombat 3 by Brandon Kuroda. Choose from
  nine character-themed paddles, each with special moves and fatalities, and
  battle across digitized arenas.
developer: Brandon Kuroda
publisher: Krappy Software
year: 1996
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
    systemless_version: 043581dba
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Pong Kombat 3 v2.0 BinHex
      archive (PK3 2.0 ƒ/PK3 2.0) on 68K at 640x480 in 8-bit color depth. Advances past the
      PK3 PRESS START title screen with Space, confirms Shang Tsung on Choose Your
      Paddle with 1, enters the digitized desert arena against Sindel (FIGHT!), and plays
      active match frames with paddle movement and health bar damage across 882 frontend
      ticks (1,482 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7527
runtime:
  executable_path: PK3 2.0 ƒ/PK3 2.0
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 03a47cd6a1ea35db4f898d91614dbffc2ef7e0a59c34f3622251ccc8e9038c55
    size_bytes: 4208275
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/pong-kombat-3-20.hqx
    - https://github.com/benletchford/systemless/issues/7527
    license: Shareware
    rights_holder: Brandon Kuroda
    permission: >-
      Freely redistributable shareware version of Pong Kombat 3 v2.0 submitted
      directly to the Info-Mac archives by author Brandon Kuroda.
    notes: >-
      Original BinHex archive containing PK3 2.0 ƒ/PK3 2.0 (4,208,275 bytes, SHA-256
      03a47cd6a1ea35db4f898d91614dbffc2ef7e0a59c34f3622251ccc8e9038c55).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 28403f0f811b4b35a783121b572368a7d927584b02752dbe269f77ac0b5e4366
    size_bytes: 455928
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7527
    rights_holder: Brandon Kuroda
    permission: >-
      Fresh Systemless capture from the freely redistributable Pong Kombat 3 v2.0
      Macintosh application.
    notes: >-
      640-by-480 content-only gameplay capture of Pong Kombat 3 (v2.0) on 68K in 256
      colors showing Shang Tsung versus Sindel in the digitized desert arena with
      FIGHT!, both character paddles, and top health bars, with no Classic Mac menu bar,
      window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/pong-kombat-3-20.hqx
- https://github.com/benletchford/systemless/issues/7527
---

![Pong Kombat 3 gameplay](https://assets.systemless.org/catalogue/media/sha256/28/28403f0f811b4b35a783121b572368a7d927584b02752dbe269f77ac0b5e4366.png)

Play **Pong Kombat 3** (v2.0, 1996), the classic Macintosh *Mortal Kombat 3*
parody of *Pong* by **Brandon Kuroda**. Pick from nine character-themed paddles
inspired by Mortal Kombat 3 fighters, each with special moves and fatalities,
and face off across digitized arenas.

## Getting Started

- Press **Space** on the **PRESS START** title screen to enter **Choose Your
  Paddle**.
- Move Player 1's selector with **E** / **S** / **D** / **F** and press **1** to
  confirm your paddle.
- Use the movement keys during the match to deflect the ball, unleash special
  moves, and drain your opponent's health bar.
