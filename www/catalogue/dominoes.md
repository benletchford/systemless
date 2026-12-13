---
id: dominoes
kind: game
title: Dominoes 3.1
summary: >-
  Classic Macintosh PowerPC shareware dominoes collection by Mike Perry (Allgood
  Software) featuring 16 variations including Draw, Block, Muggins, and Mexican
  Train, double-6/9/12 tile sets, and up to three computer opponents.
developer: Mike Perry
publisher: Allgood Software
year: 2003
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-14"
    tester: Catalogue maintainer
    systemless_version: d1c86424e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Dominoes 3.1 BinHex archive
      (Dominoes v3.1/Dominoes 3.1) on PowerPC at 800x600. Dismisses the opening shareware
      dialog and Tip of the Day popup, starts a new Draw game against AI opponent Fred,
      drags the 6|3 domino onto the right side of the 6|6 spinner, and receives Fred's
      5|6 response on the left, opening all four spinner ends and updating both hands
      and Used Dominoes across 680 frontend ticks (680 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7571
runtime:
  executable_path: Dominoes v3.1/Dominoes 3.1
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 2ff82004bc87e6589534c207bb02e78891d1975fcbed341ded2363757b18998f
    size_bytes: 414661
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dominoes-31.hqx
    - https://github.com/benletchford/systemless/issues/7571
    license: Shareware
    rights_holder: Mike Perry / Allgood Software
    permission: "Author-submitted shareware in the original Info-Mac distribution (dominoes-31.hqx, From: Mike Perry <trick@allgoodsw.com>), submitted for free public redistribution on the Info-Mac archive."
    notes: >-
      Original BinHex-encoded StuffIt archive containing Dominoes 3.1 and Register
      (414,661 bytes, SHA-256
      2ff82004bc87e6589534c207bb02e78891d1975fcbed341ded2363757b18998f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: de2e46eaa6e182b50bf183c61ae45d6b23986eeb9a2d2974db4876b46a21942c
    size_bytes: 8239
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7571
    rights_holder: Mike Perry / Allgood Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Dominoes 3.1 Macintosh
      shareware application.
    notes: >-
      654-by-548 content-only PowerPC gameplay capture showing a Draw Dominoes match
      in progress against AI opponent Fred with 6|6, 5|6, and 6|3 played on the board,
      four open spinner targets, boneyard count, and player hand, excluding the Classic
      Mac menu bar, window title bar, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/dominoes-31.hqx
- https://github.com/benletchford/systemless/issues/7571
---

![Dominoes 3.1 gameplay](https://assets.systemless.org/catalogue/media/sha256/de/de2e46eaa6e182b50bf183c61ae45d6b23986eeb9a2d2974db4876b46a21942c.png)

Play **Dominoes 3.1** (2003), **Mike Perry's** classic Macintosh PowerPC
shareware dominoes collection from **Allgood Software**, featuring 16 variations
of the tile game including **Draw**, **Block**, **Muggins**, and **Mexican
Train**. Compete against up to three computer opponents across three skill
levels using double-6, double-9, or double-12 tile sets.

## Getting Started

- Click **OK** on the opening shareware notice and **Close** on the Tip of the
  Day window.
- Click **New Game** to deal a Draw Dominoes match, or choose **Variations...**
  and **Players...** to customize the rules and opponents.
- Drag a matching domino from your hand at the bottom onto one of the
  highlighted placement slots on the board, or click **Draw** / **Pass** when
  unable to play.
