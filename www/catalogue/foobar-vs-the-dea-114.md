---
id: foobar-vs-the-dea-114
kind: game
title: Foobar vs. the DEA 1.1.4
summary: >-
  Classic 68K Macintosh 256-color Xevious-style vertical-scrolling arcade
  shooter by Richard Cross and Tom Cruse (Funner Software) where you pilot
  Foobar's ship across desert and enemy territory to rescue Ned from the DEA.
developer: Richard Cross and Tom Cruse
publisher: Funner Software
year: 1995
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
      Native headless ci-test replay of the unchanged Foobar vs. the DEA 1.1.4
      BinHex archive (Foobar Versus the DEA) on 68K. Clicks START on the title
      screen, advances past the Level 1 briefing screen, and verifies active
      vertical-scrolling desert gameplay with player ship, targeting reticle,
      terrain, and Lives/Level/Score HUD across 504 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8727
runtime:
  executable_path: Foobar Versus the DEA
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/foobar-versus-the-dea.hqx
    expected_sha256: d1ef0db27c0aca6b4b4c555bedc772efde87c0308ad7de1973c3a2c7ef8ab98f
    expected_size: 1448980
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/foobar-versus-the-dea.hqx
    - https://github.com/benletchford/systemless/issues/8727
    license: Shareware
    rights_holder: Richard Cross and Tom Cruse (Funner Software)
    permission: >-
      Freely redistributable classic Macintosh shareware game (Episode 1) by
      Richard Cross and Tom Cruse (Funner Software), submitted to the Info-Mac
      archives (/info-mac/game/arc/).
    notes: >-
      Original BinHex archive containing Foobar Versus the DEA (1,448,980
      bytes, SHA-256
      d1ef0db27c0aca6b4b4c555bedc772efde87c0308ad7de1973c3a2c7ef8ab98f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/foobar-vs-the-dea-114/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8727
    rights_holder: Richard Cross and Tom Cruse (Funner Software)
    permission: >-
      Fresh Systemless capture from the freely redistributable shareware Foobar
      vs. the DEA 1.1.4 classic Macintosh application.
    notes: >-
      Content-only gameplay capture of Foobar vs. the DEA 1.1.4 on 68K showing
      Level 1 vertical-scrolling desert terrain, player ship, targeting
      reticle, character portraits, and Lives/Level/Score HUD, with no Classic
      Mac menu bar or host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/foobar-versus-the-dea.hqx
- https://github.com/benletchford/systemless/issues/8727
---

![Foobar vs. the DEA 1.1.4 gameplay](incoming/foobar-vs-the-dea-114/screenshot.png)

Take to the skies in **Foobar vs. the DEA 1.1.4**, **Richard Cross** and **Tom
Cruse**'s classic 256-color 68K Macintosh Xevious-style vertical-scrolling arcade
shooter from **Funner Software**. Fly over desert terrain, dodge helicopters
and submarines, and battle level bosses to rescue Foobar's boyfriend Ned.

## Getting Started

- Click **START** on the title screen to enter the Level 1 briefing.
- Press any key (or click) to launch into Level 1.
- Steer with the numeric keypad (**8**, **4**, **6**, **2**), fire air weapons
  with **⌘**, and drop ground bombs with **Option**. Press **Esc** to pause.
