---
id: blown-eye-preview
kind: game
title: "Blown Eye Preview"
summary: >-
  PowerPC horizontal parallax-scrolling shoot-'em-up preview by René Bauer
  (Impression89) inspired by R-Type and Nemesis, set in 256-color alien
  caverns.
developer: René Bauer / Impression89
publisher: Impression89
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  screen_size:
  - 640
  - 480
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: 99a44ec9f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged blown-eye-preview-ppc.hqx
      archive on PowerPC at 640x480 8-bit color. Boots to the Impression89
      title screen, launches into the scrolling Classic World preview level on
      mouse click, responds to E/S/D/F flight controls and Shift firing, and
      destroys enemies (score 0 to 1050) across 425 frontend ticks (425 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9153
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/blown-eye-preview-ppc.hqx
    expected_sha256: 6b1037444312e0f51872361af29fdc86b467fb91e86684a647b437cdcfa77b49
    expected_size: 883846
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/blown-eye-preview-ppc.hqx
    - https://github.com/benletchford/systemless/issues/9153
    license: Freeware Preview (Info-Mac)
    rights_holder: René Bauer / Impression89
    permission: >-
      Classic Macintosh preview demo submitted by the author to the Info-Mac
      Archive with intact archive redistribution permitted.
    notes: >-
      Original BinHex-encoded archive blown-eye-preview-ppc.hqx (883,846 bytes,
      SHA-256 6b1037444312e0f51872361af29fdc86b467fb91e86684a647b437cdcfa77b49)
      containing the PowerPC Macintosh application Blown Eye Preview.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/blown-eye-preview/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9153
    license: Freeware Preview (Info-Mac)
    rights_holder: René Bauer / Impression89
    permission: >-
      Captured from the unchanged blown-eye-preview-ppc.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 640x480 screenshot of Blown Eye Preview running on PowerPC
      showing the player spacecraft flying through the parallax-scrolling
      Classic World cavern with approaching enemies.
---

**Blown Eye Preview** is a PowerPC horizontal shoot-'em-up preview by **René
Bauer** (**Impression89**), distributed via the Info-Mac Archive.

Click the mouse button on the title screen to launch into the Classic World
preview level. Fly with **E** (up), **S** (left), **D** (down), and **F**
(right), and press **Shift** to fire.

![Blown Eye Preview](incoming/blown-eye-preview/screenshot.png)
