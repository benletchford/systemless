---
id: mac-pipes-224
kind: game
title: MacPipes 2.2.4
summary: >-
  Classic Macintosh fat-binary (PowerPC and 68K) arcade puzzle game by Federico
  Filipponi (Factor Software) in which players build a continuous pipeline of
  required length from a queue of pipe segments before time runs out.
developer: Federico Filipponi
publisher: Factor Software
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: b379e0a1e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged MacPipes 2.2.4 BinHex archive
      (MacPipes ƒ/MacPipes 2.2.4) on PowerPC at 800x600. Dismisses the shareware
      reminder, opens Level 01 from the Game menu, and places pipe segments onto the grid
      while the queue advances and the timer runs across 820 frontend ticks (788 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7716
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: b379e0a1e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacPipes 2.2.4 BinHex archive
      (MacPipes ƒ/MacPipes 2.2.4) on 68K at 800x600. Dismisses the shareware reminder,
      opens Level 01 from the Game menu, and places pipe segments onto the grid across
      820 frontend ticks (1387 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7716
runtime:
  executable_path: MacPipes ƒ/MacPipes 2.2.4
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 71fc92e7b3cef3c10bfcbd88bec618e922b17610c83462f2a93365c1c867733b
    size_bytes: 740719
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mac-pipes-224.hqx
    - https://github.com/benletchford/systemless/issues/7716
    license: Shareware
    rights_holder: Federico Filipponi / Factor Software
    permission: >-
      Shareware submitted to the public Info-Mac archive with the author Federico
      Filipponi's release note explicitly permitting free redistribution ("You can
      distribute MacPipes freely, provided that you leave the software and the accompanying
      documentation unchanged.").
    notes: >-
      Original BinHex-encoded archive containing the fat-binary (PowerPC and 68K)
      MacPipes 2.2.4 application (740,719 bytes, SHA-256
      71fc92e7b3cef3c10bfcbd88bec618e922b17610c83462f2a93365c1c867733b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 48813bf529fafac72cc4084c17d776690470a15ae5779ca69eb6f769ae4a4062
    size_bytes: 10205
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7716
    rights_holder: Federico Filipponi / Factor Software
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware MacPipes
      2.2.4 Macintosh distribution.
    notes: >-
      512-by-342 content-only PowerPC gameplay capture showing MacPipes 2.2.4 Level
      01 mid-game with placed pipe segments, advancing pipe queue, and active countdown
      timer, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mac-pipes-224.hqx
- https://github.com/benletchford/systemless/issues/7716
---

![MacPipes 2.2.4 gameplay](https://assets.systemless.org/catalogue/media/sha256/48/48813bf529fafac72cc4084c17d776690470a15ae5779ca69eb6f769ae4a4062.png)

MacPipes 2.2.4 is a classic Macintosh arcade puzzle game by Federico Filipponi
(Factor Software) with music by George E. Kouba, Jr. Players place incoming
pipe segments onto a grid to assemble a continuous pipeline of the required
length before the countdown timer expires.
