---
id: anacrostics-1-21
kind: game
title: Anacrostics 1.21
summary: >-
  Classic 68K Macintosh acrostic quotation puzzle maker by M. Jordan (CRS) with
  live letter-frequency tracking, clue and answer editing, and crostic grid setup.
developer: M. Jordan (CRS)
publisher: CRS
year: 1995
architectures:
- 68k
default_architecture: 68k
category: Puzzle
launch_enabled: true
compatibility:
  status: playable
  verified:
  - date: "2026-12-20"
    tester: Catalogue maintainer
    systemless_version: ec9597961
    architecture: 68k
    environment: "Native headless ci-test replay of the unchanged anacrostics-121.hqx archive on 68K at 640x480. Accepts live keyboard quotation input in Edit Quotation, registers the quote, updates the A-Z letter-frequency table (Letters left: 12), and activates the Q&A editor across 199 frontend ticks (794 guest ticks) with zero budget-exhausted frames."
    status: playable
    evidence: https://github.com/benletchford/systemless/issues/8403
runtime:
  executable_path: Anacrostics from CRS/Anacrostics v1.21
  screen_size:
  - 640
  - 480
artifacts:
- id: archive
  role: archive
  format: hqx
  source:
    type: sha256
    sha256: 79a6192ff10eabb82a61bfdf4947203eeef8002ad621b610dbe9ce50d1e13258
    size_bytes: 619691
  provenance:
    redistribution: permitted
    original: true
    sources:
    - https://mirrors.nic.funet.fi/pub/mac/info-mac/game/anacrostics-121.hqx
    - https://github.com/benletchford/systemless/issues/8403
    license: Shareware
    rights_holder: M. Jordan (CRS)
    permission: "Author-submitted classic Macintosh shareware puzzle creator (From: mjordan@npcc.net) distributed via the Info-Mac Archive."
    notes: >-
      Original BinHex-encoded StuffIt archive anacrostics-121.hqx (619,691 bytes,
      SHA-256 79a6192ff10eabb82a61bfdf4947203eeef8002ad621b610dbe9ce50d1e13258) containing
      the 68K application Anacrostics from CRS/Anacrostics v1.21.
- id: gameplay-screenshot
  role: screenshot
  format: png
  source:
    type: sha256
    sha256: bb748b07f08d1afe0ac5cf6c232ce1013df8d3b6367367b7f4414e04634d2818
    size_bytes: 6778
  provenance:
    redistribution: permitted
    original: true
    content_only: true
    sources:
    - https://github.com/benletchford/systemless/issues/8403
    license: Shareware
    rights_holder: M. Jordan (CRS)
    permission: >-
      Fresh Systemless capture from the freely redistributable Anacrostics 1.21
      Info-Mac distribution.
    notes: >-
      68K 640x460 content-only capture of Anacrostics 1.21 showing a registered
      quotation, live A-Z letter-frequency counts, and active Q&A and crostic puzzle editor
      controls.
---

![Anacrostics 1.21 gameplay](https://assets.systemless.org/catalogue/media/sha256/bb/bb748b07f08d1afe0ac5cf6c232ce1013df8d3b6367367b7f4414e04634d2818.png)

**Anacrostics 1.21** is a classic 68K Macintosh acrostic quotation puzzle maker
by **M. Jordan (CRS)**.

Enter a quotation, register it to populate the live A–Z letter-frequency table,
and craft clue-and-answer pairs with optional crostic setup to build classic
acrostic word puzzles.
