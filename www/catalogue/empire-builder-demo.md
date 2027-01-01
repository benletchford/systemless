---
id: empire-builder-demo
kind: game
title: "Empire Builder Demo 1.6.1"
summary: >-
  Classic 1990 Macintosh 68K turn-based world-conquest strategy demo by
  Christopher Eliot and Clay Prestia where players explore an unknown map,
  manage city production, and command armies, fleets, and air forces.
developer: Christopher Eliot and Clay Prestia
publisher: Christopher Eliot
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: b0c988262
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged empiredemo.sit StuffIt
      archive on Classic 68K in 8-bit color. Verified startup splash, Apple ->
      About dialog displaying credits and Ordering button, File -> New map
      generation, Choose Production dialog (selecting Army production for Kobe),
      turn advancement (Day 5/3 to Day 7/3), and moving the Army across the map
      to explore unknown terrain and reveal a neutral city across 225 frontend
      ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9801
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/empiredemo.sit
    expected_sha256: 23914f92c3154e337f335b08c7fc75591aca84e2ac36b648a66e07b1fcacb27e
    expected_size: 278528
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/demo/empiredemo.sit
    - https://github.com/benletchford/systemless/issues/9801
    license: Freeware
    rights_holder: Christopher Eliot
    permission: >-
      Official Demonstration Version ("Empire Builder™ V1.6.1 Demo") by
      Christopher Eliot and Clay Prestia, distributed with Demo Manual V1.6 and
      a built-in Print Order Form / Ordering dialog for evaluation and
      redistribution.
    notes: >-
      Original MacBinary-wrapped StuffIt archive empiredemo.sit (278,528 bytes,
      SHA-256 23914f92c3154e337f335b08c7fc75591aca84e2ac36b648a66e07b1fcacb27e)
      containing Empire Builder V1.6.1 Demo and Demo Manual V1.6.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/empire-builder-demo/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9801
    license: Freeware
    rights_holder: Christopher Eliot
    permission: >-
      Captured from the unchanged empiredemo.sit archive running in Systemless
      on Classic 68K.
    notes: >-
      800-by-580 content-only screenshot of Empire Builder Demo 1.6.1 running on
      Classic 68K, showing the status bar, player city Kobe, an Army unit
      exploring the fog-of-war map, and a newly revealed neutral city.
---

![Empire Builder Demo 1.6.1 gameplay screenshot showing the status bar, city Kobe, and an Army exploring the fog-of-war map](incoming/empire-builder-demo/screenshot.png)

*Empire Builder Demo 1.6.1* is the 1990 Classic 68K Macintosh demonstration
version of Christopher Eliot and Clay Prestia's turn-based strategy wargame.
Players start from a single city on an unexplored world, assign production of
armies, fighters, ships, and bombers, and expand across the fog-of-war map to
capture neutral cities and defeat rival empires.
