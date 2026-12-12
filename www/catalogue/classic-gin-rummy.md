---
id: classic-gin-rummy
kind: game
title: Classic Gin Rummy 3.0
summary: >-
  Classic Macintosh Gin Rummy card game by Freeverse Software with computer
  opponents, customizable themes, and multiple rule variations.
developer: Freeverse Software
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
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 6a49039b0
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Classic Gin Rummy 3.0.sit
      archive (Classic Gin Rummy 3.0/Classic Gin Rummy v.3.0) on 68K at 800x600. Renders the
      30-day unregistered demo notice, dismisses it via "Register Later" after the
      countdown timer, dismisses the Tips dialog, deals both 10-card hands and the discard
      pile, processes the human pass and computer opponent's "I want the card" claim
      and discard, and draws a new card from the stock pile into the human hand with
      zero budget-exhausted frames across 1,585 frontend ticks (2,180 guest ticks).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7382
runtime:
  executable_path: Classic Gin Rummy 3.0/Classic Gin Rummy v.3.0
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: f6c962b2e329b3ae0e8a658344e0c74c6d238411fcfbe8fe7e23dee8048a8ea2
    size_bytes: 3921977
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/c/
    - https://www.vintageapplemac.com/files/games/Classic%20Gin%20Rummy%203.0.sit
    - https://github.com/benletchford/systemless/issues/7382
    rights_holder: Freeverse Software
    permission: "Unchanged original Macintosh StuffIt archive of Classic Gin Rummy 3.0. The bundled READ ME! states: \"©1999, Freeverse Software. All Rights Reserved Worldwide. License is hereby granted to redistribute the \\\"Classic Gin Rummy 3.0\\\" package in it's original, unmodified form.\""
    notes: >-
      Original StuffIt archive containing Classic Gin Rummy v.3.0, Help Files, and
      READ ME! (3,921,977 bytes, SHA-256
      f6c962b2e329b3ae0e8a658344e0c74c6d238411fcfbe8fe7e23dee8048a8ea2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: a361f412d012c0e35dd35766aa78f5b247e011a14fe41aa6f0fc110cdb11bc56
    size_bytes: 31228
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7382
    rights_holder: Freeverse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Classic Gin Rummy 3.0
      Macintosh application.
    notes: >-
      571-by-399 content-only 68K gameplay capture showing the dealt hands, score
      counters, stock and discard piles after the opening opponent turn and human draw,
      excluding the window title bar, Classic Mac menu bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/c/
- https://github.com/benletchford/systemless/issues/7382
---

![Classic Gin Rummy 3.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/a3/a361f412d012c0e35dd35766aa78f5b247e011a14fe41aa6f0fc110cdb11bc56.png)

Play classic Gin Rummy against computer opponents in **Classic Gin Rummy 3.0**
(1999), Freeverse Software's 30-day shareware Macintosh card game featuring
multiple difficulty levels, rule variations, and customizable themes.

## Controls

- **Click** the face-down stock pile or face-up discard pile to draw a card
- **Drag** cards within your hand to sort melds, or drag a card onto the discard pile to end your turn
- **Difficulty / Rules / Actions** menus — Adjust opponent skill, Gin Rummy rules, or knock/gin actions
