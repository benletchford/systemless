---
id: klondike
kind: game
title: Klondike
summary: >-
  Play classic Macintosh solitaire across Klondike, Canfield, Racing Demons,
  Golf, and Calculation in Michael A. Casteel's long-running shareware card game.
developer: Michael A. Casteel
publisher: Michael A. Casteel
year: 2001
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Strategy
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: bfb7e8a72
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged publisher Klondike 7.7.1
      MacBinary archive on classic 68K at 512x384. Pressing Return dismisses the About
      Klondike shareware dialog and clicks Play in the Klondike Scores window, dealing all
      seven tableau piles onto the green felt table. Clicking the stock pile turns three
      cards into the waste pile (4 of Diamonds, 5 of Clubs, 2 of Spades) and dragging
      the Jack of Spades onto the Queen of Diamonds stacks the card cleanly with zero
      budget-exhausted frames across 700 frontend ticks (1300 guest ticks). The PowerPC
      slice still hits a GetDItemAsControl item 11 (-50) alert after startup; browser
      qualification, sustained play, high-score persistence and audio fidelity remain
      unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/4532
runtime:
  executable_path: Klondike7.7.1.sea/Klondike 7.7.1/Klondike
  screen_size:
  - 512
  - 384
artifacts:
- id: archive
  role: archive
  format: bin
  source:
    type: sha256
    sha256: 128c96376765df683c721c0b9b95fdef5262aa7687230d180d4d6a0cdc848e31
    size_bytes: 229504
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.casteel.org/klondike.html
    - https://www.casteel.org/downloads/Klondike7.7.1.sea.bin
    - https://www.gryphel.com/c/sw/games/klondike/
    - https://github.com/benletchford/systemless/issues/4532
    license: Klondike shareware distribution notice
    rights_holder: Michael A. Casteel
    permission: >-
      The main game's HELP 8 resource permits giving away copies without charge, its
      README permits trial and sharing with friends with payment for continued use, and
      the bundled Register Klondike utility's STR# 928 separately permits free
      redistribution without modification.
    notes: >-
      Complete original publisher MacBinary archive Klondike7.7.1.sea.bin (229,504
      bytes, SHA-256 128c96376765df683c721c0b9b95fdef5262aa7687230d180d4d6a0cdc848e31),
      served without alteration with all original files and notices intact.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 0d0b25ce838535b2a28e326664830a01012044a942a065af73c19583e5c6d453
    size_bytes: 5205
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/4532
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      474-by-309 content-only crop of the deterministic classic 68K guest framebuffer
      captured during active Klondike play after drawing three cards from the stock
      and dragging the Jack of Spades onto the Queen of Diamonds, excluding menu bar,
      window frame, scrollbars, and host UI.
references:
- https://www.casteel.org/klondike.html
- https://www.gryphel.com/c/sw/games/klondike/
---

![Klondike gameplay](https://assets.systemless.org/catalogue/media/sha256/0d/0d0b25ce838535b2a28e326664830a01012044a942a065af73c19583e5c6d453.png)

Deal classic solitaire on a crisp green felt table in **Klondike** (v7.7.1),
Michael A. Casteel's long-running Macintosh shareware card game supporting
Klondike, Canfield, Racing Demons, Golf, and Calculation variants.

## Controls

- **Return** — Dismiss the shareware dialog and start a new deal from the Scores window
- **Click** — Turn cards from the stock pile or flip face-down tableau cards
- **Drag** — Move cards and stacks between tableau columns and foundations
