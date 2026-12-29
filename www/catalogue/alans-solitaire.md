---
id: alans-solitaire
kind: game
title: "Alan's Solitaire 1.03"
summary: >-
  1998 classic Macintosh PowerPC shareware pyramid solitaire card game by Alan
  Ewalt where you clear all 28 cards from the pyramid by matching sequential
  ranks against the top discard card, with hints, auto-play, and player
  statistics.
developer: "Alan Ewalt"
publisher: "Ewalt Enterprises, Inc."
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 326bbf52b
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Alan's Solitaire 1.03
      BinHex archive (Alan’s Solitaire 1.0.3/Solitaire) on PowerPC at 800x600.
      Boots cleanly to the About Solitaire dialog and pyramid board, dismisses
      the About dialog, deals a fresh pyramid with Deal, plays the Queen of
      Spades from the bottom row onto the Jack of Diamonds (updating the board
      counter from 28 to 27 cards left and uncovering the Queen of Hearts), and
      responds to Hit across 230 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9435
runtime:
  executable_path: "Alan’s Solitaire 1.0.3/Solitaire"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/alans-solitaire-103.hqx
    expected_sha256: 4b170e7ad7799ce668b2758ac2a4c8ef4a8247923651a07207e8e4cd8ac59833
    expected_size: 210584
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/alans-solitaire-103.hqx
    - https://github.com/benletchford/systemless/issues/9435
    license: Shareware
    rights_holder: "Alan Ewalt"
    permission: >-
      Author-submitted classic Macintosh shareware uploaded directly by Alan
      Ewalt (aewalt@aol.com) to the Info-Mac Archive (/info-mac/game/) for
      public redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive alans-solitaire-103.hqx (210,584
      bytes, SHA-256 4b170e7ad7799ce668b2758ac2a4c8ef4a8247923651a07207e8e4cd8ac59833)
      containing Alan's Solitaire 1.0.3 for PowerPC Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/alans-solitaire/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9435
    license: Shareware
    rights_holder: "Alan Ewalt"
    permission: >-
      Fresh Systemless capture from the unchanged Alan's Solitaire 1.03
      Info-Mac shareware distribution.
    notes: >-
      600x400 content-only PowerPC gameplay capture showing the pyramid card
      layout after playing the Queen of Spades onto the discard pile (27 cards
      left on the board, 23 cards left in the deck).
---

![Alan's Solitaire 1.03 gameplay](incoming/alans-solitaire/screenshot.png)

**Alan's Solitaire 1.03** is a 1998 PowerPC Macintosh pyramid solitaire card
game by Alan Ewalt (Ewalt Enterprises, Inc.).

Clear all 28 cards from the pyramid by clicking exposed cards one rank higher
or lower than the active discard card, or click **Hit** to draw the next card
from the deck. Includes hints, auto-play, deck preview, and player win/loss
statistics.
