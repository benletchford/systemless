---
id: cloudz-109
kind: game
title: "!Cloudz! 1.0.9"
summary: >-
  3D sky-bound arcade action game by Judah Software where a baby bat bounces
  across floating textured blocks, dodges CloudRodentz, and collects cookies
  on the way to the level exit.
developer: Adam Winiecki (Judah Software)
publisher: Judah Software
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: 536b049da
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged cloudz-109.hqx archive
      on PowerPC at 800x600. Boots cleanly through the Judah Software splash,
      title screen, and 3D block tutorial to the main menu, starts a New Game
      on Beginner difficulty, and runs full-screen 3D textured gameplay with
      mouse camera rotation and live HUD (Score, Level, Cookies, Bonus, Lives)
      across 1,245 frontend ticks (1,214 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9227
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cloudz-109.hqx
    expected_sha256: a72df679bdac7a07f08d7f8e1617c4061951389683055a80ad4631f7184f26da
    expected_size: 6245523
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/cloudz-109.hqx
    - https://github.com/benletchford/systemless/issues/9227
    license: Shareware (Judah Software / Info-Mac)
    rights_holder: Adam Winiecki (Judah Software)
    permission: >-
      Author-submitted classic Macintosh shareware 3D arcade game
      (From: judahsw@ixpres.com, Judah Software) distributed via the Info-Mac
      Archive with non-commercial redistribution permitted.
    notes: >-
      Original BinHex-encoded archive cloudz-109.hqx (6,245,523 bytes, SHA-256
      a72df679bdac7a07f08d7f8e1617c4061951389683055a80ad4631f7184f26da)
      containing the PowerPC Macintosh application !Cloudz! 1.0.9.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/cloudz-109/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9227
    license: Shareware (Judah Software / Info-Mac)
    rights_holder: Adam Winiecki (Judah Software)
    permission: >-
      Captured from the unchanged cloudz-109.hqx archive running in Systemless
      on PowerPC.
    notes: >-
      Content-only 800x600 3D gameplay screenshot of !Cloudz! 1.0.9 on Level 0
      showing the baby bat bouncing along green textured blocks toward floating
      cookies with the live Score, Level, Cookies, Bonus, and Lives HUD.
---

**!Cloudz! 1.0.9** is a 3D PowerPC arcade action game by **Adam Winiecki**
(**Judah Software**), submitted to the Info-Mac Archive in 1998.

Set high above the clouds where gravity is biased, you guide a baby bat across
floating textured blocks — including disappearing, wind, spinner, teleporter,
and moving blocks — while shooting cookies at CloudRodentz and racing to reach
the exit across Beginner, Intermediate, Advanced, and Expert levels.

![!Cloudz! 1.0.9 gameplay](incoming/cloudz-109/screenshot.png)
