---
id: pajatso-27
kind: game
title: Pajatso 2.7
summary: >-
  1999 classic Macintosh freeware simulation of the traditional Finnish
  Pajatso coin-drop arcade game by Kari Kulmala, featuring adjustable launch
  velocity and angle controls, coin payout slots, and top-ten high scores.
developer: Kari Kulmala
publisher: Kari Kulmala
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 3af385029
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged pajatso-27.hqx archive
      on Classic 68K. Verifies clean startup to the Pajatso cabinet window,
      adjusting the Velocity slider, launching a coin with the Space bar,
      decrementing the coin counter from 25 to 24, and animating coin flight
      and landing across the cabinet with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8625
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/pajatso-27.hqx
    expected_sha256: d88788b2061203f8f98f7ec2c5c3f24a02b8f2f3afea35739b14069d711a790d
    expected_size: 146501
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/pajatso-27.hqx
    - https://github.com/benletchford/systemless/issues/8625
    license: Freeware (Info-Mac distribution)
    rights_holder: Kari Kulmala
    permission: >-
      Submitted directly by the author (kk@mac.pp.fi) to the Info-Mac Archive
      on 7 May 1999 as freeware for public distribution.
    notes: >-
      Original BinHex archive pajatso-27.hqx (146,501 bytes, SHA-256
      d88788b2061203f8f98f7ec2c5c3f24a02b8f2f3afea35739b14069d711a790d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pajatso-27/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8625
    license: Freeware (Info-Mac distribution)
    rights_holder: Kari Kulmala
    permission: >-
      Captured from the unchanged pajatso-27.hqx archive running in Systemless.
---

![Pajatso 2.7 gameplay](incoming/pajatso-27/gameplay.png)

**Pajatso 2.7** is a 1999 classic Macintosh freeware simulation of the
traditional Finnish Pajatso coin-drop arcade game by Kari Kulmala. Adjust the
launch velocity and angle sliders, fire coins into the cabinet with the Space
bar to aim for the numbered payout slots, and compete for a spot on the Top 10
leaderboard.
