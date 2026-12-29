---
id: battle-pong-10
kind: game
title: "Battle Pong 1.0"
summary: >-
  1997 classic Macintosh PowerPC shareware arcade fighting-Pong mashup by
  Brandon Kuroda (Krappy Software) combining Pong with Mortal Kombat-style
  paddles, special moves, super meters, and fatalities.
developer: "Brandon Kuroda"
publisher: "Krappy Software"
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 91fb4679f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Battle Pong 1.0 BinHex
      archive (Battle Pong ƒ/BattlePong v1.0) on PowerPC. Renders the title
      screen, enters One Player Game, selects Scorpion on the 3D paddle select
      screen, advances through the tournament ladder, and enters the Scorpion
      vs. Sub-Zero match arena ("FIGHT!") with health bars and super meters
      across 775 frontend ticks (775 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9419
runtime:
  executable_path: "Battle Pong ƒ/BattlePong v1.0"
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/battle-pong-10.hqx
    expected_sha256: ce4a533542b9fb48ff0dcf46afd9a3754c17d9e828feed26231d2f1b945f0496
    expected_size: 3965730
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/battle-pong-10.hqx
    - https://github.com/benletchford/systemless/issues/9419
    license: Shareware
    rights_holder: "Brandon Kuroda / Krappy Software"
    permission: >-
      Freely redistributable classic Macintosh shareware submitted directly by
      the author Brandon Kuroda (bkuroda@galaxy.csc.calpoly.edu, Krappy
      Software) to the Info-Mac archives (/info-mac/game/arc/).
    notes: >-
      Original BinHex archive containing BattlePong v1.0 (3,965,730 bytes,
      SHA-256 ce4a533542b9fb48ff0dcf46afd9a3754c17d9e828feed26231d2f1b945f0496).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/battle-pong-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9419
    rights_holder: "Brandon Kuroda / Krappy Software"
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware
      Battle Pong 1.0 classic Macintosh application.
    notes: >-
      Content-only 544x432 gameplay capture of Battle Pong 1.0 on PowerPC
      showing Scorpion vs. Sub-Zero at match start ("FIGHT!") with health bars
      and super meters, with no Classic Mac menu bar or host UI.
references:
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/battle-pong-10.hqx
- https://github.com/benletchford/systemless/issues/9419
---

![Battle Pong 1.0 gameplay](incoming/battle-pong-10/screenshot.png)

Step into the arena in **Battle Pong 1.0: The Legend of "Tabmok Gnop"**
(1997), a PowerPC classic Macintosh shareware arcade game by **Brandon Kuroda**
(**Krappy Software**). Combining classic Pong with fighting-game combat, you
choose from 16 distinct paddles — each with their own special moves, super
meters, and fatalities — and battle your way up the tournament ladder.

## Controls

- **Player 1**: `W` / `S` (Up / Down), `A` / `D` (Back / Forward), `1` (Punch /
  Select), `2` (Kick), `3` (Run).
- **Player 2**: `P` / `;` (Up / Down), `'` / `L` (Back / Forward), `]` (Punch),
  `\` (Kick), `4` (Run).
- Open **Konfiguration** from the title screen (or `Cmd+K`) to customize keys,
  sound, and match time limits.
