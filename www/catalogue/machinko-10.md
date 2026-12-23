---
id: machinko-10
kind: game
title: Machinko 1.0
summary: >-
  1997 classic Macintosh postcardware pachinko-style arcade game by Syd Logan
  featuring a colorful pinball-like board, continuous fire mode, and a local
  high-score table.
developer: Syd Logan
publisher: Syd Logan
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 66abb51ef
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged machinko-10.hqx archive
      on classic 68K (Machinko 1.0/Machinko). Verifies booting to the Ukiyo-e
      splash screen, dismissing it to the Machinko board, starting a new game
      via File -> New Game..., dismissing the high-score entry dialog,
      toggling Continuous Fire, and firing to record a score (0025) in the
      high-score table with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8809
runtime:
  executable_path: Machinko 1.0/Machinko
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/machinko-10.hqx
    expected_sha256: d5d9cfd94dcfa2723e812ba7961287d44dd60ef59757ab83b17a59d51fa1e8ca
    expected_size: 213334
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/machinko-10.hqx
    - https://github.com/benletchford/systemless/issues/8809
    license: Freeware / Postcardware (freely redistributable)
    rights_holder: Syd Logan
    permission: >-
      Submitted directly by the author Syd Logan (slogan@cts.com) to the
      Info-Mac archive as freely redistributable postcardware.
    notes: >-
      Original BinHex archive machinko-10.hqx (213,334 bytes, SHA-256
      d5d9cfd94dcfa2723e812ba7961287d44dd60ef59757ab83b17a59d51fa1e8ca).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/machinko-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8809
    license: Freeware / Postcardware (freely redistributable)
    rights_holder: Syd Logan
    permission: >-
      Captured from the unchanged machinko-10.hqx archive running in
      Systemless.
---

![Machinko 1.0 gameplay](incoming/machinko-10/screenshot.png)

**Machinko 1.0** is a 1997 classic Macintosh postcardware pachinko-style arcade
game by Syd Logan. Launch balls into the colorful curved-track board using
single or continuous fire and climb the ten-slot high-score table.
