---
id: gnu-chess-mac-40
kind: game
title: GnuChessMac 4.0
summary: >-
  Classic Macintosh port of GNU Chess 4.0 featuring an interactive chessboard,
  game clocks, algebraic move list, and opening/search engine distributed under the
  GNU General Public License.
developer: Dan Oetting, Tom Gerardy, Erich Oetting, and Rolf Exner
publisher: Free Software Foundation / Info-Mac contributors
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 9743a0951
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged GnuChessMac 4.0 BinHex StuffIt
      archive on Classic 68K at 800x600. Launches into the chessboard, Information
      clocks (15:00 / 15:00), and Game List window, plays a three-ply opening (1. e4 e5 2.
      Nf3) by dragging pieces on the board, updates the Game List and clocks (14:59 /
      14:59), and completes 420 frontend ticks (1,020 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7858
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e3282b85365d16f98c75f22b2a84ccd3ef9ae091f28f505d10e85bc36e252d22
    size_bytes: 250479
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-chess-mac-40.hqx
    - https://github.com/benletchford/systemless/issues/7858
    license: GPL
    rights_holder: Free Software Foundation / GnuChessMac contributors
    permission: >-
      Free software distributed under the GNU General Public License (GPL), submitted
      to the Info-Mac archive by Rolf Exner.
    notes: >-
      Original BinHex-encoded StuffIt archive containing GnuChessMac 4.0 for Classic
      68K Macintosh (250,479 bytes, SHA-256
      e3282b85365d16f98c75f22b2a84ccd3ef9ae091f28f505d10e85bc36e252d22).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 3e2e0090b671fff5ba53bda6c230131c638a9614bff6c384ae4ece06f090eb6b
    size_bytes: 3721
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7858
    rights_holder: Free Software Foundation / GnuChessMac contributors
    permission: >-
      Fresh Systemless capture from the GPL-licensed GnuChessMac 4.0 Macintosh
      Info-Mac distribution.
    notes: >-
      272-by-272 content-only Classic 68K gameplay capture showing the GnuChessMac
      4.0 chessboard after 1. e4 e5 2. Nf3, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/gnu-chess-mac-40.hqx
- https://github.com/benletchford/systemless/issues/7858
---

GnuChessMac 4.0 is a Classic Macintosh port of GNU Chess 4.0, originally ported
by Dan Oetting with Tom Gerardy and Erich Oetting on Airy Andre's Macintosh
interface and updated to 4.0 by Rolf Exner. It features a crisp monochrome
chessboard, dual game clocks, an algebraic Game List window, and a full chess
engine distributed under the GNU General Public License.

![GnuChessMac 4.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/3e/3e2e0090b671fff5ba53bda6c230131c638a9614bff6c384ae4ece06f090eb6b.png)
