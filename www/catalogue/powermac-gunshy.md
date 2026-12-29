---
id: powermac-gunshy
kind: game
title: "PowerMac Gunshy 1.0"
summary: >-
  Classic Macintosh 256-color Mahjongg solitaire variant by Zeke Faux (built on
  E.C. Horvath's GunShy) where players match tiles depicting Power Macintosh
  models and Mac clones.
developer: Zeke Faux
publisher: Zeke Faux
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  screen_size:
  - 512
  - 342
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: fae6a5e7d
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged powermac-gunshy.hqx
      archive on 68K at 512x342 8-bit color. Boots cleanly to the GunShy
      startup dialog, starts a new 256-color PowerMac tile-matching board on
      clicking New, highlights a selected tile on click, and removes a matching
      pair of free tiles across 225 frontend ticks (825 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9167
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/powermac-gunshy.hqx
    expected_sha256: a587214399ea792468e094c27a5bc740880bbb83bf358a2817bfc611e1450df6
    expected_size: 599245
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/powermac-gunshy.hqx
    - https://github.com/benletchford/systemless/issues/9167
    license: Freeware (Info-Mac)
    rights_holder: Zeke Faux; E.C. Horvath
    permission: >-
      Classic Macintosh freeware submitted by Zeke Faux to the Info-Mac
      Archive; built on E.C. Horvath's GunShy whose startup notice grants
      permission to copy, not for profit, provided the copyright notice is
      retained.
    notes: >-
      Original BinHex-encoded archive powermac-gunshy.hqx (599,245 bytes,
      SHA-256 a587214399ea792468e094c27a5bc740880bbb83bf358a2817bfc611e1450df6)
      containing the 68K Macintosh application PowerMac Gunshy 1.0 and Manual.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/powermac-gunshy/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9167
    license: Freeware (Info-Mac)
    rights_holder: Zeke Faux; E.C. Horvath
    permission: >-
      Captured from the unchanged powermac-gunshy.hqx archive running in
      Systemless on 68K.
    notes: >-
      Content-only 512x322 screenshot of PowerMac Gunshy 1.0 running on 68K
      showing the 256-color tile board of Power Macintosh models and Mac clones.
---

**PowerMac Gunshy 1.0** is a classic Macintosh 256-color Mahjongg solitaire
variant by **Zeke Faux** (built on **E.C. Horvath's** *GunShy*), distributed as
freeware via the Info-Mac Archive.

Click **New** on the startup dialog to deal a pyramid of tiles featuring Power
Macintosh models and Mac clones, then click matching free tiles to clear the
board.

![PowerMac Gunshy 1.0](incoming/powermac-gunshy/screenshot.png)
