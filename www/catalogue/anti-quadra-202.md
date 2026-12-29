---
id: anti-quadra-202
kind: game
title: AntiQuadra 2.0.2
summary: >-
  Classic Macintosh Patience card game by George Stepanek featuring smooth card
  animations, colour playing cards, infinite undo/redo, and native PowerPC and 68K
  support.
developer: George Stepanek
publisher: George Stepanek
year: 1997
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
aliases:
- /antiquadra-202
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: addd2a7f4
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged AntiQuadra 2.0.2 BinHex archive
      on PowerPC (--prefer-powerpc). Boots cleanly to the card table (52 cards
      remaining, 0 discards), deals four cards on deck click with smooth animation, discards a
      lower same-suit card (2 of Spades under 6 of Spades) incrementing the discard
      counter to 1, and deals the next round across 798 frontend ticks (798 guest ticks)
      with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8097
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: addd2a7f4
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged AntiQuadra 2.0.2 BinHex archive
      on Classic 68K (--prefer-classic-68k). Boots cleanly to the card table, deals
      four cards on deck click, discards a lower same-suit card incrementing the discard
      counter to 1, and deals the next round across 798 frontend ticks (1,398 guest
      ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8097
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 7746d14a2
    architecture: ppc
    environment: >-
      Native headless ci-test replay of the unchanged AntiQuadra 2.0.2 BinHex archive
      on PowerPC. Deals cards from the 52-card deck onto the four tableau piles with
      smooth card animation, discards a card, and updates the remaining deck count from
      52 to 46 across 530 frontend ticks (530 guest ticks) with zero budget-exhausted
      frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8023
  - date: "2026-12-17"
    tester: Catalogue maintainer
    systemless_version: 7746d14a2
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged AntiQuadra 2.0.2 BinHex archive
      on Classic 68K (--prefer-classic-68k). Deals cards from the 52-card deck,
      animates tableau placement, discards a card, and updates the deck counter across 530
      frontend ticks (1,130 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8023
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 82b13e813c33c9ee3a8c4855d35bd27e32b39f9604119487c57dc98c4a52d533
    size_bytes: 192013
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/anti-quadra-202.hqx
    - https://github.com/benletchford/systemless/issues/8097
    - https://github.com/benletchford/systemless/issues/8023
    license: Freeware
    rights_holder: George Stepanek
    permission: Freely redistributable freeware submitted directly to the Info-Mac Archive by
      author George Stepanek (mephisto@ihug.co.nz).
    notes: Original BinHex-encoded StuffIt archive (192,013 bytes, SHA-256 82b13e813c33c9ee3a8c4855d35bd27e32b39f9604119487c57dc98c4a52d533)
      containing the fat binary AntiQuadra 2.0.2.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 9d9201d8090e5e58d9515fc39d0777fe3ef9162a9788883eaf9cf8aba29ab70d
    size_bytes: 18911
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8097
    rights_holder: George Stepanek
    permission: >-
      Fresh Systemless capture from the freely redistributable AntiQuadra 2.0.2
      distribution.
- id: capture-antiquadra-202
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: 35e407aaede5a39fa816e733072e5f016ed82280a82c947e67198748bb970737
    size_bytes: 2855
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8023
    rights_holder: George Stepanek
    permission: Fresh Systemless capture from the freely redistributable AntiQuadra 2.0.2 distribution.
    notes: 480-by-120 content-only PowerPC gameplay capture showing the deck, dealt color cards
      across the four tableau piles, and remaining deck counter.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/anti-quadra-202.hqx
- https://github.com/benletchford/systemless/issues/8023
---

**AntiQuadra 2.0.2** is a classic Macintosh Patience card game written by
George Stepanek, distributed as a fat binary supporting both PowerPC and
Classic 68K Macs.

Click the deck on the left to deal four cards across the four tableau piles.
Whenever two or more exposed cards share the same suit, click a lower-ranking
card to discard it. Use the **Edit** menu for infinite undo/redo and
**Preferences** to customize animation and display options.
