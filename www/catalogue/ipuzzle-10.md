---
id: ipuzzle-10
kind: game
title: "iPuzzle 1.0"
summary: >-
  Classic 4x4 sliding-tile puzzle game for PowerPC Macintosh where players
  scramble and reassemble a Bondi Blue iMac photograph by sliding tiles into
  the open slot.
developer: Alesh
publisher: Alesh
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-27"
    tester: Catalogue maintainer
    systemless_version: 08af496b6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged ipuzzle-10-ppc.hqx
      archive on PowerPC at 640x480. Boots cleanly to the 4x4 Bondi Blue iMac
      puzzle window, scrambles tiles via File -> Scramble, slides adjacent
      tiles cleanly on mouse click, and displays the About dialog via the
      Apple menu across 225 frontend ticks (194 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9233
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ipuzzle-10-ppc.hqx
    expected_sha256: 748b84df6b35d245ce62047f61b68e5fc5881aa19985667490f623b1742682fb
    expected_size: 92238
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ipuzzle-10-ppc.hqx
    - https://github.com/benletchford/systemless/issues/9233
    license: Freeware (Info-Mac)
    rights_holder: Alesh
    permission: >-
      Author-submitted classic Macintosh freeware sliding-tile puzzle game
      (From: alois@conestoga.net) distributed via the Info-Mac Archive with
      non-commercial redistribution permitted.
    notes: >-
      Original BinHex-encoded archive ipuzzle-10-ppc.hqx (92,238 bytes,
      SHA-256 748b84df6b35d245ce62047f61b68e5fc5881aa19985667490f623b1742682fb)
      containing the PowerPC Macintosh application iPuzzle v1.0 PPC.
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
    - https://github.com/benletchford/systemless/issues/9233
    license: Freeware (Info-Mac)
    rights_holder: Alesh
    permission: >-
      Captured from the unchanged ipuzzle-10-ppc.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 640x480 gameplay screenshot of iPuzzle 1.0 showing the
      scrambled 4x4 Bondi Blue iMac sliding-tile puzzle after File -> Scramble
      and tile sliding.
---
