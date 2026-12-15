---
id: qrax
kind: game
title: Qrax 1.4
summary: >-
  Classic Macintosh 256-color Qix-style arcade game by James Shaw (Quarter Note
  Software), challenging players to carve out and capture territory across 30+
  levels while evading bouncing firestix and patrolling sparx.
developer: James Shaw
publisher: Quarter Note Software
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 02d5ddfc6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Qrax 1.4 BinHex archive on
      PowerPC at 640x480 8-bit 256-color depth. Boots cleanly to the title screen and
      shareware dialog, dismisses Not yet, clicks New Game, enters Level 1 (CAPTURE 60%),
      responds to numpad movement (6/5/8), draws a claim line, captures a filled blue
      territory polygon, and increments score (235) and captured percentage (3%) across
      842 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7781
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 02d5ddfc6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Qrax 1.4 BinHex archive on
      Classic 68K at 640x480 8-bit 256-color depth. Boots cleanly to the title screen and
      shareware dialog, dismisses Not yet, clicks New Game, enters Level 1 (CAPTURE
      60%), captures a filled blue territory polygon via numpad movement (6/5/8), and
      increments score (235) and captured percentage (3%) across 842 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7781
runtime:
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 1500368f37684c6645b9f5b1a9944cf2498bb3bbdcb23ae828b1b22c260ace95
    size_bytes: 1895515
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/qrax-14.hqx
    - https://github.com/benletchford/systemless/issues/7781
    license: Shareware
    rights_holder: James Shaw (Quarter Note Software)
    permission: >-
      Author-submitted Info-Mac shareware distribution by James Shaw
      (jhs@CS.Princeton.EDU, Quarter Note Software).
    notes: >-
      Original BinHex-encoded StuffIt archive containing the fat (PowerPC/68K) Qrax
      1.4 application and Register Qrax (1,895,515 bytes, SHA-256
      1500368f37684c6645b9f5b1a9944cf2498bb3bbdcb23ae828b1b22c260ace95).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 1d5c011d1ad8ac8476a98cf74c3ef496685f27c8af15c42c0ce25f88fef1b156
    size_bytes: 11497
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7781
    rights_holder: James Shaw (Quarter Note Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable Qrax 1.4 Macintosh
      shareware distribution.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing Level 1 with a
      captured blue territory polygon, yellow player marker, animated firestix, patrolling
      green sparx, stopwatch power-up, live score/percentage HUD, and no Classic Mac menu
      bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/qrax-14.hqx
- https://github.com/benletchford/systemless/issues/7781
---

Qrax 1.4 is a Classic Macintosh 256-color Qix-style arcade game by James Shaw
(Quarter Note Software). Carve out and capture territory on the playfield across
more than 30 levels while dodging the sweeping firestix and patrolling sparx.

![Qrax 1.4 gameplay](https://assets.systemless.org/catalogue/media/sha256/1d/1d5c011d1ad8ac8476a98cf74c3ef496685f27c8af15c42c0ce25f88fef1b156.png)
