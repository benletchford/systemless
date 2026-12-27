---
id: macski
kind: game
title: MacSki 1.7.2
summary: >-
  Carve downhill through trees, moguls, snowmen and timed bonus gates in Storm
  Impact's classic Macintosh skiing arcade game.
developer: David A. Cook and Thomas J. Zehner
publisher: Storm Impact, Inc.
year: 1990
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Arcade
compatibility:
  status: playable
  verified:
  - date: "2026-12-11"
    tester: Catalogue maintainer
    systemless_version: 35f4aa63a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged creator-hosted MacSki 1.7.2
      ZipIt shareware archive. Displays the Storm Impact splash screen and loads the
      Algorithmia course behind the Distribution notice. Dismissing the Distribution notice
      opens Brew's Ski Lodge; clicking on the snow enters the slope, clicking pushes
      poles to start, and mouse movement steers the skier downhill past scrolling
      obstacles with a running timer and zero budget-exhausted frames across 935 frontend
      ticks. Browser qualification, course completion, additional courses and audio
      fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7281
artifacts:
- id: archive
  role: archive
  format: zip
  source:
    type: sha256
    sha256: 9c4598565ce07414f4c78b37354426ffbe6ced9df8aa23c317d920ffd5884e1e
    size_bytes: 909073
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.robotroom.com/StormImpact.html
    - https://www.robotroom.com/StormImpact/MacSki_v172.zip
    - https://github.com/benletchford/systemless/issues/7281
    license: Storm Impact MacSki shareware Distribution notice
    rights_holder: Storm Impact, Inc. / David Cook
    permission: >-
      The creator directly hosts this 1.7.2 shareware ZIP. The game's Distribution
      notice invites free copies and says that copies must be unaltered and complete,
      including the courses, sound, and color files, and that copies or distribution must
      not be charged for. This is the exact unregistered creator-hosted package, with
      no registration code or edits.
    notes: >-
      Complete original MacSki 1.7.2 ZipIt archive (909,073 bytes, SHA-256
      9c4598565ce07414f4c78b37354426ffbe6ced9df8aa23c317d920ffd5884e1e), served without
      alteration. Retains the application, courses, sounds, color art and original shareware
      Distribution notice.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c5efd5b64ef7c91844e27757bd1903ac6f131329ba3006d6c8aa4b14ff2d26db
    size_bytes: 1541
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7281
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Cropped the 800-by-600 deterministic native 68K guest framebuffer to the
      512-by-304 Algorithmia slope content surface during an active downhill run, excluding
      the Mac desktop, menu bar and window chrome without altering game pixels.
references:
- https://www.robotroom.com/StormImpact.html
- https://github.com/benletchford/systemless/issues/7281
---

![MacSki gameplay](https://assets.systemless.org/catalogue/media/sha256/c5/c5efd5b64ef7c91844e27757bd1903ac6f131329ba3006d6c8aa4b14ff2d26db.png)

Hit the slopes in **MacSki**, Storm Impact's classic Macintosh downhill skiing
arcade game by **David A. Cook** and **Thomas J. Zehner**. Race the clock down
dozens of quirky courses—from Algorithmia and Easy Slalom to Terror On DogCow
Hill—dodging trees, snowmen, penguins and moguls while grabbing time bonuses.

Dismiss the startup **Distribution** notice, click on the snow outside **Brew's
Ski Lodge** to head onto the course, then click to push off with your poles and
steer downhill with the mouse.

This entry uses the complete, unregistered **MacSki 1.7.2** shareware package
hosted by its creator, including the original courses, sounds and color artwork.
Bounded native 68K testing covers startup, lodge entry, pushing off and downhill
steering on Algorithmia. Browser launch remains disabled pending browser
qualification.
