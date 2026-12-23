---
id: mac-domino-100
kind: game
title: MacDomino 1.0.0
summary: >-
  Classic 68K Macintosh dominoes draw game where you match numbered tiles
  against the Mac, drawing from the stock when needed until a player empties
  their hand.
developer: fb@knoware.nl
publisher: fb@knoware.nl
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: a6eae2a0b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged MacDomino 1.0.0 BinHex
      archive on 68K (--prefer-classic-68k). Selects a matching 5|0 domino from
      the player's hand, places it onto the 5|5 starter tile, and verifies the
      Mac opponent responds with 5|1 across 207 frontend ticks (807 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8807
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mac-domino.hqx
    expected_sha256: e7d2c8aa6e2d3368d741631a7a8018af431c29ba5f2871292a77eb4184c7642f
    expected_size: 167789
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mac-domino.hqx
    - https://github.com/benletchford/systemless/issues/8807
    license: Freeware
    rights_holder: fb@knoware.nl
    permission: >-
      Freely redistributable freeware submitted directly by the author
      (fb@knoware.nl) to the Info-Mac archives (/info-mac/game/) with explicit
      permission to include MacDomino on the Internet and any CD-ROMs.
    notes: >-
      Original BinHex archive containing MacDomino 1.0.0 for 68K Macintosh
      (167,789 bytes, SHA-256
      e7d2c8aa6e2d3368d741631a7a8018af431c29ba5f2871292a77eb4184c7642f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mac-domino-100/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8807
    rights_holder: fb@knoware.nl
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware release
      of MacDomino 1.0.0 classic Macintosh application.
    notes: >-
      Content-only 510x300 gameplay capture of MacDomino 1.0.0 on 68K showing
      the domino chain mid-game after playing a matching tile and receiving the
      Mac opponent's reply, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mac-domino.hqx
- https://github.com/benletchford/systemless/issues/8807
---

![MacDomino 1.0.0 gameplay](incoming/mac-domino-100/screenshot.png)

Play classic draw dominoes against the computer in **MacDomino 1.0.0**, a 1997
68K Macintosh board game by **fb@knoware.nl**.

## Getting Started

- Click a domino in your hand on the left (**You:**) that matches either
  red-outlined open end on the green table, then click that end of the chain to
  place it.
- Click **Take** to draw from the **Stock** when you have no matching tile, or
  **Pass** if the stock is empty.
