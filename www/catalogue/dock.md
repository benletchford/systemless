---
id: dock
kind: game
title: "Dock"
summary: >-
  Freeware classic Macintosh orbital space maneuvering simulation by Enrique
  Nivasch where you fly the Space Shuttle around Earth and dock with the MIR
  space station using directional thrusters.
developer: Enrique Nivasch
publisher: Enrique Nivasch
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Simulation
launch_enabled: true
runtime:
  executable_path: "Dock 1.0.0 Install/Dock 1.0.0 ƒ/Dock Fat"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 86222ac6d
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged dock-10.hqx archive on
      PowerPC (and verified on Classic 68K). Dismisses the 256-color notice
      dialog, displays the Dock 1.0.0 title card, starts the orbital simulation
      via File -> Start, rotates the Thrust Direction dial and fires thrusters
      with keypad 8/9, and updates live HUD telemetry (Time 10:00 to 09:58,
      Shuttle-to-Earth and Shuttle-to-MIR speed and distance) across 318
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9664
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/dock-10.hqx
    expected_sha256: 778cec0fe3a816c89127cd71e01dc49a5253b9197bf5e8d7ffb39965e7461dc5
    expected_size: 287757
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/dock-10.hqx
    - https://github.com/benletchford/systemless/issues/9664
    license: Freeware (Info-Mac)
    rights_holder: Enrique Nivasch
    permission: >-
      Explicitly distributed as freeware on Info-Mac by author Enrique Nivasch
      (enivasch@sa.omnes.net) and stated on the built-in title screen:
      "This program is Freeware".
    notes: >-
      Original BinHex-encoded archive dock-10.hqx (287,757 bytes, SHA-256
      778cec0fe3a816c89127cd71e01dc49a5253b9197bf5e8d7ffb39965e7461dc5)
      containing the Fat 68K/PowerPC Macintosh application Dock 1.0.0.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/dock/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9664
    license: Freeware (Info-Mac)
    rights_holder: Enrique Nivasch
    permission: >-
      Captured from the unchanged dock-10.hqx archive running in Systemless
      on PowerPC.
    notes: >-
      Content-only 800x580 screenshot of Dock 1.0.0 running on PowerPC, showing
      the Space Shuttle and MIR space station orbiting Earth with live thrust
      direction, mission timer, and speed/distance telemetry HUD.
---

![Dock gameplay screenshot showing the Space Shuttle and MIR space station orbiting Earth with live telemetry HUD](incoming/dock/screenshot.png)

*Dock* is a classic Macintosh freeware orbital space maneuvering simulation by
**Enrique Nivasch**.

Guide the Space Shuttle in Earth orbit to dock with the MIR space station. Use
the **7**, **8**, and **9** keys on the numeric keypad to rotate the thrust
vector and fire the shuttle's thrusters, and click the mouse button to pause
the simulation.
