---
id: cryptograms-21
kind: game
title: "Cryptograms! 2.1"
summary: >-
  Classic Macintosh 68K word puzzle game by Mark Jordan (Country Road
  Software) for creating and solving encoded quotation cryptograms on screen
  with frequency tables, hints, and an elapsed timer.
developer: Mark Jordan
publisher: Country Road Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "Cryptograms!/Cryptograms! v2.1"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 03cdf1acb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged cryptograms.hqx archive
      on Classic 68K (Cryptograms!/Cryptograms! v2.1). Boots cleanly to the
      main Cryptograms! window in Play Mode, loads the 151-letter Sample
      Puzzle on click, substitutes typed cipher letters (t, h, e) across the
      grid in blue, and ticks the elapsed timer across 350 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8987
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cryptograms.hqx
    expected_sha256: a719a29d3813aec0716ce365e9c78ac17d71135494ab8e67cf106c59f34c27fc
    expected_size: 460674
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cryptograms.hqx
    - https://github.com/benletchford/systemless/issues/8987
    license: Shareware (Author-submitted to Info-Mac)
    rights_holder: Mark Jordan (Country Road Software)
    permission: >-
      Author-submitted release uploaded directly to the Info-Mac archive by
      Mark Jordan (mjordan@npcc.net) of Country Road Software.
    notes: >-
      Original BinHex-encoded archive cryptograms.hqx (460,674 bytes,
      SHA-256 a719a29d3813aec0716ce365e9c78ac17d71135494ab8e67cf106c59f34c27fc),
      containing Cryptograms!/Cryptograms! v2.1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/cryptograms-21/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8987
    license: Shareware (Author-submitted to Info-Mac)
    rights_holder: Mark Jordan (Country Road Software)
    permission: >-
      Captured from the unchanged cryptograms.hqx archive running in
      Systemless.
---

![Cryptograms! 2.1 gameplay](incoming/cryptograms-21/screenshot.png)

**Cryptograms! 2.1** is a classic 68K Macintosh word puzzle game by Mark
Jordan (Country Road Software). Load an encoded quotation in Play Mode,
substitute letters across the cipher grid using the keyboard or mouse, and
use the built-in frequency table and hints to crack the quote.
