---
id: slabbers-10
kind: game
title: Slabbers 1.0
summary: >-
  Classic Macintosh 1-bit hand-drawn arcade shooter by Ragnar Brynjulfsson where
  cheap Christmas Slabber dolls come to life and you must click to stop them.
developer: Ragnar Brynjulfsson
publisher: Ragnar Brynjulfsson
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: 75ca9cc02
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged slabbers-10.hqx archive on
      Classic 68K at 800x600. Boots cleanly to the title menu, enters the story
      introduction on Play, advances on click into active gameplay with animated Slabber dolls,
      and responds to mouse clicks (updating Points from 0 to -3) across 495 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8426
runtime:
  executable_path: Slabbers/Slabbers 1.0
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 14a88ec9b016198be092e9146da64ddaa25302a25716f41e59819f16264492c0
    size_bytes: 774034
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/slabbers-10.hqx
    - https://github.com/benletchford/systemless/issues/8426
    license: Freeware
    rights_holder: Ragnar Brynjulfsson
    permission: >-
      Classic Macintosh arcade shooter submitted directly by the author (Ragnar
      Brynjulfsson) to the public Info-Mac archive for free redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive slabbers-10.hqx (774,034 bytes, SHA-256
      14a88ec9b016198be092e9146da64ddaa25302a25716f41e59819f16264492c0) containing
      Slabbers/Slabbers 1.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: fd3ce6760b0a8380144f6182f165faa9b461ed68f29d0c25d71cad8ef58e656e
    size_bytes: 7042
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8426
    license: Freeware
    rights_holder: Ragnar Brynjulfsson
    permission: Captured from the unchanged slabbers-10.hqx archive running in Systemless.
---

![Slabbers 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/fd/fd3ce6760b0a8380144f6182f165faa9b461ed68f29d0c25d71cad8ef58e656e.png)

**Slabbers 1.0** is a fast-paced, hand-drawn 1-bit Classic Macintosh arcade
shooter by Ragnar Brynjulfsson. After buying cheap Slabber dolls as Christmas
presents, they unexpectedly come to life—use the mouse to aim and click to stop
the animated dolls before you run out of lives.
