---
id: lites-out
kind: game
title: Lites Out
summary: >-
  Toggle lights on a 5x5 grid to turn every tile dark in Pioneer Software's
  classic Macintosh shareware puzzle game.
developer: Pioneer Software
publisher: Pioneer Software
year: 1995
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Puzzle
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: b6db93ef4
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged Lites Out.sit archive (LitesOut 1.0.3) on classic 68K. Clicking Later... dismisses the Pioneer Software shareware dialog to the LitesOut splash window; choosing File -> New Game starts Level 1 (5x5 grid with three lit tiles in row 3, Current Score: 0); clicking the center tile (row 3, col 3) toggles it off and its four orthogonal neighbors on, incrementing Current Score to 1 with zero budget-exhausted frames across 385 frontend ticks (952 guest ticks). Browser qualification, sustained play, level progression, and audio fidelity remain unverified."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7322
runtime:
  executable_path: Lites Out/LitesOut 1.0.3
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: ca5701866f7bedd1e9bbb70dfd9ed4f6d03cef016882417fe79a67958e5cdab3
    size_bytes: 91470
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/l/
    - https://www.vintageapplemac.com/files/games/Lites%20Out.sit
    - https://github.com/benletchford/systemless/issues/7322
    rights_holder: Pioneer Software
    permission: >-
      Shareware ($10 registration after a 30-day trial). Unregistered evaluation is
      permitted per the in-game Pioneer Software shareware dialog; this is the unchanged
      original Macintosh StuffIt archive.
    notes: >-
      Original StuffIt archive containing LitesOut 1.0.3 (91,470 bytes, SHA-256
      ca5701866f7bedd1e9bbb70dfd9ed4f6d03cef016882417fe79a67958e5cdab3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ca2ea079fadaebb2172b08e08f4b9c02a104b4ff7ac07448a6559547cb0d4fd6
    size_bytes: 3399
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7322
    rights_holder: Pioneer Software
    permission: >-
      Fresh Systemless capture from the original Macintosh shareware game. The game
      artwork remains Pioneer Software's copyright.
    notes: "169-by-192 content-only crop of the deterministic classic 68K guest framebuffer captured during active Level 1 gameplay after toggling the center tile (Current Score: 1), excluding the Classic Mac menu bar, window chrome, and host UI."
references:
- https://www.vintageapplemac.com/software/games/l/
- https://github.com/benletchford/systemless/issues/7322
---

![Lites Out gameplay](https://assets.systemless.org/catalogue/media/sha256/ca/ca2ea079fadaebb2172b08e08f4b9c02a104b4ff7ac07448a6559547cb0d4fd6.png)

Turn off every lit tile on a 5×5 board in **Lites Out** (v1.0.3), Pioneer
Software's classic Macintosh shareware take on the *Lights Out* logic puzzle.
Clicking any tile toggles its own state along with its four orthogonal
neighbors, challenging you to clear each level in as few moves as possible.

## Controls

- **Click `Later...`** — Dismiss the startup shareware notice
- **File → New Game (`⌘N`)** — Start a new puzzle from Level 1
- **Click any tile** — Toggle that tile and its adjacent neighbors
