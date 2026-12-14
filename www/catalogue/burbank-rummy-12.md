---
id: burbank-rummy-12
kind: game
title: Burbank Rummy 1.2
summary: >-
  Classic Macintosh 68K card game by Scott A. Henderson combining classic Rummy
  with elements of Canasta and Oklahoma Gin against a computer opponent.
developer: Scott A. Henderson
publisher: Scott A. Henderson
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: d17eef1f5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Burbank Rummy 1.2 BinHex
      archive (Burbank Rummy 1.2/Burbank Rummy 1.2) on Classic 68K at 640x480. Dismisses the
      registration dialog (Not yet), selects Single player, starts a new game via File
      -> New, declines the initial discard (No -> OK), draws 7 of Clubs from the stock
      pile (hand 7 to 8), discards Ace of Hearts, and observes the computer opponent
      complete its turn and discard 7 of Hearts across 705 frontend ticks (1,305 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7588
runtime:
  executable_path: Burbank Rummy 1.2/Burbank Rummy 1.2
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: d01514b7debc736bfb25e4079230a09fe9a6e3d2fbe7fdc36e34adb825e5bca5
    size_bytes: 776368
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/burbank-rummy-12.hqx
    - https://github.com/benletchford/systemless/issues/7588
    license: Shareware
    rights_holder: Scott A. Henderson
    permission: >-
      Author-submitted shareware demo explicitly uploaded by Scott A. Henderson
      (ScottH17@aol.com) to the Info-Mac archive for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Burbank Rummy 1.2 for
      Classic 68K Macintosh (776,368 bytes, SHA-256
      d01514b7debc736bfb25e4079230a09fe9a6e3d2fbe7fdc36e34adb825e5bca5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 5435e801895a8ad63ed94a9a07bb6dd9888ababfd625f41d83973ed4f81cbe04
    size_bytes: 2518
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7588
    rights_holder: Scott A. Henderson
    permission: >-
      Fresh Systemless capture from the freely redistributable Burbank Rummy 1.2
      Macintosh shareware application.
    notes: >-
      640-by-460 content-only Classic 68K gameplay capture showing an active
      single-player hand in progress after drawing from the stock pile, discarding, and the
      computer opponent completing its turn, excluding the Classic Mac menu bar and host
      UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/burbank-rummy-12.hqx
- https://github.com/benletchford/systemless/issues/7588
---

Play **Burbank Rummy 1.2** (1999), **Scott A. Henderson's** classic Macintosh
68K rummy card game blending traditional Rummy with elements of Canasta and
Oklahoma Gin. Draw from the stock or discard pile, form melds, and outscore the
computer opponent across hands.

![Burbank Rummy 1.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/54/5435e801895a8ad63ed94a9a07bb6dd9888ababfd625f41d83973ed4f81cbe04.png)

## Getting Started

- Click **Not yet** on the startup registration dialog and choose **Single** for
  a single-player match against the computer.
- Choose **File → New** to deal a hand.
- Drag cards from the stock or discard pile into your hand to draw, and drag a
  card from your hand onto the discard pile to end your turn.
