---
id: fantasy-quest
kind: game
title: Fantasy Quest
summary: >-
  Classic 1990 monochrome Macintosh illustrated graphic adventure by Thomas
  Keith Stone, combining menu-driven room commands, weapons, and fixed or
  random game scenarios.
developer: Thomas Keith Stone
publisher: Thomas Keith Stone
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: f542d30a1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged fantquest-game.hqx
      archive on classic 68K (Fantasy Quest). Verifies booting to the
      illustrated title screen, starting a Fixed Game Scenario via
      Commands -> Play, entering the illustrated bedroom scene, and executing
      Commands -> Turn TV on to update both the room illustration and text
      transcript across 395 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8526
runtime:
  executable_path: Fantasy Quest
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/fantquest-game.hqx
    expected_sha256: 361853733e82dd70fbecfffe3a525c1f3eea1ab308902aeefd0cb08be2485874
    expected_size: 1116304
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/fantquest-game.hqx
    - https://github.com/benletchford/systemless/issues/8526
    license: Freeware / Shareware (freely redistributable)
    rights_holder: Thomas Keith Stone
    permission: >-
      Submitted to the Info-Mac archive for public redistribution.
    notes: >-
      Original BinHex archive fantquest-game.hqx (1,116,304 bytes, SHA-256
      361853733e82dd70fbecfffe3a525c1f3eea1ab308902aeefd0cb08be2485874).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/fantasy-quest/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8526
    license: Freeware / Shareware (freely redistributable)
    rights_holder: Thomas Keith Stone
    permission: >-
      Captured from the unchanged fantquest-game.hqx archive running in
      Systemless.
---

![Fantasy Quest gameplay](incoming/fantasy-quest/gameplay.png)

**Fantasy Quest** is a 1990 monochrome Macintosh illustrated adventure game by
Thomas Keith Stone. Players choose between a Fixed Game Scenario and a Random
Game Scenario, exploring illustrated rooms and issuing actions through the
**Commands** and **Weapons** menus.
