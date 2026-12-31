---
id: sword-dream-171
kind: game
title: "Sword Dream 1.7.1"
summary: >-
  Classic Macintosh 2D top-down fantasy role-playing adventure system by Luca
  Accomazzi featuring a narrative transcript, location descriptions, directional
  party exploration, and an included introductory scenario.
developer: Luca Accomazzi
publisher: Luca Accomazzi
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
category: Role-Playing
launch_enabled: true
runtime:
  executable_path: "Sword Dream 1.7.1 Folder/Sword Dream (FAT)"
  screen_size:
  - 800
  - 600
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 8d60d4516
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged sword-dream-171.hqx
      archive on PowerPC at 800x600 8-bit color. Boots cleanly to the
      illustrated splash screen, dismisses it on click, opens the bundled
      tutorial scenario (Open me) via Standard File, renders the Transcript,
      Description, and Sword Dream introduction map windows, and responds to
      repeated Up Arrow movement inputs across 520 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9630
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 8d60d4516
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sword-dream-171.hqx
      archive on Classic 68K at 800x600 8-bit color. Completes the same splash
      dismissal, Standard File scenario load, and directional movement sequence
      across 500 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9630
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/sword-dream-171.hqx
    expected_sha256: 885c0925957a9e961df65c329617f0f40697a43850289c41101e2a44598f07e2
    expected_size: 980277
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/sword-dream-171.hqx
    - https://github.com/benletchford/systemless/issues/9630
    license: Shareware (Info-Mac)
    rights_holder: Luca Accomazzi
    permission: >-
      Author-submitted shareware release to the Info-Mac Archive by Luca
      Accomazzi, freely redistributable as the intact unregistered shareware
      package.
    notes: >-
      Original BinHex-encoded archive sword-dream-171.hqx (980,277 bytes,
      SHA-256 885c0925957a9e961df65c329617f0f40697a43850289c41101e2a44598f07e2)
      containing the fat PowerPC/68K Macintosh application Sword Dream 1.7.1
      and its bundled introductory scenario.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sword-dream-171/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9630
    license: Shareware (Info-Mac)
    rights_holder: Luca Accomazzi
    permission: >-
      Captured from the unchanged sword-dream-171.hqx archive running in
      Systemless on PowerPC.
    notes: >-
      Content-only 800x580 screenshot of Sword Dream 1.7.1 running on PowerPC
      showing the Transcript, Description, and Sword Dream introduction map
      windows during exploration of the bundled introductory scenario.
---

![Sword Dream 1.7.1 gameplay screenshot showing the Transcript, Description, and map windows during exploration](incoming/sword-dream-171/screenshot.png)

*Sword Dream 1.7.1* is a classic Macintosh 2D fantasy role-playing adventure
system created by **Luca Accomazzi**.

Click past the opening splash screen and open the bundled introductory scenario
(**Open me**). Move your party of adventurers with the **arrow keys** or
**numeric keypad** (including diagonals) while following the narrative
transcript and location descriptions.
