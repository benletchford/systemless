---
id: on-the-edge-31
kind: game
title: On the Edge 3.1
summary: >-
  Classic 1995 FAT (PowerPC and 68K) Macintosh shareware solitaire card game by
  John Stiles where players place cards onto a 4x4 grid with Kings on the
  corners, Queens on the top and bottom edges, and Jacks on the sides.
developer: John Stiles
publisher: John Stiles
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 38b29d2f6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged on-the-edge-31.hqx
      archive on PowerPC (On the Edge 3.1 folder/On the Edge). Verifies opening
      File -> New Game to deal a fresh hand, placing three cards onto the 4x4
      grid (6 of Hearts, Ace of Clubs, 10 of Hearts), advancing the draw pile
      to 4 of Hearts, and updating the score to 300 across 415 frontend ticks
      (374 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8508
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 38b29d2f6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged on-the-edge-31.hqx
      archive on Classic 68K (On the Edge 3.1 folder/On the Edge). Verifies
      opening File -> New Game to deal a fresh hand, placing three cards onto
      the 4x4 grid (6 of Hearts, Ace of Clubs, 10 of Hearts), advancing the
      draw pile to 4 of Hearts, and updating the score to 300 across 415
      frontend ticks (972 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8508
runtime:
  executable_path: On the Edge 3.1 folder/On the Edge
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/on-the-edge-31.hqx
    expected_sha256: 4d9cdcb2934e7e524c407d8d515844965ff54dd1f99f7a2a6e48d5df7af0094c
    expected_size: 22720
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/on-the-edge-31.hqx
    - https://github.com/benletchford/systemless/issues/8508
    license: Shareware
    rights_holder: John Stiles
    permission: >-
      $5 US shareware by John Stiles (JohnStiles@aol.com), submitted for public
      distribution through the Info-Mac archive.
    notes: >-
      Original BinHex archive on-the-edge-31.hqx (22,720 bytes, SHA-256
      4d9cdcb2934e7e524c407d8d515844965ff54dd1f99f7a2a6e48d5df7af0094c)
      containing the FAT (PowerPC and Classic 68K) On the Edge 3.1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/on-the-edge-31/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8508
    license: Shareware
    rights_holder: John Stiles
    permission: >-
      Captured from the unchanged on-the-edge-31.hqx archive running in
      Systemless.
---

![On the Edge 3.1 gameplay](incoming/on-the-edge-31/gameplay.png)

**On the Edge 3.1** is a 1995 classic Macintosh FAT (PowerPC and 68K) shareware
solitaire card game by John Stiles. Players arrange dealt cards on a 4×4 grid,
placing Kings in the corners, Queens along the top and bottom edges, and Jacks
along the left and right sides to build the highest score.
