---
id: connect-4
kind: game
title: Connect 4 1.1.4
summary: >-
  Drop coloured discs into a seven-column grid to connect four in a row against
  the computer or a second player in Miles Michelson's classic Macintosh Fat binary
  adaptation.
developer: Miles Michelson
publisher: Miles Michelson
year: 1996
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
    systemless_version: 7e50064da
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Connect 4 1.1.4 Fat.sit archive
      (Connect 4 1.1.4 Fat/Connect 4 v1.1.4.fat) on PowerPC. Launches cleanly to the
      621x421 board window; clicking columns 4, 3, and 5 drops three red player discs
      and elicits three black computer AI counter-moves with zero budget-exhausted frames
      across 432 frontend ticks (432 guest ticks). Browser qualification, two-player
      mode, and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7333
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 7e50064da
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Connect 4 1.1.4 Fat.sit archive
      (Connect 4 1.1.4 Fat/Connect 4 v1.1.4.fat) on classic 68K. Launches cleanly to
      the 621x421 board window; clicking columns 4, 3, and 5 drops three red player
      discs and elicits identical black computer AI counter-moves with zero
      budget-exhausted frames across 432 frontend ticks (1032 guest ticks). Browser qualification,
      two-player mode, and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7333
runtime:
  executable_path: Connect 4 1.1.4 Fat/Connect 4 v1.1.4.fat
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 33147d1fa56d1aae9465d841140602b970a7f5c6cad77a1cbf5962ff13c05369
    size_bytes: 130116
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/c/
    - https://www.vintageapplemac.com/files/games/Connect%204%201.1.4%20Fat.sit
    - https://github.com/benletchford/systemless/issues/7333
    rights_holder: Miles Michelson
    permission: >-
      Unchanged original Macintosh StuffIt archive of Connect 4 v1.1.4 Fat, freely
      redistributable e-mailware per the author's in-game About dialog.
    notes: >-
      Original StuffIt archive containing Connect 4 v1.1.4.fat (130,116 bytes,
      SHA-256 33147d1fa56d1aae9465d841140602b970a7f5c6cad77a1cbf5962ff13c05369).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: eaf7d7f147f2fa2e23aacbbcdb4de8ccfc77b5afb8bb3f6c26bf8b2aa6a46c4b
    size_bytes: 94791
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7333
    rights_holder: Miles Michelson
    permission: >-
      Fresh Systemless capture from the original Macintosh game. The game artwork
      remains Miles Michelson's copyright.
    notes: >-
      621-by-421 content-only crop of the deterministic PowerPC guest framebuffer
      captured mid-game after three player moves and three AI counter-moves, excluding the
      Classic Mac menu bar, window title bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/c/
- https://github.com/benletchford/systemless/issues/7333
---

![Connect 4 gameplay](https://assets.systemless.org/catalogue/media/sha256/ea/eaf7d7f147f2fa2e23aacbbcdb4de8ccfc77b5afb8bb3f6c26bf8b2aa6a46c4b.png)

Take turns dropping red and black discs into a classic 7×6 vertical grid in
**Connect 4** (v1.1.4 Fat), Miles Michelson's 1996 e-mailware Macintosh board
game. Play against the built-in computer opponent at selectable difficulty
levels or challenge a second player on the same screen, with customizable board
and piece styles.

## Controls

- **Click a column** — Drop your disc into that column
- **NEW GAME** — Start a fresh match
- **Players / Difficulty / Board / Pieces menus** — Configure opponent, AI strength, and appearance
