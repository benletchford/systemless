---
id: project-magellan-demo-202
kind: game
title: Project Magellan Demo 2.02
summary: >-
  1998 classic Macintosh fat-binary (PowerPC and 68K) horizontal scrolling
  space shooter demo by Chris Dillman (Plaid World) in the vein of R-Type and
  Raiden 2.
developer: Chris Dillman
publisher: Plaid World
year: 1998
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-21"
    tester: Catalogue maintainer
    systemless_version: b5b6d5f85
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged
      project-magellan-demo-202.hqx archive on PowerPC. Verifies clean startup
      to the Plaid World Software Start Window, clicking Play Game into the
      rendered title screen, clicking 1 Player into Stage 1 gameplay with
      scrolling starfield, wormhole launch, live top/bottom HUDs, enemy craft,
      and responsive arrow-key movement and Space plasma firing with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8573
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/project-magellan-demo-202.hqx
    expected_sha256: 35b2f9eec85c3a17f3370295569824931336828166cc8db4b2a5c61fb251c5f6
    expected_size: 5205423
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://mirrors.nic.funet.fi/pub/mac/info-mac/game/project-magellan-demo-202.hqx
    - https://github.com/benletchford/systemless/issues/8573
    license: Demo (Info-Mac distribution)
    rights_holder: Chris Dillman / Plaid World
    permission: >-
      Submitted directly by the author (zinger@cloudnet.com) to the Info-Mac
      Archive for public demo distribution.
    notes: >-
      Original BinHex archive project-magellan-demo-202.hqx (5,205,423 bytes,
      SHA-256 35b2f9eec85c3a17f3370295569824931336828166cc8db4b2a5c61fb251c5f6).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/project-magellan-demo-202/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8573
    license: Demo (Info-Mac distribution)
    rights_holder: Chris Dillman / Plaid World
    permission: >-
      Captured from the unchanged project-magellan-demo-202.hqx archive running
      in Systemless.
---

![Project Magellan Demo 2.02 gameplay](incoming/project-magellan-demo-202/gameplay.png)

**Project Magellan Demo 2.02** is a 1998 classic Macintosh horizontal scrolling
space shooter demo by Chris Dillman (Plaid World), built as a fat binary for
PowerPC and 68K Macs. Pursuing an alien battle cruiser through a wormhole into
another dimension, you pilot an assault fighter through waves of enemy craft
with upgradeable weapons and high-resolution rendered graphics.
