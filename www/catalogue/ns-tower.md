---
id: ns-tower
kind: game
title: NS-TOWER 2.5
summary: Charge and release jumps to climb a tower of moving platforms.
developer: NAGI-P SOFT
year: 1997
architectures:
- 68k
default_architecture: 68k
category: Arcade
aliases:
- /ns-tower-25
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-10-11"
    tester: Catalogue maintainer
    systemless_version: 7ee2672626e3098f39e9376bcb60d3e99d523947
    architecture: 68k
    environment: >-
      Bounded native v0.95.2 with the merged SetPort correction, original English 2.5
      executable and explicit 68K slice, 800-by-600/8-bit display. Return dismisses
      the unchanged shareware notice; an ordinary click starts New Game. Holding Space
      fills the power meter and releasing it jumps. Longer charges reach a raised
      platform and scroll the tower upward. A fresh replay passes six measured pixel
      assertions at 1366 frontend / 1966 guest ticks with zero exhausted frames. A matched
      no-Space run stays on the bottom floor at the same clock. All eight original forks
      match independent extraction. Title-dialog remnants remain outside the playfield.
      Floor-counter progression, ordinary browser/public gameplay, saved scores, long
      runs and audio remain unverified. Browser approval is recorded separately below.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/4480
  - date: "2026-10-11"
    tester: Catalogue maintainer
    systemless_version: 3d26d9541dc82fff1304876ca0e02dd974f1ddcf
    architecture: 68k
    environment: >-
      Ordinary Chrome preview v0.96.0, actual 68K worker/WebGL, 800-by-600/8-bit
      display, 25 MHz, maximum two ticks per paint and crossOriginIsolated true. Return
      dismisses the unchanged shareware notice and an ordinary mouse click starts New
      Game. Space fills the power meter while held and releasing it jumps. A longer charge
      lands on a raised moving platform in successive captures; another jump scrolls
      the tower upward. Only localhost archive delivery uses the integrity-checked
      unchanged original byte fixture; the managed download independently matches the
      original hash and size. No guest state or archive bytes are patched. Title-dialog
      remnants reproduce outside the playfield. Floor-counter advancement, public replay,
      saved scores, long runs and audio remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/4480
  - date: "2026-10-30"
    tester: Catalogue maintainer
    systemless_version: 3dfdd1f357edad5e66e8628e5ed223b98bdb39e5
    architecture: 68k
    environment: >-
      Release-profile local browser preview of the original English archive supplied
      by exact-hash URL substitution. The shareware notice and New Game lead to a clean
      sidebar; Space input is accepted. Two uncontended 20-second gameplay samples
      measured 59.305 and 58.905 guest ticks per second. This is local preview evidence,
      not verification of the repaired runtime on the public route.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/5275
  - date: "2026-11-02"
    tester: Catalogue maintainer
    systemless_version: public deployment observed 2026-11-02
    architecture: 68k
    environment: >-
      Direct systemless.org player, Chrome 156 worker/WebGL, 800-by-600/8-bit,
      25 MHz. Return dismisses the original notice and starts a game; a 700 ms
      Space charge is released in the tower. Two fresh 20-second game samples
      report 60.223 and 60.282 guest ticks/sec, with no console errors. The
      clean sidebar is visible. The hosted original archive and current page
      screenshot independently match their recorded hashes and sizes. Earlier
      public interaction captures show the charge meter and upward jump; floor
      advancement, long runs, score persistence and audio remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/4480
  - date: "2026-12-23"
    tester: Catalogue maintainer
    systemless_version: 4ecd64711
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged NS-TOWER 2.5 BinHex
      archive (NS-TOWER 2.5/NS-TOWER) on 68K. Dismisses the shareware notice
      dialog, clicks New Game, and verifies active tower-climbing gameplay with
      character movement (Right arrow), jump power charging and jumping
      (Space), springboard landing, and POWER/floor/difficulty HUD across 355
      frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8729
