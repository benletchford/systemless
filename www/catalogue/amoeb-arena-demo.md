---
id: amoeb-arena-demo
kind: game
title: AmoebArena Demo
summary: >-
  Classic Macintosh 68K sci-fi strategy board game by Nathan Tenny and Casady &
  Greene where players grow and battle single-celled amoeba armies across a 9x9
  arena.
developer: Nathan Tenny
publisher: Casady & Greene
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 516e35b06
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged AmoebArena Demo BinHex
      archive on Classic 68K at 800x600. Skips the intro movie and splash screen,
      reveals the hidden menu bar, selects Game -> Play Demo Game, confirms the
      Player Setup dialog, transitions to the 9x9 battle arena (Lord Hogg vs
      Callipygia), and places all 6 initial amoeba cells with GrowSound audio
      across 1,685 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7882
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/amoeb-arena-demo.hqx
    expected_sha256: e5beda7e8275e4a045039fdf4a1021d9f0e4697ac7721176b8dcdc6ae39affd9
    expected_size: 3072835
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/amoeb-arena-demo.hqx
    - https://github.com/benletchford/systemless/issues/7882
    license: Commercial Demo
    rights_holder: Nathan Tenny / Casady & Greene
    permission: >-
      Author-submitted official playable demo uploaded to Info-Mac by Nathan Tenny
      ("Subject: AmoebArena Demo"; "It's a commercial product, of which this is
      the demo version.").
    notes: >-
      Original BinHex-encoded archive of AmoebArena Demo
      (3,072,835 bytes, SHA-256
      e5beda7e8275e4a045039fdf4a1021d9f0e4697ac7721176b8dcdc6ae39affd9).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/amoeb-arena-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7882
    rights_holder: Nathan Tenny / Casady & Greene
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac
      AmoebArena Demo distribution.
    notes: >-
      512-by-320 content-only Classic 68K gameplay capture showing the active 9x9
      battle arena (Lord Hogg vs Callipygia) with 6 placed red amoeba cells and
      the status bar, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/amoeb-arena-demo.hqx
- https://github.com/benletchford/systemless/issues/7882
---

AmoebArena is a classic Macintosh sci-fi strategy board game by Nathan Tenny and
Casady & Greene. Grow single-celled amoeba armies across a 9x9 arena and battle
quirky alien opponents in this official playable demo.
