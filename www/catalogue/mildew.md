---
id: mildew
kind: game
title: Mildew 1.0
summary: >-
  Classic 1998 PowerPC Macintosh jump-and-run platformer by SwordLord Coding
  Crew (Lord Eidi) featuring colorful 8-bit side-scrolling levels, parallax
  backgrounds, and customizable keyboard controls.
developer: SwordLord Coding Crew (Lord Eidi)
publisher: SwordLord Coding Crew
year: 1998
architectures:
- ppc
default_architecture: ppc
category: Arcade
launch_enabled: true
runtime:
  executable_path: Mildew PPC/Mildew PPC
compatibility:
  status: playable
  verified:
  - date: "2026-12-24"
    tester: Catalogue maintainer
    systemless_version: 92f203d48
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged mildew-ppc.hqx archive on
      PowerPC (Mildew PPC/Mildew PPC). Boots to the screen-depth prompt,
      switches to 8-bit color, dismisses the shareware dialog, renders the
      Mildew title screen, starts Level 1 (Ice Caverns of Frosthill) via
      Game -> Play and Return, and responds to Keypad 6 (move right) and
      Keypad 8 (jump) across 688 frontend ticks with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8942
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mildew-ppc.hqx
    expected_sha256: 30a5de27e97631994e3f9b1e066e05e60b034757f43dd9eae43f4c1f1db76ea9
    expected_size: 3237127
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/mildew-ppc.hqx
    - https://github.com/benletchford/systemless/issues/8942
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: SwordLord Coding Crew (Lord Eidi)
    permission: >-
      Author-submitted shareware uploaded directly to the Info-Mac archive by
      Lord Eidi (SwordLord Coding Crew, lordeidi@swordlord.ch); the unregistered
      shareware build allows playing the first of eight levels.
    notes: >-
      Original BinHex-encoded StuffIt archive mildew-ppc.hqx (3,237,127 bytes,
      SHA-256 30a5de27e97631994e3f9b1e066e05e60b034757f43dd9eae43f4c1f1db76ea9),
      containing the PowerPC Mildew 1.0 application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/mildew/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8942
    license: Shareware (author-submitted to Info-Mac)
    rights_holder: SwordLord Coding Crew (Lord Eidi)
    permission: >-
      Captured from the unchanged mildew-ppc.hqx archive running in Systemless.
---

![Mildew 1.0 gameplay](incoming/mildew/screenshot.png)

**Mildew 1.0** is a 1998 PowerPC Macintosh jump-and-run platformer by
SwordLord Coding Crew (Lord Eidi). Leap across icy platforms and dodge enemies
in *Ice Caverns of Frosthill* using the default Keypad 4 (left), Keypad 6
(right), and Keypad 8 (jump) controls, or remap the keys from **Settings ->
Setup Keys...**.
