---
id: brickles-deluxe
kind: game
title: Brickles Deluxe
summary: >-
  Classic Macintosh ball-and-paddle brick-breaking arcade game by Ken Winograd
  (Space-Time Associates). Features customizable speed, paddle and ball sizes, color
  themes, and special bonus bricks.
developer: Ken Winograd
publisher: Space-Time Associates
year: 2001
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: 8bf8a7481
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Brickles Deluxe v1.3.2 BinHex
      archive (Brickles Deluxe v1.3.2) on 68K at 800x600 in 8-bit color depth. Boots
      cleanly to the game board, begins play on click inside the window, moves the paddle,
      breaks a brick, and increments score from 0000000 to 0000001 across 424 frontend
      ticks (1,024 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7535
runtime:
  executable_path: Brickles Deluxe v1.3.2
  screen_depth: 8
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8b0fa79b7640172d72f527ef748f7a21610e50a0922aa046051ae504af136a43
    size_bytes: 482962
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/brickles-deluxe-132.hqx
    - https://github.com/benletchford/systemless/issues/7535
    license: Shareware
    rights_holder: Ken Winograd / Space-Time Associates
    permission: >-
      Freely redistributable shareware version of Brickles Deluxe v1.3.2 distributed
      via the Info-Mac archives.
    notes: >-
      Original BinHex archive containing Brickles Deluxe v1.3.2.sit with executable
      Brickles Deluxe v1.3.2 (482,962 bytes, SHA-256
      8b0fa79b7640172d72f527ef748f7a21610e50a0922aa046051ae504af136a43).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e3c6cf1ace2d3b5654c1252c2866550224200c8df884cdb18a57909e1a4e1696
    size_bytes: 5843
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7535
    rights_holder: Ken Winograd / Space-Time Associates
    permission: >-
      Fresh Systemless capture from the freely redistributable Brickles Deluxe v1.3.2
      Macintosh application.
    notes: >-
      794-by-558 content-only gameplay capture of Brickles Deluxe on 68K in 256
      colors showing the active brick field, score 0000001, remaining ball indicator, and
      bonus bricks, with no Classic Mac menu bar, window title bar, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/brickles-deluxe-132.hqx
- https://github.com/benletchford/systemless/issues/7535
---

![Brickles Deluxe gameplay](https://assets.systemless.org/catalogue/media/sha256/e3/e3c6cf1ace2d3b5654c1252c2866550224200c8df884cdb18a57909e1a4e1696.png)

Play **Brickles Deluxe** (2001), the classic Macintosh ball-and-paddle arcade
game by **Ken Winograd** (**Space-Time Associates**). Clear colorful rows of
standard and special bonus bricks while customizing speed, paddle size, ball
size, and color themes from the menus.

## Getting Started

- Click anywhere inside the **Brickles Deluxe** window to launch the ball and
  begin play.
- Move the mouse horizontally to position the paddle and keep the ball in play.
- Click again at any time to pause or resume, and use the **Speed**, **Paddle**,
  **Ball**, **Color**, and **Sound** menus to customize the game.
