---
id: thezone-151
kind: game
title: TheZone 1.5.1
summary: >-
  Classic Macintosh inertial space-arcade shooter by DAPPSoft featuring
  3D-rendered sprites, collision physics, enemy hordes, and mother bases.
developer: DAPPSoft
publisher: DAPPSoft
year: 1999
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
    systemless_version: c1fedcc0d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged zone-151.hqx archive on Classic
      68K at 800x600. Dismisses the shareware registration dialog (Not Yet), advances
      past the DAPPSoft splash screen to the main menu, starts active gameplay (Play
      The Game), and verifies ship rotation (Keypad 6), thrust and Speed gauge (Keypad
      8), plasma firing (Command), asteroid movement, radar heading rotation, and Bonus
      countdown across 530 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8436
runtime:
  executable_path: TheZone_1.5.1_Installer/TheZone 1.5.1 ƒ/TheZone
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 28ce2b629f23baa9b0be1d8ba34f5ba112085fc8141810efdb2db93e953dd6b2
    size_bytes: 1457790
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/zone-151.hqx
    - https://github.com/benletchford/systemless/issues/8436
    license: Shareware
    rights_holder: DAPPSoft
    permission: >-
      Classic Macintosh shareware arcade game (playable up to level 10 unregistered)
      submitted directly by DAPPSoft to the public Info-Mac archive for free
      redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive zone-151.hqx (1,457,790 bytes, SHA-256
      28ce2b629f23baa9b0be1d8ba34f5ba112085fc8141810efdb2db93e953dd6b2) containing
      TheZone_1.5.1_Installer/TheZone 1.5.1 ƒ/TheZone.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 055bcc3cdc49296e48539555816baf2c51dc55458fb7806a91b140aeb1a3ed8f
    size_bytes: 26910
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8436
    license: Shareware
    rights_holder: DAPPSoft
    permission: Captured from the unchanged zone-151.hqx archive running in Systemless.
---

![TheZone 1.5.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/05/055bcc3cdc49296e48539555816baf2c51dc55458fb7806a91b140aeb1a3ed8f.png)

**TheZone 1.5.1** is a classic Macintosh inertial space-arcade shooter by
DAPPSoft featuring 3D-rendered sprites, bouncy collision physics, enemy waves,
and heavily defended mother bases. Pilot your ship through evil space using
the keypad (`4`/`6` rotate, `8` thrust, `Command` fire) while tracking targets
on the radar and watching your shields, ammo, and bonus timer.
