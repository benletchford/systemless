---
id: louis-street-adventure
kind: game
title: Louis Street Adventure
summary: >-
  Classic Macintosh illustrated text adventure built with StoryMaker in which
  you explore the kooky Louis Street maze, talk to quirky neighborhood
  characters, collect valuable objects, and find your way out alive.
developer: Unknown
publisher: Info-Mac Archive
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 0ebfd3609
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged louis-street-adv.hqx
      archive on Classic 68K. Verifies clean startup into the illustrated Intro
      room, clicking the Continue arrow to advance to Intro 2, and typing "n"
      to navigate north into road2 ("The Ying House is West. You see
      Christopher.") across 382 frontend ticks (982 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8651
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/louis-street-adv.hqx
    expected_sha256: c53e76ddb0beded2ff9b2660ab99ae33acab16cbcef5db0ced889f1b98f4874c
    expected_size: 816446
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/louis-street-adv.hqx
    - https://github.com/benletchford/systemless/issues/8651
    license: Shareware (Info-Mac distribution)
    rights_holder: Louis Street Adventure authors
    permission: >-
      Distributed publicly as shareware via the Info-Mac Archive
      (game/adv/louis-street-adv.hqx).
    notes: >-
      Original BinHex archive louis-street-adv.hqx (816,446 bytes, SHA-256
      c53e76ddb0beded2ff9b2660ab99ae33acab16cbcef5db0ced889f1b98f4874c)
      containing the StoryMaker-built 68K Louis Street Adventure application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/louis-street-adventure/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8651
    license: Shareware (Info-Mac distribution)
    rights_holder: Louis Street Adventure authors
    permission: >-
      Captured from the unchanged louis-street-adv.hqx archive running in
      Systemless.
---

![Louis Street Adventure gameplay](incoming/louis-street-adventure/gameplay.png)

**Louis Street Adventure** is a classic Macintosh illustrated text adventure
created with StoryMaker. Explore the maze-like Louis Street neighborhood, talk
to characters you meet along the way, collect useful objects, avoid traps, and
escape the street alive.
