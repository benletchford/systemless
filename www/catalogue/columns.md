---
id: columns
kind: game
title: Columns 1.0
summary: >-
  Classic falling-gem puzzle game for PowerPC and 68K Macintosh by Ron Packard
  and Greg Whitehead, where you arrange falling columns of colored jewels to
  match three or more in a row.
developer: Ron Packard & Greg Whitehead
publisher: Ron Packard & Greg Whitehead
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 52ffd2833
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Columns 1.0 BinHex fat
      archive on PowerPC. Boots cleanly to the title and High Scores screen,
      starts active gameplay via File -> New Game with the dragon hoard backdrop,
      live score HUD, and falling 3-gem columns, and lands and spawns subsequent
      columns cleanly across 380 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7790
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 52ffd2833
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Columns 1.0 BinHex fat
      archive on Classic 68K. Boots cleanly to the title and High Scores screen,
      starts active gameplay via File -> New Game, and handles keyboard input
      through the High Score entry dialog with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7790
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-ppc.hqx
    expected_sha256: 0ea3ea2cc3b17d7c266f8d4825b2aea777b29fa3f7bf30e924e14c64e29b8eb3
    expected_size: 256283
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-ppc.hqx
    - https://github.com/benletchford/systemless/issues/7790
    license: Shareware
    rights_holder: Ron Packard & Greg Whitehead
    permission: >-
      Author-submitted Info-Mac shareware distribution by Ron Packard and Greg
      Whitehead (blaster@best.com, May 1995; About box confirms $8 shareware /
      free emailware).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat (PowerPC and
      68K) Columns 1.0 application (256,283 bytes, SHA-256
      0ea3ea2cc3b17d7c266f8d4825b2aea777b29fa3f7bf30e924e14c64e29b8eb3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/columns/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7790
    rights_holder: Ron Packard & Greg Whitehead
    permission: >-
      Fresh Systemless capture from the freely redistributable Columns 1.0
      Macintosh shareware distribution.
    notes: >-
      452-by-418 content-only PowerPC gameplay capture showing active falling
      gem columns, dragon hoard backdrop, live score HUD, and no Classic Mac
      menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/columns-ppc.hqx
- https://github.com/benletchford/systemless/issues/7790
---

Columns 1.0 is a classic falling-gem puzzle game for PowerPC and 68K Macintosh
by Ron Packard and Greg Whitehead. Arrange falling vertical columns of colored
jewels to match three or more of the same gem horizontally, vertically, or
diagonally, with configurable 4-, 5-, or 6-gem difficulty levels and optional
next-piece preview.
