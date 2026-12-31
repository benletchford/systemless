---
id: spaceinvader-104
kind: game
title: "SpaceInvader! 1.04"
summary: >-
  Fast-action 256-colour classic Macintosh shoot-'em-up by Hui Dong featuring
  bullet and laser guns, four bomb-ship tiers, seven special enemy warships,
  supply drops, and bonus magic targets.
developer: Hui Dong
publisher: Hui Dong
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "SpaceInvader! 1.04 ƒ/SpaceInvader! 1.04"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: e0c6d965b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged space-invader-104.hqx
      archive on Classic 68K. Dismisses the unregistered shareware dialog via
      OK, renders the full-colour title and enemy legend screen, enters Level 1
      via the PLAY button, responds to Left/Right arrow movement and Spacebar
      firing (decrementing Score by 1 per bullet fired), and animates multiple
      enemy bomb ships and falling bombs across 355 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9680
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/space-invader-104.hqx
    expected_sha256: c84f7eb3d5a5a5e5e91543691f7fdaa69f5470ae01e49b8095c4cc9e2c725294
    expected_size: 338548
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/space-invader-104.hqx
    - https://github.com/benletchford/systemless/issues/9680
    license: Shareware (Info-Mac)
    rights_holder: Hui Dong
    permission: >-
      Explicitly submitted to Info-Mac as shareware by author Hui Dong
      (hui@rainbow.uchicago.edu) on 30 July 1995 with permission to distribute
      the unregistered copy ("The game is not protected. Please distribute only
      the unregistered copy.").
    notes: >-
      Original BinHex-encoded archive space-invader-104.hqx (338,548 bytes,
      SHA-256 c84f7eb3d5a5a5e5e91543691f7fdaa69f5470ae01e49b8095c4cc9e2c725294)
      containing the Classic 68K Macintosh application SpaceInvader! 1.04.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spaceinvader-104/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9680
    license: Shareware (Info-Mac)
    rights_holder: Hui Dong
    permission: >-
      Captured from the unchanged space-invader-104.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 640x480 screenshot of SpaceInvader! 1.04 running on Classic
      68K, showing Level 1 active gameplay with the player ship, a fired
      bullet, three enemy bomb ships, a falling bomb, and the top HUD.
---

![SpaceInvader! 1.04 gameplay screenshot showing Level 1 enemy bomb ships, player cannon, bullet in flight, and HUD](incoming/spaceinvader-104/screenshot.png)

*SpaceInvader! 1.04* is a fast-action 256-colour classic Macintosh shoot-'em-up
by **Hui Dong**.

Click **OK** on the shareware notice and click **PLAY** to start Level 1. Move
with the **Left/Right arrow keys** (or `[` and `]`), fire with the **Spacebar**,
toggle sound with `S`, adjust volume with `0`–`7`, pause with `P`, and end the
current game with `Q`. Catch friendly supply drops for extra lives, free
bullets, speed upgrades, and powerful lasers while dodging enemy bombs, mines,
and special warships.
