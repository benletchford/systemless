---
id: roll-the-bones-320
kind: game
title: Roll the Bones 3.2.0
summary: >-
  Classic 68K Macintosh implementation of Yahtzee and Triple Yahtzee ("Super
  Bones") by Mikael Sheikh (1995), supporting up to six players with interactive dice
  selection, rerolls, and full upper/lower scorecard tracking.
developer: Mikael Sheikh
publisher: Mikael Sheikh
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: f333516e3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Roll the Bones 3.2.0 BinHex
      archive on classic 68K (--prefer-classic-68k). Opens File -> New Game, adds a player
      in the Game Configuration dialog, rolls five dice (5, 5, 1, 3, 3), selects die 3
      and clicks Roll to reroll it into a 3 (forming a Full House), clicks Done, and
      scores Full House for 25 points, updating Lower Total and Grand Total to 25 and
      advancing to turn 2 across 541 frontend ticks (1,098 guest ticks) with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8143
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: e1d6c7cb7f2ef8f97af625cbc505bb9dd37af51f4590cc4c05d79895afd4eb0e
    size_bytes: 35225
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/roll-the-bones-320.hqx
    - https://github.com/benletchford/systemless/issues/8143
    license: Freeware
    rights_holder: Mikael Sheikh
    permission: >-
      Freely redistributable classic Macintosh game uploaded directly by the author
      (Mikael Sheikh) to the Info-Mac Archive.
    notes: >-
      Original BinHex-encoded archive roll-the-bones-320.hqx (35,225 bytes, SHA-256
      e1d6c7cb7f2ef8f97af625cbc505bb9dd37af51f4590cc4c05d79895afd4eb0e) containing
      Roll_the_Bones folder/Roll the Bones.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 35c37e72152d2936bfb38cb78b19a4375cff4151ae5e6d45d2f1456ac42cec9b
    size_bytes: 2084
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8143
    rights_holder: Mikael Sheikh
    permission: >-
      Fresh Systemless capture from the freely redistributable Roll the Bones 3.2.0
      Info-Mac distribution.
---

![Roll the Bones 3.2.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/35/35c37e72152d2936bfb38cb78b19a4375cff4151ae5e6d45d2f1456ac42cec9b.png)

**Roll the Bones 3.2.0** is a classic 68K Macintosh implementation of Yahtzee
and Triple Yahtzee ("Super Bones") by Mikael Sheikh (1995).

Choose **File → New Game** to configure up to six players and select either
standard **Roll the Bones** or **Super Bones**. Click any dice you want to
reroll and click **Roll** (up to two rerolls per turn), then click **Done** and
select a category on the scorepad to record your points.
