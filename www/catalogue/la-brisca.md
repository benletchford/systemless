---
id: la-brisca
kind: game
title: La Brisca 1.0
summary: >-
  Classic 68K Macintosh implementation of the traditional Spanish Brisca
  trick-taking card game by Valeriano Setién. Features partner play against
  three computer opponents using a full-color 8-bit Heraclio Fournier Spanish
  deck.
developer: Valeriano Setién
publisher: Valeriano Setién
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Card
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 851d740ec
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged La Brisca 1.0 BinHex
      archive (LaBrisca/La Brisca 1.0) on Classic 68K in 8-bit color. Dismisses
      the startup splash and Opciones dialog, renders the full-color card table
      with the trump card, deck, and 3-card hand, plays the Ace of Coins to
      resolve the first trick, and opens Baza Anterior showing all four played
      cards across 420 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8696
runtime:
  executable_path: LaBrisca/La Brisca 1.0
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/labrisca.hqx
    expected_sha256: af6bd64f1eaf2de6e2db0fb0c313b4f4bef2dc8d8e7f379a4dcf82b4e77b76bd
    expected_size: 730015
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/labrisca.hqx
    - https://github.com/benletchford/systemless/issues/8696
    license: Freeware
    rights_holder: Valeriano Setién
    permission: >-
      Freely redistributable complete freeware classic Macintosh game submitted
      by the author Valeriano Setién to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing LaBrisca/La Brisca 1.0 (730,015 bytes,
      SHA-256 af6bd64f1eaf2de6e2db0fb0c313b4f4bef2dc8d8e7f379a4dcf82b4e77b76bd).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/la-brisca/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8696
    rights_holder: Valeriano Setién
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware La
      Brisca 1.0 classic 68K Macintosh application.
    notes: >-
      Content-only gameplay capture of La Brisca 1.0 on Classic 68K in 8-bit
      color showing the green card table, Heraclio Fournier Spanish deck,
      trump card, 3-card player hand, action buttons, and score display, with
      no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/labrisca.hqx
- https://github.com/benletchford/systemless/issues/8696
---

![La Brisca 1.0 gameplay](incoming/la-brisca/screenshot.png)

Play **La Brisca 1.0** (1995), **Valeriano Setién**'s classic 68K Macintosh
adaptation of the traditional Spanish *Brisca* trick-taking card game. Team up
with a computer partner against two AI opponents using a vibrant 8-bit Heraclio
Fournier Spanish deck.

## Getting Started

- Click **OK** on the startup splash screen and configure your AI opponents,
  partner, sound options, turn delay (*Tiempo*), and match length (*Juegos*) in
  the **Opciones** dialog, then click **OK** to deal.
- Click any of the three cards in your hand at the bottom of the table to play
  it into the current trick.
- Use **Baza Anterior** to review the four cards played in the previous trick,
  **Opciones** to adjust settings, or **Nueva Partida** to start a fresh match.
