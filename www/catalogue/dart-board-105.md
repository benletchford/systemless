---
id: dart-board-105
kind: game
title: Dart Board 1.05
summary: >-
  Classic Macintosh 68K darts game by Jim Plamondon featuring six game modes
  including 301, selectable dart boards (including custom PICT boards), and mouse-timed
  power throws.
developer: Jim Plamondon
publisher: Jim Plamondon
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: e3daf6452
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Dart Board 1.05 BinHex archive
      (Dart Board ƒ/Dart Board v1.05) on 68K at 800x600. Boots to the registration
      dialog, enters the Dart Board title screen via Play Unregistered Version, opens File
      -> New to configure a 301 match on the Basic board, throws Player 1's red dart,
      and advances to Player 2's blue dart turn across 250 frontend ticks (824 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7725
runtime:
  executable_path: Dart Board ƒ/Dart Board v1.05
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: bdecff1ff951c2d1ac1b21824dc5fae720e7938c6047269528b3e19d83886930
    size_bytes: 1135250
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/dart-board-105.hqx
    - https://github.com/benletchford/systemless/issues/7725
    license: Shareware
    rights_holder: Jim Plamondon
    permission: >-
      Shareware ($5 registration, fully functional unregistered version) submitted
      directly by author Jim Plamondon to the public Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive containing Dart Board v1.05 (1,135,250 bytes,
      SHA-256 bdecff1ff951c2d1ac1b21824dc5fae720e7938c6047269528b3e19d83886930).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 6f6b44d08fedfaba991f1a5abd5ae04faed91bbf621aa7bec6e59bc8d0334f83
    size_bytes: 55613
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7725
    rights_holder: Jim Plamondon
    permission: >-
      Fresh Systemless capture from the freely redistributable Dart Board 1.05
      Macintosh shareware distribution.
    notes: >-
      638-by-458 content-only 68K gameplay capture showing Dart Board 1.05 mid-match
      on the Basic board after Player 1's red dart throw with Player 2's blue dart
      ready below the Power bar, excluding the Classic Mac menu bar, window border, and
      host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/dart-board-105.hqx
- https://github.com/benletchford/systemless/issues/7725
---

![Dart Board 1.05 gameplay](https://assets.systemless.org/catalogue/media/sha256/6f/6f6b44d08fedfaba991f1a5abd5ae04faed91bbf621aa7bec6e59bc8d0334f83.png)

Dart Board 1.05 is a classic Macintosh 68K darts game by Jim Plamondon. Choose
from six game modes including 301, play on built-in or custom PICT dart boards,
and aim and time your throws with the mouse.
