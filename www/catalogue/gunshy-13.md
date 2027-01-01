---
id: gunshy-13
kind: game
title: GunShy 1.3
summary: >-
  Classic Macintosh 68K Mahjongg solitaire tile-matching game by E.C. Horvath
  in which players clear a layered 144-tile pyramid by matching free pairs of
  identical tiles.
developer: E.C. Horvath
publisher: E.C. Horvath
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 706801b27
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged gunshy13.sit archive on
      Classic 68K. Verified booting to the copyright notice dialog, starting a
      new game via Return, rendering the 256-color Mahjongg solitaire pyramid,
      selecting the top-left blue/yellow Yin-Yang tile (inverted highlight),
      and matching it with the top-right blue/yellow Yin-Yang tile to clear
      both tiles across 215 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9769
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/gunshy13.sit
    expected_sha256: 9fa8437b564deb484ffe890bc9c912da1e1f24ab99349f74362f816b71573111
    expected_size: 70282
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/gunshy13.sit
    - https://github.com/benletchford/systemless/issues/9769
    license: Freeware (non-profit redistribution permitted)
    rights_holder: E.C. Horvath
    permission: >-
      The in-app startup notice explicitly states: "GunShy, Copyright
      1987-1990 E.C. Horvath. Permission to copy, but not for profit, is
      granted provided this notice is retained."
    notes: >-
      Original StuffIt archive gunshy13.sit (70,282 bytes, SHA-256
      9fa8437b564deb484ffe890bc9c912da1e1f24ab99349f74362f816b71573111)
      containing the Classic 68K Macintosh application GunShy 1.3.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/gunshy-13/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9769
    license: Freeware (non-profit redistribution permitted)
    rights_holder: E.C. Horvath
    permission: >-
      Captured from the unchanged gunshy13.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only 512x305 screenshot of GunShy 1.3 running on Classic 68K
      after matching and removing a pair of Yin-Yang tiles from the top row of
      the Mahjongg solitaire pyramid.
---

![GunShy 1.3 gameplay screenshot showing the layered Mahjongg solitaire tile board after clearing a matching pair](incoming/gunshy-13/screenshot.png)

*GunShy 1.3* is a classic 1987–1990 Macintosh 68K Mahjongg solitaire game by
E.C. Horvath. Click pairs of matching free tiles on the outer edges of the
layered pyramid to clear the board and uncover the hidden celebration image
underneath.
