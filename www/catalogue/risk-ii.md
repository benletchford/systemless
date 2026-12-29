---
id: risk-ii
kind: game
title: Risk! II
summary: >-
  Colorized classic 68K Macintosh adaptation of the Risk world-conquest board
  game by Antonie J. Engel. Supports up to six human or computer opponents with
  random or rotational territory setup on an 8-bit Global War Map.
developer: Antonie J. Engel
publisher: Antonie J. Engel
year: 1991
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 86d505d28
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Risk! II BinHex archive
      (Risk!) on Classic 68K in 8-bit color. Configures a 3-player game (1 human
      and 2 AI opponents), renders the full-color Global War Map, places 5 human
      reinforcements on Western United States, observes AI opponents placing
      reinforcements across Asia, Europe, and Central America, and opens the
      About / Instructions dialog across 340 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8690
runtime:
  executable_path: Risk!
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/risk-ii.hqx
    expected_sha256: e3a16320fabae73a0dc9887c0a6da9dc5e25daba86341b164a434a5602191bfa
    expected_size: 117630
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/risk-ii.hqx
    - https://github.com/benletchford/systemless/issues/8690
    license: Freeware
    rights_holder: Antonie J. Engel
    permission: >-
      Freely redistributable freeware classic Macintosh game distributed through
      the Info-Mac archives by Antonie J. Engel.
    notes: >-
      Original BinHex archive containing Risk! (117,630 bytes, SHA-256
      e3a16320fabae73a0dc9887c0a6da9dc5e25daba86341b164a434a5602191bfa).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/risk-ii/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8690
    rights_holder: Antonie J. Engel
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware Risk! II
      classic 68K Macintosh application.
    notes: >-
      Content-only gameplay capture of Risk! II on Classic 68K in 8-bit color
      showing the Global War Map during a 3-player game with territory army
      counts, the player power bar, and troop reinforcement icons, with no
      Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/risk-ii.hqx
- https://github.com/benletchford/systemless/issues/8690
---

![Risk! II gameplay](incoming/risk-ii/screenshot.png)

Conquer the world in **Risk! II** (1991), **Antonie J. Engel**'s colorized
classic 68K Macintosh adaptation of the *Risk* strategy board game. Play with up
to six human or computer opponents across 42 territories on a vibrant 8-bit Global
War Map.

## Getting Started

- In the startup player setup dialog, select human or computer players using the
  radio buttons, choose your card set value and initial territory distribution,
  and click **OK**.
- Click your colored territories to place your starting armies, then attack
  adjacent enemy territories, fortify your borders, and trade Risk cards for
  reinforcements.
- Choose **Apple -> About Risk!...** at any time to read the full built-in
  instructions.
