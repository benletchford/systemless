---
id: letter-world-20
kind: game
title: "Letter World 2.0"
summary: >-
  Classic Macintosh 68K children's educational game by Matt Keith (Keith
  Productions) teaching letter-to-word associations with illustrated pictures
  and spoken prompts in six languages.
developer: Matt Keith
publisher: Keith Productions
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "Letter World ƒ/Letter World"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 5afb3e4b1
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged letter-world-20.hqx
      archive on Classic 68K (Letter World ƒ/Letter World). Boots cleanly to
      the title screen, starts a round prompting "What picture begins with the
      letter: D", and advances to "D is for Dolphin" when clicking the dolphin
      illustration across 920 frontend ticks (1,520 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9072
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/letter-world-20.hqx
    expected_sha256: 64fbfc0f2aa27656b968a3886db0db91a117a28a172d10e5b58a6ead6ae0433c
    expected_size: 3669147
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/letter-world-20.hqx
    - https://github.com/benletchford/systemless/issues/9072
    license: Shareware (Matt Keith / Keith Productions / Info-Mac)
    rights_holder: Matt Keith
    permission: >-
      Freely redistributable shareware release submitted by the author to the
      Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive letter-world-20.hqx (3,669,147 bytes,
      SHA-256 64fbfc0f2aa27656b968a3886db0db91a117a28a172d10e5b58a6ead6ae0433c),
      containing Letter World ƒ/Letter World.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/letter-world-20/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9072
    license: Shareware (Matt Keith / Keith Productions / Info-Mac)
    rights_holder: Matt Keith
    permission: >-
      Captured from the unchanged letter-world-20.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 512x322 gameplay screenshot of Letter World 2.0 prompting
      "What picture begins with the letter: D" with three illustrated choices.
---

**Letter World 2.0** is a 1998 Classic Macintosh children's educational game by
Matt Keith (Keith Productions), designed for ages 3 to 8 to practice
associations between letters, words, and pictures.

Players listen to and read a letter prompt, then choose the matching
illustrated picture from three options. Version 2.0 supports six languages
(English, Spanish, French, German, Italian, and Danish) with expanded
illustrations and spoken audio.

![Letter World 2.0 gameplay](incoming/letter-world-20/screenshot.png)
