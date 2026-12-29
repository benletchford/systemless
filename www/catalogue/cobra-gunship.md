---
id: cobra-gunship
kind: game
title: Cobra Gunship 1.2
summary: >-
  Classic Macintosh PowerPC shareware side-scrolling helicopter arcade game by
  Elysium Digital, L.L.C. where you pilot a Cobra attack helicopter across
  multi-mission campaigns, destroying enemy convoys and upgrading your engine, armor, and
  weapons between missions.
developer: Elysium Digital, L.L.C.
publisher: Elysium Digital, L.L.C.
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 33e59ec17
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Cobra Gunship 1.2
      BinHex/StuffIt archive (Cobra Gunship 1.2 Installer/Cobra Gunship 1.2/Cobra Gunship 1.2) on
      PowerPC. Dismisses the Configure Display dialog into the Elysium Digital splash and
      Cobra Gunship title screen, dismisses the Unregistered Version notice into the
      Main Menu, starts a New Game, selects Mission 0 from the Missions screen, launches
      past the Mission Briefing into Mission 0, and flies the Cobra Gunship off the
      helipad while firing its Machine Gun over scrolling mountain terrain with HUD,
      radar minimap, and ammo indicators intact across 672 frontend ticks (672 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7474
runtime:
  executable_path: Cobra Gunship 1.2 Installer/Cobra Gunship 1.2/Cobra Gunship 1.2
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e48cbb5784c99223f8555fa0937c882229ae4d8f5d4ad5b5ada84dcd18093c60
    size_bytes: 9535841
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/cobra-gunship-12.hqx
    - https://github.com/benletchford/systemless/issues/7474
    license: Shareware
    rights_holder: Elysium Digital, L.L.C.
    permission: "Author-submitted shareware in the original Info-Mac distribution (cobra-gunship-12.hqx, From: pjcreath@elys.com, Subject: Cobra-Gunship-1.2); the in-game unregistered notice also states that it may be distributed freely."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC Cobra Gunship
      1.2 application (9,535,841 bytes, SHA-256
      e48cbb5784c99223f8555fa0937c882229ae4d8f5d4ad5b5ada84dcd18093c60).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 2ceb9455ce306a06859f8c18289b05d1605e253c64ac1fc286126606abd5b68d
    size_bytes: 569067
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7474
    rights_holder: Elysium Digital, L.L.C.
    permission: >-
      Fresh Systemless capture from the freely redistributable Cobra Gunship 1.2
      Macintosh shareware application.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing the Cobra attack
      helicopter lifting off from the helipad and firing its machine gun over scrolling
      mountain terrain in Mission 0, with the weapon, credits, radar minimap, and
      armor/ammo HUD visible and no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/cobra-gunship-12.hqx
- https://github.com/benletchford/systemless/issues/7474
---

![Cobra Gunship 1.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/2c/2ceb9455ce306a06859f8c18289b05d1605e253c64ac1fc286126606abd5b68d.png)

Play **Cobra Gunship 1.2** (1997), **Elysium Digital, L.L.C.'s** classic
Macintosh PowerPC shareware side-scrolling helicopter arcade game. Pilot your
Cobra attack helicopter through enemy territory to intercept supply convoys and
armored units, then spend mission credits between sorties to upgrade your
engine, armor, utilities, and primary and secondary weapons. The unregistered
shareware edition includes the first six missions.

## Controls

- **Arrow keys / Mouse** — Fly helicopter and aim
- **`Space`** — Fire primary weapon (Machine Gun)
- **`Main Menu -> New Game -> Missions -> Mission 0`** — Start the first mission
