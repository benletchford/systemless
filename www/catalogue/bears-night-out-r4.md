---
id: bears-night-out-r4
kind: game
title: "A Bear's Night Out (Release 4)"
summary: >-
  Classic Macintosh interactive fiction adventure by David Dyte (packaged with
  MaxZip 1.7.4 by Andrew Plotkin), in which you play as a teddy bear waking up
  in the middle of the night to explore the house.
developer: "David Dyte"
publisher: "David Dyte"
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 919dd6beb
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (bears-night-out-r4.hqx, A Bear's Night Out Release 4) on PowerPC at
      800x600. Boots cleanly to the MaxZip intro screen, advances via Space to
      Bedroom (on the big bed) with Moves: 1, and responds to typed i
      (inventory) and l (look) commands (Moves: 3) with zero budget-exhausted
      frames across 257 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9507
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 919dd6beb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (bears-night-out-r4.hqx, A Bear's Night Out Release 4) on Classic 68K at
      800x600. Passes the same intro, Space, i, and l gameplay sequence with
      zero budget-exhausted frames across 257 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9507
runtime:
  executable_path: "A Bear's Night Out"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/bears-night-out-r4.hqx
    expected_sha256: cbca9fdb68a413c4e66b498cb56209e13ed0f44c10f0078659021f0afdbe99e6
    expected_size: 294637
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/bears-night-out-r4.hqx
    - https://github.com/benletchford/systemless/issues/9507
    license: Freeware (submitted to Info-Mac)
    rights_holder: "David Dyte"
    permission: >-
      Freely distributed interactive fiction release packaged with MaxZip 1.7.4
      and submitted to the Info-Mac Archive (/info-mac/game/adv/bears-night-out-r4.hqx)
      by Andrew Plotkin (erkyrath@netcom.com).
    notes: >-
      Original BinHex archive bears-night-out-r4.hqx (294,637 bytes, SHA-256
      cbca9fdb68a413c4e66b498cb56209e13ed0f44c10f0078659021f0afdbe99e6),
      containing the fat (PowerPC + 68K) A Bear's Night Out standalone MaxZip
      application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bears-night-out-r4/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9507
    license: Freeware (submitted to Info-Mac)
    rights_holder: "David Dyte"
    permission: >-
      Fresh Systemless capture from the unchanged bears-night-out-r4.hqx
      archive.
    notes: >-
      Content-only capture of A Bear's Night Out (Release 4) on PowerPC showing
      the MaxZip status and story windows in the Bedroom after inventory and
      look commands.
---

![A Bear's Night Out gameplay screenshot showing the Bedroom scene in MaxZip](incoming/bears-night-out-r4/screenshot.png)

*A Bear's Night Out* (Release 4, 1998) is an acclaimed interactive fiction
story by David Dyte, packaged as a standalone fat-binary Macintosh application
using Andrew Plotkin's MaxZip 1.7.4. Playing as a teddy bear who wakes up in
the middle of the night while his owner David is asleep, you explore the house
and solve gentle puzzles.

## Controls

- Press **Space** at the opening screen to begin.
- Type standard interactive fiction commands (such as `look` / `l`,
  `inventory` / `i`, `west` / `w`, `northwest` / `nw`, or `help`) and press
  **Return**.
