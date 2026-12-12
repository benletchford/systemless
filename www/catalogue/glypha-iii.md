---
id: glypha-iii
kind: game
title: Glypha III
summary: >-
  Joust through a 256-color Egyptian-themed arena in John Calhoun's classic
  Macintosh arcade sequel to Glypha.
developer: John Calhoun
publisher: Soft Dorothy Software
year: 1995
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 4477104ac
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Glypha III 1.0.1.sit archive
      (Glypha III 1.0.1/Glypha III) on classic 68K. Launches cleanly to the 256-color
      GLYPHA III title arena (640x460); selecting Game -> New Game starts Round 1 (4
      lives, 0 score, level 1) and spawns the player bird on the center platform; Space
      flaps and Right Arrow flies the player across the arena with horizontal wraparound
      and zero budget-exhausted frames across 264 frontend ticks (831 guest ticks).
      Browser qualification, sustained multi-wave play, and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7331
runtime:
  executable_path: Glypha III 1.0.1/Glypha III
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 7a452d4ebca236d5cdcb2288fba6f1bf2f39a2cf45c43f091d04abffdf961c00
    size_bytes: 244103
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/g/
    - https://www.vintageapplemac.com/files/games/Glypha%20III%201.0.1.sit
    - https://github.com/benletchford/systemless/issues/7331
    rights_holder: John Calhoun (Soft Dorothy Software)
    permission: >-
      Unchanged original Macintosh StuffIt archive of Glypha III 1.0.1, freely
      redistributable intact per John Calhoun's original distribution terms; the author has
      also publicly released the Glypha III source code on GitHub.
    notes: >-
      Original StuffIt archive containing Glypha III 1.0.1 and Glypha III Read Me
      (244,103 bytes, SHA-256
      7a452d4ebca236d5cdcb2288fba6f1bf2f39a2cf45c43f091d04abffdf961c00).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: b289aa2ea944d40bfe915a866a11c6e62e6ced073c21fc0799e71e2127f7cfb0
    size_bytes: 13258
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7331
    rights_holder: John Calhoun (Soft Dorothy Software)
    permission: >-
      Fresh Systemless capture from the original Macintosh game. The game artwork
      remains John Calhoun's copyright.
    notes: >-
      640-by-460 content-only crop of the deterministic classic 68K guest framebuffer
      captured during active Round 1 gameplay with the player bird in flight,
      excluding the Classic Mac menu bar, outer window chrome, and host UI.
references:
- https://www.vintageapplemac.com/software/games/g/
- https://github.com/benletchford/systemless/issues/7331
---

![Glypha III gameplay](https://assets.systemless.org/catalogue/media/sha256/b2/b289aa2ea944d40bfe915a866a11c6e62e6ced073c21fc0799e71e2127f7cfb0.png)

Take flight on a winged steed in **Glypha III** (v1.0.1), John Calhoun's
256-color Egyptian-themed sequel to *Glypha*. Flap above rival riders to unseat
them, collect eggs before they hatch, and survive increasingly fierce waves
inside the temple arena.

## Controls

- **Game → New Game (`⌘N`)** — Start a new game
- **Left / Right Arrow** — Steer left and right
- **Space** — Flap wings
