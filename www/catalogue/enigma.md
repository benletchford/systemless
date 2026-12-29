---
id: enigma
kind: game
title: Enigma 1.3
summary: >-
  Classic Macintosh code-breaking puzzle game by Freeverse Software where players
  crack Mastermind-style color sequences to unlock the Enigma Briefcase while
  enduring taunts from animated adversaries.
developer: Freeverse Software
publisher: Freeverse Software
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 04e390e3f
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged Enigma 1.3 BinHex archive on
      PowerPC. Accepts the 256-color prompt, dismisses the Freeverse Software splash,
      clicks lock 1 on the Enigma briefcase, accepts the "Shall we play a game?" dialog,
      opens the code-breaking board with the talking adversary and High I.Q. Scores
      clipboard, and places three colored pegs (cyan, magenta, green) into row 1 across
      1,255 frontend ticks (1,257 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7993
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: bd96c837d4500159a298aa2d874012f3ad3648e782e6c2c50cef1062d82663a8
    size_bytes: 1289219
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/enigma-13.hqx
    - https://github.com/benletchford/systemless/issues/7993
    license: Shareware
    rights_holder: Freeverse Software
    permission: >-
      Freely redistributable shareware Info-Mac archive submitted directly by
      developer Freeverse Software (FreeVerse@aol.com).
    notes: >-
      Original BinHex-encoded Macintosh archive for Enigma 1.3 (1,289,219 bytes,
      SHA-256 bd96c837d4500159a298aa2d874012f3ad3648e782e6c2c50cef1062d82663a8).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 0c46e67e1f2a7aef9993e3a25677b8cfcd739828d989ff36adc7418929c437d2
    size_bytes: 51559
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7993
    rights_holder: Freeverse Software
    permission: >-
      Fresh Systemless capture from the freely redistributable Enigma 1.3
      distribution.
    notes: "507-by-347 content-only PowerPC gameplay capture showing the Enigma code-breaking board with the animated adversary, High I.Q. Scores clipboard, I.Q. SCORE: 0, and three colored pegs placed in row 1."
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/enigma-13.hqx
- https://github.com/benletchford/systemless/issues/7993
---

Enigma 1.3 is a 1995 classic Macintosh code-breaking puzzle game by Freeverse
Software, combining Mastermind-style deduction with animated adversaries and
color graphics.

![Enigma 1.3 gameplay](https://assets.systemless.org/catalogue/media/sha256/0c/0c46e67e1f2a7aef9993e3a25677b8cfcd739828d989ff36adc7418929c437d2.png)

Click **Yes!** at the 256-color prompt, dismiss the Freeverse Software splash
screen, click lock **1** on the Enigma briefcase, and choose **Okay** to begin
cracking the code. Click the colored pegs along the bottom right to place a
guess in the active row.
