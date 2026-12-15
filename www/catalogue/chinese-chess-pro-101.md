---
id: chinese-chess-pro-101
kind: game
title: Chinese Chess Pro 1.0.1
summary: >-
  Classic Macintosh Xiangqi (Chinese Chess) game by Tie Zeng featuring a built-in
  opening book, colour board graphics, and computer opponent.
developer: Tie Zeng
publisher: Tie Zeng
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: "4e0771708"
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Chinese Chess Pro 1.0.1 BinHex
      archive on Classic 68K at 800x600. Boots cleanly to Chinese Chess Pro Color,
      loads the bundled cchess.book opening book, renders the Xiangqi board and pieces,
      accepts drag-and-drop Red piece moves, and responds with Blue AI counter-moves
      across 466 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7800
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5118025863684448d8258c214fe36921ee3502e912d212c90959af99ede89cf6
    size_bytes: 373208
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chinese-chess-pro-101.hqx
    - https://github.com/benletchford/systemless/issues/7800
    license: Shareware
    rights_holder: Tie Zeng
    permission: >-
      Author-submitted Info-Mac shareware distribution by Tie Zeng (zeng@apple.com,
      November 1993).
    notes: >-
      Original BinHex-encoded self-extracting archive containing Chinese Chess Pro
      1.0.1 (Color, B&W, and Sr editions) and the cchess.book opening book (373,208
      bytes, SHA-256 5118025863684448d8258c214fe36921ee3502e912d212c90959af99ede89cf6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 244d8924a4c1c73cf09bf9182014693a5783cf64431535f8604d6193c7815907
    size_bytes: 5701
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7800
    rights_holder: Tie Zeng
    permission: >-
      Fresh Systemless capture from the freely redistributable Chinese Chess Pro
      1.0.1 Macintosh shareware distribution.
    notes: >-
      560-by-350 content-only Classic 68K gameplay capture showing the Xiangqi board
      mid-opening after Red Cannon and Horse moves and Blue AI responses, with no
      Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/chinese-chess-pro-101.hqx
- https://github.com/benletchford/systemless/issues/7800
---

Chinese Chess Pro 1.0.1 is a classic Macintosh shareware Xiangqi (Chinese Chess)
game by Tie Zeng. Play against the built-in computer opponent with its bundled
opening book (`cchess.book`), drag and drop traditional Red and Blue pieces
across the river and palaces, and adjust difficulty levels from the menu bar.

![Chinese Chess Pro 1.0.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/24/244d8924a4c1c73cf09bf9182014693a5783cf64431535f8604d6193c7815907.png)
