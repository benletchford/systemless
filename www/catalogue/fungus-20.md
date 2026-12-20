---
id: fungus-20
kind: game
title: Fungus 2.0
summary: >-
  Classic 1994 color Macintosh territory-control strategy freeware game by Ryan
  Richard Koopmans, where up to four human or CPU fungal colonies grow
  polyominoes across a 20×20 grid to surround and capture rival spores.
developer: Ryan Richard Koopmans
publisher: Ryan Richard Koopmans
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 39f8a2967
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged fungus-20.hqx archive
      on classic 68K (Fungus20.cpt/Fungus 2.0). Verifies booting to the color
      title screen, opening the Instructions and four-player setup screens,
      starting both Human-vs-CPU (with piece rotation) and four-player
      CPU-vs-CPU matches, rendering active multi-colony fungal growth on the
      20x20 grid, and completing a match to the victory screen with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8537
runtime:
  executable_path: Fungus20.cpt/Fungus 2.0
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/fungus-20.hqx
    expected_sha256: 3adbc029cf43b701deacb177d25045392508279142e4a5ecb09718a67c0e3d86
    expected_size: 475554
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/fungus-20.hqx
    - https://github.com/benletchford/systemless/issues/8537
    license: Freeware (freely redistributable)
    rights_holder: Ryan Richard Koopmans
    permission: >-
      Submitted directly by the author (Ryan Richard Koopmans) to the Info-Mac
      archive on 25 September 1994 stating "This is an update of the freeware
      game Fungus."
    notes: >-
      Original BinHex archive fungus-20.hqx (475,554 bytes, SHA-256
      3adbc029cf43b701deacb177d25045392508279142e4a5ecb09718a67c0e3d86).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/fungus-20/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8537
    license: Freeware (freely redistributable)
    rights_holder: Ryan Richard Koopmans
    permission: >-
      Captured from the unchanged fungus-20.hqx archive running in Systemless.
---

![Fungus 2.0 gameplay](incoming/fungus-20/gameplay.png)

**Fungus 2.0** is a 1994 color Macintosh strategy freeware game by Ryan Richard
Koopmans. Up to four human or computer-controlled fungal colonies compete on a
20×20 grid, rotating and connecting polyomino growths to surround rival fungus
and capture the opponent's head spore.
