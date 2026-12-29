---
id: missions-of-starship-reliant-ii
kind: game
title: "The Missions of Starship Reliant II"
summary: >-
  1996 classic Macintosh 68K top-down space combat and starship command arcade
  game by Michael Rubin, putting you in charge of the Starship Reliant, its
  bridge crew, shields, lasers, and photon torpedoes across Alliance missions.
developer: "Michael Rubin"
publisher: "Michael Rubin"
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-29"
    tester: Catalogue maintainer
    systemless_version: 371ac2d93
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Missions of the Reliant!
      2.2 BinHex archive (Missions 2.2/Missions of the Reliant! 2.2) on 68K at
      800x600. Boots cleanly to the title screen, opens Mission Selection on
      clicking New Mission, launches Assault on the Alliance (Beginner) into
      the full bridge HUD, accepts the Alliance Vessel Enhancement selection
      (Triple Torpedo Firing Tubes), and raises shields to 100% on pressing 2
      across 760 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9449
runtime:
  executable_path: "Missions 2.2/Missions of the Reliant! 2.2"
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/missions-of-reliant-22.hqx
    expected_sha256: 9f2d551bf858eae8203accdd3db2690f152b98970160aae797a0515344fbb5af
    expected_size: 2223028
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/missions-of-reliant-22.hqx
    - https://github.com/benletchford/systemless/issues/9449
    license: Shareware
    rights_holder: "Michael Rubin"
    permission: >-
      Classic Macintosh shareware (version 2.2, ©1996 Michael Rubin) submitted
      to the Info-Mac Archive (/info-mac/game/arc/) for public redistribution,
      with the Assault on the Alliance mission playable in the unregistered
      edition.
    notes: >-
      Original BinHex archive missions-of-reliant-22.hqx (2,223,028 bytes,
      SHA-256 9f2d551bf858eae8203accdd3db2690f152b98970160aae797a0515344fbb5af)
      containing Missions 2.2/Missions of the Reliant! 2.2 for 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/missions-of-starship-reliant-ii/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9449
    license: Shareware
    rights_holder: "Michael Rubin"
    permission: >-
      Fresh Systemless capture from the unchanged Missions of the Reliant! 2.2
      Info-Mac shareware distribution.
    notes: >-
      652x492 content-only 68K gameplay capture showing The Missions of
      Starship Reliant II in the Assault on the Alliance mission with shields
      raised to 100%, the Reliant and Alliance starbase on the main viewscreen,
      and the bridge crew HUD.
---

![The Missions of Starship Reliant II gameplay](incoming/missions-of-starship-reliant-ii/screenshot.png)

**The Missions of Starship Reliant II** (version 2.2) is a 1996 classic
Macintosh space combat and starship command arcade game by Michael Rubin.

Take command of the Starship *Reliant* and coordinate your bridge crew—Weapons,
Helmsman, Engineer, and Doctor—while managing warp speed, shields, lasers, and
fore and aft photon torpedoes to defend the Interplanetary Alliance in *Assault
on the Alliance*.
