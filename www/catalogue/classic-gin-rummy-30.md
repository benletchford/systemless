---
id: classic-gin-rummy-30
kind: game
title: Classic Gin Rummy 3.0
summary: >-
  Classic Macintosh Gin Rummy card game by Michael Terry and Freeverse Software
  featuring three skill levels, No-Knock, Oklahoma, and Hoyle rule variations,
  customizable decks and themes, and an interactive tutorial.
developer: Michael Terry / Freeverse Software
publisher: Freeverse Software
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: e16ccdad7
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Classic Gin Rummy 3.0 BinHex
      archive on Classic 68K (--prefer-classic-68k). Boots through the shareware
      registration countdown and Startup Tips dialog, deals a full 10-card Gin Rummy hand with
      face-up discard, and advances into active turn play with opponent response across
      1,460 frontend ticks (2,050 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8089
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8c57a2c15db3ac9a9a3511b113f9bc7131c37054e6c45b5cff67058d4f6bc87c
    size_bytes: 5366840
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/classic-gin-rummy-30.hqx
    - https://github.com/benletchford/systemless/issues/8089
    license: Shareware
    rights_holder: Freeverse Software
    permission: >-
      Freely redistributable 30-day evaluation shareware submitted directly to the
      Info-Mac Archive by Freeverse Software (ian@freeverse.com).
    notes: >-
      Original BinHex-encoded StuffIt archive (5,366,840 bytes, SHA-256
      8c57a2c15db3ac9a9a3511b113f9bc7131c37054e6c45b5cff67058d4f6bc87c) containing Classic Gin Rummy
      3.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 3a954e818ca32f44cfad05206d47d29e0e4be95a65eb8f71c4074cfe25bf5b92
    size_bytes: 460426
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8089
    rights_holder: Freeverse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Classic Gin Rummy 3.0
      shareware distribution.
---

**Classic Gin Rummy 3.0** is a classic Macintosh Gin Rummy card game written by
Michael Terry and published by Freeverse Software.

Dismiss the evaluation dialog via **Register Later** to deal a ten-card hand
against the computer opponent. Choose from three AI difficulty levels, switch
between Standard, No-Knock, Oklahoma, and Hoyle rules, and customize themes,
characters, and card decks.

![Classic Gin Rummy 3.0 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/3a/3a954e818ca32f44cfad05206d47d29e0e4be95a65eb8f71c4074cfe25bf5b92.png)
