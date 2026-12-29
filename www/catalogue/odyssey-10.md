---
id: odyssey-10
kind: game
title: "Odyssey v1.0"
summary: >-
  Classic 68K Macintosh graphic-text adventure by Nick Aschbrenner (TrailBlaze
  Software), where Alaskan search-and-rescue specialist Bill Fey ventures down
  the Stampede Trail after receiving an urgent fax.
developer: "Nick Aschbrenner"
publisher: "TrailBlaze Software"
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
    systemless_version: a9fd7190b
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (odyssey.hqx, Odyssey v1.0) on Classic 68K at 640x480. Boots cleanly to
      the Trailhead scene, responds to typed movement commands (e), and
      transitions through Stampede Trail and Swampy Wood with zero
      budget-exhausted frames across 198 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9503
runtime:
  executable_path: "Odyssey/Odyssey™"
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/odyssey.hqx
    expected_sha256: 9f8ccbf8eaf4a6d0197d07e0cfa9f81276f16475618f96b158ce89416ad6591c
    expected_size: 131878
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/odyssey.hqx
    - https://github.com/benletchford/systemless/issues/9503
    license: Freeware / Shareware (submitted to Info-Mac)
    rights_holder: "Nick Aschbrenner"
    permission: >-
      Author-submitted release (From: laschbre@tcccom.net) distributed via the
      Info-Mac Archive (/info-mac/game/adv/odyssey.hqx).
    notes: >-
      Original BinHex archive odyssey.hqx (131,878 bytes, SHA-256
      9f8ccbf8eaf4a6d0197d07e0cfa9f81276f16475618f96b158ce89416ad6591c),
      containing the Classic 68K Odyssey™ application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/odyssey-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9503
    license: Freeware / Shareware (submitted to Info-Mac)
    rights_holder: "Nick Aschbrenner"
    permission: >-
      Fresh Systemless capture from the unchanged odyssey.hqx archive.
    notes: >-
      Content-only capture of Odyssey v1.0 at the Stampede Trail scene after
      moving east from Trailhead on Classic 68K.
---

![Odyssey v1.0 gameplay screenshot showing the Stampede Trail scene](incoming/odyssey-10/screenshot.png)

*Odyssey v1.0* is a 1998 classic Macintosh graphic-text adventure by Nick
Aschbrenner (TrailBlaze Software). Playing as Alaskan search-and-rescue
specialist Bill Fey, you receive an urgent fax while the rest of your team is
away near Anchorage and set out along the Stampede Trail into the wilderness.

## Controls

- Type directional and adventure commands (such as `east` or `e`, `west` or `w`,
  `southeast` or `se`) and press Return to explore each scene.
