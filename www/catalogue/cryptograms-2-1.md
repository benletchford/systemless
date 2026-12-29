---
id: cryptograms-2-1
kind: game
title: "Cryptograms! 2.1"
summary: >-
  Classic 68K Macintosh cryptogram word puzzle game and puzzle creator by Mark
  Jordan (Country Road Software) featuring live letter substitution, frequency
  tables, hints, and bundled sample puzzles.
developer: Mark Jordan (Country Road Software)
publisher: Country Road Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "Cryptograms!/Cryptograms! v2.1"
  screen_size:
  - 640
  - 480
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: f11d43fb3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged cryptograms.hqx archive
      on 68K at 640x480 (Cryptograms!/Cryptograms! v2.1). Double-clicks
      A. Sample Puzzle in Play Mode to load the 151-letter cryptogram, types
      T, H, I, S to decode the first word (CVTF -> THIS) with live blue letter
      substitution across the grid, and advances the elapsed timer to 0:02
      across 241 frontend ticks (841 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9078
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
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cryptograms.hqx
    - https://github.com/benletchford/systemless/issues/9078
    license: Shareware (Mark Jordan / Country Road Software / Info-Mac)
    rights_holder: Mark Jordan (Country Road Software)
    permission: >-
      Author-submitted classic Macintosh shareware puzzle game
      (From: mjordan@npcc.net) distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive cryptograms.hqx (460,674 bytes,
      SHA-256 a719a29d3813aec0716ce365e9c78ac17d71135494ab8e67cf106c59f34c27fc)
      containing the 68K application Cryptograms!/Cryptograms! v2.1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/cryptograms-2-1/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9078
    license: Shareware (Mark Jordan / Country Road Software / Info-Mac)
    rights_holder: Mark Jordan (Country Road Software)
    permission: >-
      Captured from the unchanged cryptograms.hqx archive running in Systemless
      on 68K.
    notes: >-
      Content-only 632x434 gameplay screenshot of Cryptograms! 2.1 in Play Mode
      decoding the bundled Sample Puzzle with live blue letter substitutions
      and elapsed timer active.
---

**Cryptograms! 2.1** is a classic 68K Macintosh cryptogram word puzzle game and
puzzle creator by **Mark Jordan (Country Road Software)**.

Players can solve encoded quotation puzzles on-screen with live letter
substitution, letter-frequency tables, optional hints, and an elapsed timer, or
switch to Edit Mode to encode and create their own cryptogram puzzle sets.

![Cryptograms! 2.1 gameplay](incoming/cryptograms-2-1/screenshot.png)
