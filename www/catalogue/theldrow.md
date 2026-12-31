---
id: theldrow
kind: game
title: "Theldrow"
summary: >-
  Classic 1988 Macintosh first-person role-playing game by Glenn Andreas
  (World of Adventure Series) featuring character creation, deity selection,
  magic and clerical spells, and wilderness and dungeon exploration around
  Boden.
developer: Glenn Andreas
publisher: Glenn Andreas
year: 1988
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
runtime:
  executable_path: "Theldrow"
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: db7a3faa8
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged theldrow.sit archive on
      Classic 68K. Renders the animated campfire title screen, opens Boden New
      Player, saves a new character, advances through the About and Create Your
      Character dialogs, enters the first-person View and Description windows,
      and advances down the road toward Boden via mouse clicks with zero
      budget-exhausted frames across 515 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9684
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/theldrow.sit
    expected_sha256: 1bd9de1617b0cc9794d5078c7b576cc38abf18065f2e28b0f2fe92ac9738fb27
    expected_size: 334208
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/theldrow.sit
    - https://github.com/benletchford/systemless/issues/9684
    license: Shareware
    rights_holder: Glenn Andreas
    permission: >-
      Freely redistributable classic Macintosh shareware distributed through
      the historical ftp.funet.fi / Info-Mac archives.
    notes: >-
      Original StuffIt archive theldrow.sit (334,208 bytes, SHA-256
      1bd9de1617b0cc9794d5078c7b576cc38abf18065f2e28b0f2fe92ac9738fb27)
      containing the Classic 68K Macintosh application Theldrow and the Boden
      scenario files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/theldrow/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9684
    license: Shareware
    rights_holder: Glenn Andreas
    permission: >-
      Captured from the unchanged theldrow.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 496x324 screenshot of Theldrow running on Classic 68K,
      showing the character sheet (Health, Fatigue, Power, Load, Gold, Dagger,
      and equipment slots), the first-person View of the tree-lined road, and
      the Description window ("The fork to your left leads to Boden.").
---

![Theldrow gameplay screenshot showing the character sheet, first-person View of the forest road, and Description window](incoming/theldrow/screenshot.png)

*Theldrow* is a classic 1988 Macintosh first-person role-playing game by **Glenn
Andreas** (who later created *Cythera* for Ambrosia Software) and the inaugural
entry in the *World of Adventure Series*.

Create a character by allocating attributes and choosing a patron deity
(Berabaku, Ipeke, or Suzes), then explore the wilderness and dungeons around
Boden using first-person navigation, martial equipment, arcane magic, and
clerical spells.
