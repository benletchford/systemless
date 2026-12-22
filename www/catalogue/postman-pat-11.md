---
id: postman-pat-11
kind: game
title: Postman Pat 1.1
summary: >-
  Classic 68K Macintosh 256-color arcade action game by Garth Shoemaker where
  you play a cyborganic postal carrier fighting through waves of angry public
  servants with projectile junk mail and a grenade launcher.
developer: Garth Shoemaker
publisher: Garth Shoemaker
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 242a9a0c2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Postman Pat 1.1 BinHex
      archive (Postman Pat) on 68K. Clicks past the Titus Entertainment splash
      screen to the title screen with High Scores, opens File -> New game to
      enter Level 1, clicks to start the wave, and verifies active gameplay
      with advancing enemies, vehicles, explosions, and HUD updates (Score,
      Lives, Grenades, Level) across 835 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8723
runtime:
  executable_path: Postman Pat
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/postman-pat-11.hqx
    expected_sha256: d6fa5c189fc05950fee1d0d42175683473d0271ac3f5ad55910924cba4c04baf
    expected_size: 971629
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/postman-pat-11.hqx
    - https://github.com/benletchford/systemless/issues/8723
    license: Freeware
    rights_holder: Garth Shoemaker
    permission: >-
      Freely redistributable classic Macintosh freeware game by Garth
      Shoemaker, submitted to the Info-Mac archives (/info-mac/game/arc/).
    notes: >-
      Original BinHex archive containing Postman Pat (971,629 bytes, SHA-256
      d6fa5c189fc05950fee1d0d42175683473d0271ac3f5ad55910924cba4c04baf).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/postman-pat-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8723
    rights_holder: Garth Shoemaker
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware
      Postman Pat 1.1 classic Macintosh application.
    notes: >-
      Content-only gameplay capture of Postman Pat 1.1 on 68K showing Level 1
      active wave with enemies, vehicles, explosion effect, and Score/Lives/
      Grenades/Level HUD, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/postman-pat-11.hqx
- https://github.com/benletchford/systemless/issues/8723
---

![Postman Pat 1.1 gameplay](incoming/postman-pat-11/screenshot.png)

Take on waves of angry public servants in **Postman Pat 1.1**, **Garth
Shoemaker**'s classic 256-color 68K Macintosh arcade action game. Armed with
projectile junk mail and a grenade launcher, your cyborganic postal carrier
must fight through the neighborhood to deliver the mail.

## Getting Started

- Click the **Titus Entertainment** splash screen to advance to the title
  screen.
- Open the **File** menu and select **New game** (or press **⌘N**) to enter
  Level 1.
- Click the playfield to begin the wave and fend off incoming enemies.
