---
id: incident-at-karrousel-park
kind: game
title: "Incident at Karrousel Park v1.0"
summary: >-
  Classic 1992 Macintosh interactive fiction adventure by David F. Curran,
  written by a former Wiseguy television writer, in which you explore
  Karrousel Park to find your missing companion.
developer: "David F. Curran"
publisher: "D F Curran Productions"
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-30"
    tester: Catalogue maintainer
    systemless_version: 467fb737e
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Info-Mac BinHex archive
      (incident-at-karrousel-park.hqx, Incident at Karrousel Park v1.0) on
      Classic 68K. Boots cleanly to the illustrated title screen, advances
      through the shareware/new-game prompt, character setup, and briefing
      into the parking lot opening scene, and responds to typed commands
      ("ne") to cross the plank footbridge to the ticket booth with zero
      budget-exhausted frames across 462 frontend ticks.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9509
runtime:
  executable_path: " Incident at Karrousel Park /1.0 KK Apl"
  screen_size:
  - 512
  - 342
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/incident-at-karrousel-park.hqx
    expected_sha256: 2f883c20be108fca1e71b6c4e97df21bd0b9702e7116159538604b560c723afc
    expected_size: 411539
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/incident-at-karrousel-park.hqx
    - https://github.com/benletchford/systemless/issues/9509
    license: Shareware (submitted to Info-Mac by author)
    rights_holder: "David F. Curran"
    permission: >-
      Shareware release submitted directly by author David F. Curran
      (dfcurran@selway.umt.edu) to the Info-Mac Archive
      (/info-mac/game/incident-at-karrousel-park.hqx), with explicit in-game
      redistribution grant ("Incident At Karrousel Park is shareware. Please
      give a copy to your friends.").
    notes: >-
      Original BinHex archive incident-at-karrousel-park.hqx (411,539 bytes,
      SHA-256 2f883c20be108fca1e71b6c4e97df21bd0b9702e7116159538604b560c723afc),
      containing the 68K Incident at Karrousel Park v1.0 application and story
      data files.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/incident-at-karrousel-park/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9509
    license: Shareware (submitted to Info-Mac by author)
    rights_holder: "David F. Curran"
    permission: >-
      Fresh Systemless capture from the unchanged
      incident-at-karrousel-park.hqx archive.
    notes: >-
      Content-only capture of Incident at Karrousel Park v1.0 on Classic 68K
      showing the plank footbridge scene after entering the NE movement command.
---

![Incident at Karrousel Park gameplay screenshot showing the plank footbridge scene](incoming/incident-at-karrousel-park/screenshot.png)

*Incident at Karrousel Park* (v1.0, 1992) is a classic 68K Macintosh
interactive fiction adventure by David F. Curran (who previously wrote for the
television series *Wiseguy*). Emphasizing narrative exploration over obscure
word puzzles, the story follows your search for a missing companion across the
attractions and grounds of Karrousel Park.

## Controls

- Click **Ok** on the title screen, choose **New**, and complete the character
  and briefing prompts to begin.
- Click the reply box and type commands (such as `ne`, `w`, `buy`, `pay`, or
  `?` to ask about the white hat with a pink ribbon), then press **Return**.
