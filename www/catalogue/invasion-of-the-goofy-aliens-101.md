---
id: invasion-of-the-goofy-aliens-101
kind: game
title: Invasion of the Goofy Aliens 1.0.1
summary: >-
  Classic Macintosh 68K arcade shooter by J. Zack in which players use a pea
  shooter to hit goofy aliens popping out around Earth landmarks before the countdown
  timer expires.
developer: J. Zack
publisher: J. Zack
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Arcade
aliases:
- /invasion-goofy-aliens
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 6898a7aa9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Invasion of the Goofy Aliens
      1.0.1 BinHex archive (Invasion of the Goofy Aliens/Invasion of the Goofy Aliens) on
      68K at 800x600. Boots to the title screen, clicks Begin New Game, dismisses the
      Level 1 briefing dialog ("A Day In The Park..."), and hits an alien with the pea
      shooter, incrementing the score from 0 to 1 while the timer counts down from 59
      to 55 across 820 frontend ticks (1420 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7718
  - date: "2026-10-02"
    tester: Catalogue maintainer
    systemless_version: 0.73.0 + deterministic play runner and release browser build
    architecture: 68k
    environment: >-
      The unchanged Info-Mac archive opened its 68K application, displayed the title
      menu, accepted Begin New Game, showed the first level objective, and reached the
      active park scene with moving aliens, a timer, and mouse aiming and shooting. The
      release browser fetched the same archive and reached the live level.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3845
runtime:
  executable_path: Invasion of the Goofy Aliens/Invasion of the Goofy Aliens
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 706345ba1bc46d8cf676256196445811ce7e0315e1fd002ebcf6862738ae31d5
    size_bytes: 2528418
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/invasion-aliens-101.hqx
    - https://github.com/benletchford/systemless/issues/7718
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/invasion-aliens-101.hqx
    license: Freeware
    rights_holder: J. Zack
    permission: Freeware submitted to the public Info-Mac archive with the author J. Zack's release
      note explicitly permitting free redistribution ("This file may be freely distributed as
      long as the \"Read Me\" file is included. Please feel free to include this game on any CD-Roms,
      see the \"Read Me\" file for more info.").
    notes: Original BinHex-encoded archive containing Invasion of the Goofy Aliens 1.0.1 (2,528,418
      bytes, SHA-256 706345ba1bc46d8cf676256196445811ce7e0315e1fd002ebcf6862738ae31d5). The bundled
      Read Me permits free redistribution of the complete, unchanged archive. It also permits
      CD-ROM distribution under the same condition.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4d75aefbe738c6b6278378790f9d8e3dcd66fbcf028b2244207c498e4f830dc7
    size_bytes: 103009
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7718
    rights_holder: J. Zack
    permission: >-
      Fresh Systemless capture from the freely redistributable Invasion of the Goofy
      Aliens 1.0.1 Macintosh distribution.
    notes: >-
      512-by-342 content-only 68K gameplay capture showing Invasion of the Goofy
      Aliens 1.0.1 Level 1 ("A Day In The Park...") mid-game with active goofy aliens,
      lives icons, score (1), and countdown timer (55), excluding the Classic Mac menu bar
      and host UI.
- id: capture-invasion-goofy-aliens
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4cd508a750704ae5720e7fa6033ea39c873bb711f202f4075b05c256c1b98236
    size_bytes: 268003
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/3845
    permission: Fresh Systemless gameplay capture from the unchanged redistributable package.
      Underlying artwork remains its owner's property.
    notes: Exact 512-by-343 game-content crop at (144,129) from an 800-by-600 Systemless framebuffer
      during the first active park level; host and emulator framing excluded.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/invasion-aliens-101.hqx
- https://github.com/benletchford/systemless/issues/7718
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/invasion-aliens-101.hqx
---

![Invasion of the Goofy Aliens 1.0.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/4d/4d75aefbe738c6b6278378790f9d8e3dcd66fbcf028b2244207c498e4f830dc7.png)

Invasion of the Goofy Aliens 1.0.1 is a classic Macintosh 68K arcade shooting
game by J. Zack. Armed with a pea shooter, players click on goofy aliens popping
out from behind scenery to rack up hits before the countdown timer runs out.
