---
id: missions-of-the-reliant-22
kind: game
title: Missions of the Reliant 2.2
summary: >-
  1996 classic Macintosh 68K starship combat and crew-command arcade-strategy
  game by Michael Rubin, combining real-time space battles with bridge crew
  orders and vessel upgrades.
developer: Michael Rubin
publisher: Michael Rubin
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: beb95cc45
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      missions-of-reliant-22.hqx archive on 68K. Verifies clean startup to the
      3D-rendered title screen, pressing N to open Mission Selection, clicking
      Begin into Mission 1 (Assault on the Alliance) with the starship Reliant,
      starbase, bridge crew portraits, radar minimap, and live HUD, selecting
      an Alliance Vessel Enhancement, raising shields to 100% with key 2, and
      smooth ship rotation with Right Arrow and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8610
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
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/missions-of-reliant-22.hqx
    - https://github.com/benletchford/systemless/issues/8610
    license: Shareware (Info-Mac distribution)
    rights_holder: Michael Rubin
    permission: >-
      Submitted directly by the author (mrubin@uic.edu) to the Info-Mac
      Archive for public shareware distribution.
    notes: >-
      Original BinHex archive missions-of-reliant-22.hqx (2,223,028 bytes,
      SHA-256 9f2d551bf858eae8203accdd3db2690f152b98970160aae797a0515344fbb5af).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/missions-of-the-reliant-22/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8610
    license: Shareware (Info-Mac distribution)
    rights_holder: Michael Rubin
    permission: >-
      Captured from the unchanged missions-of-reliant-22.hqx archive running
      in Systemless.
---

![Missions of the Reliant 2.2 gameplay](incoming/missions-of-the-reliant-22/gameplay.png)

**Missions of the Reliant 2.2** is a 1996 classic Macintosh 68K starship action
and strategy game by Michael Rubin (Honorable Mention for Best New Shareware
Game of 1994 at MacWorld Expo Boston). Commanding the starship *Reliant* and
its four bridge officers—Weapons, Helmsman, Engineer, and Doctor—you manage
shields, lasers, torpedoes, and vessel enhancements in real-time space combat
across the Interplanetary Alliance.
