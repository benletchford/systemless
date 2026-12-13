---
id: nort
kind: game
title: Nort
summary: >-
  Classic 1995 68K Macintosh two-player split-screen lightcycles arcade game by
  James Reid featuring scrolling arenas, pickups, configurable rounds, and
  background music.
developer: James Reid
publisher: James Reid
year: 1995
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
    systemless_version: 929f381ad
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Nort 2.0 BinHex archive
      (nort Folder/nort) on Classic 68K at 800x600 in 8-bit color. Boots cleanly
      to the full-screen title and configuration screen, starts a two-player
      split-screen match on clicking Play, and steers Player 1's red lightcycle
      with T (up) and G (right) while Player 2's green lightcycle scrolls across
      325 frontend ticks (925 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7560
runtime:
  executable_path: nort Folder/nort
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/nort-20.hqx
    expected_sha256: 2e0ef0a13914ac8112b3674aee368ecf13d96d216bcda14d906e64a76a3916f4
    expected_size: 1302834
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/nort-20.hqx
    - https://github.com/benletchford/systemless/issues/7560
    license: Freeware
    rights_holder: James Reid
    permission: >-
      Freely redistributable freeware release of Nort 2.0 submitted directly by
      author James Reid to the Info-Mac archives.
    notes: >-
      Original BinHex 68K archive containing nort Folder/nort (1,302,834 bytes,
      SHA-256 2e0ef0a13914ac8112b3674aee368ecf13d96d216bcda14d906e64a76a3916f4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/nort/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7560
    rights_holder: James Reid
    permission: >-
      Fresh Systemless capture from the freely redistributable Nort 2.0
      Macintosh application.
    notes: >-
      502-by-242 content-only gameplay capture of Nort 2.0 on Classic 68K
      showing both players' split-screen scrolling viewports with red and green
      lightcycle trails and no menu bar, window frame, or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/nort-20.hqx
- https://github.com/benletchford/systemless/issues/7560
---

Play **Nort** (1995), the classic 68K Macintosh two-player split-screen
lightcycles arcade game by **James Reid**. Race across scrolling arenas, collect
pickups, and outmanoeuvre your opponent to the accompaniment of Nort's built-in
music.

## Getting Started

- Adjust **General Speed**, **Volume**, **Obstacles**, **Pickups**, and
  **Rounds** on the title screen, then click **Play**.
- **Player 1 (Red):** Use **T / V / F / G** (plus diagonals **R / Y / C / B**)
  to steer and **Space** to use a pickup.
- **Player 2 (Green):** Use the **numeric keypad** (`8 / 2 / 4 / 6` and
  diagonals) to steer and **0** to use a pickup.
