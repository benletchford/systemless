---
id: tomb-of-the-taskmaker
kind: game
title: The Tomb of the TaskMaker
summary: >-
  Explore dungeons, cast Interventions and uncover a conspiracy in Storm Impact's
  classic Macintosh fantasy RPG sequel to TaskMaker.
developer: David Cook and Tom Zehner
publisher: Storm Impact, Inc.
year: 1997
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Role-Playing
compatibility:
  status: playable
  verified:
  - date: "2026-12-11"
    tester: Catalogue maintainer
    systemless_version: 17f64cb94
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged creator-hosted Tomb of
      TaskMaker 1.0 ZipIt shareware archive. Displays the Storm Impact splash screen,
      iris-wipes to the Distribution notice, and opens the New/Open and Create Character
      dialogs. Creating a character saves the player file and enters the Tutorial map;
      pressing Down arrow four times walks the player south and scrolls the map to the Magic
      Mouth and corridor beyond with zero budget-exhausted frames across 1,050 frontend
      ticks (1,300 guest ticks). Browser qualification, full quest completion, audio
      fidelity and PowerPC slice startup remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7283
artifacts:
- id: archive
  role: archive
  format: zip
  source:
    type: sha256
    sha256: 73aff3dc6a1f18a3f8afff595ca865ea5e061b8bf3c0a05622c9e9db9ed20a7a
    size_bytes: 1464300
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.robotroom.com/StormImpact.html
    - https://www.robotroom.com/StormImpact/Tomb_of_TaskMaker_v100.zip
    - https://github.com/benletchford/systemless/issues/7283
    license: Storm Impact The Tomb of the TaskMaker shareware Distribution notice
    rights_holder: Storm Impact, Inc. / David Cook
    permission: >-
      The creator directly hosts this 1.0 shareware ZIP. The game's Distribution
      notice invites free copies and states that copies must be unaltered and complete,
      including the sound and color files with the application, and that copies or
      distribution must not be charged for. This is the exact unregistered creator-hosted
      package, with no registration code or edits.
    notes: >-
      Complete original Tomb of TaskMaker 1.0 ZipIt archive (1,464,300 bytes, SHA-256
      73aff3dc6a1f18a3f8afff595ca865ea5e061b8bf3c0a05622c9e9db9ed20a7a), served
      without alteration. Retains the application, color art, sounds and original shareware
      Distribution notice.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: fea4c40787beafd65475313040466fb35a4a0b8f6fd2caf6f0ee2dd379436d8e
    size_bytes: 22238
  provenance:
    redistribution: permitted
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7283
    permission: >-
      Original gameplay screenshot captured for this catalogue at the maintainer's
      request.
    notes: >-
      Cropped the 800-by-600 deterministic native 68K guest framebuffer to the
      512-by-324 Tutorial map and status panel content surface during active movement,
      excluding the Mac desktop, menu bar and window chrome without altering game pixels.
references:
- https://www.robotroom.com/StormImpact.html
- https://github.com/benletchford/systemless/issues/7283
---

![The Tomb of the TaskMaker gameplay](https://assets.systemless.org/catalogue/media/sha256/fe/fea4c40787beafd65475313040466fb35a4a0b8f6fd2caf6f0ee2dd379436d8e.png)

Return to the world of **TaskMaker** in **The Tomb of the TaskMaker**, Storm
Impact's classic Macintosh fantasy RPG by **David Cook** and **Tom Zehner**.
Choose a **Fighter**, **Thief**, or **Magician**, explore monster-filled
dungeons and towns, cast Interventions, and uncover the truth behind the
TaskMaker's return.

Dismiss the startup **Distribution** notice, choose **New** to create a
character and save your player file, then use the arrow keys to walk south
through the Tutorial and begin your adventure.

This entry uses the complete, unregistered **Tomb of TaskMaker 1.0** shareware
package hosted by its creator, including the original color art and sounds.
Bounded native 68K testing covers startup, character creation, saving and
scrolling map movement in the Tutorial. Browser launch remains disabled pending
browser qualification.
