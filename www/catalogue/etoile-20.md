---
id: etoile-20
kind: game
title: Etoile 2.0
summary: >-
  Color Classic Macintosh Chinese Checkers game by Michiko Osakabe featuring
  single-player matches against two computer opponents, bilingual English and French
  interface, Meteor mode, and saved-game support.
developer: Michiko Osakabe
publisher: Michiko Osakabe
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 2ece86833
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Etoile 2.0 BinHex archive on
      Classic 68K at 800x600. Launches cleanly through the 3D splash screen into the
      player setup dialog, opens the 630x430 Chinese Checkers board on Go!, accepts green
      piece selection and movement into the center hexagon, and runs Computer 1 (pink)
      and Computer 2 (yellow) AI turns across 710 frontend ticks (1,310 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7868
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: d361fe1130eee719c535077ca64e12a20af1cd5671b77e67d94bc49a8219a8a2
    size_bytes: 317907
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/etoile-20.hqx
    - https://github.com/benletchford/systemless/issues/7868
    license: Freeware
    rights_holder: Michiko Osakabe
    permission: >-
      Author-authorized Info-Mac freeware upload (12 Aug 1994) submitted at the
      request of author Michiko Osakabe.
    notes: >-
      Original BinHex-encoded StuffIt archive of Etoile 2.0 by Michiko Osakabe
      (317,907 bytes, SHA-256
      d361fe1130eee719c535077ca64e12a20af1cd5671b77e67d94bc49a8219a8a2).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 49ec4d380ea04caade98ad4ae9213abc18010bbb4b389a2858d05d248c6601f7
    size_bytes: 12169
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7868
    rights_holder: Michiko Osakabe
    permission: >-
      Fresh Systemless capture from the freely redistributable Info-Mac Etoile 2.0
      distribution.
    notes: >-
      630-by-430 content-only Classic 68K gameplay capture showing an active
      three-player Chinese Checkers board in Etoile 2.0 after the player's opening move and AI
      turns, with no Classic Mac menu bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/etoile-20.hqx
- https://github.com/benletchford/systemless/issues/7868
---

Etoile 2.0 (*le jeu de diamant*) is a color Classic Macintosh Chinese Checkers
game by Michiko Osakabe. Choose your piece color (Green, Pink, or Yellow) and
English or French interface, then race your marbles across the six-pointed star
board against two computer opponents with optional Meteor mode and saved-game
support.

![Etoile 2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/49/49ec4d380ea04caade98ad4ae9213abc18010bbb4b389a2858d05d248c6601f7.png)
