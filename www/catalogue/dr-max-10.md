---
id: dr-max-10
kind: game
title: Dr. Max 1.0
summary: >-
  Classic Macintosh fat-binary falling-capsule puzzle game by Steve Chamberlin
  (Opinicus Microtech), inspired by Dr. Mario, with Escher-style backgrounds and
  custom music by William Lin.
developer: Steve Chamberlin
publisher: Opinicus Microtech
year: 1997
architectures:
- 68k
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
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
    - https://github.com/benletchford/systemless/issues/7814
    license: Shareware
    rights_holder: Steve Chamberlin / Opinicus Microtech
    permission: >-
      Author-submitted Info-Mac shareware distribution by Steve Chamberlin (Opinicus
      Microtech, 1997), freely redistributable as $15 shareware with unregistered
      evaluation permitted.
    notes: >-
      Original BinHex-encoded StuffIt archive containing Dr. Max 1.0 fat binary for
      PowerPC and Classic 68K Macintosh (1,686,841 bytes, SHA-256
      95824ef2317d5e11001288c1afed19add25e4bf2bbfd1765212b490ff20e0365).
- id: gameplay-screenshot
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
    permission: >-
      Fresh Systemless capture from the freely redistributable Dr. Max 1.0 Macintosh
      Info-Mac shareware distribution.
    notes: >-
      640-by-460 content-only PowerPC gameplay capture showing Level 1 with five
      viruses in the bottle, a dropped vertical green vitamin capsule, the next falling
      capsule, and the Score/Level/Virus/Health/Next HUD, with no Classic Mac menu bar or
      desktop chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/dr-max-10.hqx
- https://github.com/benletchford/systemless/issues/7814
---

Dr. Max 1.0 is a classic Macintosh falling-capsule puzzle game by Steve
Chamberlin (Opinicus Microtech), the author of Tetris Max, with music by
William Lin. Guide falling colored vitamin capsules into the bottle to line up
and eliminate the viruses before the lab overflows.

![Dr. Max 1.0 Level 1 gameplay](https://assets.systemless.org/catalogue/media/sha256/e6/e60a7b04c8977759edbfa9c130bfec3d0947163b79de28256d405ac5bf726f36.png)
