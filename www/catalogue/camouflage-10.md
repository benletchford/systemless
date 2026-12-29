---
id: camouflage-10
kind: game
title: "Camouflage v1.0"
summary: >-
  Classic 68K Macintosh interactive visual-perception toy by Daniel Saunders
  (Vigilax Software) where hidden shapes emerge from a random-dot pattern while
  moving and vanish when still.
developer: "Daniel Saunders"
publisher: "Vigilax Software"
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 49aaa2a42
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (camouflage-10.hqx, Camouflage v1.0) on Classic 68K at 800x600. Boots
      cleanly to the Camouflage window, animates moving camouflaged shapes
      while holding the space bar (verified distinct frame hashes across
      initial, moving, and stopped states), and opens the Vigilax Software
      About dialog with zero budget-exhausted frames across 150 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9492
runtime:
  executable_path: "Camouflage v1.0"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/camouflage-10.hqx
    expected_sha256: 11d17b0c6fe94fb1d5f2f3994cd79e47aced86816be9c9d6a80653daab763cb1
    expected_size: 53917
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/camouflage-10.hqx
    - https://github.com/benletchford/systemless/issues/9492
    license: Freeware (submitted to Info-Mac)
    rights_holder: "Daniel Saunders"
    permission: >-
      Author-submitted freeware (From: dsaunder@islandNet.com) distributed via
      the Info-Mac Archive (/info-mac/game/camouflage-10.hqx).
    notes: >-
      Original BinHex archive camouflage-10.hqx (53,917 bytes, SHA-256
      11d17b0c6fe94fb1d5f2f3994cd79e47aced86816be9c9d6a80653daab763cb1),
      containing the Classic 68K Camouflage v1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/camouflage-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9492
    license: Freeware (submitted to Info-Mac)
    rights_holder: "Daniel Saunders"
    permission: >-
      Fresh Systemless capture from the unchanged camouflage-10.hqx archive.
    notes: >-
      394x242 content-only 68K capture showing the Camouflage random-dot field
      during space-bar animation.
---

![Camouflage v1.0 gameplay](incoming/camouflage-10/screenshot.png)

**Camouflage v1.0** is a classic 68K Macintosh interactive visual-perception
toy by Daniel Saunders (Vigilax Software).

Hold down the **Space** bar to set hidden shapes in motion across the
random-dot field; release it and the shapes immediately vanish back into the
pattern.
