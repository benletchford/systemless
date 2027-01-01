---
id: card99
kind: game
title: Card99 1.0r1
summary: >-
  Classic 1990 Macintosh implementation of the 99 card game by Jack C. Hwang
  where four players take turns playing cards to keep the running total at or
  below 99 using special action cards.
developer: Jack C. Hwang
year: 1990
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 4a0b6104f
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged card99.sit archive on
      Classic 68K. Verified boot to the Card99 splash screen, About dialog,
      File -> Play starting a four-player table, AI opponent turns with special
      card effects (King "Add to 99", Jack "Pass", Queen "Minus 20"), selecting
      and playing a card from the player's hand to the center discard pile, and
      advancing subsequent rounds across 570 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9746
artifacts:
- id: archive
  role: archive
  format: bin
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/card99.sit
    expected_sha256: 1bb56f878a9aca0668235cc0fc0be47646a57f485d84ade3966b3f0322b3b0cc
    expected_size: 31543
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/card99.sit
    - https://github.com/benletchford/systemless/issues/9746
    license: Shareware
    rights_holder: Jack C. Hwang (Chia-Hwong Hwang)
    permission: >-
      Shareware distribution as stated in the About dialog ("@1985, 1989, 1990
      by Jack C. Hwang", "Card99 v 1.0r1", "This is a Shareware. Please send $7
      to the following address: Chia-Hwong Hwang, 1556 Halford Avenue, #319,
      Santa Clara, CA 95051"), freely archived on ftp.funet.fi.
    notes: >-
      Original StuffIt archive card99.sit (31,543 bytes, SHA-256
      1bb56f878a9aca0668235cc0fc0be47646a57f485d84ade3966b3f0322b3b0cc)
      containing the Classic 68K Macintosh application Card99 v 1.0r1 by Jack C.
      Hwang.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/card99/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9746
    license: Shareware
    rights_holder: Jack C. Hwang (Chia-Hwong Hwang)
    permission: >-
      Captured from the unchanged card99.sit archive running in Systemless on
      Classic 68K.
    notes: >-
      Content-only screenshot of Card99 1.0r1 running on Classic 68K showing a
      four-player game in progress with the running total at 79 ("Minus 20"),
      the Queen of Diamonds on the discard pile, and the 7 of Clubs selected in
      the player's hand.
---

![Card99 1.0r1 gameplay screenshot showing a four-player table mid-hand](incoming/card99/screenshot.png)

*Card99* (v1.0r1, 1990) is a classic Macintosh implementation of the 99 card
game by Jack C. Hwang, originally written in Turbo Pascal on IBM PC in 1985 and
ported from UNIX C to the Macintosh. Choose **File → Play** to deal a four-player
game against three computer opponents: click a card in your hand to select it,
then click the center discard pile to play it and keep the running total from
exceeding 99.
