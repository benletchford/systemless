---
id: alans-euchre-1-0
kind: game
title: "Alan's Euchre 1.0"
summary: >-
  Classic PowerPC Macintosh color card game implementing four-player Euchre
  against computer opponents with trump bidding, dealer discard, and trick play.
developer: Alan Ewalt
publisher: Ewalt Enterprises, Inc.
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
runtime:
  executable_path: "Alan's Euchre (PPC)/Alan's Euchre (PPC)"
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 63405c4cc
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged alans-euchre-ppc.hqx
      archive on PowerPC at 800x600 (Alan's Euchre (PPC)/Alan's Euchre (PPC)).
      Boots to the About Euchre dialog and full-color Euchre table, dismisses
      the dialog to the trump bidding prompt, selects Spades as trump, drops
      the Ace of Diamonds to pick up the Jack of Spades, and receives all three
      computer plays onto the table across 405 frontend ticks (405 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9086
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/alans-euchre-ppc.hqx
    expected_sha256: deaa84a536ee3285380f5c5bfe3d31a0defb3ffe86ab76eed1b7523e04597dbd
    expected_size: 308732
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/alans-euchre-ppc.hqx
    - https://github.com/benletchford/systemless/issues/9086
    license: Shareware (Alan Ewalt / Info-Mac)
    rights_holder: Alan Ewalt (Ewalt Enterprises, Inc.)
    permission: >-
      Author-submitted classic Macintosh shareware card game
      (From: ewalt@apple.com) distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive alans-euchre-ppc.hqx (308,732 bytes,
      SHA-256 deaa84a536ee3285380f5c5bfe3d31a0defb3ffe86ab76eed1b7523e04597dbd)
      containing the PowerPC application Alan's Euchre (PPC).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/alans-euchre-1-0/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9086
    license: Shareware (Alan Ewalt / Info-Mac)
    rights_holder: Alan Ewalt (Ewalt Enterprises, Inc.)
    permission: >-
      Captured from the unchanged alans-euchre-ppc.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 600x400 gameplay screenshot of Alan's Euchre 1.0 showing the
      textured blue card table, trump indicator, played trick cards, and player
      hand.
---

**Alan's Euchre 1.0** is a classic PowerPC Macintosh shareware card game written
by **Alan Ewalt** (Ewalt Enterprises, Inc.) and submitted to the Info-Mac
Archive.

Players compete in four-player Euchre against three computer opponents with full
color cards, trump bidding, dealer discard, and trick play.

![Alan's Euchre 1.0 gameplay](incoming/alans-euchre-1-0/screenshot.png)
