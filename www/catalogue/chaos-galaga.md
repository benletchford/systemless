---
id: chaos-galaga
kind: game
title: Chaos Galaga 1.2
summary: >-
  Classic Macintosh 68K freeware black-and-white vertical shoot-'em-up arcade
  game by Nicolas Juillerat featuring unlimited levels, falling weapon bonuses, and an
  in-game shop.
developer: Nicolas Juillerat
publisher: Nicolas Juillerat
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-13"
    tester: Catalogue maintainer
    systemless_version: d9ebb5af9
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Chaos Galaga 1.2 BinHex/StuffIt
      archive (ChaosGalaga/ChaosGalaga) on Classic 68K. Renders the title screen,
      starts Level 01 on Space, completes the Level 01 zoom intro, enters active combat
      with enemy ships and HUD, and responds to keypad 6 movement and Space firing across
      305 frontend ticks (905 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7458
runtime:
  executable_path: ChaosGalaga/ChaosGalaga
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 14488fd80c794547e1f705461aaf79893b5b593ca644490ab08baa21180f8d44
    size_bytes: 32859
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/chaos-galaga.hqx
    - https://github.com/benletchford/systemless/issues/7458
    license: Freeware
    rights_holder: Nicolas Juillerat
    permission: "Author-submitted freeware in the original Info-Mac distribution (chaos-galaga.hqx, From: Nicolas.Juillerat@unifr.ch, University of Fribourg); in-game title screen explicitly states \"This game is freeware\"."
    notes: >-
      Original BinHex-encoded StuffIt archive containing ChaosGalaga 1.2 (68K) and
      French documentation (32,859 bytes, SHA-256
      14488fd80c794547e1f705461aaf79893b5b593ca644490ab08baa21180f8d44).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 80c5da650c5a45aeac26af73661f078ba7f54936f19a7b02518ad7a534befd09
    size_bytes: 2329
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7458
    rights_holder: Nicolas Juillerat
    permission: >-
      Fresh Systemless capture from the freely redistributable Chaos Galaga 1.2
      Macintosh freeware application.
    notes: >-
      640-by-440 content-only Classic 68K gameplay capture showing Level 01 active
      combat with the player ship, enemy wave, shots, lives, score, and weapon HUD,
      excluding the Classic Mac menu bar, window chrome, and host UI.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/chaos-galaga.hqx
- https://github.com/benletchford/systemless/issues/7458
---

![Chaos Galaga 1.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/80/80c5da650c5a45aeac26af73661f078ba7f54936f19a7b02518ad7a534befd09.png)

Play **Chaos Galaga 1.2** (1995), **Nicolas Juillerat's** fast-paced classic
Macintosh 68K freeware vertical shoot-'em-up. Dodge waves of alien ships across
unlimited levels, collect falling money and bonuses, and buy fireballs, lasers,
and bombs at the Galaga shop.

## Controls

- **`Space`** — Start game / fire gun
- **Keypad `1`–`9`** — Move ship in 8 directions
- **`B` or `F`** — Fireball
- **`N` or `L`** — Laser
- **Hold `Command` + weapon key** — Fire a bomb with that weapon
- **`P` / `S` / `Q`** — Pause / toggle sound / quit game
