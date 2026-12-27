---
id: macqubic
kind: game
title: MacQubic 3.2
summary: >-
  Classic Macintosh 3D 4x4x4 tic-tac-toe (Qubic) strategy game by Eric D. Belsley
  and David A. Belsley, featuring a fat PowerPC and 68K binary with selectable
  computer skill levels.
developer: Eric D. Belsley and David A. Belsley
publisher: Eric D. Belsley and David A. Belsley
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
aliases:
- /mac-qubic
- /macqubic-32
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 87a7dfdb6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex StuffIt
      archive on PowerPC at 800x600. Dismisses the shareware notice, opens the 4x4x4 3D
      board, plays three human moves (red X's) across three planes, and receives three
      computer opponent replies (blue O's) over 800 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7850
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 87a7dfdb6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex StuffIt
      archive on Classic 68K at 800x600. Dismisses the shareware notice, opens the 4x4x4
      3D board, plays three human moves (red X's) across three planes, and receives
      three computer opponent replies (blue O's) over 800 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7850
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1d5d6304f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mac-qubic-32.hqx archive
      on PowerPC at 800x600. Boots MacQubic 3.2, displays the splash screen,
      renders the 4x4x4 isometric board, and completes player moves (red X) with
      computer counter-moves (blue O) across 520 frontend ticks (520 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8220
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 1d5d6304f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mac-qubic-32.hqx archive
      on Classic 68K (--prefer-classic-68k) at 800x600. Boots MacQubic 3.2,
      renders the 4x4x4 isometric board, and completes player moves (red X) with
      computer counter-moves (blue O) across 520 frontend ticks (1120 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8220
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: f502acdb5
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      PowerPC (--prefer-powerpc). Dismisses the shareware splash dialog, opens the
      4x4x4 3D perspective game board, places player X moves across multiple planes, and
      receives AI O counter-moves across 620 frontend ticks (620 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8033
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: f502acdb5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacQubic 3.2 BinHex archive on
      Classic 68K (--prefer-classic-68k). Dismisses the shareware splash dialog, opens
      the 4x4x4 3D perspective game board, places player X moves across multiple
      planes, and receives AI O counter-moves across 620 frontend ticks (1,220 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8033
runtime:
  executable_path: MacQubic 3.2
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c
    size_bytes: 65888
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
    - https://github.com/benletchford/systemless/issues/7850
    - https://github.com/benletchford/systemless/issues/8220
    - https://github.com/benletchford/systemless/issues/8033
    license: Shareware
    rights_holder: Eric D. Belsley and David A. Belsley
    permission: Author-submitted Info-Mac shareware distribution by Eric D. Belsley and David
      A. Belsley (16 August 1995) for public download from the Info-Mac archives.
    notes: Original BinHex-encoded StuffIt archive containing the fat PowerPC and 68K MacQubic
      3.2 application (65,888 bytes, SHA-256 cdb49ac84a55058a5a3f857be4e053e0e005aa799eb75e0e390bd1256cb16b6c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 77a608a50218f4270b4a35c661d9f72106c7accaf978730399698d5d337b0415
    size_bytes: 688
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7850
    rights_holder: Eric D. Belsley and David A. Belsley
    permission: >-
      Fresh Systemless capture from the freely redistributable MacQubic 3.2 Macintosh
      Info-Mac shareware distribution.
    notes: >-
      270-by-290 content-only PowerPC gameplay capture showing the 4x4x4 3D Qubic
      board after three human moves (red X's) and three computer opponent replies (blue
      O's), with no Classic Mac menu bar or window chrome.
- id: capture-mac-qubic
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ff96116add5d73e7c5afa4debbd41dd2dda3d86c548a25fc01e91379270bff6e
    size_bytes: 1542
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8220
    rights_holder: Eric David Belsley & David A. Belsley
    permission: Fresh Systemless capture from the freely redistributable MacQubic 3.2 Info-Mac
      archive distribution.
    notes: 270-by-289 content-only PowerPC gameplay capture showing the 4x4x4 isometric MacQubic
      board mid-game with player (red X) and computer (blue O) moves.
- id: capture-macqubic-32
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4924a7b5f3694bef58829a8e9c3e3cf04600f323d372b47a705250584db8e7d2
    size_bytes: 2073
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8033
    rights_holder: Eric David Belsley & David A. Belsley
    permission: Fresh Systemless capture from the freely redistributable MacQubic 3.2 distribution.
    notes: 800-by-580 content-only PowerPC gameplay capture showing the 4x4x4 3D perspective grids
      with red player X pieces and blue AI O counter-moves.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mac-qubic-32.hqx
- https://github.com/benletchford/systemless/issues/7850
- https://github.com/benletchford/systemless/issues/8033
---

MacQubic 3.2 is a classic Macintosh implementation of Qubic, 3D tic-tac-toe
played on a 4×4×4 cube, by Eric D. Belsley and David A. Belsley. Players place
markers across four stacked planes to form four in a row horizontally,
vertically, or diagonally in three dimensions against a computer opponent with
adjustable difficulty levels.

![MacQubic 3.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/77/77a608a50218f4270b4a35c661d9f72106c7accaf978730399698d5d337b0415.png)
