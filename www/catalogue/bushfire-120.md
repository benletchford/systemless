---
id: bushfire-120
kind: game
title: Bushfire 1.2.0
summary: >-
  Classic Macintosh hex-grid strategy game by Single Brain Cell where you
  command firefighting crews to dig firebreaks and contain spreading bushfires
  across generated or custom maps.
developer: Single Brain Cell
publisher: Info-Mac Archive
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 0d517281d
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged bushfire-120.hqx archive
      on PowerPC. Verifies clean startup into the Single Brain Cell splash
      screen, starting a new game via File -> New... (Difficulty: Even, Map
      Size: 10), moving a firefighter unit to an adjacent hex tile to clear a
      firebreak, and clicking Zzz to advance selection to the next unit across
      480 frontend ticks (444 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8663
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 0d517281d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bushfire-120.hqx archive
      on Classic 68K. Verifies clean startup, starting a new game via File ->
      New..., moving a firefighter unit to an adjacent hex tile, and advancing
      unit selection across 480 frontend ticks (1,042 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8663
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/bushfire-120.hqx
    expected_sha256: 9a6ab3b1da1d988e077213a06d35aba8683879832580084cc1a37e852c6fbe7a
    expected_size: 688171
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/bushfire-120.hqx
    - https://github.com/benletchford/systemless/issues/8663
    license: Shareware (Info-Mac distribution)
    rights_holder: Single Brain Cell
    permission: >-
      Released as shareware and submitted directly by the author (Single Brain
      Cell / Cthulhu) for public distribution via the Info-Mac Archive
      (game/bushfire-120.hqx, 1998).
    notes: >-
      Original BinHex archive bushfire-120.hqx (688,171 bytes, SHA-256
      9a6ab3b1da1d988e077213a06d35aba8683879832580084cc1a37e852c6fbe7a)
      containing the Bushfire 1.2.0 fat binary application and scenario editor.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bushfire-120/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8663
    license: Shareware (Info-Mac distribution)
    rights_holder: Single Brain Cell
    permission: >-
      Captured from the unchanged bushfire-120.hqx archive running in Systemless.
---

![Bushfire 1.2.0 gameplay](incoming/bushfire-120/gameplay.png)

**Bushfire 1.2.0** is a classic Macintosh turn-based hex-grid strategy game by
Single Brain Cell. Start a new game from **File → New...**, choose a
difficulty and map size, and direct your firefighting crews to dig firebreaks
and contain spreading bushfires before they consume the forest.
