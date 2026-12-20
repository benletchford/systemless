---
id: gnugo-mac-pack-05
kind: game
title: GnuGo Mac Pack 0.5
summary: >-
  Classic Macintosh Go board game combining the GNU Go 2.6 engine with the
  MacGnuGo 0.5 graphical front end, featuring 10 difficulty levels, hints,
  scoring, and real-time moyo and dragon status displays.
developer: Free Software Foundation & IceFlowr
publisher: Free Software Foundation & IceFlowr
year: 2000
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 19dedebd2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gnu-go-05.hqx archive on
      classic 68K (GnuGo MacPack/MacGnuGo). Verifies launching, opening File ->
      New, dismissing the New Game dialog (19x19 board), and playing stones on
      the board with alternating Black/White moves and last-move indicator
      across 935 frontend ticks (1502 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8520
runtime:
  executable_path: GnuGo MacPack/MacGnuGo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    expected_sha256: 650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af
    expected_size: 1417743
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/brd/gnu-go-05.hqx
    - https://github.com/benletchford/systemless/issues/8520
    license: GNU GPL / Freeware
    rights_holder: Free Software Foundation & IceFlowr
    permission: >-
      Freeware and free code (GNU Go 2.6 engine and MacGnuGo 0.5 front end with
      source code included), submitted by the author to the Info-Mac archive
      for public redistribution.
    notes: >-
      Original BinHex archive gnu-go-05.hqx (1,417,743 bytes, SHA-256
      650bfddebb912ff746a3ce63f2fab33f962c858ced3daa0bfab1725b06c293af)
      containing MacGnuGo 0.5 and GnuGo_anymac (GNU Go 2.6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/gnugo-mac-pack-05/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8520
    license: GNU GPL / Freeware
    rights_holder: Free Software Foundation & IceFlowr
    permission: >-
      Captured from the unchanged gnu-go-05.hqx archive running in Systemless.
---

![GnuGo Mac Pack 0.5 gameplay](incoming/gnugo-mac-pack-05/gameplay.png)

**GnuGo Mac Pack 0.5** brings the classic board game of Go (Igo, Baduk, WeiQi)
to classic Macintosh systems by pairing the Free Software Foundation's GNU Go
2.6 engine with the **MacGnuGo 0.5** graphical interface. Players can choose
from 10 engine strength levels, play against the computer or another player,
watch the engine play itself, request hints, and inspect live moyo and dragon
status.
