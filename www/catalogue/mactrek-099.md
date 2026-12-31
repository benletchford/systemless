---
id: mactrek-099
kind: game
title: "MacTrek 0.99"
summary: >-
  Classic 1988 Macintosh Star Trek trivia quiz game by Mark H. Anbinder
  featuring multiple-choice questions, customizable quiz length, and local
  high-score tracking.
developer: Mark H. Anbinder
publisher: Mark H. Anbinder
year: 1988
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "MacTrek 0.99"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 944b1ce76
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mactrek099.sit archive on
      Classic 68K. Renders the Star Trek Trivia Quiz title screen, opens File
      -> Start Quiz, displays the High Scores and player setup screen, starts
      the 20-question quiz, accepts a mouse click on the correct answer to
      Question 1 ("Where No Man Has Gone Before"), updates Questions Asked to
      1, Questions Remaining to 19, and Percentage Right to 100, and advances
      to Question 2 with zero budget-exhausted frames across 555 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9686
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/mactrek099.sit
    expected_sha256: e7a4283977f8cc9ea88ea074b1a070e429803dcc8ebd63a4cd072994f1647ab5
    expected_size: 98560
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/mactrek099.sit
    - https://github.com/benletchford/systemless/issues/9686
    license: Freeware
    rights_holder: Mark H. Anbinder
    permission: >-
      In-app banner explicitly states "For Free Distribution - Not to be sold
      under any circumstances". Distributed through the historical ftp.funet.fi
      / Info-Mac archives.
    notes: >-
      Original StuffIt archive mactrek099.sit (98,560 bytes, SHA-256
      e7a4283977f8cc9ea88ea074b1a070e429803dcc8ebd63a4cd072994f1647ab5)
      containing the Classic 68K Macintosh application MacTrek 0.99, question
      module, and High Scores file.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mactrek-099/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9686
    license: Freeware
    rights_holder: Mark H. Anbinder
    permission: >-
      Captured from the unchanged mactrek099.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      Content-only 500x311 screenshot of MacTrek 0.99 running on Classic 68K,
      showing Question 2 ("What is the astronomical name for the planet
      Vulcan?"), five multiple-choice answer buttons, High Scores, and live
      quiz statistics (Questions Asked: 1, Questions Remaining: 19, Percentage
      Right: 100).
---

![MacTrek 0.99 gameplay screenshot showing Question 2, five multiple-choice answer buttons, High Scores, and quiz statistics](incoming/mactrek-099/screenshot.png)

*MacTrek 0.99* is a classic 1988 Macintosh *Star Trek* trivia quiz game by
**Mark H. Anbinder**, written in Microsoft QuickBASIC with the Clear Lake
Research Toolbox Libraries.

Choose **File → Start Quiz**, enter your name and desired number of questions,
and test your *Star Trek* knowledge across multiple-choice trivia questions
with live accuracy tracking and a local High Scores board.
