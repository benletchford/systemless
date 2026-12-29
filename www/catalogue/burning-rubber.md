---
id: burning-rubber
kind: game
title: Burning Rubber 1.2.3
summary: >-
  Classic Macintosh fat-binary shareware top-down highway combat racing arcade
  game by Jonas Echterhoff, inspired by SpyHunter.
developer: Jonas Echterhoff
publisher: Jonas Echterhoff
year: 1996
architectures:
- 68k
- ppc
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: e452b355f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Burning Rubber 1.2.3 FAT
      BinHex/StuffIt archive (Burning Rubber/Burning Rubber 1.2.3) on Classic 68K. Dismisses
      the shareware notice after the countdown, clicks START, waits for the traffic
      light to turn green, accelerates with KP 8 and steers with KP 6 along the scrolling
      highway past traffic with the speedometer, timer, lives, and score HUD rendering
      cleanly across 653 frontend ticks (1,253 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7452
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: e452b355f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Burning Rubber 1.2.3 FAT
      BinHex/StuffIt archive (Burning Rubber/Burning Rubber 1.2.3) on PowerPC. Completes the
      same 653-frontend-tick (653-guest-tick) startup, traffic-light countdown,
      acceleration, steering, and scoring sequence with zero budget-exhausted frames; Classic
      68K is selected as default for cleaner sprite and speedometer rendering.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7452
runtime:
  executable_path: Burning Rubber/Burning Rubber 1.2.3
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 5b039010f223193baf15ac684e98560b9231993bbd7f37a6650b40cb792f3594
    size_bytes: 871700
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/burning-rubber-123.hqx
    - https://github.com/benletchford/systemless/issues/7452
    license: Shareware
    rights_holder: Jonas Echterhoff
    permission: "Author-submitted shareware in the original Info-Mac distribution (burning-rubber-123.hqx, From: joni@kagi.com, Jonas Echterhoff), submitted for free public redistribution on the Info-Mac archive."
    notes: >-
      Original BinHex-encoded StuffIt archive containing Burning Rubber 1.2.3 (FAT)
      and Register (871,700 bytes, SHA-256
      5b039010f223193baf15ac684e98560b9231993bbd7f37a6650b40cb792f3594).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 29f553480a40f71d592afaab61eee079f8476a368caf03c995d1ea9bd5d81b65
    size_bytes: 19277
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7452
    rights_holder: Jonas Echterhoff
    permission: >-
      Fresh Systemless capture from the freely redistributable Burning Rubber 1.2.3
      Macintosh shareware application.
    notes: >-
      620-by-482 content-only Classic 68K gameplay capture showing the red player car
      steering along the scrolling highway past oncoming traffic with the speedometer,
      Lives, Time, and Score HUD, excluding the Classic Mac menu bar and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/burning-rubber-123.hqx
- https://github.com/benletchford/systemless/issues/7452
---

![Burning Rubber 1.2.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/29/29f553480a40f71d592afaab61eee079f8476a368caf03c995d1ea9bd5d81b65.png)

Play **Burning Rubber 1.2.3** (1996), **Jonas Echterhoff's** classic Macintosh
fat-binary shareware top-down highway arcade racing game inspired by SpyHunter.
Race down winding highways at high speed, dodge or wreck rival traffic, and
finish each level before your timer runs out.

## Controls

- **Click `OK`** — Dismiss the startup shareware notice once the countdown completes
- **Click `START`** — Begin a race from the title screen (wait for the traffic light to turn green)
- **Keypad `8` / `5`** — Accelerate and brake (rebindable via `PREFS` → `Controls...`)
- **Keypad `4` / `6`** — Steer left and right
