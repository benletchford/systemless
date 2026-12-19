---
id: christminster
kind: game
title: Christminster (Release 3)
summary: >-
  Acclaimed classic Macintosh interactive fiction mystery set in a university
  town by Gareth Rees, packaged as a standalone fat binary with MaxZip 1.4.9 by
  Andrew Plotkin.
developer: Gareth Rees
publisher: Gareth Rees
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: c060c880e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged christminster-30.hqx archive
      on PowerPC at 800x600. Boots to the title screen, enters Chapel Street,
      executes open handbag (revealing telegram and map of Biblioll College), and
      moves north into Bridge Street across 340 frontend ticks (340 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8377
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: c060c880e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged christminster-30.hqx archive
      on Classic 68K at 800x600. Boots to the title screen, enters Chapel Street,
      executes open handbag (revealing telegram and map of Biblioll College), and
      moves north into Bridge Street across 340 frontend ticks (940 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8377
runtime:
  executable_path: Christminster
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/christminster-30.hqx
    expected_sha256: 0b5f9f01438a76e0aec70569de605aac1c04256ba1aa08fc5a1a26894de73e36
    expected_size: 401199
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/christminster-30.hqx
    - https://github.com/benletchford/systemless/issues/8377
    license: Freeware
    rights_holder: Gareth Rees
    permission: >-
      In-game licence (`help licence`) states: "You may copy and distribute
      verbatim copies of 'Christminster' in any medium" and "Because
      'Christminster' is made available free of charge, there is no warranty for
      'Christminster'." Distributed via the Info-Mac Archive (packaged by Andrew
      Plotkin).
    notes: >-
      Original BinHex-encoded archive christminster-30.hqx (401,199 bytes,
      SHA-256 0b5f9f01438a76e0aec70569de605aac1c04256ba1aa08fc5a1a26894de73e36)
      containing the standalone fat (PowerPC and 68K) executable Christminster.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/christminster/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8377
    license: Freeware
    rights_holder: Gareth Rees
    permission: >-
      Fresh Systemless capture from the freely redistributable Christminster
      Release 3 Info-Mac distribution.
    notes: >-
      PowerPC 465x413 content-only gameplay capture of Christminster (Release 3)
      showing Chapel Street, opening the handbag, and moving north into Bridge
      Street.
---

![Christminster (Release 3) gameplay](incoming/christminster/screenshot.png)

**Christminster** (Release 3) is an acclaimed interactive fiction mystery by
**Gareth Rees**, packaged for classic Macintosh as a standalone fat binary with
**MaxZip 1.4.9** by **Andrew Plotkin**.

Arriving in the university town of Christminster after receiving a telegram from
your brother Malcolm at Biblioll College, you uncover a centuries-old conspiracy
lurking behind the college's stone walls. Press any key at the title screen to
begin, then explore and solve puzzles using classic text-adventure commands.
