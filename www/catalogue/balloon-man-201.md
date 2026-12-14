---
id: balloon-man-201
kind: game
title: Balloon Man 2.0.1
summary: >-
  Classic Macintosh 256-color space arcade game by Helge Krabye (Zirk Studios)
  where you fly a balloon through space collecting computer disks while dodging
  sharp stars.
developer: Helge Krabye (Zirk Studios)
publisher: Zirk Studios
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 2bc1c966b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Balloon Man 2.0.1 BinHex archive
      (balloon-man-201.hqx) on Classic 68K. Boots through the Zirk Studios / Balloon Man
      animated intro to the 640x480 main menu, clicks START to reach Level 1, begins
      active gameplay on Return, moves the balloon with arrow keys while sharp stars and
      collectible floppy disks fly across the starfield, and runs 1,290 frontend ticks
      (1,890 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7661
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/balloon-man-201.hqx
    expected_sha256: 25eb0fe76fba3b1dbf40fee270ef091ad83c356060ed9678867dc39f59f59e2f
    expected_size: 2522411
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/balloon-man-201.hqx
    - https://github.com/benletchford/systemless/issues/7661
    license: Shareware
    rights_holder: Helge Krabye (Zirk Studios)
    permission: >-
      Shareware / emailware release submitted directly by the author
      (helge.krabye@login.eunet.no) to the public Info-Mac archive
      (/info-mac/game/arc/balloon-man-201.hqx) with explicit permission for public
      distribution and Info-Mac CD-ROM inclusion.
    notes: >-
      Original BinHex-encoded Compact Pro archive containing Balloon Man 2.0.1
      (2,522,411 bytes, SHA-256
      25eb0fe76fba3b1dbf40fee270ef091ad83c356060ed9678867dc39f59f59e2f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/balloon-man-201/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7661
    rights_holder: Helge Krabye (Zirk Studios)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Balloon Man
      2.0.1 Macintosh distribution.
    notes: >-
      640-by-480 content-only Classic 68K gameplay capture showing Balloon Man 2.0.1
      in Level 1 with the red balloon flying in space alongside an incoming sharp star
      and collectible floppy disk, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/balloon-man-201.hqx
- https://github.com/benletchford/systemless/issues/7661
---

![Balloon Man 2.0.1 gameplay](incoming/balloon-man-201/gameplay.png)

Balloon Man 2.0.1 is a classic Macintosh 256-color space arcade game created by
Helge Krabye (Zirk Studios). Guide the balloon through space collecting computer
disks to advance through levels while dodging sharp stars. The unregistered
emailware release includes the first three levels on the easiest difficulty.
