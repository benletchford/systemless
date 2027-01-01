---
id: bot-10
kind: game
title: "'bot 1.0"
summary: >-
  Classic 1991 Macintosh 68K robot programming and battle arena game by David H.
  Chait and Jason A. Davis (Future Generation Software) where scripted 'bots
  maneuver, scan, and duel in real time.
developer: David H. Chait and Jason A. Davis (Future Generation Software)
publisher: Future Generation Software
year: 1991
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: a720bfecb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bot10.cpt Compact Pro
      archive on Classic 68K. Verified dismissing the Future Generation Software
      splash dialog, opening File -> Open 'bot..., loading BF ZAP and KAMAKAZI
      from ".bot" Files, starting a battle via Arena -> Start Battle, and
      observing live robot movement, projectiles, and Watcher telemetry
      advancing from Ticks: 140 to Ticks: 290 across 680 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9787
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/bot10.cpt
    expected_sha256: 666a64980251aab5135db9cb054c1cc2ea607a95d9337643e5b8b3551294b51e
    expected_size: 241664
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/bot10.cpt
    - https://github.com/benletchford/systemless/issues/9787
    license: Shareware
    rights_holder: David H. Chait and Jason A. Davis (Future Generation Software)
    permission: >-
      Public $15 shareware release by Future Generation Software distributed
      through classic Macintosh shareware archives.
    notes: >-
      Original Compact Pro archive bot10.cpt (241,664 bytes, SHA-256
      666a64980251aab5135db9cb054c1cc2ea607a95d9337643e5b8b3551294b51e)
      containing 'bot Arena 1.0, 'bot Developer 1.0, sample ".bot" Files, and
      Tutorial materials.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bot-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9787
    license: Shareware
    rights_holder: David H. Chait and Jason A. Davis (Future Generation Software)
    permission: >-
      Captured from the unchanged bot10.cpt archive running in Systemless on
      Classic 68K.
    notes: >-
      500-by-323 content-only screenshot of 'bot Arena 1.0 running on Classic
      68K showing BF ZAP and KAMAKAZI battling in the ARENA window alongside the
      Watcher telemetry window at Ticks: 290.
---

!['bot 1.0 gameplay screenshot showing BF ZAP and KAMAKAZI battling in the ARENA window alongside the Watcher status window](incoming/bot-10/screenshot.png)

*'bot 1.0* (*'bot Arena 1.0*) is a 1991 Classic 68K Macintosh robot programming
and battle arena game by David H. Chait and Jason A. Davis (Future Generation
Software). Players load scripted battle robots from the included `".bot" Files`
folder—or author their own using the bundled *'bot Developer 1.0*—and pit them
against one another in real-time arena combat while monitoring armor, CPU,
engine, tread, and battery gauges in the Watcher window.
