---
id: eliza-60
kind: game
title: Eliza 6.0
summary: >-
  Classic Macintosh 68K interactive psychologist and conversational game by
  Thomas Bender (author of Tex-Edit Plus), featuring a pixel-art talking-head banner and
  open-ended clinical interviews.
developer: Thomas Bender
publisher: Info-Mac
year: 1996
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
    systemless_version: e6b3d4e88
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Eliza 6.0 BinHex archive on
      Classic 68K at 800x600. Boots cleanly to the Untitled 1 window with the Eliza
      portrait banner, starts an interview via Eliza -> Start Interview, accepts typed user
      input ("I feel great") and Return, and generates Eliza's conversational reply
      across 246 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7910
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
    sha256: 5090b94f38e65aff5c4456ce5f2af66bb0b4408990f393fd6d6188eecb0959e3
    size_bytes: 117592
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/eliza-60.hqx
    - https://github.com/benletchford/systemless/issues/7910
    license: Shareware
    rights_holder: Thomas Bender
    permission: >-
      Directly submitted by the author (Thomas Bender, TomBB@aol.com) to the public
      Info-Mac archive on 15 February 1996 for public distribution.
    notes: >-
      Original BinHex-encoded archive of Eliza 6.0 (117,592 bytes, SHA-256
      5090b94f38e65aff5c4456ce5f2af66bb0b4408990f393fd6d6188eecb0959e3).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 23712ad1962527b8a9a1547143bfb8f157be85c1af75e4bda6809a2969db2f2e
    size_bytes: 2650
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7910
    rights_holder: Thomas Bender
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Eliza 6.0
      distribution.
    notes: >-
      457-by-269 content-only Classic 68K gameplay capture showing an active Eliza
      6.0 interview session with the portrait banner and interactive response, with no
      Classic Mac menu bar, window title bar, or desktop border.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/eliza-60.hqx
- https://github.com/benletchford/systemless/issues/7910
---

Eliza 6.0 is a 1996 classic Macintosh 68K conversational game by Thomas Bender
(creator of Tex-Edit Plus). Choose **Eliza -> Start Interview** to begin an
open-ended session with your Macintosh therapist, type your thoughts and press
Return, and watch Eliza respond.

![Eliza 6.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/23/23712ad1962527b8a9a1547143bfb8f157be85c1af75e4bda6809a2969db2f2e.png)
