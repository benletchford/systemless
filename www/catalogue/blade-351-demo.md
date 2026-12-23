---
id: blade-351-demo
kind: game
title: Blade 3.5.1 Demo
summary: >-
  Classic 68K Macintosh 256-color side-scrolling action-platformer by Mark
  Fortuna and Leviathan Media where you leap across alien treetop platforms and
  battle robotic enemies.
developer: Mark Fortuna
publisher: Leviathan Media
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: e02725337
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Blade 3.5.1 Demo BinHex
      archive (Blade™ Demo V3.5.1/Blade™) on Classic 68K. Boots cleanly to the
      Flux splash screen, opens BladeData via the Standard File dialog, displays
      the Blade v3.5 title screen, loads Act 0, renders the 640x408 256-color
      platforming arena, and responds to keyboard movement (Right arrow) and
      jumping (Space) across 755 frontend ticks (1,355 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8794
runtime:
  executable_path: Blade™ Demo V3.5.1/Blade™
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/blade-351-demo.hqx
    expected_sha256: 4874f991e2795c922dc31df2f36607cc1b9e09d069ede51021fd007d07090490
    expected_size: 1544066
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/blade-351-demo.hqx
    - https://github.com/benletchford/systemless/issues/8794
    license: Demo
    rights_holder: Leviathan Media
    permission: >-
      Freely redistributable official Macintosh demo submitted directly by
      author Mark Fortuna (markf@ic.net) to the Info-Mac archives
      (/info-mac/game/com/).
    notes: >-
      Original BinHex archive containing the Blade™ Demo V3.5.1 application and
      Act 0 data files (1,544,066 bytes, SHA-256
      4874f991e2795c922dc31df2f36607cc1b9e09d069ede51021fd007d07090490).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/blade-351-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8794
    rights_holder: Leviathan Media
    permission: >-
      Fresh Systemless capture from the freely redistributable official demo of
      Blade 3.5.1 classic Macintosh application.
    notes: >-
      Content-only 640x408 gameplay capture of Blade 3.5.1 Demo on 68K showing
      the hero leaping across the Act 0 treetop platforms, with no Classic Mac
      menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/blade-351-demo.hqx
- https://github.com/benletchford/systemless/issues/8794
---

![Blade 3.5.1 Demo gameplay](incoming/blade-351-demo/screenshot.png)

Leap across alien treetops and battle mechanical foes in **Blade 3.5.1 Demo**,
a 1994 256-color side-scrolling action-platformer by **Mark Fortuna** and
**Leviathan Media** with artwork by Greg Onychuk.

## Getting Started

- Click the **Flux** splash screen to proceed, then click **Open** on the
  selected `BladeData` file when prompted.
- Click the **Blade v3.5** title screen to load Act 0, and use the **arrow
  keys** to run and **Space** to jump across platforms.
