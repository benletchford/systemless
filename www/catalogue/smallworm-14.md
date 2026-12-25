---
id: smallworm-14
kind: game
title: "SmallWorm 1.4"
summary: >-
  Classic Macintosh 68K arcade worm/lightcycle game by Lauri Heikkilä. Face
  off against a computer AI or a second human player in a bordered arena where
  two ever-growing worms try to force each other to crash.
developer: Lauri Heikkilä
publisher: Lauri Heikkilä
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "SmallWorm ƒ/SmallWorm 1.4"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: ccd51cb5b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged small-worm-14.hqx
      archive on Classic 68K (SmallWorm ƒ/SmallWorm 1.4). Boots cleanly to
      the arena window, starts a 1-player match via Return through the
      3-2-1-Go! countdown, steers Player one's red worm with Up, Left, and
      Down arrow keys while the blue Computer AI worm navigates and dodges,
      detects wall collision, increments Computer's score from 0 to 1, and
      begins the next round countdown across 640 frontend ticks (1,240 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9068
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/small-worm-14.hqx
    expected_sha256: 9f13b8539fa59a0fe9a29d9eb51e1efba359ddd78003806a61119cdaa959efa4
    expected_size: 10241
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/small-worm-14.hqx
    - https://github.com/benletchford/systemless/issues/9068
    license: Freeware (Lauri Heikkilä / Info-Mac)
    rights_holder: Lauri Heikkilä
    permission: >-
      Freely redistributable freeware release submitted by the author to the
      Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive small-worm-14.hqx (10,241 bytes, SHA-256
      9f13b8539fa59a0fe9a29d9eb51e1efba359ddd78003806a61119cdaa959efa4),
      containing SmallWorm ƒ/SmallWorm 1.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/smallworm-14/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9068
    license: Freeware (Lauri Heikkilä / Info-Mac)
    rights_holder: Lauri Heikkilä
    permission: >-
      Captured from the unchanged small-worm-14.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 498x316 gameplay screenshot of SmallWorm 1.4 mid-round
      with Player one (red) steering against the Computer AI (blue).
---

**SmallWorm 1.4** is a 1999 Classic Macintosh arcade worm game by Lauri
Heikkilä.

Play against a computer opponent or a second human player in a bordered arena
where two ever-growing worms try to outmanoeuvre each other and force a crash.
Configure game speed (`0`–`9`), round count (`-`/`+`), and one- or two-player
mode (`o`/`t`), then press Return to start.

![SmallWorm 1.4 gameplay](incoming/smallworm-14/screenshot.png)
