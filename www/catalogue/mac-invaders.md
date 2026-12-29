---
id: mac-invaders
kind: game
title: Mac Invaders
summary: >-
  Defend Earth against waves of 3D-rendered alien invaders behind destructible
  shields in BoneHead Projects' classic 1995 PowerPC Macintosh shareware arcade
  shooter.
developer: BoneHead Projects
publisher: BoneHead Projects
year: 1995
architectures:
- ppc
default_architecture: ppc
launch_enabled: true
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 48e4a0e2f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Mac Invaders v1.11 StuffIt
      shareware archive on PowerPC at 640x480. Launches cleanly into the BoneHead Projects
      shareware dialog; pressing Return dismisses it into PLAYER ONE START and Wave 1
      gameplay. Moving the mouse to h=320 repositions the player ship to center,
      pressing Space fires a blue laser bolt upward between the destructible shields, and
      alien formations march and return fire with zero budget-exhausted frames across 520
      frontend ticks (520 guest ticks). Browser qualification, sustained play,
      high-score persistence and audio fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7309
runtime:
  executable_path: Mac Invaders v1.11/Mac Invaders
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 27cfa2224c89c5d6946b0f386f9b0a797a49503a4e9a4bc5610467c0c1069d58
    size_bytes: 563023
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/m/
    - https://www.vintageapplemac.com/files/games/Mac%20Invaders%20v1.11.sit
    - https://github.com/benletchford/systemless/issues/7309
    license: Mac Invaders shareware distribution notice
    rights_holder: BoneHead Projects
    permission: >-
      The in-game BoneHead Projects shareware notice identifies Mac Invaders as $10
      shareware and permits 30-day unregistered evaluation.
    notes: >-
      Complete original Mac Invaders v1.11 StuffIt archive (563,023 bytes, SHA-256
      27cfa2224c89c5d6946b0f386f9b0a797a49503a4e9a4bc5610467c0c1069d58), served without
      alteration.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e4f5c675cb85fb5e76221b7831380b17474b8b947a0bc909ae2aa72f6d07dc33
    size_bytes: 153943
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7309
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Full-screen 640-by-480 deterministic native PowerPC guest framebuffer captured
      during Wave 1 gameplay with no menu bar, emulator framing or host UI.
references:
- https://www.vintageapplemac.com/software/games/m/
---

![Mac Invaders gameplay](https://assets.systemless.org/catalogue/media/sha256/e4/e4f5c675cb85fb5e76221b7831380b17474b8b947a0bc909ae2aa72f6d07dc33.png)

Blast waves of descending 3D-rendered alien invaders while taking cover behind
four destructible shields in **Mac Invaders** (v1.11), the 1995 PowerPC
Macintosh shareware arcade shooter by **BoneHead Projects**.

## Controls

- **Mouse** — Move ship left and right
- **Space** — Fire laser
- **Return** — Dismiss the shareware notice on launch