runtime:
  executable_path: NS-TOWER 2.5/NS-TOWER
  screen_depth: 8
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 50e9a1fd942cebf9d3a549fee19b590b0248e009d1c3cfcd613ae4ef600d3d51
    size_bytes: 829529
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.nagi-p.com/v1/files/ns-tower-25.sit.hqx
    - https://www.nagi-p.com/v1/eng/nstower.html
    - https://github.com/benletchford/systemless/issues/4480
    license: Original unchanged-package distribution permission
    rights_holder: NAGI-P SOFT / Akihiko Kusanagi
    permission: >-
      The original English 2.5 Read Me First and the matching author's Macintosh
      information page permit freely distributing the unchanged package. Other media such
      as CD-ROM require contact. This free online distribution preserves all four
      original files, documentation, registration program and the US$10 shareware reminder
      without bypassing registration.
    notes: >-
      Downloaded directly from the author's English 2.5 download link. Production
      BinHex and StuffIt decoding matches independent extraction for all four files and
      eight forks. The game has four CODE resources, an empty data fork and no CFM or PEF
      slice; this exact version is 68K-only.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 99c877db2efdf9885cd9530fafa351ad33b31af3f2fda02ecb6eb1c56f6ce058
    size_bytes: 86330
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/4480
    permission: Systemless gameplay capture requested by the maintainer.
    notes: >-
      Content-only browser capture of the original gameplay on the repaired runtime,
      including the HUD and tower without host UI, window title or Classic menu bar.
      Captured with the unchanged original archive; no guest patch.
- id: alternate-package
  role: supplement
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ns-tower-25.hqx
    expected_sha256: ac92f79a4d472b886a0a3333df5483bf2135c3e73c0b657f84a7e358c75d1566
    expected_size: 817562
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ns-tower-25.hqx
    - https://github.com/benletchford/systemless/issues/8729
    license: Shareware
    rights_holder: Akihiko Kusanagi (NAGI-P SOFT)
    permission: Freely redistributable classic Macintosh shareware game by Akihiko Kusanagi (NAGI-P
      SOFT), submitted to the Info-Mac archives (/info-mac/game/arc/).
    notes: Original BinHex archive containing NS-TOWER 2.5/NS-TOWER (817,562 bytes, SHA-256 ac92f79a4d472b886a0a3333df5483bf2135c3e73c0b657f84a7e358c75d1566).
- id: capture-ns-tower-25
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/ns-tower/ns-tower-25.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8729
    rights_holder: Akihiko Kusanagi (NAGI-P SOFT)
    permission: Fresh Systemless capture from the freely redistributable shareware NS-TOWER 2.5
      classic Macintosh application.
    notes: Content-only gameplay capture of NS-TOWER 2.5 on 68K showing active mid-jump tower-climbing
      gameplay with charged POWER gauge, floor counter (0001F), moving platforms, springboards,
      and difficulty/record HUD, with no Classic Mac menu bar or host UI.
references:
- https://www.nagi-p.com/v1/eng/nstower.html
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/arc/ns-tower-25.hqx
- https://github.com/benletchford/systemless/issues/8729
---

![NS-TOWER gameplay and sidebar](https://assets.systemless.org/catalogue/media/sha256/99/99c877db2efdf9885cd9530fafa351ad33b31af3f2fda02ecb6eb1c56f6ce058.png)

Dismiss the original shareware notice and choose New Game. Hold Space or the
mouse button to charge a jump, then release it. Longer charges jump higher,
but holding too long drains the power meter. Time jumps to land on platforms
and climb the tower.

This is the complete original English **NS-TOWER 2.5** shareware package,
downloaded directly from its author, including Read Me First and Register.
The original US$10 registration reminder is retained. This version is 68K-only.

Bounded native testing verifies charging, jumping and reaching a raised
platform. Ordinary browser testing also verifies charging, jumping, landing
on a raised moving platform and upward scrolling. A later local preview with
the dialog redraw fix shows a clean sidebar; the repaired runtime has not yet
been verified on the public route. Long runs, saved scores and audio remain
unverified.
