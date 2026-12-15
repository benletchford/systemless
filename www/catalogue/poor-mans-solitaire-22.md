---
id: poor-mans-solitaire-22
kind: game
title: Poor Man's Solitaire 2.2
summary: >-
  Classic Macintosh fat-binary (PowerPC and 68K) shareware solitaire collection
  by Mike Perry (Allgood Software) featuring 50 solitaire variations including
  Klondike and Will O the Wisp, unlimited undo/redo, deck styles, and statistics.
developer: Mike Perry
publisher: Allgood Software
year: 2001
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: c0c0c5851
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Poor Man's Solitaire 2.2 BinHex
      archive on PowerPC at 800x600. Dismisses the shareware dialog via Try it out,
      deals the seven-column Klondike tableau, drags AC onto the first foundation pile
      (flipping 2S face-up and incrementing the score to 1), and clicks the stock pile to
      deal three cards (JD, 5C, 4C) to the waste pile over 230 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7836
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: c0c0c5851
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Poor Man's Solitaire 2.2 BinHex
      archive on Classic 68K at 800x600. Dismisses the shareware dialog via Try it
      out, deals the seven-column Klondike tableau, drags AC onto the first foundation
      pile (flipping 2S face-up), and clicks the stock pile to deal three cards (JD, 5C,
      4C) to the waste pile over 230 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7836
runtime:
  executable_path: Poor Man's Solitaire v2.2/Poor Man's Solitaire 2.2
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 9c9121c7f27d32639b51085e6672168b418a04c0cd1d18c895f97019df6e0869
    size_bytes: 1957062
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/poor-mans-solitaire-22.hqx
    - https://github.com/benletchford/systemless/issues/7836
    license: Shareware
    rights_holder: Mike Perry / Allgood Software
    permission: >-
      Author-submitted Info-Mac shareware distribution by Allgood Software
      (allgoodsw@actrix.co.nz) on 27 Feb 2001 for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded archive containing Poor Man's Solitaire v2.2 (1,957,062
      bytes, SHA-256 9c9121c7f27d32639b51085e6672168b418a04c0cd1d18c895f97019df6e0869).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 53a81fb404fe30f0c7b64feed8b930965c16e6a19e04f5cd6b390b14ffe73e32
    size_bytes: 53688
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7836
    rights_holder: Mike Perry / Allgood Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Poor Man's Solitaire
      2.2 Macintosh Info-Mac shareware distribution.
    notes: >-
      635-by-438 content-only PowerPC gameplay capture showing the Klondike tableau
      after moving AC to the first foundation pile (flipping 2S) and dealing three cards
      from the stock pile, with no Classic Mac menu bar or window chrome.
references:
- >-
  https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/poor-mans-solitaire-22.hqx
- https://github.com/benletchford/systemless/issues/7836
---

Poor Man's Solitaire 2.2 is a classic Macintosh fat-binary (PowerPC and 68K)
solitaire collection by Mike Perry (Allgood Software) with 50 variations
including Klondike and Will O the Wisp, unlimited undo/redo, automatic
foundation play, customizable deck styles, and playing statistics.

![Poor Man's Solitaire 2.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/53/53a81fb404fe30f0c7b64feed8b930965c16e6a19e04f5cd6b390b14ffe73e32.png)
