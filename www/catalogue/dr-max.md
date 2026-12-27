---
id: dr-max
kind: game
title: Dr. Max 1.0
summary: >-
  Classic Macintosh 68K and PowerPC shareware puzzle game by Steve Chamberlin
  (author of Tetris Max), inspired by Dr. Mario, featuring falling vitamin capsules,
  colorful viruses, and 256-color arcade presentation.
developer: Steve Chamberlin
publisher: Opinicus Microtech
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
aliases:
- /dr-max-10
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 546e7e0f9
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Dr. Max 1.0 BinHex/StuffIt
      archive (Dr. Max/Dr. Max) on PowerPC at 640x480. Dismisses the Shareware Notice via
      Not Yet, starts a new game from File -> New Game, clears the get ready! banner,
      drops the first blue capsule onto the virus field, spawns the next green capsule,
      and updates the Next preview with score, level, virus count, and health bar intact
      across 494 frontend ticks (462 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7487
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: 546e7e0f9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Dr. Max 1.0 BinHex/StuffIt
      archive (Dr. Max/Dr. Max) on Classic 68K at 640x480. Dismisses the Shareware Notice
      via Not Yet, starts a new game from File -> New Game, clears the get ready!
      banner, drops the first blue capsule onto the virus field, spawns the next green
      capsule, and updates the Next preview with score, level, virus count, and health bar
      intact across 494 frontend ticks (1,060 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7487
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 0200730a9
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Dr. Max 1.0 BinHex archive on
      PowerPC at 800x600. Dismisses the Shareware Notice dialog (Not Yet), starts Level
      1 via File -> New Game, rotates and drops the initial green vitamin capsule with
      J/K/Space, and spawns the next capsule while updating the Next preview across 505
      frontend ticks (478 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7814
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 0200730a9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Dr. Max 1.0 BinHex archive on
      Classic 68K at 800x600. Dismisses the Shareware Notice dialog (Not Yet), starts
      Level 1 via File -> New Game, rotates and drops the initial green vitamin capsule
      with J/K/Space, and spawns the next capsule while updating the Next preview across
      505 frontend ticks (1,077 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7814
runtime:
  executable_path: Dr. Max/Dr. Max
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 95824ef2317d5e11001288c1afed19add25e4bf2bbfd1765212b490ff20e0365
    size_bytes: 1686841
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/dr-max-10.hqx
    - https://github.com/benletchford/systemless/issues/7487
    - https://github.com/benletchford/systemless/issues/7814
    license: Shareware
    rights_holder: Steve Chamberlin / Opinicus Microtech
    permission: 'Author-submitted shareware in the original Info-Mac distribution (dr-max-10.hqx,
      From: slc@pacbell.net, Subject: Dr. Max 1.0) with explicit trial/registration dialog in-game.'
    notes: Original BinHex-encoded StuffIt archive containing the FAT 68K/PowerPC Dr. Max 1.0
      application (1,686,841 bytes, SHA-256 95824ef2317d5e11001288c1afed19add25e4bf2bbfd1765212b490ff20e0365).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: d4e5284efa8ce5d5d33efd89fb1b1e84a2303501e3878d18f99367c5dac5463a
    size_bytes: 39301
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7487
    rights_holder: Steve Chamberlin / Opinicus Microtech
    permission: >-
      Fresh Systemless capture from the freely redistributable Dr. Max 1.0 Macintosh
      shareware application.
    notes: >-
      640-by-460 content-only gameplay capture of Dr. Max 1.0 showing falling vitamin
      capsules, colorful viruses, score, level, virus count, health bar, and Next
      capsule preview with no Classic Mac menu bar, window title bar, or host UI.
- id: capture-dr-max-10
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: e60a7b04c8977759edbfa9c130bfec3d0947163b79de28256d405ac5bf726f36
    size_bytes: 48721
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7814
    rights_holder: Steve Chamberlin / Opinicus Microtech
    permission: Fresh Systemless capture from the freely redistributable Dr. Max 1.0 Macintosh
      Info-Mac shareware distribution.
    notes: 640-by-460 content-only PowerPC gameplay capture showing Level 1 with five viruses
      in the bottle, a dropped vertical green vitamin capsule, the next falling capsule, and the
      Score/Level/Virus/Health/Next HUD, with no Classic Mac menu bar or desktop chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/dr-max-10.hqx
- https://github.com/benletchford/systemless/issues/7487
- https://github.com/benletchford/systemless/issues/7814
---

![Dr. Max 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/d4/d4e5284efa8ce5d5d33efd89fb1b1e84a2303501e3878d18f99367c5dac5463a.png)

Play **Dr. Max 1.0** (1997), **Steve Chamberlin's** classic Macintosh 68K and
PowerPC shareware puzzle game from Opinicus Microtech (creator of Tetris Max).
Inspired by *Dr. Mario*, guide falling two-tone vitamin capsules to line up
matching colors and clear out the runaway viruses in the lab.

## Controls

- **Left / Right Arrow** — Move falling capsule
- **Up Arrow** — Rotate capsule
- **Down Arrow / Space** — Drop capsule
- **`File -> New Game`** (after clicking **Not Yet** on the Shareware Notice) — Start a new game
