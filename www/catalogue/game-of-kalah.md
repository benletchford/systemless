---
id: game-of-kalah
kind: game
title: Game of Kalah
summary: >-
  Classic Macintosh implementation of the African mancala board game Kalah (a
  variation on Awale) by Damien Mercier, with adjustable computer difficulty levels
  and a crisp black-and-white board.
developer: Damien Mercier
publisher: Damien Mercier
year: 1992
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
    systemless_version: b0e9bc611
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Game of Kalah BinHex CompactPro
      archive on Classic 68K at 800x600. Dismisses the shareware notice, starts a new
      game via Game -> New, plays two human pit moves (earning a free turn by landing
      in the right Kalah store), and receives the computer opponent's reply (2-1 in the
      Kalah stores) over 424 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7847
runtime:
  executable_path: Kalah.cpt/Kalah Shareware/Kalah
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 9f76ad7eb1fa49d62cad9846217bbe12fd31fd9ce7d3e8bcb8b59d9dec5c4fd5
    size_bytes: 70274
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/game-of-kalah.hqx
    - https://github.com/benletchford/systemless/issues/7847
    license: Shareware
    rights_holder: Damien Mercier
    permission: >-
      Author-submitted Info-Mac shareware distribution by Damien Mercier
      (mercier@poly.polytechnique.fr) for public download from the Info-Mac archives.
    notes: >-
      Original BinHex-encoded CompactPro archive containing Game of Kalah (70,274
      bytes, SHA-256 9f76ad7eb1fa49d62cad9846217bbe12fd31fd9ce7d3e8bcb8b59d9dec5c4fd5).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 88c49805d4645eea8e6e0fc2f72036e45de8177d3fbb9adb9615c43da34528de
    size_bytes: 1108
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7847
    rights_holder: Damien Mercier
    permission: >-
      Fresh Systemless capture from the freely redistributable Game of Kalah
      Macintosh Info-Mac shareware distribution.
    notes: >-
      301-by-78 content-only Classic 68K gameplay capture showing the Kalah board
      after two human moves and the computer opponent's reply (2-1 in the Kalah stores),
      with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/game-of-kalah.hqx
- https://github.com/benletchford/systemless/issues/7847
---

Game of Kalah is a classic Macintosh implementation of the traditional African
mancala board game Kalah (a variation on Awale) by Damien Mercier. Players sow
stones counter-clockwise around the twelve pits and two Kalah stores against a
computer opponent with selectable difficulty levels.

![Game of Kalah gameplay](https://assets.systemless.org/catalogue/media/sha256/88/88c49805d4645eea8e6e0fc2f72036e45de8177d3fbb9adb9615c43da34528de.png)
