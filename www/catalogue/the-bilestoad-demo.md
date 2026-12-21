---
id: the-bilestoad-demo
kind: game
title: The Bilestoad Demo
summary: >-
  1995 classic Macintosh pre-release demo of Marc Goodman's strategic top-down
  hand-to-hand axe combat arcade game, a modernized remake of his 1982 Apple II
  classic featuring 256-color arena graphics and live tactical minimaps.
developer: Marc Goodman
publisher: Marc Goodman
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 9a56ab846
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged bilestoad-09e-demo.hqx
      archive on PowerPC with 8-bit screen depth. Verifies clean startup through
      the welcome dialog, loading all game data files, player registration,
      level briefing, and entering full-screen 800x600 256-color arena combat
      with live minimaps and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8627
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 9a56ab846
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged bilestoad-09e-demo.hqx
      archive on Classic 68K. Verifies clean startup through the welcome dialog,
      loading all game data files, player registration, level briefing, and
      entering full-screen 800x600 256-color arena combat with live minimaps
      and zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8627
runtime:
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
    expected_sha256: 309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e
    expected_size: 3393293
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bilestoad-09e-demo.hqx
    - https://github.com/benletchford/systemless/issues/8627
    license: Freeware demo (Info-Mac distribution)
    rights_holder: Marc Goodman
    permission: >-
      Pre-release demo v0.9e submitted directly by the original author
      (Marc Goodman, goodman@cs.brandeis.edu) to the Info-Mac Archive for
      public distribution.
    notes: >-
      Original BinHex archive bilestoad-09e-demo.hqx (3,393,293 bytes, SHA-256
      309b93590ca583b20ec36494c07ef3a430690c6f1c6870ffb00fe39af9c1a98e).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/the-bilestoad-demo/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8627
    license: Freeware demo (Info-Mac distribution)
    rights_holder: Marc Goodman
    permission: >-
      Captured from the unchanged bilestoad-09e-demo.hqx archive running in
      Systemless.
---

![The Bilestoad Demo gameplay](incoming/the-bilestoad-demo/gameplay.png)

**The Bilestoad Demo** (v0.9e) is a 1995 classic Macintosh pre-release demo of
Marc Goodman's strategic top-down hand-to-hand axe combat arcade game, a
modernized 256-color remake of his 1982 Apple II classic. Battle opponents in
overhead arena duels with directional movement, axe swings, and live tactical
minimaps.
