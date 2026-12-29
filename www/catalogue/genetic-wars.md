---
id: genetic-wars
kind: game
title: Genetic Wars
summary: >-
  Classic Macintosh freeware artificial-life strategy and battle game where you
  choose, breed, and mutate genotypes across generations to build stronger
  soldiers, gather energy, and capture every goal.
developer: e-brains
publisher: e-brains
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 9a56ab846
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged genetic-wars.hqx archive
      on Classic 68K. Verifies clean startup into the Genebank 1 and Kaled Base
      windows, starting the artificial-life simulation via the Play toolbar
      button, spawning food orbs, and updating Kaleds/Thals energy and
      phenotype counters across 550 frontend ticks (1148 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8629
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/genetic-wars.hqx
    expected_sha256: e3b264307a0278c17df17ce3c7883271844bff52a5990f46cefb81f3aea1e65e
    expected_size: 562256
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/genetic-wars.hqx
    - https://github.com/benletchford/systemless/issues/8629
    license: Freeware (Info-Mac distribution)
    rights_holder: e-brains
    permission: >-
      Submitted directly by the author (koops@e-brains.com) to the Info-Mac
      Archive as freeware ("The game is free") for public distribution.
    notes: >-
      Original BinHex archive genetic-wars.hqx (562,256 bytes, SHA-256
      e3b264307a0278c17df17ce3c7883271844bff52a5990f46cefb81f3aea1e65e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/genetic-wars/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8629
    license: Freeware (Info-Mac distribution)
    rights_holder: e-brains
    permission: >-
      Captured from the unchanged genetic-wars.hqx archive running in
      Systemless.
---

![Genetic Wars gameplay](incoming/genetic-wars/gameplay.png)

**Genetic Wars** is a classic Macintosh freeware artificial-life strategy game
of battles and breeding. Drag genotypes from your Genebank onto your base,
start the simulation, and breed and mutate stronger soldiers across generations
to gather food energy and capture all goals.
