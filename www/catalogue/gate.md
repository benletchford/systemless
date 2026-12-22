---
id: gate
kind: game
title: Gate
summary: >-
  Classic Macintosh top-down action-adventure game by Joerg Kienzle and Seven
  Hills Software where you escape a castle prison, explore interconnected
  dungeon rooms, battle enemies, and defeat Darg the Firemaster.
developer: Joerg Kienzle
publisher: Seven Hills Software
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: da07be966
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gate.hqx archive on
      Classic 68K. Verifies clean startup through the Seven Hills Software
      splash screen to the Gate title screen, starting a new game via the Game
      menu into the dungeon playfield, and moving the hero with arrow keys to
      scroll the dungeon and trigger the wounded knight's quest scroll across
      540 frontend ticks (1,122 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8676
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/gate.hqx
    expected_sha256: 6a11cc6baaca8ab05a116dc0093681ccae4fa562211748b9a170ff849d502f28
    expected_size: 2032732
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/gate.hqx
    - https://github.com/benletchford/systemless/issues/8676
    license: Shareware (Info-Mac distribution)
    rights_holder: Seven Hills Software Corporation / Joerg Kienzle
    permission: >-
      Submitted by Joerg Kienzle for public shareware distribution via the
      Info-Mac Archive (game/adv/gate.hqx).
    notes: >-
      Original BinHex archive gate.hqx (2,032,732 bytes, SHA-256
      6a11cc6baaca8ab05a116dc0093681ccae4fa562211748b9a170ff849d502f28)
      containing the Gate 68K application (English, French, and German
      localisations) and registration utility.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/gate/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8676
    license: Shareware (Info-Mac distribution)
    rights_holder: Seven Hills Software Corporation / Joerg Kienzle
    permission: >-
      Captured from the unchanged gate.hqx archive running in Systemless.
---

![Gate gameplay](incoming/gate/gameplay.png)

**Gate** is a classic Macintosh top-down action-adventure game by Joerg Kienzle
and Seven Hills Software (1994). Escape the castle prison, explore
interconnected dungeon chambers, collect keys and items, battle enemies, and
defeat Darg the Firemaster to restore peace to the land.
