---
id: fortune-hangman-10
kind: game
title: Fortune Hangman 1.0
summary: >-
  Classic Macintosh 68K hangman word game by Chris Parker that challenges players
  to guess phrases drawn from a 650-entry UNIX fortune file.
developer: Chris Parker
publisher: Info-Mac
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 931fcbfa5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Fortune Hangman 1.0 BinHex
      archive on Classic 68K at 800x600. Boots cleanly to the Fortune Hangman
      window with a masked fortune phrase and alphabet bar, accepts keyboard
      letter guesses (e, a, t, s, r), reveals matched letters (A, t, e, r) in the
      phrase, removes missed letter S from the alphabet bar, and draws the hangman
      head on the gallows across 195 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7895
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/fortune-hangman-10.hqx
    expected_sha256: 9c6774504183a0a939b73a5b0dc1a9d1ce55181060027867abb07545e311151c
    expected_size: 128310
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/fortune-hangman-10.hqx
    - https://github.com/benletchford/systemless/issues/7895
    license: Freeware
    rights_holder: Chris Parker
    permission: >-
      Explicitly submitted by the author to Info-Mac on 29 January 1994 with
      redistribution permission ("I give permission to include this submission on
      any CD-ROM produced by the Info-mac moderators.").
    notes: >-
      Original BinHex-encoded Compact Pro archive of Fortune Hangman v1.0
      (128,310 bytes, SHA-256
      9c6774504183a0a939b73a5b0dc1a9d1ce55181060027867abb07545e311151c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/fortune-hangman-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7895
    rights_holder: Chris Parker
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Fortune
      Hangman 1.0 distribution.
    notes: >-
      506-by-336 content-only Classic 68K gameplay capture showing an active
      Fortune Hangman round with the gallows, partially revealed fortune phrase,
      and remaining red alphabet bar, with no Classic Mac menu bar, window title
      bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/fortune-hangman-10.hqx
- https://github.com/benletchford/systemless/issues/7895
---

Fortune Hangman 1.0 is a 1994 classic Macintosh 68K word-guessing game by Chris
Parker. Type letters to uncover phrases drawn from a bundled 650-entry UNIX
fortune file before the hangman is completed on the gallows.
