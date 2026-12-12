---
id: cribbage
kind: game
title: Cribbage 2.6
summary: >-
  Classic Macintosh Cribbage card game by Chris Christensen featuring color
  playing cards, a pegging cribbage board, built-in online help, and computer opponent
  play.
developer: Chris Christensen
publisher: Elegant Solutions
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 89ab426b8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Cribbage 2.6 BinHex/StuffIt
      archive (Cribbage 2.6) on Classic 68K at 800x600. Starts a new game from the File
      menu, deals six cards each, lays away two cards to the crib, turns up the starter
      card (5 of Diamonds), and plays through the pegging phase (Mac leads Ace of
      Diamonds, player plays 3 of Hearts, Mac responds with Jack of Hearts for 14 points
      played) across 480 frontend ticks (1047 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7410
runtime:
  executable_path: Cribbage 2.6
  screen_size:
  - 512
  - 342
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: cee5065267442de4acda17fd2f18fd8165515b969f8f3b244362a7c43846767c
    size_bytes: 163113
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/cribbage-26.hqx
    - https://github.com/benletchford/systemless/issues/7410
    license: Shareware (freely redistributable)
    rights_holder: Chris Christensen
    permission: "Author-submitted shareware in the original Info-Mac distribution (cribbage-26.hqx, From: christensen@newton.apple.com) and bundled Help dialog (\"This version is being made available as shareware.\")."
    notes: >-
      Original BinHex-encoded StuffIt archive containing Cribbage 2.6 (163,113 bytes,
      SHA-256 cee5065267442de4acda17fd2f18fd8165515b969f8f3b244362a7c43846767c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 2030e5406d8f13ac4dcb48d0d046e5fbe75bb092a36294b224c3ee568219a459
    size_bytes: 5231
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7410
    rights_holder: Chris Christensen
    permission: >-
      Fresh Systemless capture from the freely redistributable Cribbage 2.6 Macintosh
      application.
    notes: >-
      512-by-342 content-only 68K gameplay capture showing the cribbage board,
      starter card (5 of Diamonds), and active pegging phase after laying away to the crib
      and playing cards, excluding letterbox framing and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/cribbage-26.hqx
- https://github.com/benletchford/systemless/issues/7410
---

![Cribbage 2.6 gameplay](https://assets.systemless.org/catalogue/media/sha256/20/2030e5406d8f13ac4dcb48d0d046e5fbe75bb092a36294b224c3ee568219a459.png)

Play **Cribbage 2.6** (1994), **Chris Christensen's** classic Macintosh
Cribbage card game featuring color playing cards, a pegging cribbage board,
built-in online help, and computer opponent play.

## Controls

- **File → New** — Start a new game of Cribbage
- **Click cards** — Lay away two cards to the crib and play cards during pegging
- **Apple → About Cribbage… → HELP** — View rules, scoring, and version history
