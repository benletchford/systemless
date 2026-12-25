---
id: ipuzzle-10
kind: game
title: "iPuzzle 1.0"
summary: >-
  Classic Macintosh 68K 15-tile sliding puzzle by Alesh featuring a Bondi Blue
  iMac split into a 4x4 grid of clickable tiles.
developer: Alesh
publisher: Alesh
year: 1999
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
    systemless_version: 7a9735065
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ipuzzle-10-68k.hqx
      archive on Classic 68K at 800x600. Launches directly into the 4x4 Bondi
      Blue iMac sliding puzzle window, responds to tile clicks by sliding
      adjacent pieces into the empty slot, displays the About iPuzzle view from
      the Apple menu, and runs cleanly across 220 frontend ticks (792 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9123
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ipuzzle-10-68k.hqx
    expected_sha256: a6e049878770fe0c1531159c80ea4b45fd40e808ace8457a472690ef80dc2071
    expected_size: 89881
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ipuzzle-10-68k.hqx
    - https://github.com/benletchford/systemless/issues/9123
    license: Freeware (Info-Mac)
    rights_holder: Alesh
    permission: >-
      Author-submitted classic Macintosh freeware game
      (From: alois@conestoga.net, Alesh) distributed via the Info-Mac Archive
      with non-commercial redistribution permitted.
    notes: >-
      Original BinHex-encoded archive ipuzzle-10-68k.hqx (89,881 bytes,
      SHA-256 a6e049878770fe0c1531159c80ea4b45fd40e808ace8457a472690ef80dc2071)
      containing the 68K Macintosh application iPuzzle v1.0 68k.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ipuzzle-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9123
    license: Freeware (Info-Mac)
    rights_holder: Alesh
    permission: >-
      Captured from the unchanged ipuzzle-10-68k.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 128x128 gameplay screenshot of iPuzzle 1.0 showing the 4x4
      Bondi Blue iMac sliding puzzle mid-game after sliding tiles into the empty
      slot.
---

**iPuzzle 1.0** is a classic Macintosh 68K 15-tile sliding puzzle by **Alesh**,
submitted to the Info-Mac Archive in April 1999.

Click any tile adjacent to the empty space to slide the pieces of the Bondi
Blue iMac back into place.

![iPuzzle 1.0 gameplay](incoming/ipuzzle-10/screenshot.png)
