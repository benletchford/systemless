---
id: path-to-fortune
kind: game
title: The Path to Fortune (Release 3)
summary: >-
  Set out from the city of Windhall on a fantasy quest in the first volume of The
  Windhall Chronicles.
developer: Jeff Cassidy and C.E. Forman
year: 1996
architectures:
- ppc
- 68k
default_architecture: ppc
category: Role-Playing
aliases:
- /path-to-fortune-r3
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-10-31"
    tester: Catalogue maintainer
    systemless_version: cc1a0a22 deterministic play runner
    architecture: ppc
    environment: >-
      The original Info-Mac package opened its bundled MaxZip interpreter on the
      PowerPC slice and printed the opening text. Typing n to decline a saved game, then
      look and pressing Return produced a parser response. A matched control without
      typing was identical until the input and then differed by 23719 pixels. An exact
      replay matched both checkpoints, with zero exhausted frames. The MaxZip status window
      renders as a solid black bar. Saves, longer play and browser performance remain
      unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/5437
  - date: "2026-10-31"
    tester: Catalogue maintainer
    systemless_version: cc1a0a22 browser build with launch flag
    architecture: ppc
    environment: >-
      Three release-mode headless Chromium 156 (aarch64 Linux) worker/WebGL runs of a
      locally served trunk build used the exact pinned original archive. Scripted
      ordinary input declined the saved-game prompt with N, then typed LOOK and Return; the
      story window showed the response. Twenty-second samples reached 59.54, 60.98 and
      60.01 guest ticks per second, with no console errors. This approves bounded
      browser launch; saves, longer play and the blank status bar remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/5437
  - date: "2026-10-02"
    tester: Catalogue maintainer
    systemless_version: 0.74.0 + deterministic play runner and release browser build
    architecture: 68k
    environment: >-
      The unchanged Info-Mac package opened its bundled 68K MaxZip interpreter.
      Answering N to the resume prompt and advancing the introduction reached Central
      Windhall. Typing LOOK and Return printed the town description again at a new prompt.
      The release browser fetched the original archive once and reproduced the command
      response.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/3908
runtime:
  executable_path: The Path to Fortune
  show_menu_bar: true
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 4b23687e4ccbdf35c05e57747dfcf1acb2992935a8512161197b637fbf909cfa
    size_bytes: 475234
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/adv/path-to-fortune.hqx
    - https://github.com/benletchford/systemless/issues/5437
    - https://info-mac.org/viewtopic.php?t=13925
    - https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/path-to-fortune.hqx
    license: Original free distribution notice
    rights_holder: Jeff Cassidy and C.E. Forman
    permission: Copyright 1995-1996 by Jeff Cassidy and C.E. Forman. The Info-Mac submission says
      the game can be freely distributed, provided no profit is involved; the separate maps and
      hint booklet are not freely distributable and are not included. Preserve the complete unchanged
      archive.
    notes: Stand-alone Macintosh application built with Andrew Plotkin's MaxZip Z-machine interpreter;
      the archive contains only the application. The author-submitted Info-Mac description permits
      free distribution of the game without profit. The separately offered maps and hint book
      are excluded.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 36c90d4eb82b04dc017b9debc5c7cf67b5bbddeff3dc901200b3d50a3bfaf1cb
    size_bytes: 9893
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/5437
    permission: >-
      Fresh gameplay capture from the permitted unchanged original package. The story
      text remains its authors' property.
    notes: >-
      Native PowerPC MaxZip story window after the first command, cropped to the
      window.
- id: capture-path-to-fortune-r3
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 37afb6af12c80198e42bbba0ff86590ed59c66833a145416671fdb74b270815d
    size_bytes: 22393
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/3908
    permission: Fresh Systemless gameplay capture from the unchanged original package. Underlying
      story text remains its authors' property.
    notes: 484-by-448 MaxZip story-window crop at (31,121) from an 800-by-600 deterministic framebuffer
      after the LOOK command.
references:
- https://github.com/benletchford/systemless/issues/5437
- https://info-mac.org/viewtopic.php?t=13925
- https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/adv/path-to-fortune.hqx
---

## Read, then type

![The Path to Fortune (Release 3) story window](https://assets.systemless.org/catalogue/media/sha256/36/36c90d4eb82b04dc017b9debc5c7cf67b5bbddeff3dc901200b3d50a3bfaf1cb.png)

Set out from the city of Windhall on a fantasy quest in the first volume of The Windhall Chronicles.

Type commands such as LOOK, EXAMINE DOOR or GO NORTH and press Return. Type HELP
or ABOUT for the game's own instructions.
