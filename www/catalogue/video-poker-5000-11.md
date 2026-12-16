---
id: video-poker-5000-11
kind: game
title: Video Poker 5000 1.1
summary: >-
  Classic PowerPC Macintosh Jacks-or-Better video poker game by Slovis Software
  featuring multi-player profiles, a bank ledger, animated card dealing, and
  hold/draw gameplay.
developer: Slovis Software
publisher: Slovis Software
year: 2001
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 9b90f7bd8
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Video Poker 5000 1.1 BinHex
      archive on PowerPC. Dismisses the shareware dialog, accepts the Large Card Deck
      options, clicks past the Slovis Software splash screen, creates a player profile,
      places a 5-coin max bet, deals a 5-card hand, holds two cards, and draws replacement
      cards across 1,238 frontend ticks (1,238 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8016
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: b4d02287bf124be0629bef3caf6e4a53e80ef80fdb697d33d0cb3e678ad79558
    size_bytes: 1689635
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/video-poker-5000-11.hqx
    - https://github.com/benletchford/systemless/issues/8016
    license: Shareware
    rights_holder: Slovis Software
    permission: Freely redistributable Info-Mac shareware archive for Video Poker 5000 1.1.
    notes: >-
      Original BinHex-encoded StuffIt archive for Video Poker 5000 1.1 (1,689,635
      bytes, SHA-256 b4d02287bf124be0629bef3caf6e4a53e80ef80fdb697d33d0cb3e678ad79558).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 810d51e0269645b5594ea64e73a495aff1b62dec393ff45326e33203bf762f88
    size_bytes: 162292
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8016
    rights_holder: Slovis Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Video Poker 5000 1.1
      distribution.
    notes: >-
      643-by-483 content-only PowerPC gameplay capture showing a 5-coin max bet hand
      with two held cards, paytable, coin counters, and Bank of Slovis controls.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/video-poker-5000-11.hqx
- https://github.com/benletchford/systemless/issues/8016
---

Video Poker 5000 1.1 is a PowerPC Macintosh Jacks-or-Better video poker game by
Slovis Software with up to four saved player profiles, a Bank of Slovis ledger,
animated dealing, and configurable card sizes.

![Video Poker 5000 1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/81/810d51e0269645b5594ea64e73a495aff1b62dec393ff45326e33203bf762f88.png)

Click **Not Yet** on the shareware dialog, press **Return** to accept the display
options, and click the Slovis Software splash screen to enter the table. Add a
player profile, click **Done**, choose **BET** or **MAX BET**, and click **DEAL**
to start playing.
