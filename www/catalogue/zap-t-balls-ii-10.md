---
id: zap-t-balls-ii-10
kind: game
title: Zap'T'Balls II 1.0
summary: >-
  Classic Macintosh Pang-style arcade game by Richard Bannister (Titan Software)
  where you dodge and split bouncing balls with a mouse-controlled laser across
  scenic 256-colour backdrops.
developer: Richard Bannister
publisher: Titan Software
year: 1999
architectures:
- ppc
- 68k
default_architecture: ppc
category: Arcade
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: d6cbb0789
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged zap-t-balls-ii-10.hqx archive
      on PowerPC at 640x480 / 8-bit color. Completes the shareware registration
      countdown, starts Level 1 via File -> New Game submenu, verifies the scenic backdrop,
      bouncing ball physics, timer countdown, mouse-controlled movement, and vertical
      laser firing across 1,080 frontend ticks with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8440
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: d6cbb0789
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged zap-t-balls-ii-10.hqx archive
      on Classic 68K at 640x480 / 8-bit color across 1,080 frontend ticks with zero
      budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8440
runtime:
  executable_path: Zap'T'Balls II v1.0/Zap'T'Balls II
  screen_depth: 8
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 48bef02a3cbeb00f66c117e3234a8fb57f4a65d7c8dc2703e7ae09f7fce2c1f6
    size_bytes: 5291205
  provenance:
    redistribution: permitted
    original: true
    sources:
    - >-
      https://ftp.zx.net.nz/pub/archive/ftp.funet.fi/pub/mac/info-mac/game/arc/zap-t-balls-ii-10.hqx
    - https://github.com/benletchford/systemless/issues/8440
    license: Shareware
    rights_holder: Richard Bannister / Titan Software
    permission: >-
      Classic Macintosh shareware arcade game submitted directly by Titan Software
      (titan@indigo.ie) to the public Info-Mac archive for free redistribution.
    notes: >-
      Original BinHex-encoded StuffIt archive zap-t-balls-ii-10.hqx (5,291,205 bytes,
      SHA-256 48bef02a3cbeb00f66c117e3234a8fb57f4a65d7c8dc2703e7ae09f7fce2c1f6)
      containing the fat PowerPC/68K application Zap'T'Balls II v1.0/Zap'T'Balls II.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: c0de60f2e1aa15bb12620e35b840d0dd3923803b549efe76e13ced2b860deeb8
    size_bytes: 154081
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8440
    license: Shareware
    rights_holder: Richard Bannister / Titan Software
    permission: Captured from the unchanged zap-t-balls-ii-10.hqx archive running in Systemless.
---

![Zap'T'Balls II 1.0 gameplay](https://assets.systemless.org/catalogue/media/sha256/c0/c0de60f2e1aa15bb12620e35b840d0dd3923803b549efe76e13ced2b860deeb8.png)

**Zap'T'Balls II 1.0** is a classic Macintosh Pang-style arcade game by Richard
Bannister (Titan Software). Move your character horizontally with the mouse and
click to fire vertical laser beams at bouncing balls—splitting large balls into
medium and small ones until the screen is cleared—while avoiding contact before
the timer runs out.
