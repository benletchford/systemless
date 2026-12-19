---
id: jewel-of-arabia
kind: game
title: Jewel of Arabia 1.6
summary: >-
  Classic PowerPC Macintosh fantasy role-playing game by James Shaw (Quarter Note
  Software) set in ancient Arabia, featuring party creation, turn-based adventure,
  magic, and animated overworld exploration.
developer: James Shaw
publisher: Quarter Note Software
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-19"
    tester: Catalogue maintainer
    systemless_version: d562eb86f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged jewel-of-arabia-16.hqx archive
      on PowerPC (--prefer-powerpc) at 800x600. Accepts the 256-color display prompt,
      advances past the Quarter Note Software splash and title screen, dismisses the
      shareware notice, creates a party (Prince Munavar, Djinni Khursheed, and Pixel the
      Monkey), advances through the intro story into the Ibrizia Lands overworld, and
      moves east across the map with the right arrow key across 2,270 frontend ticks
      (2,270 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8344
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 28eda75f731bc70972eccec008f4376b58372e2f7d477277fed9309c3c27394c
    size_bytes: 8114617
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/jewel-of-arabia-16.hqx
    - https://github.com/benletchford/systemless/issues/8344
    license: Shareware
    rights_holder: James Shaw / Quarter Note Software
    permission: >-
      Author-submitted classic Macintosh shareware RPG distributed via the Info-Mac
      Archive with a 30-day free trial.
    notes: "Original BinHex-encoded archive jewel-of-arabia-16.hqx (8,114,617 bytes, SHA-256 28eda75f731bc70972eccec008f4376b58372e2f7d477277fed9309c3c27394c) containing Jewel of Arabia: Dreamers 1.6 for PowerPC Macintosh."
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: eb724039428a9c719ca22f311010ba1a68d9c8c8e942dd6cae8de7877c6905f3
    size_bytes: 39660
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8344
    license: Shareware
    rights_holder: James Shaw / Quarter Note Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Jewel of Arabia 1.6
      Info-Mac shareware distribution.
    notes: >-
      PowerPC 640x460 content-only gameplay capture of Jewel of Arabia 1.6 in the
      Ibrizia Lands overworld with Prince Munavar, Djinni Khursheed, and Pixel the Monkey
      after moving east across the map.
---

![Jewel of Arabia 1.6 gameplay](https://assets.systemless.org/catalogue/media/sha256/eb/eb724039428a9c719ca22f311010ba1a68d9c8c8e942dd6cae8de7877c6905f3.png)

**Jewel of Arabia: Dreamers 1.6** is a classic PowerPC Macintosh fantasy
role-playing game by James Shaw (Quarter Note Software), set in ancient Arabia.
Assemble a party led by a Prince or Princess and a Djinni, then explore the
Ibrizia Lands, cast spells, trade, and uncover the story of Prince Munavar.

Accept the 256-color prompt at launch, click **New game** to create your party,
and use the arrow keys to travel across the overworld map.
