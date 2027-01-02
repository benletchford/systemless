---
id: mildew-68k
kind: game
title: "Mildew 1.0.0"
summary: >-
  Classic 68K Macintosh jump-and-run platformer by SwordLord Coding Crew where
  players guide a green dinosaur across icy caverns, floating platforms, and
  hazards to recover what was lost.
developer: SwordLord Coding Crew (Lord Eidi)
publisher: SwordLord Coding Crew
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: e3262e549
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged mildew-68k.hqx BinHex
      archive on Classic 68K. Verified startup to the shareware notice dialog,
      dismissal to the Mildew 1.0.0 title screen, starting via Game -> Play,
      entering Level 1 (Ice Caverns of Frosthill) with Return, and responsive
      running and jumping via Keypad 6 and Keypad 8 across 495 frontend ticks
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9847
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mildew-68k.hqx
    expected_sha256: afe0c337a085473797e6deec11be43d2d04d8566a08e29a1cb9fed4c02daadc2
    expected_size: 3212708
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mildew-68k.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/00game-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9847
    license: Shareware
    rights_holder: SwordLord Coding Crew (Lord Eidi)
    permission: >-
      Freely redistributable shareware submitted directly by author Lord Eidi
      (SwordLord Coding Crew) to the public Info-Mac Macintosh games archive
      (info-mac/game/mildew-68k.hqx).
    notes: >-
      Original BinHex archive mildew-68k.hqx (3,212,708 bytes, SHA-256
      afe0c337a085473797e6deec11be43d2d04d8566a08e29a1cb9fed4c02daadc2)
      containing the Mildew 68k application, level/sprite/sound data files,
      TouchMe documentation, and SwordLord Register utility.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mildew-68k/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9847
    license: Shareware
    rights_holder: SwordLord Coding Crew (Lord Eidi)
    permission: >-
      Captured from the unchanged mildew-68k.hqx archive running in Systemless
      on Classic 68K.
    notes: >-
      448-by-256 content-only screenshot of Mildew 1.0.0 running on Classic 68K
      during Level 1 (Ice Caverns of Frosthill), showing the green dinosaur
      jumping across the snowy terrain toward floating ice platforms with the
      Lives and Score HUD at the top.
---

![Mildew 1.0.0 gameplay screenshot showing the green dinosaur jumping across the snowy terrain of Ice Caverns of Frosthill toward floating ice platforms with the Lives and Score HUD](incoming/mildew-68k/screenshot.png)

*Mildew 1.0.0* is a 1998 Classic 68K Macintosh jump-and-run platformer by
SwordLord Coding Crew (Lord Eidi). Players guide a green dinosaur through
colourful side-scrolling stages, starting in the *Ice Caverns of Frosthill*,
leaping across ice platforms and dodging hazards while collecting items for
points.

By default, movement uses **Keypad 4** (left), **Keypad 6** (right),
**Keypad 8** (jump), and **Space** (self-destruct), and all keys can be
rebound from the **Settings** menu. The unregistered shareware release includes
full access to the first of eight levels.
