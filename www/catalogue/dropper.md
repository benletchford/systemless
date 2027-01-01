---
id: dropper
kind: game
title: Dropper
summary: >-
  Classic 1991 Macintosh color falling-block puzzle game by C.K. Haun
  (RavenWare Software) featuring configurable keyboard controls, next-block
  preview, and a Hall of Fame.
developer: C.K. Haun
year: 1991
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: b8de6f85f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged dropper.sit archive on
      Classic 68K. Verified boot to the full-color title screen, Apple -> About
      dialog, Game -> Set Keys dialog (J left, L right, Space drop), Game ->
      Start game into active falling-block gameplay with keyboard movement and
      animated side-panel art across 250 frontend ticks, and playthrough to the
      Game Over dialog across 325 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9733
artifacts:
- id: archive
  role: archive
  format: bin
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/dropper.sit
    expected_sha256: 59be87918c6cd3698ea8fe81764c1c56b5dd6d4c3a4d8bb3c0f8cd18cdfed6d6
    expected_size: 69888
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/dropper.sit
    - https://github.com/benletchford/systemless/issues/9733
    license: Shareware
    rights_holder: C.K. Haun
    permission: >-
      Shareware distribution as stated in the in-game About dialog ("Dropper
      v1.1.2 — ShareWare, if you enjoy it please send $5 to keep me motivated to
      write more. RavenWare Software/Mac division, 22045 McClellan Rd.,
      Cupertino, CA 95014. © 1990, 1991 C.K Haun").
    notes: >-
      Original StuffIt archive dropper.sit (69,888 bytes, SHA-256
      59be87918c6cd3698ea8fe81764c1c56b5dd6d4c3a4d8bb3c0f8cd18cdfed6d6)
      containing the Classic 68K Macintosh application Dropper v1.1.2 by C.K.
      Haun (RavenWare Software).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/dropper/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9733
    license: Shareware
    rights_holder: C.K. Haun
    permission: >-
      Captured from the unchanged dropper.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 512x302 screenshot of Dropper v1.1.2 running on Classic 68K
      showing the full-color falling-block well, score/stage/level HUD, and
      animated side-panel art.
---

![Dropper v1.1.2 gameplay screenshot showing colored falling blocks, score and stage HUD, and animated side panel](incoming/dropper/screenshot.png)

*Dropper* is a 1991 Macintosh shareware color falling-block puzzle game written
in MPW C by **C.K. Haun** (*RavenWare Software*).

Choose **Game → Start game** (`⌘G`) to begin. Use **J** to move left, **L** to
move right, and **Space** to drop blocks (rebindable via **Game → Set Keys**).
Toggle sound with `⌘S` and next-cube preview with `⌘P`.
