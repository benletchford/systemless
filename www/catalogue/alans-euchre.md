---
id: alans-euchre
kind: game
title: Alan's Euchre 1.0
summary: Bid for trump and play Euchre against three computer opponents.
developer: Alan Ewalt
publisher: Ewalt Enterprises, Inc.
year: 1998
architectures:
- 68k
- ppc
default_architecture: 68k
category: Strategy
aliases:
- /alans-euchre-1-0
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 93de978da
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged alans-euchre-68k.hqx archive on
      classic 68K (--prefer-classic-68k) at 800x600. Dismisses the color-depth prompt
      and About Euchre dialog, selects Spades as trump, discards the Ace of Diamonds to
      pick up the Jack of Spades, and plays the 10 of Diamonds to resolve trick 1
      (partner wins trick 1 and leads the Ace of Hearts into trick 2) across 805 frontend
      ticks (1,400 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8171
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
runtime:
  executable_path: Alan's Euchre (68k)/Alan's Euchre (68k)
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 681ad4b9063b5cc9371336b558f975213c61183aca5b7958f13ffa0109239253
    size_bytes: 288118
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/alans-euchre-68k.hqx
    - https://github.com/benletchford/systemless/issues/8171
    license: Shareware
    rights_holder: Alan Ewalt
    permission: >-
      Author-submitted shareware explicitly uploaded by Alan Ewalt (ewalt@apple.com)
      to the Info-Mac Archive for public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive alans-euchre-68k.hqx (288,118 bytes,
      SHA-256 681ad4b9063b5cc9371336b558f975213c61183aca5b7958f13ffa0109239253)
      containing Alan's Euchre 1.0 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 69720a01450362898819b4caaad502bdbd01efcd8c51b874814e3a243265b3c7
    size_bytes: 497681
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8171
    rights_holder: Alan Ewalt
    permission: >-
      Fresh Systemless capture from the freely redistributable Alan's Euchre 1.0
      Info-Mac shareware distribution.
    notes: >-
      800-by-600 content-only Classic 68K gameplay capture showing Alan's Euchre
      during trick 1 with Spades set as trump, three cards played to the center trick, and
      the player's five-card hand ready to play.
- id: archive-ppc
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
    permission: 'Author-submitted classic Macintosh shareware card game (From: ewalt@apple.com)
      distributed via the Info-Mac Archive.'
    notes: Original BinHex-encoded archive alans-euchre-ppc.hqx (308,732 bytes, SHA-256 deaa84a536ee3285380f5c5bfe3d31a0defb3ffe86ab76eed1b7523e04597dbd)
      containing the PowerPC application Alan's Euchre (PPC).
- id: capture-alans-euchre-1-0
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/alans-euchre/alans-euchre-1-0.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9086
    license: Shareware (Alan Ewalt / Info-Mac)
    rights_holder: Alan Ewalt (Ewalt Enterprises, Inc.)
    permission: Captured from the unchanged alans-euchre-ppc.hqx archive running in Systemless
      on PowerPC.
    notes: Content-only 600x400 gameplay screenshot of Alan's Euchre 1.0 showing the textured
      blue card table, trump indicator, played trick cards, and player hand.
architecture_archives:
  68k: archive
  ppc: archive-ppc
architecture_runtime:
  ppc:
    executable_path: Alan's Euchre (PPC)/Alan's Euchre (PPC)
    screen_size:
    - 800
    - 600
---

![Alan's Euchre 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/69/69720a01450362898819b4caaad502bdbd01efcd8c51b874814e3a243265b3c7.png)

**Alan's Euchre 1.0** is a 1998 Classic Macintosh Euchre card game by Alan Ewalt
featuring three computer opponents, trump bidding, going-alone play, hand
history, and high score tracking.

Choose whether to order up the turned card as trump or pass, discard when
dealing, and click cards in your hand to play each trick.

Choose 68K or PowerPC before launching to use the original archive for that processor.
