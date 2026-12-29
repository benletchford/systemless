---
id: celest-101
kind: game
title: Celest 1.01
summary: >-
  1997 classic Macintosh orbital mechanics simulation game by Mike Ash where
  you pilot a spacecraft through accurately simulated stellar systems with
  minimum fuel usage, or explore binary and trinary star orbits.
developer: Mike Ash
publisher: Mike Ash
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 8eb54626f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged celest-101.hqx archive on
      PowerPC (Celest FAT). Dismisses the shareware reminder (Not Yet), opens
      Celest Systems/Examples/Elliptical Orbit via File -> Open..., starts the
      simulation via Simulation -> Run, and applies thruster input with the
      central star, orbiting body, orbital trail, Ship indicator, and Fuel
      gauge rendering cleanly across 695 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8870
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 8eb54626f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged celest-101.hqx archive on
      Classic 68K (Celest FAT). Dismisses the shareware reminder (Not Yet),
      opens Celest Systems/Examples/Elliptical Orbit via File -> Open...,
      starts the simulation via Simulation -> Run, and advances across 695
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8870
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/celest-101.hqx
    expected_sha256: 21402d8d76bf86e4cc1747be171b68bc766f9c0787f08a914af617461ee472dc
    expected_size: 160210
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/celest-101.hqx
    - https://github.com/benletchford/systemless/issues/8870
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Mike Ash
    permission: >-
      Submitted directly by the author (mash@tomah.com) to the Info-Mac archive
      for public $10 shareware distribution.
    notes: >-
      Original BinHex archive celest-101.hqx (160,210 bytes, SHA-256
      21402d8d76bf86e4cc1747be171b68bc766f9c0787f08a914af617461ee472dc),
      containing the Celest FAT (PowerPC + 68K) application and bundled
      Celest Systems scenarios.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/celest-101/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8870
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Mike Ash
    permission: >-
      Captured from the unchanged celest-101.hqx archive running in Systemless.
---

![Celest 1.01 gameplay](incoming/celest-101/screenshot.png)

**Celest 1.01** is a 1997 classic Macintosh orbital simulation game by Mike
Ash. Pilot a spacecraft through accurately simulated stellar systems using
minimum fuel, or experiment with binary and trinary star configurations and
bundled orbital scenarios such as Elliptical Orbit and Slingshot.
