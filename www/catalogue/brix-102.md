---
id: brix-102
kind: game
title: Brix 1.0.2
summary: >-
  Classic Macintosh 68K 256-color Breakout arcade game by Hugh Wilson (Curried
  Yak Productions) featuring mouse-controlled paddle action, textured backgrounds,
  and multi-row brick levels.
developer: Hugh Wilson
publisher: Curried Yak Productions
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
    systemless_version: 6d7eea064
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Brix 1.0.2 BinHex archive (Brix
      1.0.2 folder/Brix 1.0.2) on Classic 68K at 640x480. Boots cleanly to the
      tile-dissolve title screen, starts Level 1 via new game, launches the ball, breaks two
      bricks (Score advances to 100), tracks mouse paddle movement, and counts down the
      level timer across 470 frontend ticks (1,070 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7764
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: dac77eb9adb1edb49b85700d3d917aba4711c798875716dc82823b6957c1d041
    size_bytes: 595191
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/brix-102.hqx
    - https://github.com/benletchford/systemless/issues/7764
    license: Shareware
    rights_holder: Hugh Wilson
    permission: "Author-submitted Info-Mac shareware distribution by Hugh Wilson (hwilson@ans.com.au, Curried Yak Productions, 1997). The in-app About Brix screen explicitly grants redistribution permission: \"Please feel free to distribute this game as widely as you like.\""
    notes: >-
      Original BinHex-encoded StuffIt archive containing the Classic 68K Brix 1.0.2
      application (595,191 bytes, SHA-256
      dac77eb9adb1edb49b85700d3d917aba4711c798875716dc82823b6957c1d041).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 7f5c3001a138afe939a2991c285a3d176bc0b056b325563e8513c6173be7f66a
    size_bytes: 46306
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7764
    rights_holder: Hugh Wilson
    permission: >-
      Fresh Systemless capture from the freely redistributable Brix 1.0.2 Macintosh
      shareware distribution.
    notes: "640-by-460 content-only Classic 68K gameplay capture showing Level 1 Breakout action with the ball in mid-flight, two bricks cleared (Score: 100), paddle tracking below, and no Classic Mac menu bar."
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/brix-102.hqx
- https://github.com/benletchford/systemless/issues/7764
---

![Brix 1.0.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/7f/7f5c3001a138afe939a2991c285a3d176bc0b056b325563e8513c6173be7f66a.png)

Brix 1.0.2 is a Classic Macintosh 68K 256-color Breakout arcade game by Hugh
Wilson (Curried Yak Productions). Guide the paddle with the mouse to keep the
ball in play and clear rows of colored bricks before the level timer runs out.
The unregistered shareware edition includes the first four levels.
