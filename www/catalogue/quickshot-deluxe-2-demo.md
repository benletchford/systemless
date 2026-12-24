---
id: quickshot-deluxe-2-demo
kind: game
title: QuickShot Deluxe 2.03 Demo
summary: >-
  Classic 1999 PowerPC Macintosh light-gun style firearms training and arcade
  shooter by Jim Plamondon, featuring digitized-video targets, threat
  assessment between armed assailants and innocent bystanders, breakable
  scenery, and shot replays.
developer: Jim Plamondon
publisher: Jim Plamondon
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 80cb20960
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged quickshot-dx-203.hqx
      archive on PowerPC. Launches cleanly to the intro and QuickShot Deluxe
      2.0 title screen, starts a Standard game via the Game menu, advances
      past the level briefing via Continue into the driveway stage, renders
      digitized-video targets (both innocent bystanders and armed assailants),
      and registers mouse-aimed shots (leaving bullet holes and decrementing
      the ammo counter) across 595 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8933
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/quickshot-dx-203.hqx
    expected_sha256: f208cb08d0c246d9619ccd3ff761917051ead4bb30f45b0980fd00a7ff0d56d9
    expected_size: 7314876
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/quickshot-dx-203.hqx
    - https://github.com/benletchford/systemless/issues/8933
    license: Shareware demo (author-submitted to Info-Mac)
    rights_holder: Jim Plamondon
    permission: >-
      Author-submitted shareware demo uploaded directly to the Info-Mac
      archive by Jim Plamondon (QSDX@aol.com) for public distribution.
    notes: >-
      Original BinHex archive quickshot-dx-203.hqx (7,314,876 bytes, SHA-256
      f208cb08d0c246d9619ccd3ff761917051ead4bb30f45b0980fd00a7ff0d56d9),
      containing the QuickShot Deluxe 2.03 Demo PowerPC application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/quickshot-deluxe-2-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8933
    license: Shareware demo (author-submitted to Info-Mac)
    rights_holder: Jim Plamondon
    permission: >-
      Captured from the unchanged quickshot-dx-203.hqx archive running in
      Systemless.
---

![QuickShot Deluxe 2.03 Demo gameplay](incoming/quickshot-deluxe-2-demo/screenshot.png)

**QuickShot Deluxe 2.03 Demo** is a 1999 PowerPC Macintosh police-style
firearms training and arcade shooter by Jim Plamondon. Digitized-video targets
pop out from behind cover—requiring quick reflexes and threat assessment to
neutralize armed assailants while sparing innocent bystanders—complete with
destructible scenery, varied impact sounds, and post-level shot replays.
