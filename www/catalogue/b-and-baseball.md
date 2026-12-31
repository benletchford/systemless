---
id: b-and-baseball
kind: game
title: "B&Baseball"
summary: >-
  Classic Macintosh PowerPC arcade baseball game featuring a 9-inning diamond,
  mouse-controlled bat positioning, and click-to-swing hitting against an
  outfield of single, double, triple, and home-run targets.
developer: "Cathy Dozier"
publisher: "Info-Mac Archive"
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 7e719aca1
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (b-&-baseball.hqx) on PowerPC. Boots cleanly to the baseball diamond,
      enters Stage A on click, renders all fielders and the 9-inning scoreboard,
      tracks horizontal bat movement with the mouse, and swings the bat on
      click with zero budget-exhausted frames across 370 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9628
runtime:
  executable_path: "B&Baseball/B&BVer_1.3.0 (E)"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/b-%26-baseball.hqx
    expected_sha256: d0d69f87329edfa07d3a82d534f0fe652f7bec0ad442c319655d51eadac75623
    expected_size: 558286
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/b-%26-baseball.hqx
    - https://github.com/benletchford/systemless/issues/9628
    license: Freeware (submitted to Info-Mac)
    rights_holder: "Cathy Dozier"
    permission: >-
      Original Info-Mac archive submission (b-&-baseball.hqx) for free public
      distribution.
    notes: >-
      Original BinHex archive b-&-baseball.hqx (558,286 bytes, SHA-256
      d0d69f87329edfa07d3a82d534f0fe652f7bec0ad442c319655d51eadac75623),
      containing the PowerPC B&Baseball v1.3.0 (E) application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/b-and-baseball/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9628
    license: Freeware (submitted to Info-Mac)
    rights_holder: "Cathy Dozier"
    permission: >-
      Fresh Systemless capture from the unchanged b-&-baseball.hqx archive.
    notes: >-
      Content-only 320x480 capture of B&Baseball running on PowerPC in Stage A
      with fielders positioned and the bat swinging across the plate.
---

![B&Baseball gameplay screenshot showing Stage A on the green baseball diamond with fielders and swinging bat](incoming/b-and-baseball/screenshot.png)

*B&Baseball* (v1.3.0) is a Classic Macintosh PowerPC arcade baseball game
combining pinball-style hitting targets with a 9-inning baseball scoreboard.
Position your bat along the batting bar with the mouse and click to swing for
singles, doubles, triples, and home runs while avoiding the outfielders.

## Controls

- **Start / Swing**: Click the mouse button to start Stage A and to swing the
  bat.
- **Move Bat**: Move the mouse horizontally to position the bat along the
  yellow batting bar.
