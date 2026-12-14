---
id: short-circuit-13
kind: game
title: Short Circuit 1.3
summary: >-
  Classic Macintosh 256-color action-puzzle game by Carl Limsico where you clear
  circuit tiles across eight worlds before time runs out.
developer: Carl Limsico
publisher: Carl Limsico
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 5f76534a8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Short Circuit 1.3 BinHex
      archive (short-circuit-13.hqx) on Classic 68K. Boots cleanly to the Shareware Notice
      dialog, clicks Play to reach the title screen, opens File -> New Game to display
      the Welcome to WORLD 1 banner, presses Return to enter Level 1-1's 4x4 circuit tile
      board, responds to mouse clicks on tiles with the timer bar advancing, and runs
      440 frontend ticks (1,002 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7663
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: b9071de55d8ebe0f1a1f5abf669481f683ad7fe9d67e2fa527284cfc7bfc0b88
    size_bytes: 607559
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/short-circuit-13.hqx
    - https://github.com/benletchford/systemless/issues/7663
    license: Shareware
    rights_holder: Carl Limsico
    permission: >-
      Shareware release submitted directly by the author (limsico@ituner.com) to the
      public Info-Mac archive (/info-mac/game/arc/short-circuit-13.hqx) for public
      distribution.
    notes: >-
      Original BinHex-encoded archive containing Short Circuit 1.3 (607,559 bytes,
      SHA-256 b9071de55d8ebe0f1a1f5abf669481f683ad7fe9d67e2fa527284cfc7bfc0b88).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8b8613b3a8b962132b8e221e3384fa97dbbe98bc510f0ec42aa33b3ae51946db
    size_bytes: 1438137
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7663
    rights_holder: Carl Limsico
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Short
      Circuit 1.3 Macintosh distribution.
    notes: >-
      800-by-600 content-only Classic 68K gameplay capture showing Short Circuit 1.3
      in Level 1-1 with the 4x4 colored tile board, circuit-board background, and
      bottom HUD (score, level, timer, and tools), excluding the Classic Mac menu bar and
      host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/short-circuit-13.hqx
- https://github.com/benletchford/systemless/issues/7663
---

![Short Circuit 1.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/8b/8b8613b3a8b962132b8e221e3384fa97dbbe98bc510f0ec42aa33b3ae51946db.png)

Short Circuit 1.3 is a classic Macintosh 256-color action-puzzle game by Carl
Limsico. Clear all tiles across eight worlds—each with its own rules—within the
allotted time by matching tiles that form a circuit.
