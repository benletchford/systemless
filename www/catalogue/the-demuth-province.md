---
id: the-demuth-province
kind: game
title: The Demuth Province 1.0.3
summary: >-
  Classic Macintosh 68K graphic adventure by Asa Swain (Aardvark Software)
  featuring over 240 hand-drawn scenes in a quest to find the Xaria flower.
developer: Asa Swain
publisher: Aardvark Software
year: 1996
architectures:
- 68k
default_architecture: 68k
category: Role-Playing
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: f3dfeafd6
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged the-demuth-province.hqx
      archive on Classic 68K. Verified boot to The Demuth Province 1.0.3 title
      screen, clicking Begin Game to reach Part 1: The Test, clicking Continue
      with Game to enter Outside Town, and clicking Go North to transition to
      Fork in Road with full color artwork and interactive choice buttons across
      285 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9757
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/the-demuth-province.hqx
    expected_sha256: cf03dfcfae57fe8131b01bc84963fcf07f70664d5d7a04dd6efabb8a26a4d8e1
    expected_size: 618884
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/the-demuth-province.hqx
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/00adv-abstracts.txt
    - https://github.com/benletchford/systemless/issues/9757
    license: Shareware
    rights_holder: Asa Swain
    permission: >-
      Un-crippled $5 shareware submitted directly by author Asa Swain (Aardvark
      Software) to the Info-Mac archive for public distribution.
    notes: >-
      Original BinHex archive the-demuth-province.hqx (618,884 bytes, SHA-256
      cf03dfcfae57fe8131b01bc84963fcf07f70664d5d7a04dd6efabb8a26a4d8e1)
      containing the Classic 68K Macintosh application The Demuth Province 1.0.3.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/the-demuth-province/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9757
    license: Shareware
    rights_holder: Asa Swain
    permission: >-
      Captured from the unchanged the-demuth-province.hqx archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 506x297 screenshot of The Demuth Province 1.0.3 running on
      Classic 68K at the Fork in Road scene with hand-drawn color artwork and
      interactive choice buttons.
---

![The Demuth Province 1.0.3 gameplay screenshot at the Fork in Road scene](incoming/the-demuth-province/screenshot.png)

*The Demuth Province 1.0.3* is a classic Macintosh 68K graphic adventure by
Asa Swain (Aardvark Software), created with GameMaker. Exiled from your
village until you can retrieve the Xaria flower from the distant mountains,
explore over 240 hand-drawn scenes of swamps, forests, trails, and caverns
using point-and-click choice buttons.
