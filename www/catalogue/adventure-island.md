---
id: adventure-island
kind: game
title: Adventure Island
summary: >-
  Classic Macintosh 68K freeware illustrated text adventure by Kim Raymond
  (created with StoryMaker), where you explore a tropical island after a
  hurricane shipwreck to find a way home.
developer: Kim Raymond
publisher: Kim Raymond
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 9954e85bc
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged adventure-island.hqx
      archive on 68K (Adventure Island/Adventure Island). Verifies the Start
      title screen, typing east to transition into the illustrated Beginning
      shipwreck scene, and interactive parser commands (talk) across 390
      frontend ticks (990 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8476
runtime:
  executable_path: Adventure Island/Adventure Island
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/adventure-island.hqx
    expected_sha256: 5948f1d54097055ea60d678058f739ac267674806c4a3a380d4f1df47f2c1d02
    expected_size: 201736
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/adventure-island.hqx
    - https://github.com/benletchford/systemless/issues/8476
    license: Freeware
    rights_holder: Kim Raymond
    permission: >-
      Explicitly labeled Freeware in-game ("By Kim Raymond 1998. Freeware") and
      submitted directly by the author (xphiler@home.com) to the public
      Info-Mac archive.
    notes: >-
      Original BinHex archive adventure-island.hqx (201,736 bytes, SHA-256
      5948f1d54097055ea60d678058f739ac267674806c4a3a380d4f1df47f2c1d02)
      containing the 68K Adventure Island StoryMaker application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/adventure-island/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8476
    license: Freeware
    rights_holder: Kim Raymond
    permission: >-
      Captured from the unchanged adventure-island.hqx archive running in
      Systemless.
---

![Adventure Island gameplay](incoming/adventure-island/gameplay.png)

**Adventure Island** is a classic Macintosh 68K freeware illustrated text
adventure created by Kim Raymond in 1998 using StoryMaker. Shipwrecked during a
seven-day leisure cruise, navigate the island with text commands and mouse
interactions to examine objects, talk to characters, and find a way off the
island.
