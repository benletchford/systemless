---
id: soldiers-of-the-sun-30
kind: game
title: Soldiers of the Sun 3.0
summary: >-
  Classic 68K Macintosh shareware planetary rescue arcade shooter by Gerrit
  Goossen (Mixed Metaphor Software) where you pilot an expandable VX-12 patrol ship to
  rescue hostages from enemy defenses.
developer: Gerrit Goossen
publisher: Mixed Metaphor Software
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: e014f4870
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged Soldiers of the Sun 3.0 BinHex archive (Soldiers 3.0 (68K)/Soldiers of the Sun 3.0 (68K)) on 68K at 8-bit color depth (screen_depth: 8). Boots cleanly to the 3D-rendered splash screen, opens the File -> New Game level chooser, loads 1 - Droid Rescue Training, and responds to thrust, rotation, and firing with active plasma projectiles, HUD bars, and planetary terrain across 475 frontend ticks (1,037 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7974
runtime:
  executable_path: Soldiers 3.0 (68K)/Soldiers of the Sun 3.0 (68K)
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: fef9264e4e56f31c9a527f63def7fc67eaf0905edf3d927ea8d88f04accf4dcc
    size_bytes: 1737841
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/soldiers-of-the-sun-3.hqx
    - https://github.com/benletchford/systemless/issues/7974
    license: Shareware
    rights_holder: Gerrit Goossen / Mixed Metaphor Software
    permission: "Author-submitted Info-Mac shareware archive (From: gerrit@funnytown.com (Gerrit Goossen), Mixed Metaphor Software, August 1999)."
    notes: >-
      Original BinHex-encoded Macintosh shareware archive containing Soldiers 3.0
      (68K)/Soldiers of the Sun 3.0 (68K), Soldiers Manual, seven levels, and Soldiers 3.0
      README (1,737,841 bytes, SHA-256
      fef9264e4e56f31c9a527f63def7fc67eaf0905edf3d927ea8d88f04accf4dcc).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 31e4a0e7c1499b9a03873a9e9cfb003105226603105c2cf9115aa49af1ab8763
    size_bytes: 16765
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7974
    rights_holder: Gerrit Goossen / Mixed Metaphor Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Soldiers of the Sun
      3.0 Macintosh shareware distribution.
    notes: >-
      640-by-480 content-only 68K 8-bit gameplay capture showing the VX-12 patrol
      ship in flight firing plasma shots over red planetary terrain in Droid Rescue
      Training, with Shield, Fuel, Score, and weapon slot HUD, excluding emulator
      letterboxing and Classic Mac menu bar framing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/soldiers-of-the-sun-3.hqx
- https://github.com/benletchford/systemless/issues/7974
---

Soldiers of the Sun 3.0 is a Classic 68K Macintosh shareware planetary rescue
arcade shooter by Gerrit Goossen (Mixed Metaphor Software). Pilot your VX-12
patrol ship across alien landscapes, destroy hostage camps, and rescue captives
while evading enemy defenses.

![Soldiers of the Sun 3.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/31/31e4a0e7c1499b9a03873a9e9cfb003105226603105c2cf9115aa49af1ab8763.png)

Choose **New Game** from the **File** menu to select a level. Use the **Left**
and **Right** arrow keys to turn, **Up** to thrust, **Down** to drop a bomb,
**Space** to shoot, and **Esc** to end the game.
