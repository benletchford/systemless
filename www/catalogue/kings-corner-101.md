---
id: kings-corner-101
kind: game
title: King's Corner 1.0.1
summary: >-
  Classic Macintosh 68K freeware solitaire card game by Craig Marciniak in which
  players arrange a 52-card deck onto a 4x4 grid with Kings in the corners, Queens
  on the top and bottom edges, and Jacks on the sides.
developer: Craig Marciniak
publisher: Craig Marciniak
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: 86072eaa4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged King's Corner 1.0.1 BinHex
      archive (King's Corner 1.0.1) on 68K at 800x600. Opens the 4x4 King's Corner tableau,
      draws cards from the deck, and drags the 10 of Clubs, 3 of Diamonds, and Jack of
      Diamonds into valid grid slots (deck count 51 to 48) across 210 frontend ticks
      (810 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7710
runtime:
  executable_path: King's Corner 1.0.1
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 18e93a0b4638fac1fb319aa0fe4c8638a1119e43c8bd5a1f7bcdc6b605c81904
    size_bytes: 274445
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/kings-corner-101.hqx
    - https://github.com/benletchford/systemless/issues/7710
    license: Freeware
    rights_holder: Craig Marciniak
    permission: >-
      Freeware submitted to the public Info-Mac archive on 3 Oct 1994 with the author
      Craig Marciniak's release note explicitly permitting free redistribution ("Feel
      free to give this to anybody with a Macintosh.").
    notes: >-
      Original BinHex-encoded archive containing the 68K King's Corner 1.0.1
      application (274,445 bytes, SHA-256
      18e93a0b4638fac1fb319aa0fe4c8638a1119e43c8bd5a1f7bcdc6b605c81904).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 4cafbedcd3e1d5abe7710a98e9474ad82ff0f42503b94e93e2ad437967456cf1
    size_bytes: 11639
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7710
    rights_holder: Craig Marciniak
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware King's Corner
      1.0.1 Macintosh distribution.
    notes: >-
      462-by-365 content-only 68K gameplay capture showing King's Corner 1.0.1
      mid-game after placing the 10 of Clubs, 3 of Diamonds, and Jack of Diamonds onto the
      4x4 grid, excluding the Classic Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/kings-corner-101.hqx
- https://github.com/benletchford/systemless/issues/7710
---

![King's Corner 1.0.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/4c/4cafbedcd3e1d5abe7710a98e9474ad82ff0f42503b94e93e2ad437967456cf1.png)

King's Corner 1.0.1 is a classic Macintosh 68K freeware solitaire card game by
Craig Marciniak. Players drag drawn cards onto a 4×4 tableau—placing Kings in
the four corners, Queens along the top and bottom edges, and Jacks along the
left and right sides—while clearing pairs of number cards that sum to ten.
