---
id: eurohist
kind: game
title: "EuroHist!"
summary: >-
  Shareware classic Macintosh educational arcade matching game by Torpedo
  Software (level one of the Sands of Time world history package), pairing
  portraits of European historical figures with their corresponding historical
  clues, inventions, and eras.
developer: Torpedo Software
publisher: Torpedo Software
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "EurHist1/Euro_Hist!/Euro-Hist!"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 6c292a3f1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged eurhist-10.hqx archive on
      Classic 68K. Boots cleanly to the dual 3x3 portrait and historical-clue
      matching board, toggles the Traffic Light start/stop control, responds to
      tile clicks, opens the hypertext Help window and Copyright notice, and
      opens the Globe Sands of Time dialog across 384 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9660
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/eurhist-10.hqx
    expected_sha256: 6e9a69a97b731ca5b96b33b6b435fe08a0762589e9c20d0e7985cc665777ff64
    expected_size: 274607
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/eurhist-10.hqx
    - https://github.com/benletchford/systemless/issues/9660
    license: Shareware (Info-Mac)
    rights_holder: Torpedo Software
    permission: >-
      Explicit redistribution grant in the built-in Help -> Copyright notice:
      "The shareware version 'EuroHist!' may freely be copied or sold, by
      anyone, to anyone, any number of times, to or from any machine, disk or
      CD, without royalty to Torpedo Software, for any reason."
    notes: >-
      Original BinHex-encoded archive eurhist-10.hqx (274,607 bytes, SHA-256
      6e9a69a97b731ca5b96b33b6b435fe08a0762589e9c20d0e7985cc665777ff64)
      containing the 68K Macintosh application Euro-Hist! (EuroHist! 1.0).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/eurohist/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9660
    license: Shareware (Info-Mac)
    rights_holder: Torpedo Software
    permission: >-
      Captured from the unchanged eurhist-10.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 796x553 screenshot of EuroHist! 1.0 running on 68K, showing
      the toolbar and dual 3x3 grids of European historical portraits and
      historical clues.
---

![EuroHist! gameplay screenshot showing the dual 3x3 grids of European historical figures and clues](incoming/eurohist/screenshot.png)

*EuroHist!* is a classic Macintosh shareware educational arcade game by
**Torpedo Software**, released as level one of the *Sands of Time* world
history package.

Click the **Traffic Light** button to start or pause a round and match the
portraits of European historical figures on the left grid with their
corresponding clues and inventions on the right grid. Use the **`??`** button
to open the built-in hypertext Help and history notes.
