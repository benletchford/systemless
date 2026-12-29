---
id: tron-96
kind: game
title: Tron 96
summary: >-
  Classic Macintosh fat-binary shareware split-screen scrolling light-cycle
  arcade game by Flying Cat Software for one or two players.
developer: Flying Cat Software
publisher: Flying Cat Software
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 1fad86fca
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Tron 96 FAT BinHex/StuffIt
      archive (Tron 96/Tron 96 (FAT)) on PowerPC. Launches to the title screen, enters the
      split-screen arena via PLAY!, starts the round with Space, and renders both light
      cycles racing with glowing trails, scrolling arena walls, and filling POWER bars
      across 290 frontend ticks (290 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7448
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 1fad86fca
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Tron 96 FAT BinHex/StuffIt
      archive (Tron 96/Tron 96 (FAT)) on Classic 68K. Completes the same 290-frontend-tick
      (890-guest-tick) split-screen light-cycle round with identical arena, trails, and
      POWER bars and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7448
runtime:
  executable_path: Tron 96/Tron 96 (FAT)
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 03c52172f2f706f58a3eeb16478d91372804d55ca09edfee978971751f891ba2
    size_bytes: 1106086
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/tron-96.hqx
    - https://github.com/benletchford/systemless/issues/7448
    license: Shareware
    rights_holder: Flying Cat Software
    permission: "Author-submitted shareware in the original Info-Mac distribution (tron-96.hqx, From: tcb@planete.net (TCB), Flying Cat Software), submitted for free public redistribution on the Info-Mac archive."
    notes: >-
      Original BinHex-encoded StuffIt archive containing Tron 96 (FAT) and About
      Flying Cat Software (1,106,086 bytes, SHA-256
      03c52172f2f706f58a3eeb16478d91372804d55ca09edfee978971751f891ba2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7d649c997525e4158ddef59f9f63484c56633196411d1915d51239bdefca62c2
    size_bytes: 30311
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7448
    rights_holder: Flying Cat Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Tron 96 Macintosh
      shareware application.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing the split-screen
      scrolling light-cycle arena with both players racing, glowing trails, textured arena
      walls, and POWER gauges, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/tron-96.hqx
- https://github.com/benletchford/systemless/issues/7448
---

![Tron 96 gameplay](https://assets.systemless.org/catalogue/media/sha256/7d/7d649c997525e4158ddef59f9f63484c56633196411d1915d51239bdefca62c2.png)

Play **Tron 96** (1996), **Flying Cat Software's** classic Macintosh fat-binary
shareware light-cycle arcade game. Race in a high-speed split-screen scrolling
arena for one or two players, leaving glowing trails behind your cycle while
building power and outmaneuvering your opponent.

## Controls

- **Click `PLAY!`** — Enter the split-screen light-cycle arena from the title screen
- **Space** — Start a round in the arena
- **Keyboard steering** — Turn your light cycle left and right to avoid walls and trails
- **Click `ABORT` or `QUIT`** — End the current match or return to the menu
