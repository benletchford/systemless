---
id: mad-breaker-11
kind: game
title: "MadBreaker 1.1"
summary: >-
  1999 Macintosh PowerPC Breakout-style arcade brick-breaker by Marc Honnorat
  (Chamane eMedia), complete with multiple difficulty levels and the bundled
  MadEditor level creator.
developer: Marc Honnorat
publisher: Chamane eMedia
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 1f2545742
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mad-breaker-11.hqx BinHex
      archive on PowerPC. Verified startup into the playfield window, starting
      Level 1 via File -> New, mouse paddle tracking, ball launch on click,
      mid-flight ball trajectory, and ball-count transition (3 to 2 balls)
      across 306 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9823
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mad-breaker-11.hqx
    expected_sha256: c28bc5882fcd9342544388d968f2a2214da8683b7210758582aeeda8975c78cf
    expected_size: 537924
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/mad-breaker-11.hqx
    - https://github.com/benletchford/systemless/issues/9823
    license: Freeware
    rights_holder: Marc Honnorat
    permission: >-
      Freely redistributable Freeware submitted directly by Marc Honnorat
      (Chamane eMedia) to the public Info-Mac archive in August 1999.
    notes: >-
      Original BinHex-encoded archive mad-breaker-11.hqx (537,924 bytes,
      SHA-256 c28bc5882fcd9342544388d968f2a2214da8683b7210758582aeeda8975c78cf)
      containing MadBreaker 1.1 and MadEditor 1.0 for PowerPC Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mad-breaker-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9823
    license: Freeware
    rights_holder: Marc Honnorat
    permission: >-
      Captured from the unchanged mad-breaker-11.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      624-by-452 content-only screenshot of MadBreaker 1.1 running on PowerPC,
      showing Level 1 with the multi-color brick layout, silver paddle, blue
      ball in mid-flight, and top status bar (Score, Balls, Difficulty).
---

![MadBreaker 1.1 gameplay screenshot showing Level 1 with multi-color bricks, silver paddle, blue ball in flight, and top status bar](incoming/mad-breaker-11/screenshot.png)

*MadBreaker 1.1* is a 1999 Macintosh PowerPC Breakout-style arcade game by Marc
Honnorat (Chamane eMedia). Players bounce the ball off the mouse-controlled
paddle to clear multi-color brick formations across escalating levels and
difficulty settings, with the bundled *MadEditor 1.0* utility included for
designing custom levels.
