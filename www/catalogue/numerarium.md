---
id: numerarium
kind: game
title: Numerarium 1.1
summary: >-
  Classic 68K Macintosh Roman-numeral arithmetic puzzle game by Edwin Bos (505
  Nijmegen). Combine six Roman numeral tiles with addition, subtraction,
  multiplication, and division to reach the target Roman numeral.
developer: Edwin Bos
publisher: 505 Nijmegen
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: daa684a7a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Numerarium 1.1 BinHex
      archive (numerarium) on Classic 68K in 8-bit color. Selects EASY on the
      title screen, clicks LET'S PLAY! on the rules overlay, rolls the Roman
      numeral dice to deal X, VIII, V, V, IV, XX for target LXXIV, and executes
      X * V = L to produce the reduced tile row VIII, L, V, IV, XX with the undo
      button active across 425 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8698
runtime:
  executable_path: numerarium
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/numerarium.hqx
    expected_sha256: 375b5b03af9d4969e6c718d9211cab40b67fedebe9b902f72f20a02b513082aa
    expected_size: 706924
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/numerarium.hqx
    - https://github.com/benletchford/systemless/issues/8698
    license: Shareware
    rights_holder: Edwin Bos (505 Nijmegen)
    permission: >-
      Freely redistributable classic Macintosh shareware game submitted by the
      author Edwin Bos to the Info-Mac archives.
    notes: >-
      Original BinHex archive containing numerarium (706,924 bytes, SHA-256
      375b5b03af9d4969e6c718d9211cab40b67fedebe9b902f72f20a02b513082aa).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/numerarium/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8698
    rights_holder: Edwin Bos (505 Nijmegen)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Numerarium 1.1 classic 68K Macintosh application.
    notes: >-
      Content-only gameplay capture of Numerarium 1.1 on Classic 68K in 8-bit
      color showing the target Roman numeral LXXIV, the Roman numeral dice and
      cup, the arithmetic operators, and an active calculation step (X * V = L)
      with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/word/numerarium.hqx
- https://github.com/benletchford/systemless/issues/8698
---

![Numerarium 1.1 gameplay](incoming/numerarium/screenshot.png)

Test your Roman numeral arithmetic in **Numerarium 1.1** (1997), **Edwin Bos**'s
classic 68K Macintosh number puzzle game. Combine up to six Roman numeral tiles
using addition, subtraction, multiplication, and division to match the target
Roman numeral displayed at the top of the board.

## Getting Started

- Choose **EASY** or **HARD** on the title screen, then click **LET'S PLAY!** on
  the rules overlay to roll the Roman numeral dice and deal your six tiles.
- Click a blue number tile, choose one of the four yellow arithmetic operators
  (`+`, `-`, `x`, `:`) on the left, and click a second tile to compute a new
  value.
- Use the red undo arrow on the right to step back through your calculation, or
  click the abacus at the bottom left to play against Maestro Manus.
