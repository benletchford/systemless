---
id: avalon-2029
kind: game
title: Avalon 2029
summary: >-
  Classic 1995 68K Macintosh pseudo-3D tank shoot-em-up action game by EOM
  featuring five mission types, a bonus level, five upgradable weapons, and
  missiles.
developer: EOM
publisher: EOM
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 1389facbb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Avalon 2029 BinHex archive
      (Avalon 2029/Avalon 2029) on Classic 68K at 800x600 in 8-bit color. Boots
      cleanly through the EOM splash screen and shareware notice to the title
      screen, starts Level 1 (Mission: Fill Kill Quota) from the File menu, and
      enters active behind-tank arcade shooter gameplay with moving enemies,
      weapons HUD, and missiles across 765 frontend ticks (1322 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7569
runtime:
  executable_path: Avalon 2029/Avalon 2029
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/avalon-2029.hqx
    expected_sha256: 709efcd6f7f91dffeccf552fe235b92fb7a0d2f2cbaa12c06bb18da093e46547
    expected_size: 2114914
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/avalon-2029.hqx
    - https://github.com/benletchford/systemless/issues/7569
    license: Shareware
    rights_holder: EOM
    permission: >-
      Freely redistributable shareware release of Avalon 2029 submitted directly
      by the author to the Info-Mac archives.
    notes: >-
      Original BinHex 68K archive containing Avalon 2029 (2,114,914 bytes,
      SHA-256 709efcd6f7f91dffeccf552fe235b92fb7a0d2f2cbaa12c06bb18da093e46547).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/avalon-2029/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7569
    rights_holder: EOM
    permission: >-
      Fresh Systemless capture from the freely redistributable Avalon 2029
      Macintosh application.
    notes: >-
      640-by-480 content-only gameplay capture of Avalon 2029 on Classic 68K
      showing Level 1 with the tank turret, missile launcher, targeting crosshair,
      running enemy, terrain, score, life meter, and weapons panel with no menu
      bar, window frame, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/avalon-2029.hqx
- https://github.com/benletchford/systemless/issues/7569
---

Take command of a futuristic battle tank in **Avalon 2029** (1995), a classic 68K
Macintosh pseudo-3D arcade shoot-em-up by **EOM**. Blast waves of enemies across
five mission types and a bonus level while collecting five different weapons,
missiles, and power-ups.

![Avalon 2029 gameplay](incoming/avalon-2029/screenshot.png)

## Getting Started

- Click through the opening **EOM Presents** splash screen and click **Later** on
  the shareware notice to reach the title screen.
- Choose **New Game** from the **File** menu and click past the mission briefing
  to begin Level 1.
- Aim with the **mouse**, click to fire, press **Tab** to switch weapons, and
  press **Escape** to pause.
