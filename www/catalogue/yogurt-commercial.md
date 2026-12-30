---
id: yogurt-commercial
kind: game
title: "Yogurt Commercial"
summary: >-
  Classic 1998 Macintosh top-down comedy game by Ryan Foltz (Epic Banana)
  where you play Tom, an actor on the set of a Bob Yogurt commercial who can
  follow the script or find creative ways to ruin the shoot.
developer: "Ryan Foltz"
publisher: "Epic Banana"
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 5c3c58216
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (yogurt-commercial.hqx) on Classic 68K. Boots cleanly into the commercial
      set window, renders the announcer, director, cameraman, yogurt table, and
      Tom, advances the announcer's script, and responds to arrow-key movement
      across the set with zero budget-exhausted frames across 305 frontend
      ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9579
runtime:
  executable_path: "Yogurt Commercial ƒ/Yogurt Commercial"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/yogurt-commercial.hqx
    expected_sha256: cb5f6f9500cf9a2744f3df70470fff7f7c1b4ed9758beebffc38b780f8e5cfeb
    expected_size: 191690
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/yogurt-commercial.hqx
    - https://github.com/benletchford/systemless/issues/9579
    license: Freeware (submitted to Info-Mac by author)
    rights_holder: "Ryan Foltz"
    permission: >-
      Freeware release submitted directly by author Ryan Foltz
      (foltz@mix-net.net) to the Info-Mac Archive
      (/info-mac/game/yogurt-commercial.hqx).
    notes: >-
      Original BinHex archive yogurt-commercial.hqx (191,690 bytes, SHA-256
      cb5f6f9500cf9a2744f3df70470fff7f7c1b4ed9758beebffc38b780f8e5cfeb),
      containing the 68K Yogurt Commercial application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/yogurt-commercial/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9579
    license: Freeware (submitted to Info-Mac by author)
    rights_holder: "Ryan Foltz"
    permission: >-
      Fresh Systemless capture from the unchanged yogurt-commercial.hqx archive.
    notes: >-
      Content-only 256x224 capture of Yogurt Commercial on Classic 68K showing
      Tom walking across the commercial set next to the announcer and yogurt
      table.
---

![Yogurt Commercial gameplay screenshot showing Tom on the Bob Yogurt commercial set](incoming/yogurt-commercial/screenshot.png)

*Yogurt Commercial* (1998) is a classic 68K Macintosh top-down comedy game by
Ryan Foltz (Epic Banana) and the predecessor to *A Day at Work*. Playing as Tom,
you step onto the set of a Bob Yogurt commercial where you can play along with
the announcer or find ways to disrupt the shoot.

## Controls

- Use the **arrow keys** to walk Tom around the commercial set.
- Click the **I** and **II** buttons to interact with the scene.
