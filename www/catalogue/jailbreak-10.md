---
id: jailbreak-10
kind: game
title: Jailbreak 1.0
summary: >-
  Classic Macintosh illustrated text adventure by Asa Swain (AArdvark Software)
  in which you play a captured secret agent using wits and scavenged items to
  escape an enemy prison.
developer: Asa Swain (AArdvark Software)
publisher: AArdvark Software
year: 1998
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
    systemless_version: 1792499cb
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged jail-break.hqx archive on
      Classic 68K. Verifies clean startup into the illustrated Title Page,
      typing "start" to advance through the Intro countdown into the Front of
      Cell room with text and graphics rendered cleanly, and executing the
      "look" command across 942 frontend ticks (1,542 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8641
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/jail-break.hqx
    expected_sha256: 4d46e451e0158eb796b964f7f9b2a57ea51a2203fd1c0c40a5411e0f1fbf7310
    expected_size: 83871
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/jail-break.hqx
    - https://github.com/benletchford/systemless/issues/8641
    license: Shareware (Info-Mac distribution)
    rights_holder: Asa Swain (AArdvark Software)
    permission: >-
      Submitted directly by the author (Asa Swain / AArdvark Software) to the
      Info-Mac Archive as shareware for public distribution.
    notes: >-
      Original BinHex archive jail-break.hqx (83,871 bytes, SHA-256
      4d46e451e0158eb796b964f7f9b2a57ea51a2203fd1c0c40a5411e0f1fbf7310)
      containing the StoryMaker-built 68K Jailbreak 1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/jailbreak-10/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8641
    license: Shareware (Info-Mac distribution)
    rights_holder: Asa Swain (AArdvark Software)
    permission: >-
      Captured from the unchanged jail-break.hqx archive running in Systemless.
---

![Jailbreak 1.0 gameplay](incoming/jailbreak-10/gameplay.png)

**Jailbreak 1.0** is a classic 1998 Macintosh illustrated text adventure created
with StoryMaker by Asa Swain (AArdvark Software). Captured as Special Agent 489
in a border prison, you must explore your cell, interact with guards and
objects, and solve puzzles to escape home.
