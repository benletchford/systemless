---
id: knight
kind: game
title: Knight
summary: >-
  Classic 1992 Macintosh Knight's Tour puzzle game by Michael A. Kelly where
  you guide a chess knight across an 8x8 board to visit every square once,
  complete with an animated spiral solution.
developer: Michael A. Kelly
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 88c4720cf
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged knight.sit archive on
      Classic 68K. Verified boot to the 8x8 Knight's Tour chessboard window,
      About dialog, Game menu (Knight Cursor, Solution), placing the knight and
      making multiple valid L-shaped moves across the board with visited-square
      tracking, and the Game -> Solution confirmation dialogs and animated
      spiral tour across 530 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9744
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/knight.sit
    expected_sha256: 13cf466b3a2dcfc0b7b2625198987a37cf27cb8eeccf3ad5af36d71d55d7bfc1
    expected_size: 55936
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/knight.sit
    - https://github.com/benletchford/systemless/issues/9744
    license: Freeware (Postcardware)
    rights_holder: Michael A. Kelly
    permission: >-
      Freeware / postcardware grant as stated in the About dialog ("Knight is
      free, but I ask that you send a picture postcard of your town to me or
      drop me some email so I can see how far Knight has spread. (Please!)"),
      freely archived on ftp.funet.fi.
    notes: >-
      Original StuffIt archive knight.sit (55,936 bytes, SHA-256
      13cf466b3a2dcfc0b7b2625198987a37cf27cb8eeccf3ad5af36d71d55d7bfc1)
      containing the Classic 68K Macintosh application Knight (third
      pre-release) by Michael A. Kelly, written in THINK C 4.0.2 with the THINK
      Class Library.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/knight/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9744
    license: Freeware (Postcardware)
    rights_holder: Michael A. Kelly
    permission: >-
      Captured from the unchanged knight.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only screenshot of Knight running on Classic 68K showing the 8x8
      Knight's Tour board mid-tour with visited squares and the current knight
      position.
---

![Knight gameplay screenshot showing the 8x8 Knight's Tour board mid-tour](incoming/knight/screenshot.png)

*Knight* (third pre-release, 1992) is a classic Macintosh Knight's Tour puzzle
game by Michael A. Kelly, written in THINK C 4.0.2 with the THINK Class
Library. Click any square on the 8×8 chessboard to place the knight, then move
in standard L-shaped chess knight jumps to visit every square without repeating
one—or choose **Game → Solution** to watch an animated spiral tour.
