---
id: joy-of-hex-130
kind: game
title: The Joy Of Hex 1.3.0
summary: >-
  Classic Macintosh 68K hex-based tactical wargame using a planning-execution
  engine with battalion and company units, desert and European scenarios, weather
  simulation, and computer, hotseat, or play-by-email opponents.
developer: Cthulhu Software
publisher: Info-Mac Archive
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 2198cb294
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged joy-of-hex-130.hqx archive
      on Classic 68K (--prefer-classic-68k) at 800x600. Opens File -> New,
      selects scenarios/Desert1_001.map, accepts the opponent/difficulty dialog,
      and clicks a Combat Engineers unit on the hex map to display the green
      selection highlight, command toolbar, unit statistics, and weather/turn
      sidebar across 440 frontend ticks (1,007 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8252
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/joy-of-hex-130.hqx
    expected_sha256: f12db73ba33e6ff4bcb38a78a617945ed830df580e1da665b56f8763351838d9
    expected_size: 4636759
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/joy-of-hex-130.hqx
    - https://github.com/benletchford/systemless/issues/8252
    license: Shareware
    rights_holder: Cthulhu Software
    permission: >-
      Author-submitted classic Macintosh shareware ($39) distributed via the
      Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive joy-of-hex-130.hqx (4,636,759 bytes,
      SHA-256 f12db73ba33e6ff4bcb38a78a617945ed830df580e1da665b56f8763351838d9)
      containing The Joy Of Hex 1.3.0, scenario maps, and tutorials.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/joy-of-hex-130/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8252
    license: Shareware
    rights_holder: Cthulhu Software
    permission: >-
      Fresh Systemless capture from the freely redistributable The Joy Of Hex
      1.3.0 Info-Mac archive distribution.
    notes: >-
      Classic 68K 800x600 gameplay capture of Desert1_001.map with a Combat
      Engineers battalion selected, showing the command toolbar, unit stats,
      and weather/turn sidebar.
---

**The Joy Of Hex 1.3.0** is a classic Macintosh hex-based tactical wargame
built around a simultaneous planning-and-execution engine, featuring battalion-
and company-scale NATO units, weather and terrain effects, included scenarios
and tutorials, and play against the computer, a local opponent, or by email.

Choose **File -> New**, open the **scenarios** or **tutorials** folder, pick a
`.map` file, and click **OK** to begin; click any friendly unit on the hex map
to inspect its statistics and issue movement, attack, or engineering orders.
