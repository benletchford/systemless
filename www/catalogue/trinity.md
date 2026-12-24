---
id: trinity
kind: game
title: Trinity 1.1
summary: >-
  Classic 1999 PowerPC Macintosh triangular tile-matching board game by Divinity
  Software where up to four human or computer players match numbered triangle
  edges and score bonus plays.
developer: Divinity Software
publisher: Divinity Software
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Strategy
launch_enabled: true
runtime:
  executable_path: Trinity PPC 1.1/Trinity 1.1
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: aa7568e1a
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged trinity-11-ppc.hqx archive
      on PowerPC (Trinity PPC 1.1/Trinity 1.1). Boots cleanly through the
      Divinity Software splash screen, dismisses the shareware dialog via Not
      Yet, starts Round 1 from New Game against three AI opponents, and responds
      to tile selection, tile rotation, and DRAW across 975 frontend ticks with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8946
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/trinity-11-ppc.hqx
    expected_sha256: 4a7bedd70f961e58da309e99e7e609986754f9fff108ce1958b84dac5acafbca
    expected_size: 1200690
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/trinity-11-ppc.hqx
    - https://github.com/benletchford/systemless/issues/8946
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Divinity Software
    permission: >-
      Author-submitted shareware uploaded directly to the Info-Mac archive by
      Divinity Software (support@divinitysw.com) for a 30-day trial period.
    notes: >-
      Original BinHex-encoded StuffIt archive trinity-11-ppc.hqx (1,200,690
      bytes, SHA-256
      4a7bedd70f961e58da309e99e7e609986754f9fff108ce1958b84dac5acafbca),
      containing the PowerPC Trinity 1.1 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/trinity/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8946
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: Divinity Software
    permission: >-
      Captured from the unchanged trinity-11-ppc.hqx archive running in
      Systemless.
---

![Trinity 1.1 gameplay](incoming/trinity/screenshot.png)

**Trinity 1.1** is a 1999 PowerPC Macintosh triangular tile-matching board game
by Divinity Software. Match the numbers on the sides of triangular playing
pieces in your hand against tiles on the board, rotate pieces with the toolbar
buttons, and complete special plays such as the Hexagon, Slide, or Span against
up to three human or computer opponents.
