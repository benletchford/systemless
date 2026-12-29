---
id: chiral-104
kind: game
title: Chiral 1.0.4
summary: >-
  Award-winning 1994–1996 Ambrosia Software puzzle game by Trevor Powell and
  Andrew Welch where you bond falling atoms into stable molecules before they
  overflow the vial.
developer: Trevor Powell & Andrew Welch
publisher: Ambrosia Software, Inc.
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 8717f358a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged chiral-104.hqx archive on
      PowerPC (Chiral Installer/Chiral 1.0.4 ƒ/Chiral). Verifies booting through
      the splash screen and Ambrosia shareware dialog (dismissed via Not Yet),
      starting Level 1 via Play Chiral, and clicking to place multiple atoms on
      the playfield forming single and double chemical bonds with active bonus
      countdown and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8545
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 8717f358a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged chiral-104.hqx archive on
      classic 68K (Chiral Installer/Chiral 1.0.4 ƒ/Chiral). Verifies booting
      through the splash screen and Ambrosia shareware dialog into active Level
      1 gameplay with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8545
runtime:
  executable_path: Chiral Installer/Chiral 1.0.4 ƒ/Chiral
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/chiral-104.hqx
    expected_sha256: 85b1327b0603ad6021cfb9bcf4da7fd1d6823bb2e30c4e5528c862a46fed7b4b
    expected_size: 2120753
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/chiral-104.hqx
    - https://github.com/benletchford/systemless/issues/8545
    license: Shareware (freely redistributable)
    rights_holder: Ambrosia Software, Inc.
    permission: >-
      Submitted directly by Andrew Welch (Ambrosia Software, Inc.) to the
      Info-Mac archive as $15 shareware with a 30-day trial.
    notes: >-
      Original BinHex archive chiral-104.hqx (2,120,753 bytes, SHA-256
      85b1327b0603ad6021cfb9bcf4da7fd1d6823bb2e30c4e5528c862a46fed7b4b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/chiral-104/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8545
    license: Shareware (freely redistributable)
    rights_holder: Ambrosia Software, Inc.
    permission: >-
      Captured from the unchanged chiral-104.hqx archive running in Systemless.
---

![Chiral 1.0.4 gameplay](incoming/chiral-104/gameplay.png)

**Chiral 1.0.4** is an award-winning classic Macintosh shareware puzzle game by
Trevor Powell and Andrew Welch (Ambrosia Software, Inc.), winner of MacUser's
1994 Shareware of the Year Award. Place atoms from the vial onto the playfield
to form complete, stable molecules before the vial overflows.
