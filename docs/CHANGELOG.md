# Changelog

Earlier history begins in [CHANGELOG-2026-09a.md](CHANGELOG-2026-09a.md), whose
archive navigation continues chronologically back through 2026-08-11.

## 2026-12-26

### Additions and New Features

- Added the `ferrum-reaction-v1` JSON contract, `ferrum_api::reaction`, and five
  `ferrum reaction` commands for schema export, validation, inspection, frame rendering,
  and looping WebP export.
- Added eight reproducible reaction examples, from highlights and rigid motion through carbonyl
  hydration, hemiacetal formation, and the net enolase reaction.

### Behavior or Interface Changes

- Updated the 15-member Rust workspace to Rust 1.101.0 and edition 2024, with wildcard direct
  dependency requirements and a reproducible Cargo lockfile.
- Routed reaction CLI commands through the shared Rust facade and retained staged CLI, GUI, and
  CPython-extension consumers.
- Kept the shipped template catalog optional and Rust-owned.

### Fixes and Maintenance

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
- Rotated the eight oldest date blocks into [CHANGELOG-2026-09a.md](CHANGELOG-2026-09a.md).

### Developer Tests and Notes

- Added an external Rust consumer and decoded SVG, PNG, RGBA, and WebP checks for label and bond
  geometry, reaction timing, and looping playback.
- Verified the staged consumers, materialized fixtures, strict Qt fixtures, font catalog, and
  final decoded reaction gallery. Independent integration review found no blockers or drift.

## 2026-10-11

### Fixes and Maintenance

- Synchronized shared style guides, tests, and repository support files from the starter template.
