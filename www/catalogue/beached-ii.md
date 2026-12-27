---
id: beached-ii
kind: game
title: Beached II 1.0.1
summary: >-
  Survive a tropical island shipwreck, gather food and water, and build a raft
  before a tornado strikes in Marc Boxall's turn-based Macintosh survival strategy
  game.
developer: Marc Boxall
publisher: Marc Boxall
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
launch_enabled: true
category: Strategy
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: a455879c7
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Beached II 1.0.1.sit archive
      (Beached II 1.0.1/Beached II) on PowerPC at 8-bit depth. Launches cleanly to the
      title dialog, advances through Game Options into Day 1 on the tropical island, and
      responds to map clicks by moving Plato inland (Beach -> Land, Moves left 7 -> 6)
      with zero budget-exhausted frames across 350 frontend ticks (350 guest ticks).
      Browser qualification and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7349
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: a455879c7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Beached II 1.0.1.sit archive
      (Beached II 1.0.1/Beached II) on classic 68K at 8-bit depth. Launches cleanly to
      the title dialog, advances through Game Options into Day 1 on the tropical island,
      and responds to map clicks by moving Plato inland (Beach -> Land, Moves left 7 ->
      6) with zero budget-exhausted frames across 350 frontend ticks (950 guest
      ticks). Browser qualification and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7349
runtime:
  executable_path: Beached II 1.0.1/Beached II
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: b8278966b83c98fa8b220ad0ebb2502079b399360e42d5895a2cab6e3982c0eb
    size_bytes: 289792
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/b/
    - https://www.vintageapplemac.com/files/games/Beached%20II%201.0.1.sit
    - https://github.com/benletchford/systemless/issues/7349
    rights_holder: Marc Boxall
    permission: "Unchanged original Macintosh StuffIt archive of Beached II 1.0.1. The bundled Read Me explicitly permits redistribution: \"Beached II is shareware. If you decide to keep it, please pay the registration fee (see Registering section below). Beached II can be distributed freely and unrestricted, as long as none of the files are modified, and under the condition that the Register application and Read Me file are supplied with the Beached II application.\""
    notes: >-
      Original StuffIt archive containing Beached II (FAT) v1.0.1, Beached II Sounds,
      Read Me, and Register (289,792 bytes, SHA-256
      b8278966b83c98fa8b220ad0ebb2502079b399360e42d5895a2cab6e3982c0eb).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e75a6bb1b7150a0d3639caa9f9dde55888000d870526883329fcba962b228088
    size_bytes: 49050
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7349
    rights_holder: Marc Boxall
    permission: >-
      Fresh Systemless capture from the original Macintosh game. The game artwork
      remains Marc Boxall's copyright.
    notes: "Cropped 800-by-392 content-only PowerPC guest playfield captured on Day 1 (Daybreak) after moving Plato inland from the Beach to Land (Moves left: 6), excluding the Classic Mac menu bar and host UI."
references:
- https://www.vintageapplemac.com/software/games/b/
- https://github.com/benletchford/systemless/issues/7349
---

![Beached II gameplay](https://assets.systemless.org/catalogue/media/sha256/e7/e75a6bb1b7150a0d3639caa9f9dde55888000d870526883329fcba962b228088.png)

Stranded on a tropical island with two other castaways after a shipwreck, you
have roughly one week before a tornado strikes in **Beached II** (v1.0.1, 1998),
Marc Boxall's turn-based survival strategy game for classic Macintosh. Gather
food, water, and materials to build a raft while managing hydration,
nourishment, and rest—and decide whether to cooperate with the other survivors
or look out for yourself.

Click **Start** on the title screen, choose your player options and starting
tools, then click **Okay** to begin Day 1.

## Controls

- **Mouse click** — Move across the island map and interact with tiles
- **Move / Consume / Camp / Statistics menus** — Manage survival actions, camp storage, and progress
