---
id: pacmac-deluxe
kind: game
title: PacMac Deluxe
summary: >-
  Guide PacMac through 3D-rendered mazes, eat every dot, swallow power pills to
  turn the tables on four chasing ghosts, and groove to tracker music in
  DAPPSoft's classic Macintosh arcade shareware game.
developer: DAPPSoft
publisher: DAPPSoft
year: 1996
architectures:
- ppc
default_architecture: ppc
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: d11df7b0c
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged PacMac Deluxe.sit archive
      (PacMac Deluxe/PacMac Deluxe) on PowerPC with the LMGetCaretTime import fix
      (#7339). Launches cleanly through the 256-color depth prompt and shareware
      dialog to the full-screen 800x600 title menu; clicking Play The Game starts
      Level 1 ("Pac Levels"), arrow keys move PacMac through the maze and eat dots
      (Food: 090%, Score: 0000120), and ghosts actively pursue with zero
      budget-exhausted frames across 752 frontend ticks (781 guest ticks). Browser
      qualification, audio fidelity, and classic 68K execution (blocked by SoundTool
      initialization error -5) remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7341
runtime:
  executable_path: PacMac Deluxe/PacMac Deluxe
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://www.vintageapplemac.com/files/games/PacMac%20Deluxe.sit
    expected_sha256: 5ea0c5a658632ee122925a71919eedf8a82fa78a9f4cbc82a9d75ef939810119
    expected_size: 1051505
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/p/
    - https://www.vintageapplemac.com/files/games/PacMac%20Deluxe.sit
    - https://github.com/benletchford/systemless/issues/7341
    rights_holder: DAPPSoft
    permission: >-
      Unchanged original Macintosh StuffIt archive of PacMac Deluxe v1.1. The
      bundled PacMac Deluxe Read Me (Shareware Issues) explicitly permits
      redistribution: "You may distribute this program in any way you wish, but
      you have to keep this documentation file with the program. The package must
      be distributed totally unaltered."
    notes: >-
      Original StuffIt archive containing PacMac Deluxe v1.1, levels, sprites,
      sounds, tracker music, Register DAPPSoft, and PacMac Deluxe Read Me
      (1,051,505 bytes, SHA-256
      5ea0c5a658632ee122925a71919eedf8a82fa78a9f4cbc82a9d75ef939810119).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pacmac-deluxe/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7341
    rights_holder: DAPPSoft
    permission: >-
      Fresh Systemless capture from the original Macintosh game. The game artwork
      remains DAPPSoft's copyright.
    notes: >-
      Full 800-by-600 content-only PowerPC guest framebuffer captured mid-game on
      Level 1 ("Pac Levels") after moving through the maze and eating 12 dots
      (Food: 090%, Score: 0000120), excluding any Classic Mac menu bar or host UI.
references:
- https://www.vintageapplemac.com/software/games/p/
- https://github.com/benletchford/systemless/issues/7341
---

![PacMac Deluxe gameplay](incoming/pacmac-deluxe/gameplay.png)

Chomp your way through 3D-rendered mazes in **PacMac Deluxe** (v1.1, 1996),
DAPPSoft's classic Macintosh arcade take on Pac-Man. Eat every dot on the board
while dodging four ghosts, grab power pills to turn the ghosts vulnerable, and
play along to bundled MOD tracker music.

Click **Not Yet** on the shareware dialog to play the unregistered default level
set, then click **Play The Game** on the title screen.

## Controls

- **Arrow keys** — Move PacMac through the maze
- **Space** — Toggle the menu bar on the title screen
