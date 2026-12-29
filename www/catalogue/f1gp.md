---
id: f1gp
kind: game
title: F1GP
summary: >-
  1993 classic Macintosh high-speed split-screen Formula 1 racing game by
  Satoru Nishisaka (English translation by Masafumi Ueda) with Top View, Bird
  View, and 1- or 2-player racing.
developer: Satoru Nishisaka
publisher: Satoru Nishisaka
year: 1993
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: fe726b783
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged f1gp.hqx archive on
      Classic 68K. Accepts the 16-color screen depth prompt, verifies the
      pixel-art title screen and File/View menus, starts a race via File ->
      Game (Left Side), advances past the Ready./3-2-1/Go! countdown, and
      accelerates with Shift into Lap 1 with curving track scrolling and live
      race timer across 650 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8896
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/f1gp.hqx
    expected_sha256: 75821c617fad4ac44dbfb2669873eab75831f2985c0ca1b501d3562094a00b86
    expected_size: 98733
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/f1gp.hqx
    - https://github.com/benletchford/systemless/issues/8896
    license: Freeware (freely redistributable unmodified)
    rights_holder: Satoru Nishisaka
    permission: >-
      Translated to English and submitted by Masafumi Ueda
      (hajime@singnet.com.sg) on behalf of author Satoru Nishisaka to the
      Info-Mac public software archive on 8 April 1995 for free redistribution.
    notes: >-
      Original BinHex archive f1gp.hqx (98,733 bytes, SHA-256
      75821c617fad4ac44dbfb2669873eab75831f2985c0ca1b501d3562094a00b86),
      containing the F1GP 68K application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/f1gp/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8896
    license: Freeware (freely redistributable unmodified)
    rights_holder: Satoru Nishisaka
    permission: >-
      Captured from the unchanged f1gp.hqx archive running in Systemless.
---

![F1GP gameplay](incoming/f1gp/screenshot.png)

**F1GP** is a 1993 classic Macintosh high-speed split-screen Formula 1 racing
game by Satoru Nishisaka (English translation by Masafumi Ueda) featuring Top
View and Bird View perspectives for one or two players.
