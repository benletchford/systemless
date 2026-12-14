---
id: battletanks-212
kind: game
title: BattleTanks 2.12.1
summary: >-
  Classic Macintosh artillery game by Niklas Frykholm where up to ten players
  battle across hilly terrain using sixteen different weapons, adjustable angle and
  power, and wind physics.
developer: Niklas Frykholm
publisher: Info-Mac
year: 1995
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
    systemless_version: 53fce762d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged BattleTanks 2.12.1 BinHex
      archive (battle-tanks-212.hqx) on Classic 68K. Boots to the 256-color artillery UI,
      starts a 2-player match via File -> New..., adjusts aiming angle, fires both
      players' turns via Tank -> FIRE!, and renders the hilly terrain, tanks, and impact
      craters across 475 frontend ticks (946 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7629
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
    sha256: 983ed243035bb06f4587067c707401bae35e9f3aed56d3e5872bf57e6f4ef1c5
    size_bytes: 73566
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/battle-tanks-212.hqx
    - https://github.com/benletchford/systemless/issues/7629
    license: Shareware
    rights_holder: Niklas Frykholm
    permission: >-
      Shareware submitted directly by the author Niklas Frykholm
      (nisfrm95@student.umu.se) to the public Info-Mac archive (/info-mac/game/arc/battle-tanks-212.hqx, 21
      February 1995) as part of the Niklas Frykholm ShareWare package ($5
      registration).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the BattleTanks 2.12.1
      Classic 68K application (73,566 bytes, SHA-256
      983ed243035bb06f4587067c707401bae35e9f3aed56d3e5872bf57e6f4ef1c5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e4f44eb6afbc168d0b061452a3ac35370032a2cec9d111b143cda6e0c3e964b1
    size_bytes: 3920
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7629
    rights_holder: Niklas Frykholm
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware BattleTanks
      2.12.1 Macintosh distribution.
    notes: >-
      800-by-580 content-only Classic 68K gameplay capture showing BattleTanks 2.12.1
      mid-match with two tanks on rolling green hills, impact craters from the first
      volley, and the aiming HUD, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/battle-tanks-212.hqx
- https://github.com/benletchford/systemless/issues/7629
---

![BattleTanks 2.12.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/e4/e4f44eb6afbc168d0b061452a3ac35370032a2cec9d111b143cda6e0c3e964b1.png)

BattleTanks 2.12.1 is a classic Macintosh artillery game by Niklas Frykholm for
up to ten players. Select a weapon from the sixteen-item arsenal, adjust your
firing angle and power to account for wind and terrain, and choose **FIRE!**
from the **Tank** menu to launch simultaneous volleys across the hills.
