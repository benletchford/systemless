---
id: sword-dream-ii-3d-demo
kind: game
title: "Sword Dream II 3D Demo 1.52d"
summary: >-
  Classic 68K Macintosh first-person 3D RPG engine demo by Luca Accomazzi and
  Alex G. Raccuglia, featuring texture-mapped stone corridors, animated torches,
  and real-time exploration.
developer: Luca Accomazzi and Alex G. Raccuglia
publisher: Luca Accomazzi
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 34b95a901
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged sword-dream-ii-3d-demo.hqx
      BinHex archive on Classic 68K. Verified startup into the Dream II Engine
      3D Demo 1.52d control selection dialog, selecting Keypad, entering the
      320-by-200 texture-mapped 3D viewport, and moving and turning through the
      stone-walled environment with animated torches across 255 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9837
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/sword-dream-ii-3d-demo.hqx
    expected_sha256: 471ebe573336efa481b754cd27940022196a7183a4c363335a1cee8261b77c6d
    expected_size: 453769
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/sword-dream-ii-3d-demo.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/00adv-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9837
    license: Freeware demo
    rights_holder: Luca Accomazzi and Alex G. Raccuglia
    permission: >-
      Freely redistributable demo submitted directly by Luca Accomazzi to the
      public Info-Mac Macintosh games archive with explicit permission: "The
      demo can (and should) be redistributed. Feel free to do so."
    notes: >-
      Original BinHex archive sword-dream-ii-3d-demo.hqx (453,769 bytes, SHA-256
      471ebe573336efa481b754cd27940022196a7183a4c363335a1cee8261b77c6d)
      containing the Dream II Engine 3D Demo 1.52d application for 68K
      Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/sword-dream-ii-3d-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9837
    license: Freeware demo
    rights_holder: Luca Accomazzi and Alex G. Raccuglia
    permission: >-
      Captured from the unchanged sword-dream-ii-3d-demo.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      320-by-200 content-only screenshot of Sword Dream II 3D Demo 1.52d running
      on Classic 68K, showing the texture-mapped stone walls, flickering torches,
      grass terrain, and night sky.
---

![Sword Dream II 3D Demo 1.52d gameplay screenshot showing texture-mapped stone walls and flickering torches](incoming/sword-dream-ii-3d-demo/screenshot.png)

*Sword Dream II 3D Demo 1.52d* is a 1996 Classic 68K Macintosh first-person 3D
engine demonstration created by Luca Accomazzi and graphics programmer Alex G.
Raccuglia for *Sword Dream II*. It lets players explore a real-time
texture-mapped 3D outdoor and dungeon environment with stone walls, flickering
torches, and configurable detail, lighting, and movement controls via the
numeric keypad or main keyboard digits.
