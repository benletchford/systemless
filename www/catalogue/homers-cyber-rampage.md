---
id: homers-cyber-rampage
kind: game
title: "Homers Cyber Rampage"
summary: >-
  Classic 68K Macintosh arcade chase game by Cyber Cheese Software where players
  guide Homer around a Krusty-themed grid to collect roaming televisions while
  dodging Chief Wiggum.
developer: Cyber Cheese Software
publisher: Cyber Cheese Software
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 552070a72
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged homers-cyber-rampage.hqx
      BinHex archive on Classic 68K. Verified startup, About dialog, Game ->
      Begin menu selection, clicking to start active gameplay, mouse-guided
      movement across the Krusty grid, moving television and Chief Wiggum
      sprites, and Bonus timer countdown (250 to 200) across 270 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9841
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/homers-cyber-rampage.hqx
    expected_sha256: 4153649265889c6b79b728514285792e55dcea6b631d0456f9ff7c4371ad8842
    expected_size: 293570
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/homers-cyber-rampage.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/00arc-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9841
    license: Freeware
    rights_holder: Cyber Cheese Software
    permission: >-
      Freely redistributable freeware submitted to the public Info-Mac Macintosh
      games archive; the in-game About dialog explicitly states "Shareware Cost
      = Free".
    notes: >-
      Original BinHex archive homers-cyber-rampage.hqx (293,570 bytes, SHA-256
      4153649265889c6b79b728514285792e55dcea6b631d0456f9ff7c4371ad8842)
      containing the Homers Cyber Rampage application for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/homers-cyber-rampage/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9841
    license: Freeware
    rights_holder: Cyber Cheese Software
    permission: >-
      Captured from the unchanged homers-cyber-rampage.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      800-by-580 content-only screenshot of Homers Cyber Rampage running on
      Classic 68K during Stage 1 gameplay, showing the Krusty grid, Points and
      Bonus HUD, roaming televisions, Chief Wiggum, and Homer.
---

![Homers Cyber Rampage gameplay screenshot showing the Krusty grid, roaming televisions, Chief Wiggum, and Homer](incoming/homers-cyber-rampage/screenshot.png)

*Homers Cyber Rampage* is a 1996 Classic 68K Macintosh arcade chase game by
Cyber Cheese Software. Players steer Homer with the mouse across a grid of
Krusty sprites, chasing down roaming televisions to score points while avoiding
Chief Wiggum and racing the stage bonus timer, with configurable sound, speed,
and high-score tracking.
