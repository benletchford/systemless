---
id: trinity-solitaire
kind: game
title: Trinity Solitaire
summary: >-
  1995 classic Macintosh freeware Klondike solitaire game by Bryan Horling,
  featuring selectable card and background styles, scalable windows,
  asynchronous sound, and click-to-move card play.
developer: Bryan Horling
publisher: Bryan Horling
year: 1995
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: cdb76e0f6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged trinity-solitaire.hqx
      archive on PowerPC. Verifies clean startup to the full-screen Klondike
      tableau, clicking the Draw pile to flip three cards (QH, 7C, 3C),
      selecting AH on column 3 and clicking the first Ace foundation column to
      move AH onto the foundation and automatically flip the hidden card beneath
      it (4H), with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8623
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/trinity-solitaire.hqx
    expected_sha256: 41a381a2f4f8e9d8921e2f933cc9ffc5c7d1a3f1ad73f36e1dfdb2da77c5e99d
    expected_size: 754380
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/trinity-solitaire.hqx
    - https://github.com/benletchford/systemless/issues/8623
    license: Freeware (Info-Mac distribution)
    rights_holder: Bryan Horling
    permission: >-
      Submitted directly by the author (bhorling@trincoll.edu) to the Info-Mac
      Archive on 19 May 1995 as freeware for public distribution.
    notes: >-
      Original BinHex archive trinity-solitaire.hqx (754,380 bytes, SHA-256
      41a381a2f4f8e9d8921e2f933cc9ffc5c7d1a3f1ad73f36e1dfdb2da77c5e99d).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/trinity-solitaire/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8623
    license: Freeware (Info-Mac distribution)
    rights_holder: Bryan Horling
    permission: >-
      Captured from the unchanged trinity-solitaire.hqx archive running in
      Systemless.
---

![Trinity Solitaire gameplay](incoming/trinity-solitaire/gameplay.png)

**Trinity Solitaire** is a 1995 classic Macintosh freeware Klondike solitaire
game by Bryan Horling. It features customizable card decks and tabletop
backgrounds, scalable window layouts, asynchronous sound effects, and
click-to-select, click-to-place card movement across seven tableau columns and
four Ace foundations.
