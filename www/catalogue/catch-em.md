---
id: catch-em
kind: game
title: CatchEm
summary: >-
  Classic 68K Macintosh arcade prank game by Joseph Fish where you try to catch
  dancing desktop icons on a simulated Mac desktop.
developer: Joseph Fish
publisher: Joseph Fish
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 3aa4d7b88
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged CatchEm BinHex archive (CatchEm ƒ/CatchEm™) on 68K at 8-bit color depth (screen_depth: 8). Boots cleanly to the 640x480 simulated Mac desktop and responds to mouse movement and clicks as the StuffIt Expander™ and Documents icons dodge and relocate across the screen across 400 frontend ticks (1,000 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7976
runtime:
  executable_path: CatchEm ƒ/CatchEm™
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 2c121e3aca9ffe73474b2e86fdd9802e78d9a3938a9e7940d22bc0e8573f0e49
    size_bytes: 491643
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/catch-em.hqx
    - https://github.com/benletchford/systemless/issues/7976
    license: Freeware
    rights_holder: Joseph Fish
    permission: "Author-submitted Info-Mac freeware archive (From: jfish@mdminc.pdial.interpath.net (Joseph Fish), June 1995)."
    notes: >-
      Original BinHex-encoded Macintosh freeware archive containing CatchEm
      ƒ/CatchEm™ (491,643 bytes, SHA-256
      2c121e3aca9ffe73474b2e86fdd9802e78d9a3938a9e7940d22bc0e8573f0e49).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c8b2cd1f8b59ceb21614290e4950690b737c1b7e5262e4796c9699d9e2abeff4
    size_bytes: 22994
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7976
    rights_holder: Joseph Fish
    permission: >-
      Fresh Systemless capture from the freely redistributable CatchEm Macintosh
      freeware distribution.
    notes: >-
      640-by-480 content-only 68K 8-bit gameplay capture showing the simulated Mac
      desktop with dodging icons (DropStuff™, StuffIt Expander™, Documents, The Mac, and
      Trash), excluding emulator letterboxing.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/catch-em.hqx
- https://github.com/benletchford/systemless/issues/7976
---

CatchEm is a Classic 68K Macintosh arcade prank game by Joseph Fish (1995).
Disguised as a Macintosh desktop, the game challenges you to catch dancing
desktop icons as they dodge your cursor across the screen.

![CatchEm gameplay](https://assets.systemless.org/catalogue/media/sha256/c8/c8b2cd1f8b59ceb21614290e4950690b737c1b7e5262e4796c9699d9e2abeff4.png)

Move the mouse over the icons and click to try to catch them as they jump
around the desktop.
