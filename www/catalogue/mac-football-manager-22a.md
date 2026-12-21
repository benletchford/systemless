---
id: mac-football-manager-22a
kind: game
title: Macintosh Football Manager 2.2a
summary: >-
  Classic Macintosh freeware soccer management simulation set across four
  divisions of the English league with over 2,500 players, transfers, tactics,
  and a player-manager mode.
developer: Malcolm McQuoid (TigaByte Software)
publisher: TigaByte Software
year: 1999
architectures:
- 68k
default_architecture: 68k
category: Simulation
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-22"
    tester: Catalogue maintainer
    systemless_version: ea0310f04
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged
      mac-football-manager-22a.hqx archive on Classic 68K. Verifies clean
      startup through the 640x480 splash screen into the Main Screen, entering
      New Game -> Standard Game -> Contract, entering manager surname/initial
      and selecting Premier / Arsenal, signing the contract, and unlocking all
      club management and match screens across 791 frontend ticks (1,391 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8637
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mac-football-manager-22a.hqx
    expected_sha256: 52c631ea1901461c60b0c9fe8274da4c29b84d8202d06aab75b0d7c902752052
    expected_size: 718242
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/mac-football-manager-22a.hqx
    - https://github.com/benletchford/systemless/issues/8637
    license: Freeware (Info-Mac distribution)
    rights_holder: Malcolm McQuoid (TigaByte Software)
    permission: >-
      Submitted directly by the author (Malcolm McQuoid) to the Info-Mac
      Archive as freeware for public distribution.
    notes: >-
      Original BinHex archive mac-football-manager-22a.hqx (718,242 bytes,
      SHA-256 52c631ea1901461c60b0c9fe8274da4c29b84d8202d06aab75b0d7c902752052)
      containing MFM 2.2a/MFM 2.2 and PData.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mac-football-manager-22a/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8637
    license: Freeware (Info-Mac distribution)
    rights_holder: Malcolm McQuoid (TigaByte Software)
    permission: >-
      Captured from the unchanged mac-football-manager-22a.hqx archive running
      in Systemless.
---

![Macintosh Football Manager 2.2a gameplay](incoming/mac-football-manager-22a/gameplay.png)

**Macintosh Football Manager 2.2a** (MFM 2.2) is a classic Macintosh freeware
soccer management simulation by Malcolm McQuoid (TigaByte Software). Manage a
club across four English divisions (Premier and Divisions 1–3) with over 2,500
players, set your squad and tactics, handle transfers and finances, and compete
for the Premier Championship and FA Cup.
