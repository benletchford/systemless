---
id: montana-21
kind: game
title: Montana 2.1
summary: >-
  Classic Macintosh 68K shareware solitaire card game by Eric Snider (author of
  Eric's Ultimate Solitaire) where you arrange all four suits from 2 to King in
  ascending order across four rows using strategic card-sliding moves.
developer: Eric Snider
publisher: Info-Mac Archive
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 3e2d9bece
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Montana 2.1 BinHex archive on
      Classic 68K (--prefer-classic-68k). Dismisses the shareware title screen, deals
      the 4x13 color tableau, drags 3 of Spades into the gap after 2 of Spades and Jack
      of Diamonds into the gap after 10 of Diamonds, and advances the score from 2 to 5
      (out of 336) across 485 frontend ticks (1,085 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8035
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 8cb796e796e37554d181f6ab9b92d76a6a5efb20a88d5c0a627a062682576722
    size_bytes: 109665
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/montana-21.hqx
    - https://github.com/benletchford/systemless/issues/8035
    license: Shareware
    rights_holder: Eric Snider
    permission: >-
      Freely redistributable Info-Mac shareware archive; the in-game title screen
      explicitly permits non-commercial sharing ("You may share this program with friends
      but it may not be distributed for profit without the permission of the author.").
    notes: >-
      Original BinHex-encoded Compact Pro archive containing the 68K Macintosh
      application Montana 2.1 (109,665 bytes, SHA-256
      8cb796e796e37554d181f6ab9b92d76a6a5efb20a88d5c0a627a062682576722).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 41d6e1b12e7a205d8ab4e1190f012cb6131bc8d4106b7823e9437ff634389bf3
    size_bytes: 10915
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8035
    rights_holder: Eric Snider
    permission: >-
      Fresh Systemless capture from the freely redistributable Montana 2.1
      distribution.
---

**Montana 2.1** is a 1992 classic Macintosh shareware solitaire card game by
Eric Snider, who later created *Eric's Ultimate Solitaire* for Delta Tao
Software.

All 52 cards are dealt into four rows of thirteen, with the four Aces removed to
create empty spaces. Slide cards into the gaps so that each card follows the
card immediately to its left in the same suit and ascending rank, starting with
a Two in the leftmost column of each row, until every row runs cleanly from Two
through King.

![Montana 2.1 gameplay screenshot](https://assets.systemless.org/catalogue/media/sha256/41/41d6e1b12e7a205d8ab4e1190f012cb6131bc8d4106b7823e9437ff634389bf3.png)
