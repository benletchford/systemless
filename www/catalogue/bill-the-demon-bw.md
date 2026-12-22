---
id: bill-the-demon-bw
kind: game
title: Bill the Demon (B&W)
summary: >-
  Classic 1996 68K Macintosh black-and-white arcade platformer by James Burton
  where you guide Bill through the Circles of Hell, collecting souls and
  keeping his hunger bar filled while navigating platforms and hazards.
developer: James Burton
publisher: James Burton
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: 242a9a0c2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Bill the Demon (B&W)
      BinHex archive (billDemonBW.cpt/Bill the Demon) on 68K. Clicks Switch on
      the 1-bit depth prompt, opens the Game menu to enter Circle 1, and moves
      Bill right across the starting platform with the right arrow key while
      the Hunger Bar updates across 565 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8720
runtime:
  executable_path: billDemonBW.cpt/Bill the Demon
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bill-the-demon-bw.hqx
    expected_sha256: e26b2831d11373381b17315454ef35d22112ca20d368e4df3e060f0e87282c48
    expected_size: 767540
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bill-the-demon-bw.hqx
    - https://github.com/benletchford/systemless/issues/8720
    license: Freeware
    rights_holder: James Burton
    permission: >-
      Freely redistributable classic Macintosh freeware game by James Burton
      (©1996, "free high-quality games for the Mac"), submitted to the Info-Mac
      archives (/info-mac/game/arc/) on 19 August 1999.
    notes: >-
      Original BinHex archive containing billDemonBW.cpt/Bill the Demon
      (767,540 bytes, SHA-256
      e26b2831d11373381b17315454ef35d22112ca20d368e4df3e060f0e87282c48).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/bill-the-demon-bw/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8720
    rights_holder: James Burton
    permission: >-
      Fresh Systemless capture from the freely redistributable freeware
      Bill the Demon (B&W) classic Macintosh application.
    notes: >-
      Content-only 532x400 gameplay capture of Bill the Demon (B&W) on 68K
      showing Circle 1 with Bill on the starting platform, Lives Left, Souls
      Collected, and Hunger Bar HUD, with no Classic Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/bill-the-demon-bw.hqx
- https://github.com/benletchford/systemless/issues/8720
---

![Bill the Demon (B&W) gameplay](incoming/bill-the-demon-bw/screenshot.png)

Guide Bill through the Circles of Hell in **Bill the Demon (B&W)** (1996),
**James Burton**'s classic black-and-white 68K Macintosh arcade platformer.
Leap across brick platforms, collect souls, and keep Bill's Hunger Bar filled
as you explore each stage.

## Getting Started

- Click **Switch** on the startup black-and-white monitor depth prompt to
  launch the title screen.
- Open the **Game** menu and select **New Game** to begin Circle 1.
- Use the arrow keys to move Bill across platforms and explore the level.
