---
id: brickwell
kind: game
title: BRICKWELL
summary: >-
  Classic 1990 Macintosh Klax-style arcade puzzle game by David W. Lee where you
  catch falling patterned bricks on a paddle and drop them into five columns to
  form vertical, horizontal, or diagonal matches of three or more.
developer: David W. Lee
year: 1990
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
    systemless_version: 3fecfe4d0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged brickwell.sit archive on
      Classic 68K. Verified boot, the About dialog, clicking Start on Level 1,
      moving the paddle with l, accelerating falling bricks with Space, catching
      a brick (Score: 10, Bricks Caught: 1), dropping a brick into column 5 with
      k, and catching subsequent falling bricks across 428 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9723
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/brickwell.sit
    expected_sha256: 6d0af8b40c8a3876259395898e063490410759029929f07e6bd571ab7a6d43fa
    expected_size: 103029
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/brickwell.sit
    - https://github.com/benletchford/systemless/issues/9723
    license: Freeware
    rights_holder: David W. Lee
    permission: >-
      Freeware distribution as stated in the bundled BRICKWELL.README ("This
      program is completely free for personal use only." — David W. Lee,
      Copyright © 1990 David W. Lee).
    notes: >-
      Original StuffIt archive brickwell.sit (103,029 bytes, SHA-256
      6d0af8b40c8a3876259395898e063490410759029929f07e6bd571ab7a6d43fa)
      containing the Classic 68K Macintosh application BRICKWELL 1.0 and
      BRICKWELL.README by David W. Lee.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/brickwell/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9723
    license: Freeware
    rights_holder: David W. Lee
    permission: >-
      Captured from the unchanged brickwell.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 404x288 screenshot of BRICKWELL 1.0 running on Classic 68K
      during Level 1, showing a brick dropped in column 5, a brick caught on the
      paddle, a falling brick, and Score: 10 / Bricks Caught: 1.
---

![BRICKWELL 1.0 gameplay screenshot showing falling and caught bricks on Level 1 with score and brick counters](incoming/brickwell/screenshot.png)

*BRICKWELL* is a 1990 Macintosh freeware Klax-style arcade puzzle game written
by **David W. Lee**.

Select **Level 1** or **Level 6** and click **Start** to begin. Use **J** and
**L** to move the paddle left and right, **Space** to make bricks fall faster,
and **K** to drop the top brick from your paddle into one of the five columns.
Align three or more matching bricks vertically, horizontally, or diagonally to
form a Brickwell and clear each of the 11 levels.
