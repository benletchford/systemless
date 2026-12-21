---
id: giza-217
kind: game
title: Giza 2.1.7
summary: >-
  2000 classic Macintosh first-person 3D texture-mapped adventure game by Bob
  Mancarella (Squeegee Software), exploring 25 levels of ancient Egyptian
  pyramids filled with puzzles, gold, and traps.
developer: Bob Mancarella
publisher: Squeegee Software
year: 2000
architectures:
- ppc
default_architecture: ppc
category: FPS
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: d5a8dd522
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged giza-217.hqx archive on
      PowerPC. Verifies clean startup through the 8-bit colour prompt, welcome
      dialog, and order form to the pyramid main menu, clicking Begin New Game,
      dismissing the in-game Newton PDA help screen, entering Level 1's 3D
      texture-mapped pyramid corridor with live Level/Score/Health HUD, and
      smooth forward and turning movement (Up and Left Arrows) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8615
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/giza-217.hqx
    expected_sha256: 3a73370e892cd3455016acae91493189347257184fd0c0503cf16d98e22dcce4
    expected_size: 2061356
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/giza-217.hqx
    - https://github.com/benletchford/systemless/issues/8615
    license: Shareware (Info-Mac distribution)
    rights_holder: Bob Mancarella / Squeegee Software
    permission: >-
      Submitted directly by the author (mancarella@caesarsoftware.com) to the
      Info-Mac Archive for public shareware distribution.
    notes: >-
      Original BinHex archive giza-217.hqx (2,061,356 bytes, SHA-256
      3a73370e892cd3455016acae91493189347257184fd0c0503cf16d98e22dcce4).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/giza-217/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8615
    license: Shareware (Info-Mac distribution)
    rights_holder: Bob Mancarella / Squeegee Software
    permission: >-
      Captured from the unchanged giza-217.hqx archive running in Systemless.
---

![Giza 2.1.7 gameplay](incoming/giza-217/gameplay.png)

**Giza 2.1.7** is a Macintosh-exclusive first-person 3D texture-mapped
adventure game by Bob Mancarella (Squeegee Software). Playing as a scientist
racing to save the Great Pyramids of Egypt from destruction, you explore 25
levels of hieroglyph-lined corridors, secret passageways, transporters, and
puzzle pieces using an in-game Apple Newton PDA.
