---
id: cedlecca-briscola-11
kind: game
title: "Briscola! 1.1"
summary: >-
  Classic Macintosh 68K adaptation of the traditional Italian trick-taking card
  game Briscola by CED Lecca, featuring traditional Italian deck artwork and
  computer opponents.
developer: "CED Lecca"
publisher: "CED Lecca"
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 6f9caf3ae
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged CED Lecca Briscola! 1.1
      BinHex archive (Briscola Demo Ing/Briscola 1.1 Demo Ing) on 68K at
      1024x900. Boots cleanly to the shareware splash, dismisses on Return,
      starts a new game via Game -> New, deals 3-card hands and the trump card,
      highlights the 3 of Cups on click, plays it via the Play Card button, and
      receives the AI opponent's 5 of Batons response across 820 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9459
runtime:
  executable_path: "Briscola Demo Ing/Briscola 1.1 Demo Ing"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/cedlecca-briscola-11.hqx
    expected_sha256: 1480ca4ffe586403e795974b8d76e34e928f8b79781c4dca9b48e8568e8e5ddb
    expected_size: 1161301
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/cedlecca-briscola-11.hqx
    - https://github.com/benletchford/systemless/issues/9459
    license: Shareware
    rights_holder: "CED Lecca"
    permission: >-
      Classic Macintosh shareware release by CED Lecca submitted to the
      Info-Mac Archive (/info-mac/game/crd/) for public redistribution.
    notes: >-
      Original BinHex archive cedlecca-briscola-11.hqx (1,161,301 bytes,
      SHA-256 1480ca4ffe586403e795974b8d76e34e928f8b79781c4dca9b48e8568e8e5ddb)
      containing Briscola Demo Ing/Briscola 1.1 Demo Ing for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/cedlecca-briscola-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9459
    license: Shareware
    rights_holder: "CED Lecca"
    permission: >-
      Fresh Systemless capture from the unchanged CED Lecca Briscola! 1.1
      Info-Mac distribution.
    notes: >-
      532x430 content-only 68K gameplay capture showing an active Briscola
      trick with traditional Italian playing cards on the green felt table.
---

![Briscola! 1.1 gameplay](incoming/cedlecca-briscola-11/screenshot.png)

**Briscola! 1.1** is a classic Macintosh 68K adaptation of Italy's traditional
trick-taking card game by CED Lecca.

Play against the computer using traditional Italian playing cards—select a card
from your hand, click **Play Card** to contest each trick around the trump suit,
and outscore your opponent to win the match.
