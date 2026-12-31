---
id: pedestrian-devastation
kind: game
title: "Pedestrian Devastation"
summary: >-
  Classic 1999 Macintosh 68K side-scrolling action game by Gib and Ry Foltz
  (Epic Banana) where Agent Paroxysm uses over 12 nonlethal weapons to stop
  riots and protests across 5 regular levels and multiple bonus stages.
developer: "Gib and Ry Foltz (Epic Banana)"
publisher: "Epic Banana"
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-31"
    tester: Catalogue maintainer
    systemless_version: 4d89ed7e5
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (pedestrian-devastation.hqx) on Classic 68K. Boots cleanly to the
      level-select screen, enters Floyd's Quick-E Mart on click, animates
      protestors, and responds to keyboard movement (Right Arrow) and action
      input (Space) with zero budget-exhausted frames across 252 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9626
runtime:
  executable_path: "Pedestrian Devastation/Pedestrian Devastation"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/pedestrian-devastation.hqx
    expected_sha256: 277722be367ac83904cfdb36191be335e0b69b73a419015f548ba13a1240789a
    expected_size: 670466
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/pedestrian-devastation.hqx
    - https://github.com/benletchford/systemless/issues/9626
    license: Freeware (submitted to Info-Mac by authors)
    rights_holder: "Gib and Ry Foltz (Epic Banana)"
    permission: >-
      Original Info-Mac archive submission by authors Gib and Ry Foltz
      (foltz@mix-net.net) for free public distribution.
    notes: >-
      Original BinHex archive pedestrian-devastation.hqx (670,466 bytes,
      SHA-256 277722be367ac83904cfdb36191be335e0b69b73a419015f548ba13a1240789a),
      containing the Classic 68K Pedestrian Devastation application and game
      data files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/pedestrian-devastation/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9626
    license: Freeware (submitted to Info-Mac by authors)
    rights_holder: "Gib and Ry Foltz (Epic Banana)"
    permission: >-
      Fresh Systemless capture from the unchanged pedestrian-devastation.hqx
      archive.
    notes: >-
      Content-only 500x360 capture of Pedestrian Devastation running on Classic
      68K in Level 1 (Floyd's Quick-E Mart) after moving Agent Paroxysm across
      the street.
---

![Pedestrian Devastation gameplay screenshot showing Agent Paroxysm and protestors in front of Floyd's Quick-E Mart](incoming/pedestrian-devastation/screenshot.png)

*Pedestrian Devastation* (1999) is a Classic Macintosh 68K side-scrolling
action game by Gib and Ry Foltz (Epic Banana). Take on the role of Agent
Paroxysm, a protestor enforcement officer equipped with more than 12 nonlethal
weapons to stop riots, protests, and the occasional rabid man across 5 regular
levels and multiple bonus levels.

## Controls

- **Select Level**: Click a destination icon on the title screen (such as
  *Floyd's Quick-E Mart*).
- **Move & Action**: Use the arrow keys to move Agent Paroxysm and Space to
  use your equipped nonlethal weapon; use the **Game**, **Options**, and
  **Help** menus for level and control options.
