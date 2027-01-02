---
id: icthian-project-prelude
kind: game
title: "The Icthian Project: Prelude"
summary: >-
  Classic Macintosh illustrated sci-fi adventure set in 2300 AD where a
  scientist travels to four silent production regions to recover fusion
  processors.
developer: Daniel Davis
publisher: Daniel Davis
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-02"
    tester: Catalogue maintainer
    systemless_version: 92cf4a31a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged prelude.hqx BinHex
      archive on Classic 68K (executable Prelude/The Icthian Project- Prelude).
      Verified startup through the shareware notice, title screen (Begin),
      introductory story sequence (Next), interactive world map region
      selection (Part Meter and Energy 65), and launching the Falconite into a
      selected production region across 420 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9854
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/prelude.hqx
    expected_sha256: c7fdbf56e4f71a01b9f6912b9a977c6b6659b26edaa4ae736c9ea2f1c1225462
    expected_size: 701821
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/prelude.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/00game-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9854
    license: Shareware
    rights_holder: Daniel Davis
    permission: >-
      Freely redistributable shareware submitted directly by author Daniel
      Davis to the public Info-Mac Macintosh games archive
      (info-mac/game/prelude.hqx).
    notes: >-
      Original BinHex archive prelude.hqx (701,821 bytes, SHA-256
      c7fdbf56e4f71a01b9f6912b9a977c6b6659b26edaa4ae736c9ea2f1c1225462)
      containing the Classic 68K The Icthian Project- Prelude application.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/icthian-project-prelude/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9854
    license: Shareware
    rights_holder: Daniel Davis
    permission: >-
      Captured from the unchanged prelude.hqx archive running in Systemless on
      Classic 68K.
    notes: >-
      509-by-361 content-only screenshot of The Icthian Project: Prelude
      running on Classic 68K, showing the world map with four highlighted
      production regions, mission briefing text, Part Meter, and Energy
      readout.
---

![The Icthian Project: Prelude gameplay screenshot showing the world map with four highlighted production regions, mission briefing text, Part Meter, and Energy readout](incoming/icthian-project-prelude/screenshot.png)

*The Icthian Project: Prelude* is a Classic Macintosh illustrated sci-fi
adventure by Daniel Davis. Set in 2300 AD, you play as a prominent scientist
working with your assistant Mortimer on a fusion generation unit when
communications with four production regions suddenly go dark.

Click to dismiss the shareware notice, select **Begin** on the title screen,
and choose highlighted regions on the world map to launch the Falconite and
recover the missing processors while managing your energy reserves.
