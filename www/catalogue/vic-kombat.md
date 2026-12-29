---
id: vic-kombat
kind: game
title: Vic Kombat 4.1
summary: >-
  Classic 68k Macintosh shareware digitized-photo fighting game by Jim & i
  Productions featuring mouse-driven martial arts combat, sound effects, and
  fatalities.
developer: Jim & i Productions
publisher: Jim & i Productions
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: a0a26940c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged vic-kombat-11.hqx archive
      on 68k (VK4.1/Vic Kombat4.1). Verifies dismissing the Unregistered Copy
      shareware dialog, advancing past the skull title screen, starting a New
      Game from the File menu, and live mouse-click combat with fighter kick
      animation and opponent damage bar progression across 594 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8490
runtime:
  executable_path: VK4.1/Vic Kombat4.1
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/vic-kombat-11.hqx
    expected_sha256: 54735bbb262643a99f9075bb0674e4086e6e909a2602fbc43aebabf4a8ff7d85
    expected_size: 1314415
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/vic-kombat-11.hqx
    - https://github.com/benletchford/systemless/issues/8490
    license: Shareware
    rights_holder: Jim & i Productions
    permission: >-
      Explicitly labeled shareware in the in-game Unregistered Copy dialog and
      distributed publicly through the Info-Mac archive.
    notes: >-
      Original BinHex archive vic-kombat-11.hqx (1,314,415 bytes, SHA-256
      54735bbb262643a99f9075bb0674e4086e6e909a2602fbc43aebabf4a8ff7d85)
      containing the 68k Vic Kombat 4.1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/vic-kombat/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8490
    license: Shareware
    rights_holder: Jim & i Productions
    permission: >-
      Captured from the unchanged vic-kombat-11.hqx archive running in
      Systemless.
---

![Vic Kombat 4.1 gameplay](incoming/vic-kombat/gameplay.png)

**Vic Kombat 4.1** is a classic 68k Macintosh shareware fighting game created by
Jim & i Productions in 1995. Inspired by *Mortal Kombat*, it uses digitized
black-and-white fighter photography and unique mouse-only controls—click
directly on your opponent to strike specific body parts, adjust difficulty and
speed from the Options menu, and wear down your rival's health bar.
