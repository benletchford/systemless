---
id: states3000
kind: game
title: "States3000 v1.02"
summary: >-
  2001 classic Macintosh PowerPC shareware hangman-style word guessing game by
  Ken Winograd (Space-Time Associates) featuring US states and custom word
  categories, configurable guess limits, and special aids.
developer: "Ken Winograd"
publisher: "Space-Time Associates"
year: 2001
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 326bbf52b
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged States3000 v1.02 BinHex
      archive (States3000-PPC-v1.02) on PowerPC at 800x600. Boots cleanly into
      Category: States with a 7-letter mystery state and full A–Z letter
      keyboard; clicking A reveals two matching letters (_ _ _ _ A _ A) and
      marks the A tile as used, while clicking F records an incorrect guess
      across 190 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9439
runtime:
  executable_path: "States3000-PPC-v1.02"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/states-3000-102-ppc.hqx
    expected_sha256: afa5b8dcef81384257d2895e990c361b0d8e85c6b6ebb34811cd297ffc047d6f
    expected_size: 836296
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/states-3000-102-ppc.hqx
    - https://github.com/benletchford/systemless/issues/9439
    license: Shareware
    rights_holder: "Ken Winograd"
    permission: >-
      Author-submitted classic Macintosh shareware uploaded directly by Ken
      Winograd (ken@winograd.com, Space-Time Associates) to the Info-Mac
      Archive (/info-mac/game/) for public redistribution.
    notes: >-
      Original BinHex archive states-3000-102-ppc.hqx (836,296 bytes, SHA-256
      afa5b8dcef81384257d2895e990c361b0d8e85c6b6ebb34811cd297ffc047d6f)
      containing States3000-PPC-v1.02 for PowerPC Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/states3000/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9439
    license: Shareware
    rights_holder: "Ken Winograd"
    permission: >-
      Fresh Systemless capture from the unchanged States3000 v1.02 Info-Mac
      shareware distribution.
    notes: >-
      760x558 content-only PowerPC gameplay capture showing States3000 v1.02
      mid-round in Category: States with two matching A letters revealed and
      the A–Z letter keyboard.
---

![States3000 v1.02 gameplay](incoming/states3000/screenshot.png)

**States3000 v1.02** is a 2001 PowerPC Macintosh hangman-style word guessing
game by Ken Winograd (Space-Time Associates).

Guess letters from the on-screen A–Z keyboard to uncover mystery US states and
other word categories before running out of guesses, with configurable maximum
guesses and optional special aids.
