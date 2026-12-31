---
id: five-stones
kind: game
title: "FiveStones"
summary: >-
  Shareware classic Macintosh Go-Moku (Connect-Five) board game by Xin Xu
  supporting 19x19 and 15x15 boards, multiple difficulty levels, and native
  PowerPC and 68K execution.
developer: Xin Xu
publisher: Xin Xu
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
runtime:
  executable_path: "FiveStones2.4 ƒ/FiveStones2.4"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 2812482fa
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged five-stones-24.hqx
      archive on PowerPC. Boots to the shareware registration dialog, dismisses
      it via "Not Yet", opens a 19x19 game via Game -> New Game -> 19x19, and
      plays multiple human-vs-AI turns with black stones placed by mouse click
      and immediate white AI responses across 465 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9676
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 2812482fa
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged five-stones-24.hqx
      archive on Classic 68K. Boots to the shareware registration dialog,
      dismisses it via "Not Yet", opens a 19x19 game via Game -> New Game ->
      19x19, and plays multiple human-vs-AI turns with black stones placed by
      mouse click and immediate white AI responses across 465 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9676
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/five-stones-24.hqx
    expected_sha256: 9fe89beb7b8492a1c87fcb88cacd75bb8c8934c6f012bd8e52de5124bc9eea7b
    expected_size: 109973
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/five-stones-24.hqx
    - https://github.com/benletchford/systemless/issues/9676
    license: Shareware (Info-Mac)
    rights_holder: Xin Xu
    permission: >-
      Explicitly submitted to Info-Mac as $10 shareware by author Xin Xu
      (xux@ucunix.san.uc.EDU).
    notes: >-
      Original BinHex-encoded archive five-stones-24.hqx (109,973 bytes,
      SHA-256 9fe89beb7b8492a1c87fcb88cacd75bb8c8934c6f012bd8e52de5124bc9eea7b)
      containing the fat PowerPC/68K Macintosh application FiveStones2.4.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/five-stones/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9676
    license: Shareware (Info-Mac)
    rights_holder: Xin Xu
    permission: >-
      Captured from the unchanged five-stones-24.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 403x421 screenshot of FiveStones 2.4 running on PowerPC,
      showing an active 19x19 Go-Moku game with black player stones and white
      AI counter-moves.
---

![FiveStones 2.4 gameplay screenshot showing an active 19x19 Go-Moku game](incoming/five-stones/screenshot.png)

*FiveStones* is a classic Macintosh shareware Go-Moku (Connect-Five) board game
by **Xin Xu**, distributed as a fat binary for both PowerPC and 68K Macs.

Choose **Game -> New Game** to start a 19x19 or 15x15 match, click any empty
intersection to place a stone, and be the first to line up five stones in a row
horizontally, vertically, or diagonally against the computer AI.
