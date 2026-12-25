---
id: spoydworks-solitaire-2-0-2
kind: game
title: "SpoydWorks Solitaire 2.0.2"
summary: >-
  Classic Macintosh shareware solitaire collection by Steve Boyd featuring
  eleven card game variations including Klondike, Baker's Dozen, Canfield,
  Seahaven, Spiderette, and Yukon.
developer: Steve Boyd
publisher: SpoydWorks
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  screen_size:
  - 512
  - 384
compatibility:
  status: playable
  verified:
  - date: "2026-12-26"
    tester: Catalogue maintainer
    systemless_version: cbd792885
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sw-solitaire-202.hqx
      archive on Classic 68K at 512x384. Boots directly into Klondike, deals
      three cards from the stock pile (24 to 21), drags the 2 of hearts from
      the waste pile onto the 3 of spades, and drags the 7 of spades onto the
      8 of diamonds across 235 frontend ticks (835 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9151
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    expected_sha256: 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72
    expected_size: 291654
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/sw-solitaire-202.hqx
    - https://github.com/benletchford/systemless/issues/9151
    license: Shareware (Info-Mac)
    rights_holder: Steve Boyd
    permission: >-
      Classic Macintosh shareware submitted by the author to the Info-Mac
      Archive with intact archive redistribution permitted.
    notes: >-
      Original BinHex-encoded archive sw-solitaire-202.hqx (291,654 bytes,
      SHA-256 6ff8b25d6d3096bc96b631fab14453389de7a588c5d9826062aa191f8f46bd72)
      containing the Classic 68K Macintosh application SpoydWorks Solitaire
      2.0.2.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/spoydworks-solitaire-2-0-2/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9151
    license: Shareware (Info-Mac)
    rights_holder: Steve Boyd
    permission: >-
      Captured from the unchanged sw-solitaire-202.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 512x384 screenshot of SpoydWorks Solitaire 2.0.2 running on
      Classic 68K mid-game in Klondike after dealing from the stock pile and
      moving cards across the tableau.
---

**SpoydWorks Solitaire 2.0.2** is a classic Macintosh shareware solitaire
collection by **Steve Boyd**, distributed via the Info-Mac Archive.

It includes eleven solitaire variations in the shareware distribution —
Baker's Dozen, Beleaguered Castle, Canfield, Easthaven, Klondike, Klondike
(Headstart), Napoleon, Seahaven, Spiderette, Will o' the Wisp, and Yukon —
along with selectable card decks and score tracking.

![SpoydWorks Solitaire 2.0.2](incoming/spoydworks-solitaire-2-0-2/screenshot.png)
