---
id: kung-fu-chivalry
kind: game
title: Kung-Fu Chivalry
summary: >-
  Classic 1992 Macintosh 1-bit martial arts side-scrolling beat-'em-up by Albert
  Lin featuring two playable fighters, configurable punch/kick/catch combat
  controls, multiple difficulty levels, and detailed monochrome pixel art.
developer: Albert Lin
year: 1992
architectures:
- 68k
default_architecture: 68k
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2027-01-01"
    tester: Catalogue maintainer
    systemless_version: 5ae6b1d7a
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged kungfuchivalry.sea archive
      on Classic 68K at 512x342 1-bit monochrome. Verified the animated title
      screens, main menu, English About shareware notice (Albert Lin, February
      1992), Key Option configuration dialog, fighter selection, Stage 1 forest
      combat, walking right (D), enemy knife throw, and executing punch (8) and
      kick (5) attacks with sound output across 950 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/9719
runtime:
  screen_size:
  - 512
  - 342
  screen_depth: 1
artifacts:
- id: archive
  role: archive
  format: opaque
  source:
    type: url
    url: https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/kungfuchivalry.sea
    expected_sha256: 2db4a02bfd1771773545d6accfe85d104cab2b2bbdfc98f5fb5fd4aceb1242e2
    expected_size: 2097792
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/games/kungfuchivalry.sea
    - https://github.com/benletchford/systemless/issues/9719
    license: Shareware
    rights_holder: Albert Lin
    permission: >-
      Shareware distribution as stated on the in-app main menu ("A surprising
      shareware gift for Mac lovers — February '1992") and English About screen
      ("The author: Albert Lin, Mathematics Dep. TungHi University, Taiwan
      R.O.C. February '1992", US$ 20 or NT$ 500 shareware).
    notes: >-
      Original self-extracting archive kungfuchivalry.sea (2,097,792 bytes,
      SHA-256 2db4a02bfd1771773545d6accfe85d104cab2b2bbdfc98f5fb5fd4aceb1242e2)
      containing the Classic 68K Macintosh application Kung-Fu Chivalry by
      Albert Lin.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/kung-fu-chivalry/screenshot.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/9719
    license: Shareware
    rights_holder: Albert Lin
    permission: >-
      Captured from the unchanged kungfuchivalry.sea archive running in
      Systemless on Classic 68K.
    notes: >-
      Content-only 512x342 1-bit monochrome screenshot of Kung-Fu Chivalry
      running on Classic 68K during Stage 1 forest combat, showing the player
      executing a high kick against two knife-wielding opponents with health
      bars along the bottom HUD.
---

![Kung-Fu Chivalry gameplay screenshot showing the player executing a high kick against two opponents in a monochrome forest stage](incoming/kung-fu-chivalry/screenshot.png)

*Kung-Fu Chivalry* (鐵血悍將) is a classic 1992 Macintosh 1-bit monochrome
martial arts beat-'em-up designed and written by **Albert Lin**.

Click through the opening title screens to reach the main menu, optionally
check **Display About & Help in English**, choose a difficulty (**Easy**,
**Standard**, or **Advanced**), and click **Play Kung-Fu Chivalry** to select
your fighter. Move with **W** / **A** / **S** / **D**, punch with **7** / **8**
/ **9** (slight, middle, heavy), kick with **4** / **5** / **6**, and catch
with **0** (all customizable under **Key Option**).
