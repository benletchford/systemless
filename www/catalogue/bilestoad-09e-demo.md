---
id: bilestoad-09e-demo
kind: game
title: The Bilestoad 0.9e Demo
summary: >-
  Classic Macintosh 256-color remake of Marc Goodman's 1982 strategic arcade
  axe-combat game where two Meatlings duel across island arenas.
developer: Marc Goodman
publisher: Marc Goodman
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 9b3e42372
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Bilestoad 0.9e Demo
      BinHex archive (Bilestoad Pre-demo/Bilestoad v0.9e) on PowerPC in 8-bit
      color mode. Boots cleanly to the Welcome dialog, accepts player
      registration and keyboard text input, displays the Level 0 mission
      briefing, and enters the 256-color island arena with animated Meatling
      axe combat and three minimap panels across 1,015 frontend ticks (1,015
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8790
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 9b3e42372
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bilestoad 0.9e Demo
      BinHex archive (Bilestoad Pre-demo/Bilestoad v0.9e) on Classic 68K.
      Boots cleanly through the Welcome, player registration, and Level 0
      mission briefing dialogs into the 256-color island arena with animated
      Meatling axe combat across 1,015 frontend ticks (1,615 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8790
runtime:
  executable_path: Bilestoad Pre-demo/Bilestoad v0.9e
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
    expected_sha256: 309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e
    expected_size: 3393293
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
    - https://github.com/benletchford/systemless/issues/8790
    license: Demo
    rights_holder: Marc Goodman
    permission: >-
      Freely redistributable pre-release Macintosh demo submitted directly by
      the original author, Marc Goodman (goodman@cs.brandeis.edu), to the
      Info-Mac archives (/info-mac/game/arc/).
    notes: >-
      Original BinHex archive containing the fat-binary Bilestoad v0.9e
      application and Data folder (3,393,293 bytes, SHA-256
      309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bilestoad-09e-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8790
    rights_holder: Marc Goodman
    permission: >-
      Fresh Systemless capture from the freely redistributable pre-release demo
      of The Bilestoad 0.9e classic Macintosh application.
    notes: >-
      Content-only 800x580 gameplay capture of The Bilestoad 0.9e Demo on
      PowerPC (8-bit color) showing two Meatlings dueling with axes on the
      island arena alongside the three minimap panels, with no Classic Mac menu
      bar or letterbox border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
- https://github.com/benletchford/systemless/issues/8790
---

![The Bilestoad 0.9e Demo gameplay](incoming/bilestoad-09e-demo/screenshot.png)

Duel with axes and shields in **The Bilestoad 0.9e Demo**, a 1995 PowerPC and
68K Macintosh 256-color remake of the 1982 Apple II strategic arcade combat
classic by its original author, **Marc Goodman**.

## Getting Started

- Press **Return** to dismiss the welcome notice, enter a name for **Player 1**
  (or leave **City Control** for an AI-controlled Meatling), and press
  **Return** again to begin Level 0.
- Navigate the island arena using the three minimap views on the right, swing
  your battle-axe, and defeat your opponent or reach the Zonenstrall.
