---
id: a-day-at-work
kind: game
title: "A Day at Work"
summary: >-
  Classic 1999 Macintosh top-down comedy adventure by Ryan Foltz (Epic Banana)
  starring Tom from Yogurt Commercial, where you leave home, head into town,
  and decide whether to put in an honest day at the office or cause chaos.
developer: "Ryan Foltz"
publisher: "Epic Banana"
year: 1999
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
    systemless_version: a9130412b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (a-day-at-work.hqx) on Classic 68K. Boots cleanly to the title screen,
      starts into Tom's house on clicking Start, responds to arrow-key movement
      across the room and out the front door into the neighborhood street scene,
      and walks smoothly along the road with zero budget-exhausted frames across
      285 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9560
runtime:
  executable_path: "A Day at Work/Day at Work"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/a-day-at-work.hqx
    expected_sha256: f3b05b418d1ff65719410a74684152bf10f2e5a2eb3d6cdc5b8a11db965d94b2
    expected_size: 341664
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/a-day-at-work.hqx
    - https://github.com/benletchford/systemless/issues/9560
    license: Freeware (submitted to Info-Mac by author)
    rights_holder: "Ryan Foltz"
    permission: >-
      Freeware release submitted directly by author Ryan Foltz
      (foltz@mix-net.net) to the Info-Mac Archive
      (/info-mac/game/a-day-at-work.hqx).
    notes: >-
      Original BinHex archive a-day-at-work.hqx (341,664 bytes, SHA-256
      f3b05b418d1ff65719410a74684152bf10f2e5a2eb3d6cdc5b8a11db965d94b2),
      containing the 68K Day at Work application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/a-day-at-work/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9560
    license: Freeware (submitted to Info-Mac by author)
    rights_holder: "Ryan Foltz"
    permission: >-
      Fresh Systemless capture from the unchanged a-day-at-work.hqx archive.
    notes: >-
      Content-only capture of A Day at Work on Classic 68K showing Tom walking
      down the neighborhood road outside his house.
---

![A Day at Work gameplay screenshot showing Tom walking down the road outside his house](incoming/a-day-at-work/screenshot.png)

*A Day at Work* (1999) is a classic 68K Macintosh top-down comedy adventure by
Ryan Foltz (Epic Banana). Playing as Tom (from *Yogurt Commercial*), you wake up
at home, head out to your car, and choose between commuting to work to type and
photocopy documents—or going completely off-script around town.

## Controls

- Click **Start** on the title screen to begin inside Tom's house.
- Use the **arrow keys** to walk around, exit through doors, and explore the
  neighborhood.
