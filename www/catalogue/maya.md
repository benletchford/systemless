---
id: maya
kind: game
title: Maya
summary: >-
  Classic Macintosh 68K graphic adventure by Brian Jones (Brian Jones
  Productions) in which an archaeologist explores a sealed Mayan tomb in search
  of the Scepter of Quetesoma.
developer: Brian Jones
publisher: Brian Jones Productions
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: a23aa32b9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged maya.hqx archive on
      Classic 68K. Verified booting through the Brian Jones Productions splash
      to the Maya title screen, clicking Begin Game to reach the tomb exterior
      with the carved Mayan face, and clicking the green jewel to trigger the
      Thunder and Footstep sound effects and enter the tomb with interactive
      navigation buttons across 462 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9760
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/maya.hqx
    expected_sha256: c3fbbb1396891cce447ecd052e9e4747688d65eb38ddd822ccb9ff51d0ae344f
    expected_size: 2232246
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/maya.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/00adv-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9760
    license: Freeware
    rights_holder: Brian Jones
    permission: >-
      Freeware adventure submitted directly by author Brian Jones (Brian Jones
      Productions) to the Info-Mac archive for public distribution.
    notes: >-
      Original BinHex archive maya.hqx (2,232,246 bytes, SHA-256
      c3fbbb1396891cce447ecd052e9e4747688d65eb38ddd822ccb9ff51d0ae344f)
      containing the Classic 68K Macintosh application Maya.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/maya/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9760
    license: Freeware
    rights_holder: Brian Jones
    permission: >-
      Captured from the unchanged maya.hqx archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 506x339 screenshot of Maya running on Classic 68K inside the
      sealed Mayan tomb with interactive navigation buttons, fuel gauge, and
      move counter.
---

![Maya gameplay screenshot inside the sealed Mayan tomb](incoming/maya/screenshot.png)

*Maya* is a classic 1998 Macintosh 68K graphic adventure by Brian Jones (Brian
Jones Productions), created with Al Staffieri's GameMaker. Playing as an
archaeologist searching for the Scepter of Quetesoma, unlock the sealed
entrance to a Mayan tomb and navigate its corridors while managing your fuel
supply to find the scepter and escape alive.
