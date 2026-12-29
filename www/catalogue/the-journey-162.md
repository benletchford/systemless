---
id: the-journey-162
kind: game
title: "The Journey v1.6.2"
summary: >-
  Classic 68K Macintosh World Builder graphic-text-sound adventure by Gokhan
  Ozar, where you survive a spaceship crash on Earth and journey across over
  100 scenes to reach a rescue ship atop Falcon Mountains.
developer: "Gokhan Ozar"
publisher: "Gokhan Ozar"
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 467b93430
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (journey-162.hqx, The Journey 1.6.2 US) on Classic 68K at 640x480. Boots
      cleanly to the title screen, starts the game, plays through the animated
      spaceship-crash introduction into the SPACESHIP scene, responds to typed
      commands (n, s), and transitions south out of the spaceship with zero
      budget-exhausted frames across 1,082 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9497
runtime:
  executable_path: "The Journey 1.6.2 US (32) ƒ/The Journey 1.6.2 US"
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/journey-162.hqx
    expected_sha256: ef740fdde241dc4d7eceea3bf0bf94aa269ffa24389a0cfc12310eb3a40841dc
    expected_size: 855930
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/journey-162.hqx
    - https://github.com/benletchford/systemless/issues/9497
    license: Shareware (submitted to Info-Mac)
    rights_holder: "Gokhan Ozar"
    permission: >-
      Author-submitted shareware (From: ozar@ug.bcc.bilkent.edu.tr) distributed
      via the Info-Mac Archive (/info-mac/game/adv/journey-162.hqx).
    notes: >-
      Original BinHex archive journey-162.hqx (855,930 bytes, SHA-256
      ef740fdde241dc4d7eceea3bf0bf94aa269ffa24389a0cfc12310eb3a40841dc),
      containing the Classic 68K The Journey 1.6.2 US application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/the-journey-162/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9497
    license: Shareware (submitted to Info-Mac)
    rights_holder: "Gokhan Ozar"
    permission: >-
      Fresh Systemless capture from the unchanged journey-162.hqx archive.
    notes: >-
      507x320 content-only 68K capture showing the crashed spaceship cockpit
      scene and mission briefing in The Journey v1.6.2.
---

![The Journey v1.6.2 gameplay](incoming/the-journey-162/screenshot.png)

**The Journey v1.6.2** is a classic 68K Macintosh World Builder
graphic-text-sound adventure by Gokhan Ozar.

After your spaceship is shot down while departing Earth, escape the wreckage,
retrieve your report and guidance compass, and explore over 100 illustrated
scenes with digitized sound effects to reach the rescue ship waiting atop
Falcon Mountains.
