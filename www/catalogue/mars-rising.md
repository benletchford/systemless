---
id: mars-rising
kind: game
title: Mars Rising
summary: >-
  Pilot a prototype Vac-Fighter over Martian cities and strongholds in a fast
  vertical shooter.
developer: David Wareing
publisher: Ambrosia Software
year: 1998
architectures:
- ppc
default_architecture: ppc
launch_enabled: true
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-11"
    tester: Catalogue maintainer
    systemless_version: e6c962d2d
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Mars Rising 1.0.2 StuffIt
      installer archive at 640x480. Confirming the resolution-switching prompt advances
      through the David Wareing and Mars Rising loading screens to the shareware notice.
      Dismissing Not Yet opens the main menu; clicking 1 PLAYER enters Level 1 at 640x480
      where arrow-key input steers the Vac-Fighter across scrolling Martian terrain
      with enemies entering the playfield and zero budget-exhausted frames. Browser
      qualification, full-level completion, two-player mode and audio fidelity remain
      unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7278
runtime:
  executable_path: Mars Rising Installer/Mars Rising 1.0.2 ƒ/Mars Rising
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 1da22597ee828561d58c30b874aa4d8436677edfd7df7328e7e0aff9b16d0d9f
    size_bytes: 5361710
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://archive.org/details/tucows_205646_Mars_Rising
    - https://archive.org/download/tucows_205646_Mars_Rising/marsrising.sit
    - https://github.com/benletchford/systemless/issues/7278
    license: Ambrosia Software nonprofit distribution licence
    rights_holder: David Wareing and Ambrosia Software, Inc.
    permission: >-
      Ambrosia Software's shareware distribution terms permit nonprofit
      redistribution of the unchanged, complete original archive without prior written notice.
      Distribution for profit requires written permission.
    notes: >-
      Complete original Mars Rising 1.0.2 StuffIt installer archive, served without
      alteration. Retains the game, Register Mars Rising and original shareware trial
      notice.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: ac37bfdd40deec41e609aaf13234688d8791a540428d06b3bf8433c05b2dcc66
    size_bytes: 347486
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7278
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Exact native PPC verified replay of the unchanged archive during Level 1,
      showing the 640-by-480 game-owned playfield and HUD with no emulator framing, host UI
      or Classic Mac menu bar.
references:
- https://archive.org/details/tucows_205646_Mars_Rising
---

![Mars Rising gameplay](https://assets.systemless.org/catalogue/media/sha256/ac/ac37bfdd40deec41e609aaf13234688d8791a540428d06b3bf8433c05b2dcc66.png)

Pilot a prototype Terran **Vac-Fighter** across Martian cities, deserts and
fortifications in this classic vertical-scrolling arcade shooter by **David
Wareing**, published by **Ambrosia Software**.

Confirm the startup resolution-switching prompt, dismiss the shareware notice
with **Not Yet** once enabled, and click **1 PLAYER** to launch into Level 1.
Use the arrow keys to steer and spacebar to fire.

This is the original **Mars Rising 1.0.2** shareware installer archive,
preserving its bundled registration utility and shareware trial notice. Bounded
native PowerPC testing covers startup, main menu navigation, entering Level 1
and arrow-key steering. Browser launch remains disabled pending browser
qualification.
