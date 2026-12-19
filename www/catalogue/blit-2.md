---
id: blit-2
kind: game
title: Blit 2!
summary: >-
  Classic Macintosh animated jigsaw puzzle game by Mark and Suellen Adams
  (Maverick Software) where players reassemble scrambled puzzles while objects such as
  flying shuttles, swimming fish, and bouncing balls animate continuously across the
  tiles.
developer: Mark & Suellen Adams
publisher: Maverick Software
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 472773fa1
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged blit-2.hqx archive on PowerPC
      (Blit 2!/Blit 2!). Verifies title screen, Game -> Play, skill-level dialog, Level
      1 (Around the world...) 5-second animated preview, scrambled board with moving
      Space Shuttle animation, dragging a puzzle tile to swap/snap into place (Score 0 ->
      50, Bonus Moves 25 -> 24), and timer countdown (00:58 -> 00:55) across 615
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8450
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 472773fa1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged blit-2.hqx archive on Classic
      68K (--prefer-classic-68k, Blit 2!/Blit 2!). Completes the same Level 1 startup,
      scramble, tile swap, and timer countdown scenario across 615 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8450
runtime:
  executable_path: Blit 2!/Blit 2!
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e3e16522d93f67ddfbb2d667d10e4f9b65af2fa9912159d70fd091533eef9fc5
    size_bytes: 924913
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/blit-2.hqx
    - https://github.com/benletchford/systemless/issues/8450
    license: Shareware
    rights_holder: Mark & Suellen Adams / Maverick Software
    permission: >-
      Classic Macintosh 10-level shareware trial submitted directly by Maverick
      Software (MavSftWre@aol.com) to the public Info-Mac archive for free redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive blit-2.hqx (924,913 bytes, SHA-256
      e3e16522d93f67ddfbb2d667d10e4f9b65af2fa9912159d70fd091533eef9fc5) containing fat
      PowerPC/68K executable Blit 2!/Blit 2!.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c3f47fc480ebfe68d35da7375ac6c5a09cfb1b99efcac021c318bbe74391783b
    size_bytes: 14899
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8450
    license: Shareware
    rights_holder: Mark & Suellen Adams / Maverick Software
    permission: Captured from the unchanged blit-2.hqx archive running in Systemless.
---

![Blit 2! gameplay](https://assets.systemless.org/catalogue/media/sha256/c3/c3f47fc480ebfe68d35da7375ac6c5a09cfb1b99efcac021c318bbe74391783b.png)

**Blit 2!** is a classic Macintosh animated jigsaw puzzle game by Mark and
Suellen Adams (Maverick Software), the sequel to their 1992 original. Study each
animated scene for five seconds before it scrambles, then drag tiles back into
place before the timer runs out while shuttles, fish, bees, and bouncing balls
move continuously across the puzzle pieces. This shareware trial includes 10
levels with Beginner, Intermediate, and Advanced skill settings.
