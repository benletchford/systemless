---
id: spoydworks-solitaire-202
kind: game
title: SpoydWorks Solitaire 2.0.2
summary: >-
  Classic Macintosh shareware solitaire collection by Steve Boyd featuring 11
  solitaire variations including Klondike, Baker's Dozen, Beleaguered Castle,
  Canfield, Easthaven, Seahaven, Spiderette, and Yukon.
developer: Steve Boyd
publisher: SpoydWorks
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 472773fa1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sw-solitaire-202.hqx archive on
      68K (SW Solitaire/Solitaire). Verifies Klondike initial deal, stock-pile dealing
      (stock counter 24 -> 21 -> 18, 3-card waste fan), and dragging the 7 of Clubs from
      column 6 onto the 8 of Diamonds in column 1 across 125-160 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8448
runtime:
  executable_path: SW Solitaire/Solitaire
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    expected_sha256: 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72
    expected_size: 291654
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    - https://github.com/benletchford/systemless/issues/8448
    license: Shareware
    rights_holder: Steve Boyd
    permission: >-
      Classic Macintosh shareware solitaire collection submitted directly by author
      Steve Boyd (spoyd@omni.voicenet.com) to the public Info-Mac archive for free
      redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive sw-solitaire-202.hqx (291,654 bytes,
      SHA-256 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72)
      containing SW Solitaire/Solitaire.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spoydworks-solitaire-202/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8448
    license: Shareware
    rights_holder: Steve Boyd
    permission: Captured from the unchanged sw-solitaire-202.hqx archive running in Systemless.
---

![SpoydWorks Solitaire 2.0.2 gameplay](incoming/spoydworks-solitaire-202/gameplay.png)

**SpoydWorks Solitaire 2.0.2** is a classic Macintosh shareware solitaire
collection by Steve Boyd. This Info-Mac release includes 11 solitaire
variations—Baker's Dozen, Beleaguered Castle, Canfield, Easthaven, Klondike,
Klondike (Headstart), Napoleon, Seahaven, Spiderette, Will o'the Wisp, and
Yukon—with customizable decks and score tracking.
