---
id: grotic
kind: game
title: "GROTIC"
summary: >-
  Shareware classic Macintosh arcade-puzzle bubble shooter by René Bauer
  (Imp89) where you aim with the mouse to clear a field of colored balls by
  matching three or more of the same color against the clock.
developer: René Bauer (Imp89)
publisher: René Bauer (Imp89)
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "GROTIC 3.2 68k/GROTIC 3.2 68k"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: e9a16bf1c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged grotic-32.hqx archive on
      Classic 68K. Boots to the 256-color title and menu screen, clicks play to
      enter Level 1, dismisses the ready prompt, aims with the mouse and fires
      colored balls onto the playfield, matches a cluster of 3+ yellow balls to
      increment the score (0 to 100), loads the next ball in the launcher, and
      counts down the level timer (183 to 174) across 866 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9666
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/grotic-32.hqx
    expected_sha256: 985c5c0cdc4da3e67bd788180db0145a2959e0eaa5d80fb7999ce5ce92053e1a
    expected_size: 1068049
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/grotic-32.hqx
    - https://github.com/benletchford/systemless/issues/9666
    license: Shareware (Info-Mac)
    rights_holder: René Bauer (Imp89)
    permission: >-
      Explicitly distributed as shareware (7-level demo version) on Info-Mac by
      author René Bauer (rebauer@studi.unizh.ch / Imp89).
    notes: >-
      Original BinHex-encoded archive grotic-32.hqx (1,068,049 bytes, SHA-256
      985c5c0cdc4da3e67bd788180db0145a2959e0eaa5d80fb7999ce5ce92053e1a)
      containing the Classic 68K Macintosh application GROTIC 3.2 68k.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/grotic/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9666
    license: Shareware (Info-Mac)
    rights_holder: René Bauer (Imp89)
    permission: >-
      Captured from the unchanged grotic-32.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 640x400 screenshot of GROTIC 3.2 running on Classic 68K,
      showing Level 1 active gameplay with colored balls on the playfield,
      the ball launcher, score, and countdown timer.
---

![GROTIC 3.2 gameplay screenshot showing Level 1 colored balls, launcher, score, and timer](incoming/grotic/screenshot.png)

*GROTIC* is a classic Macintosh shareware arcade-puzzle game by **René Bauer
(Imp89)**.

Aim with the mouse and click to launch colored balls into the playfield; when
three or more matching balls connect, they disappear. Clear the board before
the timer runs out across the shareware release's 7 playable levels, or press
**Space** to pause.
