---
id: ocean-bound-11
kind: game
title: "Ocean Bound 1.1"
summary: >-
  Classic Macintosh 68K 256-color island survival and colony-building strategy
  game by Richard White, published by Spiderweb Software. Guide your shipwrecked
  crew across 60 islands (first 8 playable in shareware) by gathering resources,
  building shelters, and constructing a ship to escape.
developer: Richard White
publisher: Spiderweb Software
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
runtime:
  executable_path: "Ocean Bound v1.1 ƒ/Ocean Bound v1.1"
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: c68cc8369
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged ocean-bound-11.hqx archive
      on Classic 68K (Ocean Bound v1.1 ƒ/Ocean Bound v1.1). Boots cleanly
      through the Spiderweb Software splash, title art, and Shareware Notice to
      the main menu, starts Island 1, dismisses the Instant Help and Getting
      Started dialogs, selects the house tool, and places two houses on the
      island (decrementing wood from 150 to 140) across 1,794 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9003
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ocean-bound-11.hqx
    expected_sha256: 8ce3479f60e9499401b54572df1c33c846da9f6406e4bdc58962a968e06672c6
    expected_size: 1543463
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/ocean-bound-11.hqx
    - https://github.com/benletchford/systemless/issues/9003
    license: Shareware (Spiderweb Software / Info-Mac)
    rights_holder: Richard White / Spiderweb Software
    permission: >-
      Freely redistributable shareware release (first 8 of 60 islands playable
      unregistered) published by Spiderweb Software and distributed via the
      Info-Mac archive.
    notes: >-
      Original BinHex-encoded archive ocean-bound-11.hqx (1,543,463 bytes,
      SHA-256 8ce3479f60e9499401b54572df1c33c846da9f6406e4bdc58962a968e06672c6),
      containing Ocean Bound v1.1 ƒ/Ocean Bound v1.1.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ocean-bound-11/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9003
    license: Shareware (Spiderweb Software / Info-Mac)
    rights_holder: Richard White / Spiderweb Software
    permission: >-
      Captured from the unchanged ocean-bound-11.hqx archive running in
      Systemless.
---

![Ocean Bound 1.1 gameplay](incoming/ocean-bound-11/screenshot.png)

**Ocean Bound 1.1** is a classic 68K Macintosh 256-color island survival and
colony-building strategy game by Richard White, published by Spiderweb Software.
Lead your shipwrecked crew to gather wood and food, construct shelters and
defenses, and build a new vessel to escape across 60 islands (with the first 8
islands playable in the shareware release).
