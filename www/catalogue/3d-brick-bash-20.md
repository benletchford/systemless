---
id: 3d-brick-bash-20
kind: game
title: 3D Brick Bash! 2.0
summary: >-
  Classic Macintosh 3D breakout arcade game by Matt Diamond where you steer a
  floor paddle in perspective to bounce a ball into overhead layers of bricks.
developer: Matt Diamond
publisher: Matt Diamond
year: 2001
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-16"
    tester: Catalogue maintainer
    systemless_version: 838b2f05e
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged 3D Brick Bash! 2.0 BinHex
      archive on PowerPC at 800x600. Accepts the 256-color monitor switch prompt,
      starts a new game via File -> New Game (#Balls: 3), positions the 3D floor
      paddle under the ball via mouse input, bounces the ball into the overhead
      brick ceiling, breaks a brick, and increases Score from 0 to 20 across 732
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7806
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/3d-brick-bash-20-ppc.hqx
    expected_sha256: fe3f0283235ee9549e2a4d87378f5c3f43b81a26a1bd27d3b181ddd46980f56c
    expected_size: 254920
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/3d-brick-bash-20-ppc.hqx
    - https://github.com/benletchford/systemless/issues/7806
    license: Freeware
    rights_holder: Matt Diamond
    permission: >-
      Author-submitted Info-Mac distribution by Matt Diamond (mtdiamond@home.com,
      April 2001), explicitly released as freeware and marked OK to redistribute,
      including Info-Mac CD archives.
    notes: >-
      Original BinHex-encoded StuffIt archive containing 3d Brick Bash! 2 for
      PowerPC (254,920 bytes, SHA-256
      fe3f0283235ee9549e2a4d87378f5c3f43b81a26a1bd27d3b181ddd46980f56c).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/3d-brick-bash-20/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7806
    rights_holder: Matt Diamond
    permission: >-
      Fresh Systemless capture from the freely redistributable 3D Brick Bash! 2.0
      Macintosh Info-Mac distribution.
    notes: >-
      640-by-460 content-only PowerPC gameplay capture showing the 3D brick court
      with a broken overhead brick, the ball in mid-air above its floor shadow,
      the floor paddle, Score 20, and 3 balls remaining, with no Classic Mac menu
      bar or window chrome.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/3d-brick-bash-20-ppc.hqx
- https://github.com/benletchford/systemless/issues/7806
---

3D Brick Bash! 2.0 is a PowerPC-native 3D take on Breakout by Matt Diamond. Move
the floor paddle with the mouse in depth and across the room, track the ball's
shadow on the floor, and bounce shots upward to smash through the overhead brick
layers.

![3D Brick Bash! 2.0 gameplay](incoming/3d-brick-bash-20/gameplay.png)
