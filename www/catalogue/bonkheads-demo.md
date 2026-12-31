---
id: bonkheads-demo
kind: game
title: "Bonkheads Demo 1.0.4"
summary: >-
  Classic Macintosh 1-or-2-player simultaneous subterranean arcade platformer by
  1 A.M. Productions starring the troll brothers Grag and Thog defending
  Trollsville across 18 demo levels in 3 Underworlds.
developer: 1 A.M. Productions (Jason Tartaglia)
publisher: 1 A.M. Productions
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
runtime:
  executable_path: "Bonkheads Demo Installer/Bonkheads DEMO/BONKHEADS DEMO"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: e0c6d965b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      grag-and-thog-bonkheads-104.hqx archive on Classic 68K. Renders the 1 A.M.
      Productions splash screen, advances to the Main Menu with scrolling High
      Scores, opens the Worlds map dialog (Surfaceville) via ONE PLAYER, enters
      Level 1 via OK, and responds to keyboard movement across 600 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9682
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/grag-and-thog-bonkheads-104.hqx
    expected_sha256: 5e86c0bb62d2ec959417d37a7a13a1081d7b55f404e683e8f63750dfec2e0281
    expected_size: 2345330
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/grag-and-thog-bonkheads-104.hqx
    - https://github.com/benletchford/systemless/issues/9682
    license: Commercial demo (Info-Mac)
    rights_holder: 1 A.M. Productions
    permission: >-
      Explicitly submitted to Info-Mac by Jason Tartaglia (jtartaglia@1am.com,
      1 A.M. Productions) with explicit redistribution permission ("We grant
      permission for this program to be included on the Info-Mac CD-ROM.").
    notes: >-
      Original BinHex-encoded archive grag-and-thog-bonkheads-104.hqx
      (2,345,330 bytes, SHA-256
      5e86c0bb62d2ec959417d37a7a13a1081d7b55f404e683e8f63750dfec2e0281)
      containing the Classic 68K Macintosh application BONKHEADS DEMO 1.0.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bonkheads-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9682
    license: Commercial demo (Info-Mac)
    rights_holder: 1 A.M. Productions
    permission: >-
      Captured from the unchanged grag-and-thog-bonkheads-104.hqx archive
      running in Systemless on Classic 68K.
    notes: >-
      Content-only 640x480 screenshot of Bonkheads Demo 1.0.4 running on
      Classic 68K, showing Level 1 (Surfaceville) with Grag moving along the
      bottom floor, a bulldog patrolling the upper platform, the central TNT
      crate, and the score/trolls/level HUD.
---

![Bonkheads Demo 1.0.4 gameplay screenshot showing Grag in Level 1 Surfaceville with platforms, TNT crate, bulldog enemy, and HUD](incoming/bonkheads-demo/screenshot.png)

*Bonkheads* is a classic Macintosh 1-or-2-player simultaneous arcade platformer
by **1 A.M. Productions** starring the troll brothers **Grag** and **Thog**.

After a massive earthquake opens a passage from the surface down to
Trollsville, headbutt enemies from below to flip them and kick them off the
platforms before they recover. This playable demo includes **18 levels** across
**3 Underworlds** (Surfaceville, Ancientville, and Waterville).
