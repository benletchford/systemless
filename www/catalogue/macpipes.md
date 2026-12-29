---
id: macpipes
kind: game
title: MacPipes 2.2.3
summary: >-
  Classic Macintosh arcade puzzle game inspired by Amiga Pipeline where you lay
  connected pipe sections before the timer runs out and the flow begins.
developer: Federico Filipponi (Factor Software)
publisher: Factor Software
year: 1997
architectures:
- 68k
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 14272db1a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged MacPipes 2.2.3.sit archive
      (MacPipes 2.2.3/MacPipes 2.2.3) on PowerPC at 8-bit depth (800x600). Dismisses the
      shareware reminder via Not Yet, starts Level 01 via NEW GAME, places two pipe
      pieces (cross and elbow) on the 9x7 grid with queue advancement and active countdown
      timer (70 to 63), with zero budget-exhausted frames across 1,104 frontend ticks
      (1,104 guest ticks). Browser qualification remains unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7358
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 14272db1a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacPipes 2.2.3.sit archive
      (MacPipes 2.2.3/MacPipes 2.2.3) on classic 68K at 8-bit depth (800x600). Dismisses
      the shareware reminder via Not Yet, starts Level 01 via NEW GAME, places a cross
      pipe on the 9x7 grid with queue advancement and active countdown timer (70 to 67),
      with zero budget-exhausted frames across 624 frontend ticks (1,224 guest ticks).
      Browser qualification remains unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7358
runtime:
  executable_path: MacPipes 2.2.3/MacPipes 2.2.3
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 8861e2170d833b16c98c7ba7ca0272d19fcb50b8dd83b20d0001af9f1f35a2a2
    size_bytes: 547275
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/m/
    - https://www.vintageapplemac.com/files/games/MacPipes%202.2.3.sit
    - https://github.com/benletchford/systemless/issues/7358
    rights_holder: Federico Filipponi (Factor Software)
    permission: "Unchanged original Macintosh StuffIt shareware archive of MacPipes 2.2.3. The bundled MacPipes READ ME states: \"You can distribute MacPipes freely, provided that you leave the software and the accompanying documentation unchanged. You can include MacPipes in CD-ROMs and other software collections only by previous agreement.\""
    notes: >-
      Original StuffIt archive containing MacPipes 2.2.3 (fat 68K/PPC application),
      MacPipes Music, MacPipes Docs (MacPipes READ ME, MacPipes FAQ, Factor Software
      FAQ, What's New in 2.2.3), and Registration folder (547,275 bytes, SHA-256
      8861e2170d833b16c98c7ba7ca0272d19fcb50b8dd83b20d0001af9f1f35a2a2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: dd8c9ba5786c2bcca1f6f3758893cf26cc1837f191889bd24bb56a43baa4b892
    size_bytes: 6534
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7358
    rights_holder: Federico Filipponi (Factor Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable MacPipes 2.2.3
      Macintosh shareware application.
    notes: >-
      Cropped 512-by-342 content-only PowerPC guest playfield showing Level 01 with
      two placed pipes on the 9x7 grid, the upcoming pipe queue, and the countdown
      meter, excluding the Classic Mac menu bar and host UI.
references:
- https://www.vintageapplemac.com/software/games/m/
- https://github.com/benletchford/systemless/issues/7358
---

![MacPipes 2.2.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/dd/dd8c9ba5786c2bcca1f6f3758893cf26cc1837f191889bd24bb56a43baa4b892.png)

Build a continuous pipeline before the flow starts in **MacPipes 2.2.3** (1997),
Federico Filipponi's classic Macintosh arcade puzzle game inspired by Amiga
*Pipeline*. Place pieces from the upcoming queue onto the 9×7 grid to reach the
required pipe length for each level, using fast-flow and bombs when you need to
clear mistakes.

## Controls

- **Mouse click** — Place the next pipe piece from the queue onto the highlighted tile
- **Right-click / Bomb** — Clear an existing pipe tile using a bomb
- **Fast-flow button** — Accelerate liquid flow once your pipeline is complete
