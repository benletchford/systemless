---
id: round-n-round-10
kind: game
title: "'Round'n'Round 1.0"
summary: >-
  Classic Macintosh loop-building puzzle game by Michael Andersson where you
  rotate and connect pipe segments into closed loops before the timer runs out.
developer: Michael Andersson
publisher: Michael Andersson
year: 1997
architectures:
- ppc
default_architecture: ppc
category: Puzzle
launch_enabled: true
runtime:
  executable_path: "'Round'n'Round (FAT)/'Round'n'Round (v1.0)"
  screen_depth: 8
compatibility:
  status: playable
  verified:
  - date: "2026-12-25"
    tester: Catalogue maintainer
    systemless_version: 52d6ce324
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged round-n-round.hqx archive
      on PowerPC ('Round'n'Round (FAT)/'Round'n'Round (v1.0)) at 8-bit color
      depth. Boots cleanly to the shareware Reminder dialog and title screen,
      opens the About, Help, Preferences, and Configure Keys dialogs, launches
      active gameplay via Play, and places multiple rotated pipe segments on
      the board with live piece counter increment and ticking stopwatch across
      365 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8974
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/round-n-round.hqx
    expected_sha256: 59fad9b015d3bfdb8c209664b1a24bc311e673dd006bbdc277115e8a35901aaa
    expected_size: 1394257
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/round-n-round.hqx
    - https://github.com/benletchford/systemless/issues/8974
    license: Shareware (Free unaltered redistribution permitted; author-submitted to Info-Mac)
    rights_holder: Michael Andersson
    permission: >-
      Author-submitted release uploaded directly to the Info-Mac archive by
      Michael Andersson (d94-man@nada.kth.se); in-app Reminder dialog states
      "as long as I am unaltered I may also be copied freely to anyone who
      might want me."
    notes: >-
      Original BinHex-encoded archive round-n-round.hqx (1,394,257 bytes,
      SHA-256 59fad9b015d3bfdb8c209664b1a24bc311e673dd006bbdc277115e8a35901aaa),
      containing 'Round'n'Round (v1.0) (Fat 68K/PowerPC).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/round-n-round-10/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8974
    license: Shareware (Free unaltered redistribution permitted; author-submitted to Info-Mac)
    rights_holder: Michael Andersson
    permission: >-
      Captured from the unchanged round-n-round.hqx archive running in Systemless.
---

!['Round'n'Round 1.0 gameplay](incoming/round-n-round-10/screenshot.png)

**'Round'n'Round 1.0** is a classic Macintosh loop-building puzzle game by
Michael Andersson. Move, rotate, and connect appearing pipe segments to form
complete closed loops before the timer expires, clearing space on the board for
new pieces while managing your supply of ankhs and bonus tiles.
