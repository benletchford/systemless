---
id: freecell-10
kind: game
title: "FreeCell 1.0"
summary: >-
  1997 Macintosh 68K implementation of the classic FreeCell solitaire card game
  by Alberto Hung, featuring POV-Ray 3.0 rendered face cards, automatic
  foundation moves, and multi-card stack shortcuts.
developer: Alberto Hung
publisher: Alberto Hung
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 84e7c2b4e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged free-cell-10.hqx BinHex
      archive on 68K. Verified startup into the 614x420 "FreeCell for
      Macintosh" board window with all 52 cards dealt, moving Ace of Hearts to
      the home cell (auto-moving Ace of Diamonds and Ace of Spades), stacking
      2 of Hearts onto Ace of Hearts, moving King of Spades into a free cell,
      and invalid-move alert handling across 219 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9809
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/free-cell-10.hqx
    expected_sha256: a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e
    expected_size: 61799
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/free-cell-10.hqx
    - https://github.com/benletchford/systemless/issues/9809
    license: Shareware
    rights_holder: Alberto Hung
    permission: >-
      Freely redistributable Shareware ($10 registration fee) submitted
      directly by the author Alberto Hung to the Info-Mac archive on
      1997-06-26.
    notes: >-
      Original BinHex-encoded archive free-cell-10.hqx (61,799 bytes, SHA-256
      a97a43b80c4ffc71e2ef225dffe722db29c08f54f2d1d76ad215b77add76809e)
      containing FreeCell for Macintosh 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/freecell-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9809
    license: Shareware
    rights_holder: Alberto Hung
    permission: >-
      Captured from the unchanged free-cell-10.hqx archive running in
      Systemless on 68K.
    notes: >-
      614-by-420 content-only screenshot of FreeCell 1.0 running on 68K,
      showing the green-felt tableau, POV-Ray rendered face cards, King of
      Spades in a free cell, and foundations started with 2 of Hearts, Ace of
      Diamonds, and Ace of Spades.
---

![FreeCell 1.0 gameplay screenshot showing the green-felt card table, POV-Ray face cards, King of Spades in a free cell, and foundation piles](incoming/freecell-10/screenshot.png)

*FreeCell 1.0* (*FreeCell for Macintosh*) is a 1997 Macintosh 68K
implementation of the classic FreeCell solitaire card game by Alberto Hung,
built with CodeWarrior 9 C++ and POV-Ray 3.0 graphics. Players work to move
all 52 cards from eight tableau cascades onto four suit foundations using four
free cells as temporary storage, with automatic foundation moves and
click-to-move multi-card shortcuts.
