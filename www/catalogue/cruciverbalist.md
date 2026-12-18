---
id: cruciverbalist
kind: game
title: Cruciverbalist
summary: >-
  Classic Macintosh 68K crossword solver and constructor with an 80,000-word
  dictionary, custom grid layout generator, word-suggestion tools, and bundled
  sample puzzles.
developer: Frederick Groth
publisher: Info-Mac Archive
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: 6a9b91be3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged cruciverbalist.hqx
      archive on Classic 68K (--prefer-classic-68k) at 800x600. Dismisses the
      startup dialog, opens File -> Open..., navigates into For demonstration,
      loads 14 * 14 Test Puzzle, selects 1 Across, and types APPLE into the
      grid with green word-highlight feedback across 442 frontend ticks (1,012
      guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8255
runtime:
  screen_size:
  - 800
  - 600
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/cruciverbalist.hqx
    expected_sha256: a601ba2c32dcea40cb0c55af66a358e1b3f0d0ae157ab35224e44b3299dbd25e
    expected_size: 919082
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/cruciverbalist.hqx
    - https://github.com/benletchford/systemless/issues/8255
    license: Shareware
    rights_holder: Frederick Groth
    permission: >-
      Author-submitted classic Macintosh freeware/shareware crossword program
      distributed via the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive cruciverbalist.hqx (919,082 bytes,
      SHA-256 a601ba2c32dcea40cb0c55af66a358e1b3f0d0ae157ab35224e44b3299dbd25e)
      containing Cruciverbalist 68K, word lists, documentation, templates, and
      demonstration puzzles.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/cruciverbalist/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8255
    license: Shareware
    rights_holder: Frederick Groth
    permission: >-
      Fresh Systemless capture from the freely redistributable Cruciverbalist
      Info-Mac archive distribution.
    notes: >-
      Classic 68K 800x600 gameplay capture of 14 * 14 Test Puzzle with APPLE
      entered in 1 Across (1A 5 Ltrs) and highlighted in green.
---

**Cruciverbalist** is a classic Macintosh crossword solving and construction
program by Frederick Groth, bundled with an almost 80,000-word dictionary,
templates, documentation, and demonstration puzzles.

Click **OK** on the startup prompt to create a new 14x14 crossword grid, or
choose **File -> Open...** and open **For demonstration -> 14 * 14 Test
Puzzle** to solve a bundled puzzle. Click any cell to select a word and type
letters directly into the grid, or use the **Words** and **Suggest** menus for
dictionary lookup.
