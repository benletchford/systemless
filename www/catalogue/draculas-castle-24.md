---
id: draculas-castle-24
kind: game
title: "Dracula's Castle v2.4"
summary: >-
  Classic 68K Macintosh text adventure game by Al Staffieri Jr. set on Devil's
  Island, where you explore the island, gather items, defeat the vampire, and
  escape with the hidden treasure.
developer: "Al Staffieri Jr."
publisher: "Al Staffieri Jr."
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: f7e57d8fe
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (draculas-castle-24.hqx, Dracula's Castle v2.4) on Classic 68K at
      800x600. Boots cleanly to the Dracula's Castle title screen, displays
      New Game / Saved Game / Quit buttons, starts a new game through the
      Devil's Island introduction to BEACH, and processes typed commands
      (moving north to THIN FOREST) with zero budget-exhausted frames across
      404 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9494
runtime:
  executable_path: "Dracula's Castle v2.4/Dracula's Castle 2.4"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/draculas-castle-24.hqx
    expected_sha256: e51e4189a3fd6364bcae936d4bf5653ac1a252684cf557102cdd873be78e0f99
    expected_size: 100788
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/draculas-castle-24.hqx
    - https://github.com/benletchford/systemless/issues/9494
    license: Shareware (submitted to Info-Mac)
    rights_holder: "Al Staffieri Jr."
    permission: >-
      Author-submitted shareware (From: AlStaff@aol.com) distributed via the
      Info-Mac Archive (/info-mac/game/adv/draculas-castle-24.hqx).
    notes: >-
      Original BinHex archive draculas-castle-24.hqx (100,788 bytes, SHA-256
      e51e4189a3fd6364bcae936d4bf5653ac1a252684cf557102cdd873be78e0f99),
      containing the Classic 68K Dracula's Castle 2.4 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/draculas-castle-24/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9494
    license: Shareware (submitted to Info-Mac)
    rights_holder: "Al Staffieri Jr."
    permission: >-
      Fresh Systemless capture from the unchanged draculas-castle-24.hqx
      archive.
    notes: >-
      484x288 content-only 68K capture showing BEACH, the typed north command,
      and THIN FOREST in Dracula's Castle v2.4.
---

![Dracula's Castle v2.4 gameplay](incoming/draculas-castle-24/screenshot.png)

**Dracula's Castle v2.4** is a classic 68K Macintosh text adventure game by Al
Staffieri Jr.

Sail to Devil's Island, type commands to explore the beaches, forests, and
castle, gather useful items, defeat the evil vampire, and escape the island
with the hidden treasure.
