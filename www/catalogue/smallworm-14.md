---
id: smallworm-14
kind: game
title: SmallWorm 1.4
summary: >-
  1999 classic Macintosh 68K Tron-style worm arcade game by Lauri Heikkilä
  where two ever-growing worms try to force each other to crash against a
  human or computer opponent.
developer: Lauri Heikkilä
publisher: Lauri Heikkilä
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: e060dc81e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged small-worm-14.hqx
      archive on 68K (SmallWorm ƒ/SmallWorm 1.4). Verifies booting to the
      SmallWorm 1.4 playfield window, starting a 1-player vs. Computer round
      with Return, completing the 3-2-1 countdown to Go!, and steering the
      red player worm with Up/Left/Down arrow keys against the advancing blue
      computer worm with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8834
runtime:
  executable_path: SmallWorm ƒ/SmallWorm 1.4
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
    - https://github.com/benletchford/systemless/issues/8834
    license: Freeware (freely redistributable)
    rights_holder: Lauri Heikkilä
    permission: >-
      Submitted directly by the author Lauri Heikkilä (laurih@sci.fi) to the
      Info-Mac archive as freely redistributable freeware.
    notes: >-
      Original BinHex archive small-worm-14.hqx (10,241 bytes, SHA-256
      9f13b8539fa59a0fe9a29d9eb51e1efba359ddd78003806a61119cdaa959efa4).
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
    - https://github.com/benletchford/systemless/issues/8834
    license: Freeware (freely redistributable)
    rights_holder: Lauri Heikkilä
    permission: >-
      Captured from the unchanged small-worm-14.hqx archive running in
      Systemless.
---

![SmallWorm 1.4 gameplay](incoming/smallworm-14/screenshot.png)

**SmallWorm 1.4** is a 1999 classic Macintosh 68K arcade game by Lauri
Heikkilä. Pit two ever-growing worms against each other in one-player mode
against the computer AI or two-player local mode, with configurable speed
(0–9) and round count (-/+), and force your opponent to crash into the
arena walls or a worm trail.
