---
id: gryphon-bricks-10-demo
kind: game
title: Gryphon Bricks 1.0 Demo
summary: >-
  Classic 68K Macintosh 256-color isometric virtual brick construction toy by
  Gryphon Software where you snap, stack, rotate, and color interlocking
  plastic bricks on a 3D baseplate.
developer: Gryphon Software
publisher: Gryphon Software
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 59493809b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Gryphon Bricks 1.0 Demo
      BinHex archive (Gryphon Bricks 1.0 Demo/Gryphon Bricks™ Demo) on Classic
      68K. Boots cleanly to the 256-color isometric green baseplate and tool
      palette, selects the brick placement tool, switches colors (red, blue,
      yellow, white) and brick shapes (2x4, 2x3, 2x2, 1x1), snaps bricks onto
      the baseplate, and stacks bricks vertically with click sound feedback
      across 417 frontend ticks (1,017 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8792
runtime:
  executable_path: Gryphon Bricks 1.0 Demo/Gryphon Bricks™ Demo
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/gryphon-bricks-10-demo.hqx
    expected_sha256: 7892b045b65a37d05178a71ca6addcf2ef85ec8403b62729a0c0e77a3cb28c28
    expected_size: 242174
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/gryphon-bricks-10-demo.hqx
    - https://github.com/benletchford/systemless/issues/8792
    license: Demo
    rights_holder: Gryphon Software
    permission: >-
      Freely redistributable official Macintosh demo submitted directly by
      Michael Peay (mpeay@gryphonsw.com) of Gryphon Software to the Info-Mac
      archives (/info-mac/game/com/).
    notes: >-
      Original BinHex archive containing the Gryphon Bricks™ Demo application
      (242,174 bytes, SHA-256
      7892b045b65a37d05178a71ca6addcf2ef85ec8403b62729a0c0e77a3cb28c28).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/gryphon-bricks-10-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8792
    rights_holder: Gryphon Software
    permission: >-
      Fresh Systemless capture from the freely redistributable official demo of
      Gryphon Bricks 1.0 classic Macintosh application.
    notes: >-
      Content-only 520x417 gameplay capture of Gryphon Bricks 1.0 Demo on 68K
      showing red, blue, yellow, and stacked white interlocking bricks on the
      isometric green baseplate, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/com/gryphon-bricks-10-demo.hqx
- https://github.com/benletchford/systemless/issues/8792
---

![Gryphon Bricks 1.0 Demo gameplay](incoming/gryphon-bricks-10-demo/screenshot.png)

Snap, stack, and build in 3D with **Gryphon Bricks 1.0 Demo**, a 1996 68K
Macintosh virtual construction toy by **Gryphon Software**. Choose from four
classic interlocking brick shapes and a full palette of colors to assemble
isometric creations on the green baseplate.

## Getting Started

- Select the **brick tool** (second row, left) in the floating palette on the
  left, pick a color and brick size, and click the green baseplate to snap
  bricks into place.
- Use the **rotate buttons** below the color cube to turn bricks before placing
  them, or click directly on top of existing bricks to stack higher.
