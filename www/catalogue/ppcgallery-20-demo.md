---
id: ppcgallery-20-demo
kind: game
title: "PPCGallery 2.0 Demo"
summary: >-
  Classic 1999 PowerPC Macintosh shooting gallery arcade game by Taro Kobo
  where you aim and shoot animated teddy-bear targets popping out of a
  3D-rendered street scene.
developer: "Taro Kobo"
publisher: "Taro Kobo"
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 85934812e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (gallery-demo-ppc.hqx) on PowerPC. Boots cleanly through the Demo notice
      dialog and animated title screen into Stage 1, renders the street scene
      and HUD (Bullets, Enemies, Lives), and registers target hits (Bullets
      10 -> 9, Enemies 15 -> 14) with zero budget-exhausted frames across 835
      frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9570
runtime:
  executable_path: "PPCGalleryDemo/PPCGalleryDemo"
  screen_size: [640, 480]
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/gallery-demo-ppc.hqx
    expected_sha256: 1f6dd347656457646894d348e8e332db2e11c7c97aa848cb0672c72f8f4b2fcb
    expected_size: 1533938
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/gallery-demo-ppc.hqx
    - https://github.com/benletchford/systemless/issues/9570
    license: Freeware demo (submitted to Info-Mac by author)
    rights_holder: "Taro Kobo"
    permission: >-
      Demo release distributed by the author (setorika@lib.bekkoame.or.jp)
      through the Info-Mac Archive (/info-mac/game/gallery-demo-ppc.hqx).
    notes: >-
      Original BinHex archive gallery-demo-ppc.hqx (1,533,938 bytes, SHA-256
      1f6dd347656457646894d348e8e332db2e11c7c97aa848cb0672c72f8f4b2fcb),
      containing the PowerPC PPCGalleryDemo application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ppcgallery-20-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9570
    license: Freeware demo (submitted to Info-Mac by author)
    rights_holder: "Taro Kobo"
    permission: >-
      Fresh Systemless capture from the unchanged gallery-demo-ppc.hqx archive.
    notes: >-
      Content-only 640x480 capture of PPCGallery 2.0 Demo on PowerPC showing
      Stage 1 gameplay after hitting a teddy-bear target.
---

![PPCGallery 2.0 Demo gameplay screenshot showing Stage 1 street scene and HUD](incoming/ppcgallery-20-demo/screenshot.png)

*PPCGallery 2.0 Demo* (1999) is a classic PowerPC Macintosh shooting gallery
arcade game by Taro Kobo. This one-stage demo features smooth animated
teddy-bear targets popping out of windows and doorways along a 3D-rendered
street.

## Controls

- Click **OK** on the demo notice dialog, then click the title screen to start
  Stage 1.
- Move the mouse to aim and click to shoot targets before they shoot back.
