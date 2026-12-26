# Changelog

Earlier history begins in [CHANGELOG-2026-09a.md](CHANGELOG-2026-09a.md), whose
archive navigation continues chronologically back through 2026-08-11.

## 2026-12-26

### Additions and New Features

- Replaced the pre-production reaction animation contract with `ferrum-reaction-v2`. Scripts now
  reference bounded external CDML drawings or trusted inline SMILES, derive target-keyframe
  chemistry, support mapped multistep mechanisms, and expose deterministic sampling through Rust,
  CLI, and protocol interfaces.
- Added energetic break, formation, and order-change choreography with tension, recoil, approach,
  connection, settling, highlights, and electron arrows.
- Added five focused reaction studies, including a three-keyframe mapped proton transfer, to the
  eight migrated CDML studies. The generated gallery contains 12 CDML-backed studies, and the
  separate SMILES pose is a staged native-adapter smoke.
- Added the `ferrum_api::reaction` facade and `ferrum reaction` commands for schema export,
  validation, inspection, still rendering, and looping WebP export.
- Added the active Ferrum reaction choreography blueprint and factual execution ledger for the
  source-referenced v2 animation system.
- Made the 12-study reaction gallery reproducible: its checked-in HTML template is emitted with
  the SVG, WebP, and proof artifacts by the Rust gallery example.

### Behavior or Interface Changes

- Made `animation.style: "auto"` the public default. It resolves to energetic chemistry or smooth
  position-only motion. `instant` now represents only an endpoint cut and refuses motion, paths,
  and early commits.
- Replaced protocol reaction operations with `reaction.validate.v2` and `reaction.inspect.v2`.
  Their generated schema accepts logical source references and retains the resolver boundary.
- Updated the 15-member Rust workspace to Rust 1.101.0 and edition 2024, with wildcard direct
  dependency requirements and a reproducible Cargo lockfile.
- Routed reaction CLI commands through the shared Rust facade and retained staged CLI, GUI, and
  CPython-extension consumers.
- Kept the shipped template catalog optional and Rust-owned.

### Fixes and Maintenance

- Completed 21 cohesive splits across Rust rendering, session, API, Qt interaction, capture, and
  contract modules. Cleared all source-limit advisories with the existing gate unchanged.
  Screenshot capture now verifies actual fit when zoom rounds to 100%.
- Preserved mapped explicit hydrogens through the native SMILES adapter and added strict sampled
  checks for hydrogen count, cap height, baseline, and side stability.
- Kept changing bond-order lanes connected through their transition while increasing their optical
  terminal clearance. Break and formation fragments keep glyph-clipped attached ends, each at
  least 2.5 stroke widths long, with a visible center gap.
- Strengthened independent reaction evidence. The audits distinguish intentional split strokes
  from connected order changes, inspect source-order molecular ink separately from presentation
  overlays, verify capture receipts, and compare decoded WebP frames with their full presentation.
- Hardened SVG evidence parsing with a DTD-safe parser. The reaction example validates generated
  SVG output without parsing untrusted XML.
- Restored local Qt and native imports after the shell template sync. Repeated sourcing
  preserves caller paths without duplicating Ferrum entries. Moved Python checks out of
  Bash scripts and into the runtime receipt and wheel helpers.
- Synchronized shared style guides, tests, and repository support files from the starter template.
- Updated PyO3 declarations to remove deprecated options, documented Rust public APIs, and
  refreshed native SMARTS target properties before matching chiral hydrogen fixtures.
- Stabilized Atkinson Hyperlegible Next H placement and final-ink collision checks.
- Preserved both pinned OFL licenses byte for byte by exempting just those files from whitespace
  cleanup. Added the direct RDKit CMake `<vector>` include required by LLVM 23.
- Hardened named CLI input and output handling: inputs require a regular `NOFOLLOW` and
  `NONBLOCK` file, and outputs use atomic create-new publication.
- Added the reaction-scene per-run collision sweep and its step-1, 500 ms regression coverage.
- Recorded the Ferrum Rust reaction animation blueprint and progress ledger covering the
  versioned JSON contract, native renderer, public Rust and CLI operations, and independent
  verification.
- Split local-build lifecycle code into focused shell helpers, and moved the E2E command list into
  a checked manifest. Rewrapped affected Python files to meet the repository line-length policy.
- Normalized the archived ribbon-density diagram to ASCII source text.
- Rotated the eight oldest date blocks into [CHANGELOG-2026-09a.md](CHANGELOG-2026-09a.md).

### Developer Tests and Notes

- Added an external Rust consumer and decoded SVG, PNG, RGBA, and WebP checks for label and bond
  geometry, reaction timing, and looping playback.
- Added staged consumer, materialized-fixture, strict Qt, font-catalog, and decoded-gallery
  checks. Final acceptance remains recorded in the reaction choreography progress ledger.

## 2026-10-11

### Fixes and Maintenance

- Synchronized shared style guides, tests, and repository support files from the starter template.
