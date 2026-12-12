---
id: star-chaos
kind: game
title: Star Chaos 1.3
summary: >-
  Fast-paced classic Macintosh Space Invaders-style arcade shooter by Richard
  Bannister with mouse-controlled ship movement, shields, crystal upgrades, and
  fat 68K/PowerPC support.
developer: Richard Bannister
publisher: Titan Software
year: 1996
architectures:
- 68k
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 81fc966f6
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Star Chaos 1.3 FAT.sit archive
      (Star Chaos 1.3 FAT/Star Chaos v1.3 FAT) on PowerPC at 800x600. Dismisses the
      SmartShareware dialog via Not Yet, starts a game via File -> New game, renders
      the HUD, starfield, enemy formation, and player ship, responds to mouse movement
      and firing, and destroys enemies (Score: 180), with zero budget-exhausted frames
      across 512 frontend ticks (504 guest ticks).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7370
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: 81fc966f6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Star Chaos 1.3 FAT.sit archive
      (Star Chaos 1.3 FAT/Star Chaos v1.3 FAT) on classic 68K at 800x600. Dismisses the
      SmartShareware dialog via Not Yet, starts a game via File -> New game, renders
      the HUD, starfield, enemy formation, and player ship, responds to mouse movement
      and firing, and destroys enemies (Score: 180), with zero budget-exhausted frames
      across 782 frontend ticks (1,356 guest ticks).
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7370
runtime:
  executable_path: Star Chaos 1.3 FAT/Star Chaos v1.3 FAT
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://www.vintageapplemac.com/files/games/Star%20Chaos%201.3%20FAT.sit
    expected_sha256: c81999d648f62caeb2c59960d936c9d22929dfa2f1d74a4cab17525c24b75f2b
    expected_size: 512415
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/s/
    - https://www.vintageapplemac.com/files/games/Star%20Chaos%201.3%20FAT.sit
    - https://github.com/benletchford/systemless/issues/7370
    rights_holder: Richard Bannister / Titan Software
    permission: "Unchanged original Macintosh StuffIt archive of Star Chaos 1.3 (FAT). The bundled SC Manual v1.3 states: \"STAR CHAOS IS © 1996 TITAN SOFTWARE. THIS SOFTWARE MAY BE FREELY DISTRIBUTED BY ANYONE. HOWEVER, SHOULD ANYONE KEEP THIS SOFTWARE FOR MORE THAN 30 DAYS, THEY MUST PAY AS OUTLINED ABOVE. ALL ™s AND ®s ARE PROPERTY OF THEIR RESPECTIVE OWNERS.\""
    notes: >-
      Original StuffIt archive containing Star Chaos v1.3 FAT (fat 68K/PPC
      application) and SC Manual v1.3 (512,415 bytes, SHA-256
      c81999d648f62caeb2c59960d936c9d22929dfa2f1d74a4cab17525c24b75f2b).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/star-chaos/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7370
    rights_holder: Richard Bannister / Titan Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Star Chaos 1.3
      Macintosh application.
    notes: >-
      800-by-600 content-only PowerPC fullscreen gameplay capture showing the
      Star Chaos HUD, starfield, enemy formation, projectile, and player
      spaceship, excluding the Classic Mac menu bar and host UI.
references:
- https://www.vintageapplemac.com/software/games/s/
- https://github.com/benletchford/systemless/issues/7370
---

![Star Chaos 1.3 gameplay](incoming/star-chaos/gameplay.png)

Defend the galaxy in **Star Chaos 1.3** (1996), Richard Bannister's fast-action
Space Invaders-style arcade shooter for classic Macintosh. Pilot your ship with
the mouse, blast incoming enemy waves, activate your limited shield to survive
enemy fire, and collect crystals to upgrade your ship.

## Controls

- **Mouse** — Move your spaceship
- **Mouse click** — Fire weapons
- **Space** — Activate shield (limited supply)
- **Caps Lock** — Pause
- **Q** — Abort current game
- **⌘N** (`File -> New game`) — Start a new game
