---
id: missions-of-reliant-22
kind: game
title: Missions of the Reliant 2.2
summary: >-
  Classic 68K Macintosh 256-color starship command arcade-strategy game by
  Michael Rubin (DoD Productions) where you pilot the Starship Reliant, manage
  a four-member bridge crew, and battle enemies across space missions.
developer: Michael Rubin
publisher: DoD Productions
year: 1996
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
    systemless_version: 8b34ca758
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Missions of the Reliant
      2.2 BinHex archive (Missions 2.2/Missions of the Reliant! 2.2) on 68K.
      Boots cleanly to the 256-color title screen, opens the mission selection
      dialog via New Mission, launches Mission 1 with the tactical viewport and
      four bridge crew portraits, selects Triple Torpedo Firing Tubes on the
      Alliance Vessel Enhancement screen, raises shields to 100% via Weapons
      order 2, and activates Target Scan via order 4 across 790 frontend ticks
      (1,390 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8784
runtime:
  executable_path: Missions 2.2/Missions of the Reliant! 2.2
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/missions-of-reliant-22.hqx
    expected_sha256: 9f2d551bf858eae8203accdd3db2690f152b98970160aae797a0515344fbb5af
    expected_size: 2223028
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/missions-of-reliant-22.hqx
    - https://github.com/benletchford/systemless/issues/8784
    license: Shareware
    rights_holder: Michael Rubin (DoD Productions)
    permission: >-
      Freely redistributable classic Macintosh shareware game submitted by the
      author to the Info-Mac archives (/info-mac/game/arc/) with explicit
      redistribution permission ("I give permission for my program to be
      included on the Info-Mac CD-ROM.").
    notes: >-
      Original BinHex archive containing Missions of the Reliant! 2.2, manual,
      and data files (2,223,028 bytes, SHA-256
      9f2d551bf858eae8203accdd3db2690f152b98970160aae797a0515344fbb5af).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/missions-of-reliant-22/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8784
    rights_holder: Michael Rubin (DoD Productions)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Missions of the Reliant 2.2 classic Macintosh application.
    notes: >-
      Content-only 640x480 gameplay capture of Missions of the Reliant 2.2 on
      68K showing the Starship Reliant near a space station, four bridge crew
      portraits, 100% shields, and active Target Scan, with no Classic Mac menu
      bar or letterbox border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/missions-of-reliant-22.hqx
- https://github.com/benletchford/systemless/issues/8784
---

![Missions of the Reliant 2.2 gameplay](incoming/missions-of-reliant-22/screenshot.png)

Take command of the **Starship Reliant** in **Missions of the Reliant 2.2**, a
1996 68K Macintosh 256-color arcade-strategy game by **Michael Rubin**
(**DoD Productions**), updated from the 1994 MacWorld Expo Boston Honorable
Mention shareware release.

## Getting Started

- Click **N (New Mission)** on the title screen, choose a mission, and click
  **Begin** to launch.
- Select a vessel enhancement from the Interplanetary Alliance, then issue
  orders to your **Weapons**, **Helmsman**, **Engineer**, and **Doctor** bridge
  officers while piloting the ship and engaging enemy vessels.
