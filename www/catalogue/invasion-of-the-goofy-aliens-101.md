---
id: invasion-of-the-goofy-aliens-101
kind: game
title: Invasion of the Goofy Aliens 1.0.1
summary: >-
  Classic Macintosh 68K arcade shooter by J. Zack in which players use a pea
  shooter to hit goofy aliens popping out around Earth landmarks before the
  countdown timer expires.
developer: J. Zack
publisher: J. Zack
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Arcade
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
      1.0.1 BinHex archive (Invasion of the Goofy Aliens/Invasion of the Goofy Aliens)
      on 68K at 800x600. Boots to the title screen, clicks Begin New Game, dismisses
      the Level 1 briefing dialog ("A Day In The Park..."), and hits an alien with the
      pea shooter, incrementing the score from 0 to 1 while the timer counts down from
      59 to 55 across 820 frontend ticks (1420 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7718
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
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/invasion-aliens-101.hqx
    expected_sha256: 706345ba1bc46d8cf676256196445811ce7e0315e1fd002ebcf6862738ae31d5
    expected_size: 2528418
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/invasion-aliens-101.hqx
    - https://github.com/benletchford/systemless/issues/7718
    license: Freeware
    rights_holder: J. Zack
    permission: >-
      Freeware submitted to the public Info-Mac archive with the author J. Zack's
      release note explicitly permitting free redistribution ("This file may be
      freely distributed as long as the \"Read Me\" file is included. Please feel
      free to include this game on any CD-Roms, see the \"Read Me\" file for more
      info.").
    notes: >-
      Original BinHex-encoded archive containing Invasion of the Goofy Aliens 1.0.1
      (2,528,418 bytes, SHA-256
      706345ba1bc46d8cf676256196445811ce7e0315e1fd002ebcf6862738ae31d5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/invasion-of-the-goofy-aliens-101/gameplay.png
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
      512-by-342 content-only 68K gameplay capture showing Invasion of the Goofy Aliens
      1.0.1 Level 1 ("A Day In The Park...") mid-game with active goofy aliens, lives
      icons, score (1), and countdown timer (55), excluding the Classic Mac menu bar
      and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/invasion-aliens-101.hqx
- https://github.com/benletchford/systemless/issues/7718
---

![Invasion of the Goofy Aliens 1.0.1 gameplay](incoming/invasion-of-the-goofy-aliens-101/gameplay.png)

Invasion of the Goofy Aliens 1.0.1 is a classic Macintosh 68K arcade shooting
game by J. Zack. Armed with a pea shooter, players click on goofy aliens popping
out from behind scenery to rack up hits before the countdown timer runs out.
