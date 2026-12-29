---
id: overload
kind: game
title: "Overload"
summary: >-
  Classic Macintosh bomb-defusal logic puzzle by TechnoGeeks Software where
  you race a ticking countdown timer to deduce the electrical pulse combination
  needed to short-circuit a bomb.
developer: TechnoGeeks Software
publisher: TechnoGeeks Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  screen_size:
  - 800
  - 600
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: fa018522b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged overload.hqx archive on
      Classic 68K at 800x600. Boots cleanly through the TechnoGeeks Presents
      intro to the Choose Mode dialog, enters the SBDA Simulator, starts a
      6-circuit / 2:30 bomb defusal puzzle, and accepts a 6-digit pulse guess
      (123456 + Return) with live countdown timer, LED indicators, and
      Send/Measure/Calculate status progression across 1,201 frontend ticks
      (1,801 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9109
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/overload.hqx
    expected_sha256: 410957f4f03b0171b89eff2428f7422a4cc31bfc15129550f6748602a80261a6
    expected_size: 1450332
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/overload.hqx
    - https://github.com/benletchford/systemless/issues/9109
    license: Shareware (TechnoGeeks Software / Info-Mac)
    rights_holder: TechnoGeeks Software
    permission: >-
      Author-submitted classic Macintosh shareware puzzle game
      (From: tg_webmast@geocities.com, TechnoGeeks Software) distributed via
      the Info-Mac Archive with non-commercial redistribution permitted.
    notes: >-
      Original BinHex-encoded archive overload.hqx (1,450,332 bytes, SHA-256
      410957f4f03b0171b89eff2428f7422a4cc31bfc15129550f6748602a80261a6)
      containing the 68K Macintosh application Overload.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/overload/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9109
    license: Shareware (TechnoGeeks Software / Info-Mac)
    rights_holder: TechnoGeeks Software
    permission: >-
      Captured from the unchanged overload.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 800x580 gameplay screenshot of Overload in SBDA Simulator
      mode showing the BobCo notepad, 6-circuit LCD display, live 2:25
      countdown timer, and Send/Measure/Calculate status indicators.
---

**Overload** is a classic Macintosh bomb-defusal logic puzzle by **TechnoGeeks
Software**, submitted to the Info-Mac Archive.

As a recruit in the elite bomb squad SBDA, you race against a ticking countdown
timer to deduce the correct combination of electrical pulses to short-circuit
the bomb in the SBDA simulator.

![Overload gameplay](incoming/overload/screenshot.png)
