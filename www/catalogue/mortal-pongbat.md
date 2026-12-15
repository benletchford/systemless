---
id: mortal-pongbat
kind: game
title: Mortal Pongbat 1.4.1
summary: >-
  Classic Macintosh 256-color PowerPC arcade Pong game by David C. Hirschfield
  featuring beam weapons that burn holes through your opponent's paddle,
  autonomous mines, multiple pucks, and collectible prize pods.
developer: David C. Hirschfield
publisher: David C. Hirschfield
year: 1999
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-15"
    tester: Catalogue maintainer
    systemless_version: df646e318
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Mortal Pongbat 1.4.1 PPC
      BinHex archive on PowerPC at 640x480 and 8-bit 256-color depth. Boots
      cleanly through the animated vector title intro, opens Game -> Keys and
      Game -> New Game, responds to Shift (move Blue paddle up) and z (fire beam
      weapon, burning a hole through the Red paddle and updating the recharge
      bar), and tracks goals across 945 frontend ticks (909 guest ticks) with
      zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7777
runtime:
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mortal-pongbat-141-ppc.hqx
    expected_sha256: 50bceb039fd773d6b45ad420d11e91fa2d085373cfa1d980615a3e411b2b6a8f
    expected_size: 697587
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mortal-pongbat-141-ppc.hqx
    - https://github.com/benletchford/systemless/issues/7777
    license: Shareware
    rights_holder: David C. Hirschfield
    permission: >-
      Author-submitted Info-Mac shareware distribution by David C. Hirschfield
      (dch+@andrew.cmu.edu): "Mortal Pongbat is shareware."
    notes: >-
      Original BinHex-encoded StuffIt archive containing the PowerPC Mortal
      Pongbat 1.4.1 PPC application (697,587 bytes, SHA-256
      50bceb039fd773d6b45ad420d11e91fa2d085373cfa1d980615a3e411b2b6a8f).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mortal-pongbat/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7777
    rights_holder: David C. Hirschfield
    permission: >-
      Fresh Systemless capture from the freely redistributable Mortal Pongbat
      1.4.1 PPC Macintosh shareware distribution.
    notes: >-
      640-by-480 content-only PowerPC gameplay capture showing active play with
      the Blue paddle moved to the top, a beam-burned hole in the Red paddle,
      bouncing puck, prize pods, beam recharge bar, and no Classic Mac menu bar.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/mortal-pongbat-141-ppc.hqx
- https://github.com/benletchford/systemless/issues/7777
---

Mortal Pongbat 1.4.1 is a Classic Macintosh 256-color PowerPC arcade Pong game
by David C. Hirschfield. Play one-player against the computer or two-player
head-to-head with beam weapons that burn holes through your opponent's paddle,
autonomous bouncing mines, multiple pucks, and prize pods granting
invincibility, extra pucks, larger beams, and shield repairs.

![Mortal Pongbat 1.4.1 gameplay](incoming/mortal-pongbat/gameplay.png)
