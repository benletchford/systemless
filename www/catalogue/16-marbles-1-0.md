---
id: 16-marbles-1-0
kind: game
title: "16 Marbles 1.0"
summary: >-
  Classic 1997 Macintosh shareware peg-solitaire board game where you jump
  marbles across a double-diamond board to remove as many as possible.
developer: Joachim Kulla
publisher: Joachim Kulla
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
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
    systemless_version: e07598ff4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged 16-marbles-10.hqx
      archive on Classic 68K at 800x600. Boots cleanly to the 16 Marbles
      window, starts a game via Start Game, performs two consecutive marble
      jumps removing the jumped marbles and advancing Score from 0 to 20, and
      opens the About 16 Marbles dialog across 316 frontend ticks (882 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9100
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/16-marbles-10.hqx
    expected_sha256: fccee1a4f4b643db1ecaf76a17e71cc9d406cfd30483be85dd3b572a06cca45c
    expected_size: 706373
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/16-marbles-10.hqx
    - https://github.com/benletchford/systemless/issues/9100
    license: Shareware (Joachim Kulla / Info-Mac)
    rights_holder: Joachim Kulla
    permission: >-
      Author-submitted classic Macintosh shareware board game
      (From: jkusv93@www.tufvan.hv.se, Copyright © 1997 Joachim Kulla)
      distributed via the Info-Mac Archive with non-commercial redistribution
      permitted.
    notes: >-
      Original BinHex-encoded archive 16-marbles-10.hqx (706,373 bytes,
      SHA-256 fccee1a4f4b643db1ecaf76a17e71cc9d406cfd30483be85dd3b572a06cca45c)
      containing the fat 68K/PowerPC application 16 Marbles.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/16-marbles-1-0/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9100
    license: Shareware (Joachim Kulla / Info-Mac)
    rights_holder: Joachim Kulla
    permission: >-
      Captured from the unchanged 16-marbles-10.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 266x258 gameplay screenshot of 16 Marbles 1.0 showing an
      active board after two consecutive jumps with two marbles removed and
      Score 20.
---

**16 Marbles 1.0** is a classic Macintosh shareware peg-solitaire board game
written by **Joachim Kulla** in 1997 and submitted to the Info-Mac Archive.

Players jump blue and red marbles across a double-diamond board to remove as
many marbles as possible and maximize their score.

![16 Marbles 1.0 gameplay](incoming/16-marbles-1-0/screenshot.png)
