---
id: despair-14
kind: game
title: Despair 1.4
summary: >-
  Classic black-and-white Macintosh arcade toy by Lloyd Burchill where tiny
  animated figures traverse multi-tiered platforms while you unleash hazards
  from the Threats menu.
developer: Lloyd Burchill
publisher: Lloyd Burchill
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: e2353c371
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged Despair 1.4 BinHex archive on Classic 68K at 800x600 in 256-color mode (screen_depth: 8). Launches cleanly to the splash dialog; clicking OK opens the live playfield window with animated figures traversing the multi-tiered platforms and interactive Threats menu across 390 frontend ticks (990 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7941
runtime:
  executable_path: despair.cpt/Despair
  screen_depth: 8
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/despair-14.hqx
    expected_sha256: 2dbe9a4676f0f337e62903e546ecbcd92cb14d0a004ffdbf2be5022a3bd6715b
    expected_size: 185047
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/despair-14.hqx
    - https://github.com/benletchford/systemless/issues/7941
    license: Freeware
    rights_holder: Lloyd Burchill
    permission: Freely redistributable Info-Mac freeware release of Despair 1.4.
    notes: >-
      Original BinHex-encoded Compact Pro archive of Despair 1.4 for Classic
      68K Macintosh by Lloyd Burchill (185,047 bytes, SHA-256
      2dbe9a4676f0f337e62903e546ecbcd92cb14d0a004ffdbf2be5022a3bd6715b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/despair-14/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7941
    rights_holder: Lloyd Burchill
    permission: >-
      Fresh Systemless capture from the freely redistributable Despair 1.4
      Macintosh Info-Mac distribution.
    notes: >-
      504-by-307 content-only Classic 68K gameplay capture showing animated
      figures walking across the multi-tiered platform playfield, excluding the
      Classic Mac menu bar and window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/despair-14.hqx
- https://github.com/benletchford/systemless/issues/7941
---

Despair 1.4 is a 1995 Classic Macintosh freeware arcade toy by Lloyd Burchill.
Click **OK** on the splash screen to open the playfield, where tiny figures
wander across multi-tiered platforms while you select hazards from the
**Threats** menu and click in the window to unleash them.
