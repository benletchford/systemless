---
id: antiquadra-202
kind: game
title: AntiQuadra 2.0.2
summary: >-
  Classic Macintosh fat-binary freeware patience card game by George Stepanek
  featuring color cards, smooth dealing animations, infinite undo/redo, and X-Ray peek
  mode.
developer: George Stepanek
publisher: Info-Mac Archive
year: 1995
architectures:
- ppc
- 68k
default_architecture: ppc
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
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
    - https://github.com/benletchford/systemless/issues/8023
    license: Freeware
    rights_holder: George Stepanek
    permission: >-
      Freely redistributable Info-Mac freeware archive submitted directly by author
      George Stepanek ("AntiQuadra 2.0.2 attached (freeware for Macs)").
    notes: >-
      Original BinHex-encoded fat-binary (PowerPC and 68K) Macintosh application for
      AntiQuadra 2.0.2 (192,013 bytes, SHA-256
      82b13e813c33c9ee3a8c4855d35bd27e32b39f9604119487c57dc98c4a52d533).
- id: gameplay-screenshot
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
    permission: >-
      Fresh Systemless capture from the freely redistributable AntiQuadra 2.0.2
      distribution.
    notes: >-
      480-by-120 content-only PowerPC gameplay capture showing the deck, dealt color
      cards across the four tableau piles, and remaining deck counter.
references:
- https://mirrors.nic.funet.fi/pub/mac/info-mac/game/crd/anti-quadra-202.hqx
- https://github.com/benletchford/systemless/issues/8023
---

AntiQuadra 2.0.2 is a classic Macintosh fat-binary freeware patience card game
by George Stepanek featuring color cards, smooth dealing animations, infinite
undo/redo, X-Ray peek mode, and customizable preferences.

![AntiQuadra 2.0.2 gameplay](https://assets.systemless.org/catalogue/media/sha256/35/35e407aaede5a39fa816e733072e5f016ed82280a82c947e67198748bb970737.png)

Click the deck on the left to deal cards onto the four tableau slots and click
matching cards to clear them from the table while tracking your remaining deck
and score on the right.
