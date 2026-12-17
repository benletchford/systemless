---
id: alans-euchre
kind: game
title: Alan's Euchre 1.0
summary: >-
  Classic 1998 Macintosh Euchre card game by Alan Ewalt with three
  computer-controlled opponents, trump bidding, going-alone play, hand history, and color playing
  cards.
developer: Alan Ewalt
publisher: Ewalt Enterprises, Inc.
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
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
---

![Alan's Euchre 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/69/69720a01450362898819b4caaad502bdbd01efcd8c51b874814e3a243265b3c7.png)

**Alan's Euchre 1.0** is a 1998 Classic Macintosh Euchre card game by Alan Ewalt
featuring three computer opponents, trump bidding, going-alone play, hand
history, and high score tracking.

Choose whether to order up the turned card as trump or pass, discard when
dealing, and click cards in your hand to play each trick.
