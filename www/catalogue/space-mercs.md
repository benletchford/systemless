---
id: space-mercs
kind: game
title: Space Mercs 0.9.5
summary: >-
  Classic 68K Macintosh space-war and mining arcade game by Scott A. Miller,
  blending fast-paced multi-ship combat with ore harvesting, refining, and
  between-round ship upgrades.
developer: Scott A. Miller
publisher: Scott A. Miller
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 68a4492cc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Space Mercs 0.9.5 BinHex
      archive on classic 68K (--prefer-classic-68k). Opens File -> New Game from the
      256-color title screen, confirms the 4-player setup dialog (Return), dismisses the
      Entering Mining Zone prompt (OK), and plays in the starfield arena—holding W (thrust),
      D (rotate right), and Ctrl (Ion Cannon) to move Player 1 and fire 7 Ion Cannon
      shots (ammo 2000 to 1993, heat 1 to 2) while AI ships battle across 470 frontend
      ticks (1,042 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8151
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 3dfbce14971f2ff9180d448d5bb161ebd731ec8ea58458e2a19ef63423cc2037
    size_bytes: 943681
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/space-mercs-95.hqx
    - https://github.com/benletchford/systemless/issues/8151
    license: Freeware
    rights_holder: Scott A. Miller
    permission: >-
      Freely redistributable public beta release uploaded directly by the author
      (Scott A. Miller) to the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded Compact Pro archive space-mercs-95.hqx (943,681 bytes,
      SHA-256 3dfbce14971f2ff9180d448d5bb161ebd731ec8ea58458e2a19ef63423cc2037)
      containing Space Mercs 0.9.5 and its default game sets.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 597697d6328444ea27f59cc918d0e2bf85f9fe2012d3986ba62f2a915df4862d
    size_bytes: 7656
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8151
    rights_holder: Scott A. Miller
    permission: >-
      Fresh Systemless capture from the freely redistributable Space Mercs 0.9.5
      Info-Mac distribution.
---

![Space Mercs 0.9.5 gameplay](https://assets.systemless.org/catalogue/media/sha256/59/597697d6328444ea27f59cc918d0e2bf85f9fe2012d3986ba62f2a915df4862d.png)

**Space Mercs 0.9.5** is a classic 68K Macintosh space-war and mining arcade
game by Scott A. Miller that pairs multi-ship combat with ore harvesting and
between-round ship refitting.

Pilot your mining craft through disputed space to collect and refine ore
deposits for credits while fending off rival human or AI pilots. Player 1 flies
with **W** (thrust), **A**/**D** (rotate), **Q**/**E** (thrust and turn),
**Ctrl** (Weapon 1), and **Shift** (Weapon 2), and the built-in editor lets you
customize game sets, weapons, and physics.
