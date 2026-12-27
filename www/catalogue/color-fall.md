---
id: color-fall
kind: game
title: ColorFall 1.11
summary: Arrange falling four-color blocks to clear matching rows and columns.
developer: John V. Holder
publisher: John V. Holder
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Puzzle
aliases:
- /colorfall
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-10-01"
    tester: Catalogue maintainer
    systemless_version: 0.71.0 + deterministic play runner
    architecture: 68k
    environment: >-
      The unchanged Info-Mac archive opened in 68K Systemless. A new game showed a
      falling four-color block; the configured 4 key moved it left.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3737
  - date: "2026-10-01"
    tester: Catalogue maintainer
    systemless_version: 0.71.0 + release browser build
    architecture: 68k
    environment: >-
      Chrome loaded the local release build and the unchanged archive once. ColorFall
      began active play, accepted the 4 key for left movement, and advanced 301 guest
      ticks across a five-second sample at about 60 ticks per second.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3737
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 0afaee260
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ColorFall 1.11 .sit archive
      (ColorFall (1.11)/ColorFall) on 68K at 800x600. Starts a new game via File -> New
      Game..., moves and drops falling 2x2 color blocks with keyboard input, lands blocks
      on the playfield, clears a 4-in-a-row match advancing SCORE from 0000000 to
      0000009, and spawns subsequent pieces with updated Next Piece preview across 1,745
      frontend ticks (2,312 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7392
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 37847a4d020d1b705182319bf48e142ee04f299ca15d43e4de46de71f2d35752
    size_bytes: 154219
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/mirror/ftp.funet.fi/pub/mac/info-mac/game/arc/color-fall-111.hqx
    rights_holder: John V. Holder
    permission: >-
      The bundled Help Manual permits uploading ColorFall and distributing it on CDs
      so long as both documents accompany the game; it requests a copy of any CD. This
      entry uses the complete unchanged archive with the Help Manual, Read Me, and
      registration program.
    notes: >-
      Original 154,219-byte BinHex/StuffIt archive, SHA-256
      37847a4d020d1b705182319bf48e142ee04f299ca15d43e4de46de71f2d35752.
      The public object was fetched back and matched the original hash and size.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 77d3b9b9bfe5b4afd887bb1e97439de3f65610517b6de129bb2aa7fbbbaca55d
    size_bytes: 2858
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/3737
    permission: >-
      Fresh Systemless gameplay capture from the unchanged shareware game for this
      catalogue entry. Underlying artwork remains its owner's property.
    notes: >-
      Exact 388-by-313 game-content crop at (206,154) from an 800-by-600 Systemless
      framebuffer after moving the block left. The public media object was fetched
      back and matched the submitted hash and size.
- id: alternate-package
  role: supplement
  format: sit
  source:
    type: sha256
    sha256: e98a95c1c2b867e4b448e46cecedab917947696aa4f8b20f422ec9c45390b661
    size_bytes: 113595
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/c/
    - https://www.vintageapplemac.com/files/games/ColorFall%20(1.11).sit
    - https://github.com/benletchford/systemless/issues/7392
    rights_holder: John V. Holder
    permission: 'Unchanged original Macintosh StuffIt archive of ColorFall 1.11 (1994-1996). The
      bundled ColorFall Help resource states under Distribution: "It''s OK to upload this program
      to any BBS (or place on CD''s) as long as the two documents accompany the game and I am
      sent a copy of the CD."'
    notes: Original StuffIt archive containing ColorFall, ColorFall - Help Manual, ColorFall -
      Read Me!, and Registration (open me!) (113,595 bytes, SHA-256 e98a95c1c2b867e4b448e46cecedab917947696aa4f8b20f422ec9c45390b661).
- id: capture-colorfall
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: cc8b163419dccf91c6e53b28d5d26941ee2d91e98868fc9e9cbe3df308e43be5
    size_bytes: 1506
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7392
    rights_holder: John V. Holder
    permission: Fresh Systemless capture from the freely redistributable ColorFall 1.11 Macintosh
      application.
    notes: 386-by-293 content-only 68K gameplay capture showing a landed 2x2 color block, an active
      falling block, the Next Piece preview, and SCORE 0000009 on Level 01, excluding window title
      bars, borders, Classic Mac menu bar, and host UI.
references:
- https://ftp.zx.net.nz/pub/mirror/ftp.funet.fi/pub/mac/info-mac/game/arc/color-fall-111.hqx
- https://www.vintageapplemac.com/software/games/c/
- https://github.com/benletchford/systemless/issues/7392
---

## Match colors as they fall

![A falling block in ColorFall](https://assets.systemless.org/catalogue/media/sha256/77/77d3b9b9bfe5b4afd887bb1e97439de3f65610517b6de129bb2aa7fbbbaca55d.png)

Start a new game from the File menu. Use **4** to move left, **6** to move
right, **5** to rotate, and **2** to drop. The keys can be changed from the
Options menu. Arrange matching colors to clear pieces and score points.
