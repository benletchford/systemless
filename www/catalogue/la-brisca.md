---
id: la-brisca
kind: game
title: La Brisca
summary: >-
  Classic 1998 Spanish-language Macintosh 68K trick-taking card game by Valeriano
  Setien featuring full-color traditional Spanish Naipes (Heraclio Fournier Vitoria
  deck) and four-player team play.
developer: Valeriano Setien
publisher: Info-Mac Archive
year: 1998
architectures:
- 68k
default_architecture: 68k
category: Strategy
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-18"
    tester: Catalogue maintainer
    systemless_version: d0f0171e3
    architecture: 68k
    environment: >-
      Native headless ci-test replay of the unchanged labrisca.hqx archive on
      Classic 68K (--prefer-classic-68k) at 800x600. Dismisses the startup screen
      and Opciones dialog, deals traditional Spanish Naipes onto the green table,
      plays the As de Oros from the player hand, and resolves the trick across
      498 frontend ticks (1,008 guest ticks) with zero budget-exhausted frames.
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8243
runtime:
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: url
    url: https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/labrisca.hqx
    expected_sha256: af6bd64f1eaf2de6e2db0fb0c313b4f4bef2dc8d8e7f379a4dcf82b4e77b76bd
    expected_size: 730015
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/brd/labrisca.hqx
    - https://github.com/benletchford/systemless/issues/8243
    license: Freeware
    rights_holder: Valeriano Setien
    permission: >-
      Author-submitted complete freeware ("This is the complete version") uploaded
      for Valeriano Setien (Zaragoza, Spain) to the Info-Mac Archive for public
      redistribution.
    notes: >-
      Original BinHex-encoded archive labrisca.hqx (730,015 bytes, SHA-256
      af6bd64f1eaf2de6e2db0fb0c313b4f4bef2dc8d8e7f379a4dcf82b4e77b76bd) containing
      La Brisca for Classic 68K Macintosh.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: incoming
    path: catalogue/incoming/la-brisca/gameplay.png
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8243
    license: Freeware
    rights_holder: Valeriano Setien
    permission: >-
      Fresh Systemless capture from the freely redistributable La Brisca Info-Mac
      archive distribution.
    notes: >-
      Classic 68K gameplay capture showing the La Brisca table with traditional
      Spanish Naipes cards dealt, trump suit revealed under the deck, and opponents'
      cards on the table.
---

**La Brisca** is a 1998 Classic 68K Macintosh implementation of the traditional
Spanish trick-taking card game by Valeriano Setien (Zaragoza, Spain), rendered
with full-color Spanish Naipes (Heraclio Fournier Vitoria deck).

Configure your partner and opponents in the **Opciones** dialog, click **OK** to
deal, and click any card in your three-card hand to play it to the trick.
