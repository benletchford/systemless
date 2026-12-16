---
id: gophergolf
kind: game
title: GopherGolf 3.1.0
summary: >-
  Classic PowerPC Macintosh shareware miniature golf game by B&B Software
  featuring five multi-hole courses, up to four players, practice and competition modes,
  and animated power-meter putting.
developer: Bob Mancarella
publisher: B&B Software
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: de0765546
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged GopherGolf 3.1.0.sit archive
      (GopherGolf 3.1.0/GopherGolf) on PowerPC at 8-bit color depth. Boots cleanly past
      the intro splash, dismisses the shareware Order Form, opens courses/Course 1(9"),
      enters a player name, starts Competition mode on Hole 1, and takes a putt with
      the power meter filling and stroke count advancing from 0 to 1 across 841 frontend
      ticks (841 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7959
runtime:
  executable_path: GopherGolf 3.1.0/GopherGolf
  screen_depth: 8
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: 81d12cfc62cbc953908ee2021e67d090548fa73519d5e235cc6bb614a4b68fbb
    size_bytes: 530046
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/g/
    - https://www.vintageapplemac.com/files/games/GopherGolf%203.1.0.sit
    - https://github.com/benletchford/systemless/issues/7959
    license: Shareware
    rights_holder: B&B Software
    permission: >-
      Original shareware distribution by B&B Software. The in-application Order Form
      dialog identifies GopherGolf as $15 shareware, allowing unregistered play of the
      included courses without saving games or creating custom courses.
    notes: >-
      Original StuffIt archive containing GopherGolf 3.1.0/GopherGolf (PowerPC
      application), courses, and documentation (530,046 bytes, SHA-256
      81d12cfc62cbc953908ee2021e67d090548fa73519d5e235cc6bb614a4b68fbb).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 252c5fc131bc4351cf155ee3297eaa28c776ce270897dff45d8c32a6c6224173
    size_bytes: 26603
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7959
    rights_holder: B&B Software
    permission: >-
      Fresh Systemless capture from the freely redistributable GopherGolf 3.1.0
      Macintosh shareware distribution.
    notes: >-
      642-by-462 content-only PowerPC 8-bit gameplay capture showing Hole 1 of Course
      1(9"), the scorecard, and the ball in play after the first putt (stroke 1),
      excluding the Classic Mac menu bar and desktop framing.
references:
- https://www.vintageapplemac.com/software/games/g/
- https://www.vintageapplemac.com/files/games/GopherGolf%203.1.0.sit
- https://github.com/benletchford/systemless/issues/7959
---

GopherGolf 3.1.0 is a 1998 Classic Macintosh shareware miniature golf game by
Bob Mancarella (B&B Software). Play up to four players across five bundled
18-hole courses in Practice or Competition mode, aiming and powering each putt
with the mouse.

![GopherGolf 3.1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/25/252c5fc131bc4351cf155ee3297eaa28c776ce270897dff45d8c32a6c6224173.png)

Click past the opening splash and press **Cancel** on the shareware Order Form,
then open a course from the `courses` folder, enter player names, and click
**Competition** or **Practice** to tee off.
