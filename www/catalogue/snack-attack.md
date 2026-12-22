---
id: snack-attack
kind: game
title: Snack Attack 1.0.0
summary: >-
  Classic 68K Macintosh color roll-and-move picnic board game for 1 to 4
  players by Jean M. Wakefield (TJMW Enterprises, LLC) where picnic friends
  race to rescue Sweet Chips from Burger Kong.
developer: Jean M. Wakefield (TJMW Enterprises, LLC)
publisher: TJMW Enterprises, LLC
year: 1998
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
    systemless_version: 9b7a607e2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Snack Attack 1.0.0 BinHex
      archive (Snack Attack ƒ/Snack Attack) on 68K. Dismisses the Gepetto's
      Workshop splash and 30-day shareware notice (Not Yet), advances through
      the title screen and character roster, selects Cheese Man (Human) and Hot
      Dog Harry (Computer), clicks GO to enter the picnic board, rolls the
      ketchup bottle with Space (squirting 3), advances Hot Dog Harry along the
      path, and transitions the active turn indicator to Cheese Man across
      2,925 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8737
runtime:
  executable_path: Snack Attack ƒ/Snack Attack
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/snack-attack.hqx
    expected_sha256: 1ce93c257b670ca71ec128b17d1cc448884321dbb5a7752336d23a2a727e29fa
    expected_size: 2104681
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/snack-attack.hqx
    - https://github.com/benletchford/systemless/issues/8737
    license: Shareware
    rights_holder: TJMW Enterprises, LLC
    permission: >-
      Freely redistributable classic Macintosh shareware game by Jean M.
      Wakefield (TJMW Enterprises, LLC), submitted to the Info-Mac archives
      (/info-mac/game/brd/).
    notes: >-
      Original BinHex archive containing Snack Attack ƒ/Snack Attack
      (2,104,681 bytes, SHA-256
      1ce93c257b670ca71ec128b17d1cc448884321dbb5a7752336d23a2a727e29fa).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/snack-attack/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8737
    rights_holder: TJMW Enterprises, LLC
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Snack
      Attack 1.0.0 classic Macintosh application.
    notes: >-
      Content-only 640x480 gameplay capture of Snack Attack 1.0.0 on 68K
      showing the illustrated picnic board, the ketchup bottle squirting a 3,
      Hot Dog Harry and Cheese Man on the board, and the left-side controls
      with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/snack-attack.hqx
- https://github.com/benletchford/systemless/issues/8737
---

![Snack Attack 1.0.0 gameplay](incoming/snack-attack/screenshot.png)

Join Hot Dog Harry, Cheese Man, Gidget Grape, and Bugaloo in **Snack Attack
1.0.0**, a colorful 68K Macintosh roll-and-move board game by **Jean M.
Wakefield** (**TJMW Enterprises, LLC**). Race up the picnic board to rescue
Sweet Chips from the evil Burger Kong, with support for 1 to 4 human or
computer players.

## Getting Started

- Click through the **Gepetto's Workshop** splash screen and click **Not Yet**
  on the 30-day shareware notice.
- Click the title screen and pick up to four **Human** or **Computer** players,
  then click **GO** to begin.
- Press **Space** (or click the ketchup bottle) to roll and advance along the
  picnic trail.
