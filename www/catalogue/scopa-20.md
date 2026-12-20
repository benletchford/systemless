---
id: scopa-20
kind: game
title: Scopa 2.0
summary: >-
  Classic 1997 color Macintosh shareware adaptation of the traditional Italian
  card game Scopa by Fabio Lecca (CED Lecca), featuring illustrated Italian
  playing cards and a computer opponent.
developer: Fabio Lecca
publisher: CED Lecca
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: 802f4ec8c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged scopa-20.hqx archive on
      classic 68K (Scopa Eng ƒ/Scopa 2.0). Verifies booting to the color CED
      Lecca splash screen, starting a new game from the Game menu, rendering
      all 40 Italian playing card PICT resources on the green felt table,
      selecting and playing a card with the Play Card button, and observing the
      CPU opponent reveal and play its response with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8539
runtime:
  executable_path: Scopa Eng ƒ/Scopa 2.0
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/scopa-20.hqx
    expected_sha256: f27f511296b30a1a2f069e58cc6558d46232bfb20f037fde7e36b4bb3c98c31a
    expected_size: 848781
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/crd/scopa-20.hqx
    - https://github.com/benletchford/systemless/issues/8539
    license: Shareware (freely redistributable)
    rights_holder: Fabio Lecca (CED Lecca)
    permission: >-
      Submitted directly by the author (Fabio Lecca / CED Lecca) to the
      Info-Mac archive on 26 June 1997 stating "This is the shareware Macintosh
      version, which runs on any Mac..."
    notes: >-
      Original BinHex archive scopa-20.hqx (848,781 bytes, SHA-256
      f27f511296b30a1a2f069e58cc6558d46232bfb20f037fde7e36b4bb3c98c31a).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/scopa-20/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8539
    license: Shareware (freely redistributable)
    rights_holder: Fabio Lecca (CED Lecca)
    permission: >-
      Captured from the unchanged scopa-20.hqx archive running in Systemless.
---

![Scopa 2.0 gameplay](incoming/scopa-20/gameplay.png)

**Scopa 2.0** is a 1997 color Macintosh shareware adaptation of the traditional
Italian card game Scopa by Fabio Lecca (CED Lecca). Play against a computer
opponent using illustrated 40-card Italian decks, capturing cards from the table
by matching values or sums to score points and sweeps (*scope*).
