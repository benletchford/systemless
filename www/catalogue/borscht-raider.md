---
id: borscht-raider
kind: game
title: Borscht Raider 1.0
summary: >-
  Classic Macintosh 68K and PowerPC overhead arcade obstacle-course game by
  Shannon Schroeder where you guide a feisty hero through 25 levels dodging enemies and
  collecting keys in search of borscht.
developer: Shannon Schroeder
publisher: Shannon Schroeder
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: fcf40d911
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Borscht Raider 1.0 BinHex
      archive (Borscht Raider™ 1.0 Installer/Borscht Raider™ 1.0 PPC/Borscht Raider™ 1.0
      PPC) on PowerPC at 800x600. Boots to the shareware Register dialog, enters the title
      screen after clicking Not yet, starts Level 1 overhead gameplay via NEW GAME,
      and responds to keyboard arrow movement across 938 frontend ticks (938 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7744
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: fcf40d911
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Borscht Raider 1.0 BinHex
      archive (Borscht Raider™ 1.0 Installer/Borscht Raider™ 1.0 68k/Borscht Raider™ 1.0
      68k) on Classic 68K at 800x600. Boots to the shareware Register dialog, enters the
      title screen after clicking Not yet, starts Level 1 overhead gameplay via NEW
      GAME, and responds to keyboard arrow movement across 938 frontend ticks (1,538 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7744
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 664f6d3abf6fb951288316ac642454bc2e8eaaa0d94f9e0bf3ae5c77ff81720e
    size_bytes: 1687684
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/borscht-raider-10.hqx
    - https://github.com/benletchford/systemless/issues/7744
    license: Shareware
    rights_holder: Shannon Schroeder
    permission: >-
      Author-submitted Info-Mac shareware distribution ($10 US) with in-game
      shareware evaluation notice ("Borscht Raider is distributed as shareware. That means
      you're free to test it for as long as it takes to decide whether or not you intend to
      keep it.").
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Borscht Raider 1.0
      Installer VISE package with both PowerPC and Classic 68K builds (1,687,684 bytes,
      SHA-256 664f6d3abf6fb951288316ac642454bc2e8eaaa0d94f9e0bf3ae5c77ff81720e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b4cfc1f37b3425db75df2277b9064e4f73b219c184c48e2545917d9d46ce9a5c
    size_bytes: 42085
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7744
    rights_holder: Shannon Schroeder
    permission: >-
      Fresh Systemless capture from the freely redistributable Borscht Raider 1.0
      Macintosh shareware distribution.
    notes: >-
      546-by-424 content-only PowerPC gameplay capture showing Level 1 with the
      player hero, patrolling enemies, campfire, keys, locked doors, and the score, keys,
      and lives HUD, excluding the Classic Mac menu bar and window frame.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/borscht-raider-10.hqx
- https://github.com/benletchford/systemless/issues/7744
---

![Borscht Raider 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/b4/b4cfc1f37b3425db75df2277b9064e4f73b219c184c48e2545917d9d46ce9a5c.png)

Borscht Raider 1.0 is a classic 68K and PowerPC Macintosh overhead arcade
obstacle-course game by Shannon Schroeder. Dismiss the shareware prompt with
**Not yet**, click **NEW GAME**, and navigate 25 levels across 5 themed areas
while dodging enemies, unlocking doors, and hunting for borscht.
