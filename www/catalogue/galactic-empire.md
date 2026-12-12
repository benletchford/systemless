---
id: galactic-empire
kind: game
title: Galactic Empire 2.03
summary: >-
  Classic Macintosh space conquest strategy game by Cary Torkelson where you
  command an interstellar fleet to unite twenty planets across the galaxy.
developer: Cary Torkelson
publisher: Cary Torkelson
year: 1994
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: e3b44bc8c
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Galactic Empire 2.03 .sit
      archive (Galactic Empire 2.03 /Galactic Empire 2.03) on 68K at 800x600.
      Renders the title screen, starts a new game via File -> New Game, displays
      the 20-planet Galactic Map, Fleet Information, Planet Information, and
      Orbiting Galactica windows, selects Eventide, embarks the fleet with
      hyperspace warp animation, and arrives at Orbiting Eventide with Star Date
      advancing from 0.00 to 7.06 and fuel/supplies deducting accurately across
      879 frontend ticks (1,446 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7384
runtime:
  executable_path: "Galactic Empire 2.03 /Galactic Empire 2.03"
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://www.vintageapplemac.com/files/games/Galactic%20Empire%202.03%20.sit
    expected_sha256: 9d2c10279c5aecec9eec5e47a409a4efcc9d05782ad6a1969b46919a3e29fd87
    expected_size: 163650
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/g/
    - https://www.vintageapplemac.com/files/games/Galactic%20Empire%202.03%20.sit
    - https://github.com/benletchford/systemless/issues/7384
    rights_holder: Cary Torkelson
    permission: >-
      Unchanged original Macintosh StuffIt archive of Galactic Empire 2.03
      (February 1994). The application title screen and embedded resources state:
      "This copy of Galactic Empire is shareware and may be freely distributed"
      and "The Macintosh version of Galactic Empire was inspired by the original
      Galactic Empire written by Douglas Carlston, © 1979. This Macintosh version
      is distributed with his permission."
    notes: >-
      Original StuffIt archive containing Galactic Empire 2.03 (163,650 bytes,
      SHA-256 9d2c10279c5aecec9eec5e47a409a4efcc9d05782ad6a1969b46919a3e29fd87).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/galactic-empire/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7384
    rights_holder: Cary Torkelson
    permission: >-
      Fresh Systemless capture from the freely redistributable Galactic Empire 2.03
      Macintosh application.
    notes: >-
      467-by-336 content-only 68K gameplay capture showing the 20-planet Galactic
      Map after embarking the fleet from Galactica to Eventide, excluding window
      title bars, scrollbars, Classic Mac menu bar, and host UI.
references:
- https://www.vintageapplemac.com/software/games/g/
- https://github.com/benletchford/systemless/issues/7384
---

![Galactic Empire 2.03 gameplay](incoming/galactic-empire/screenshot.png)

Command an interstellar fleet in **Galactic Empire 2.03** (1994), Cary Torkelson's
classic Macintosh shareware strategy game inspired by Douglas Carlston's 1979
original. Manage fuel, supplies, fighters, transports, and spy satellites as you
explore and unite twenty worlds across the galaxy.

## Controls

- **File → New Game** — Start a new galactic conquest campaign
- **Click** a planet on the Galactic Map to inspect it and set it as your fleet's destination
- **Fleet Information** toolbar / **Fleet** menu — Embark to the selected planet, launch spy satellites, or manage ships and cargo
- **Planet** menu — Adjust resource allocation and manage conquered worlds
