---
id: mr-mind-game-11
kind: game
title: Mr. Mind Game 1.1
summary: >-
  Classic 1995 Macintosh Mastermind-style code-breaking puzzle game with
  drag-and-drop colored pegs, black-and-white match feedback, a digital timer, and built-in
  hints.
developer: Chan Kwok Wing
publisher: Chan Kwok Wing
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 9010efef8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mr-mind-game-11.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Dismisses the two-page welcome
      dialog to open the 304x422 Mr. Mind Game v1.1 board, drags five colored pegs into
      Row 1 and clicks OK (scored with 1 black and 1 white feedback pegs), drags five
      colored pegs into Row 2 and clicks OK (scored with 3 white feedback pegs), advances
      the turn arrow to Row 3, and increments the LCD timer to 00:00:03 across 616
      frontend ticks (1,216 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8188
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 87fdd19ca4c1d73469d6ed6c554a26e2f8816b7bb7d335376db365533ae4d242
    size_bytes: 214701
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/mr-mind-game-11.hqx
    - https://github.com/benletchford/systemless/issues/8188
    license: Freeware
    rights_holder: Chan Kwok Wing
    permission: >-
      Author-submitted freeware uploaded by Chan Kwok Wing (wingchan@HK.Super.NET) to
      the Info-Mac Archive for public redistribution.
    notes: >-
      Original BinHex-encoded Compact Pro archive mr-mind-game-11.hqx (214,701 bytes,
      SHA-256 87fdd19ca4c1d73469d6ed6c554a26e2f8816b7bb7d335376db365533ae4d242)
      containing Mr.Mind v1.1 for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 16513ed3d06ce898107d644f7e99e6b8323e2258ae680c672f225ea99ac485d7
    size_bytes: 4769
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8188
    rights_holder: Chan Kwok Wing
    permission: >-
      Fresh Systemless capture from the freely redistributable Mr. Mind Game 1.1
      Info-Mac archive distribution.
    notes: >-
      304-by-422 content-only Classic 68K gameplay capture showing Mr. Mind Game v1.1
      after two evaluated five-peg guesses with black-and-white feedback pegs and the
      LCD timer running.
---

![Mr. Mind Game 1.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/16/16513ed3d06ce898107d644f7e99e6b8323e2258ae680c672f225ea99ac485d7.png)

**Mr. Mind Game 1.1** is a 1995 Classic Macintosh Mastermind-style code-breaking
puzzle game by Chan Kwok Wing.

Drag colored pegs from the eight-color palette onto the active row and click
**OK** to test your guess against the hidden five-peg code. Black and white
feedback pegs show how many colors match in exact or alternate positions as you
race the digital timer.
