---
id: hexx
kind: game
title: Hexx! 1.2
summary: >-
  Classic Macintosh hexagonal bubble-shooter action-puzzle game by Phil
  Stroffolino where players aim and fire colored hexagons to match and clear clusters across
  custom puzzle stages.
developer: Phil Stroffolino
publisher: Phil Stroffolino
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: cd74877db
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Hexx! 1.2 BinHex archive on
      Classic 68K. Accepts the 256-color prompt, clicks Not Yet on the shareware dialog,
      clicks the title window to start, opens the Puzzles folder in the Standard File
      dialog to load Stage 01, aims the launcher arrow right with the right arrow key,
      and launches a green hexagon mid-flight toward the top cluster across 690 frontend
      ticks (1,290 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8002
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 4a793812e67ac80411e50f206d45610b6382c7c473b62169235a34de097fcb27
    size_bytes: 466781
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/hexx-12.hqx
    - https://github.com/benletchford/systemless/issues/8002
    license: Shareware
    rights_holder: Phil Stroffolino
    permission: >-
      Freely redistributable shareware Info-Mac archive submitted directly by author
      Phil Stroffolino (phil@maya.com).
    notes: >-
      Original BinHex-encoded Macintosh archive for Hexx! 1.2 (466,781 bytes, SHA-256
      4a793812e67ac80411e50f206d45610b6382c7c473b62169235a34de097fcb27).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ba6d414fc47d162523f6e06e1e5fe67497523bd1a1763b6ea78af5e4a91b4740
    size_bytes: 20333
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8002
    rights_holder: Phil Stroffolino
    permission: Fresh Systemless capture from the freely redistributable Hexx! 1.2 distribution.
    notes: >-
      259-by-392 content-only Classic 68K gameplay capture showing Stage 01 with four
      rows of colored hexagons, the aimed launcher arrow, the next red hexagon queued
      below, and a launched green hexagon mid-flight.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/hexx-12.hqx
- https://github.com/benletchford/systemless/issues/8002
---

Hexx! 1.2 is a 1996 classic Macintosh hexagonal action-puzzle game by Phil
Stroffolino. Aim the launcher and fire colored hexagons to match and clear
clusters before the board fills up.

Click **OK** at the 256-color prompt, click **Not Yet** on the shareware
dialog, click inside the window to start, and open a stage from the **Puzzles**
folder.
