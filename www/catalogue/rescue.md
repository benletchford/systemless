---
id: rescue
kind: game
title: Rescue!
summary: >-
  Command a Federation starship to rescue stranded colonists and battle an
  invading enemy fleet in Tom Spreen's classic multi-window Macintosh space
  action-strategy game.
developer: Tom Spreen
publisher: Tom Spreen
year: 1994
architectures:
- 68k
default_architecture: 68k
launch_enabled: true
category: Strategy
compatibility:
  status: playable
  verified:
  - date: "2026-12-12"
    tester: Catalogue maintainer
    systemless_version: "607e60150"
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged Rescue! 2.0.5.sit archive
      (Rescue! 2.0.5/Rescue! 2.0.5) on classic 68K at 8-bit depth (800x600). Launches
      cleanly to the title splash, starts a new mission via File -> New Game with all
      multi-window panels (Main Viewer, Command Console, Long Range Scan, Status Report,
      Text), responds to Command Console controls (raising shields to 100% with active
      energy drain and triggering torpedo scanner checks), with zero budget-exhausted frames
      across 225 frontend ticks (803 guest ticks). Browser qualification and audio
      fidelity remain unverified.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/7352
runtime:
  executable_path: Rescue! 2.0.5/Rescue! 2.0.5
  screen_depth: 8
artifacts:
- id: archive
  role: archive
  format: sit
  source:
    type: sha256
    sha256: b40083a9ce6cda4555f002db7cce79cd1a110e1299434a365553c2ba26936daf
    size_bytes: 1006923
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://www.vintageapplemac.com/software/games/r/
    - https://www.vintageapplemac.com/files/games/Rescue!%202.0.5.sit
    - https://github.com/benletchford/systemless/issues/7352
    rights_holder: Tom Spreen
    permission: "Unchanged original Macintosh StuffIt archive of Rescue! 2.0.5. The bundled Rescue! 2.0.5 READ ME explicitly permits non-profit redistribution: \"Rescue! may not be distributed for profit. Non-profit distribution of Rescue! is acceptable and encouraged, providing that the software is not modified in any way, and this read me file always accompanies the program.\""
    notes: >-
      Original StuffIt archive containing Rescue! 2.0.5 (68K), Rescue! 2.0.5 READ ME,
      and accompanying release notes (1,006,923 bytes, SHA-256
      b40083a9ce6cda4555f002db7cce79cd1a110e1299434a365553c2ba26936daf).
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 8dc189ce96ecabc35d261d944e5889480fcd825698427554dec7d6b314b66495
    size_bytes: 30394
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/7352
    rights_holder: Tom Spreen
    permission: >-
      Fresh Systemless capture from the original Macintosh game. The game artwork
      remains Tom Spreen's copyright.
    notes: >-
      Cropped 800-by-580 content-only 68K guest playfield captured during a Cadet
      mission after raising shields to 100% and testing the torpedo scanner, excluding the
      Classic Mac menu bar and host UI.
references:
- https://www.vintageapplemac.com/software/games/r/
- https://github.com/benletchford/systemless/issues/7352
---

![Rescue! gameplay](https://assets.systemless.org/catalogue/media/sha256/8d/8dc189ce96ecabc35d261d944e5889480fcd825698427554dec7d6b314b66495.png)

Take command of a Federation starship in **Rescue!** (v2.0.5, 1994), Tom Spreen's
classic multi-window Macintosh space action-strategy game. Navigate sectors at
warp and impulse speeds, locate stranded Federation outposts on Long Range Scan,
beam colonists aboard, and defend against an invading enemy fleet using phasers,
photon torpedoes, shields, and tractor beams.

Click the title splash to dismiss it, then choose **File -> New Game** to begin a
mission.

## Controls

- **Command Console** — Control warp and impulse drives, phasers, torpedoes, shields, sensor scan, and tractor beam
- **Main Viewer** — View your starship, enemy vessels, outposts, and HUD status
- **Long Range Scan & Status Report** — Track sector contacts, energy reserves, and system diagnostics
- **Command-?** — Open built-in online help
