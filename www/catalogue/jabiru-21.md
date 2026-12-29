---
id: jabiru-21
kind: game
title: "Jabiru 2.1"
summary: >-
  Classic Macintosh 68K French 6-letter word Mastermind game by Michel Buttet
  featuring solo and vs-Mac play with a 25,000-word dictionary, 5,000
  definitions, and five difficulty levels.
developer: Michel Buttet
publisher: Michel Buttet
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 5f09ac14f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged jabiru-21.hqx archive on
      Classic 68K at 800x600. Opens the JABIRU window, starts a Solitaire game
      via Jabiru -> Solitaire, accepts the difficulty dialog (Valider), enters
      live Solitaire - taquin gameplay, evaluates valid 6-letter French guesses
      (MAISON, JARDIN) against the bundled dictionary, rejects invalid words
      (CHEVAL n'existe pas.), and updates the countdown timer across 608
      frontend ticks (1,165 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9119
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/jabiru-21.hqx
    expected_sha256: 083ef1caa983f2c25251afca21aa94b8804bcdebf0c66b23ae8ca8e617f9b9ff
    expected_size: 1710733
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/jabiru-21.hqx
    - https://github.com/benletchford/systemless/issues/9119
    license: Shareware (Info-Mac)
    rights_holder: Michel Buttet
    permission: >-
      Author-submitted classic Macintosh shareware word game
      (From: buttet@pobox.com, Michel Buttet) distributed via the Info-Mac
      Archive with non-commercial redistribution permitted.
    notes: >-
      Original BinHex-encoded archive jabiru-21.hqx (1,710,733 bytes, SHA-256
      083ef1caa983f2c25251afca21aa94b8804bcdebf0c66b23ae8ca8e617f9b9ff)
      containing the 68K Macintosh application JABIRU 2.1 and bundled French
      dictionary files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/jabiru-21/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9119
    license: Shareware (Info-Mac)
    rights_holder: Michel Buttet
    permission: >-
      Captured from the unchanged jabiru-21.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 268x328 gameplay screenshot of Jabiru 2.1 in Solitaire
      (taquin) mode showing evaluated 6-letter French word guesses (MAISON,
      JARDIN), live dictionary validation feedback, and the active countdown
      timer.
---

**Jabiru 2.1** is a classic Macintosh French 6-letter word Mastermind game by
**Michel Buttet**, submitted to the Info-Mac Archive.

Play solo (**Solitaire**) or against the Mac (**Jouer avec Mac**) across five
difficulty levels, deducing a secret six-letter French word using a built-in
25,000-word dictionary and 5,000 definitions.

![Jabiru 2.1 gameplay](incoming/jabiru-21/screenshot.png)
