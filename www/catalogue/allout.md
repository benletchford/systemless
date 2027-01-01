---
id: allout
kind: game
title: "ALLOUT 1.1"
summary: >-
  2001 Macintosh PowerPC Lights Out-style puzzle game by Keith McLeod (NetCent
  Communications / NCBuy Development), hosted by Lew from the Down to Earth
  cartoon with over 50 levels and a random puzzle generator.
developer: Keith McLeod
publisher: NetCent Communications
year: 2001
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 99deffef4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged allout.hqx BinHex archive
      on PowerPC. Verified startup through the animated intro into the 5x5
      puzzle board (Level 01), live timer progression, animated host character
      (Lew), interactive level/control buttons, and tile hover/click input
      across 740 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9816
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/allout.hqx
    expected_sha256: cde7ec871c643ab22831437c9424cd0e2a16a80942ccbde75a3d2eca5b220b30
    expected_size: 536487
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/allout.hqx
    - https://github.com/benletchford/systemless/issues/9816
    license: Freeware
    rights_holder: NetCent Communications
    permission: >-
      Freely redistributable Freeware submitted directly by Keith McLeod (NCBuy
      Development) to the Info-Mac archive with explicit permission: "May be
      distributed freely, online or via CD-ROM providing that the software is
      not altered."
    notes: >-
      Original BinHex-encoded archive allout.hqx (536,487 bytes, SHA-256
      cde7ec871c643ab22831437c9424cd0e2a16a80942ccbde75a3d2eca5b220b30)
      containing ALLOUT v1.1 for PowerPC Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/allout/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9816
    license: Freeware
    rights_holder: NetCent Communications
    permission: >-
      Captured from the unchanged allout.hqx archive running in Systemless on
      PowerPC.
    notes: >-
      550-by-400 content-only screenshot of ALLOUT 1.1 running on PowerPC,
      showing the 5x5 puzzle grid with the center tile highlighted, level
      controls, timer and move counter, and Lew peeking from the lower-left
      portal.
---

![ALLOUT 1.1 gameplay screenshot showing the 5x5 puzzle grid with highlighted center tile, level controls, timer, move counter, and Lew](incoming/allout/screenshot.png)

*ALLOUT 1.1* is a 2001 Macintosh PowerPC Lights Out-style logic puzzle by Keith
McLeod (NetCent Communications / NCBuy Development), hosted by Lew from the
*Down to Earth* cartoon. Clicking any tile toggles the state of its neighbors
across more than 50 handcrafted levels plus a random board generator, built-in
solver, and move/time tracker.
