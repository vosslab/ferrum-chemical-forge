# Chemistry engine boundary

## Decision

Ferrum owns chemistry through a small safe Rust `ChemEngine` interface.  The only
native implementation is `NativeChemEngine`, which crosses a versioned Ferrum C ABI
to a private C++ adapter linked with RDKit.  No Rust crate outside that boundary,
Python package, or runtime workflow imports or links RDKit directly.

`MolGraph` is the structural exchange type.  It carries Ferrum-owned atoms, bonds,
coordinates, and optional atom facts; it never carries an RDKit object or handle.
The native layer converts the graph at the ABI boundary and returns a new
`MolGraph`, so Rust ownership and error handling remain explicit on both sides.

## Boundary contract

- The public header is the numeric authority for ABI version, status codes, wire
  limits, record widths, atom facts, bond orders, and operation options.
- The ABI exposes chemistry operations and their ownership rules only. Build labels
  are not exported: relink evidence records independently built adapter digests at
  the stable package-relative target, reloads the ABI in a fresh process, and reruns
  the safe Rust semantic operation. The E2E deliberately pairs a `Release` wheel
  adapter with a distinct-byte `RelWithDebInfo` replacement.
- ABI version 7 uses owned request and response byte buffers. The native caller owns
  each returned buffer until it releases it through the matching versioned free
  function. FCM1 is the strict molecule response for SMILES, including canonical
  text, complete atom and bond facts, and atom-order-aligned finite coordinates.
- The Rust FFI crate loads an explicit library path, validates the adapter ABI before
  invoking an operation, and keeps the library handle and returned-buffer ownership
  local to the native engine.
- `NativeChemEngine` is deliberately not transferable across threads. This avoids
  silently assuming that the loaded native library and its ABI are thread-safe.
- The adapter rejects malformed, truncated, trailing, out-of-range, and
  semantically-invalid records at the boundary. It reports a structured failure;
  exceptions do not cross the C ABI.

## Current operations

The first native operation is kekulization. Its Ferrum default is stated explicitly:

| Option | Default |
| --- | --- |
| `clear_aromatic_flags` | `false` |
| `canonical` | `true` |
| `max_backtracks` | `100` |

Before conversion, the operation accepts only the aromatic input representation:
aromatic bonds use the aromatic bond order, carry the aromatic flag, and join
aromatic atoms. After successful kekulization, the same topology and atom facts are
retained while the aromatic bonds become alternating single and double bonds. Whether
aromatic flags remain is controlled only by `clear_aromatic_flags`.

This is a contract for the current operation, not a promise that every future RDKit
entry point shares its defaults. Each new operation states its own defaults and
validates its own output invariants.

The layout call uses the same `FCG1` graph as matching and export. It carries
atom chirality, radical counts, bond directions, double-bond configuration and
the indices of both reference ligands. The smaller kekulization request omits
those stereo facts. Using it for layout previously made cis and trans graphs
indistinguishable.

SMILES and InChI import share layout and wedge assignment. CDML stores
alternating bond orders. When a coordinate request has no aromatic flags,
RDKit perceives aromatic rings on the temporary graph before ranking atoms.
This keeps a Kekule drawing of the same ring from changing the layout ranks.
The adapter orders a copy by degree and canonical rank. Renumbering atoms
alone preserves the input bond order, which RDKit uses to walk fused rings.
The layout copy visits peripheral bonds first, in descending order of
their sorted endpoint indices. An odd permutation of a tetrahedral atom's
incident bonds reverses its local tag to preserve its configuration. E/Z
references follow the ranked atom indices. The adapter returns the finite
points in source order and leaves the original graph untouched. The following
settings control RDKit depiction.

| Option | Value |
| --- | --- |
| `canonOrient` | `true` |
| `clearConfs` | `true` |
| `forceRDKit` | `true` |
| random samples | none |
| ring templates | disabled |

The adapter also handles SMILES parsing and writing, SMARTS export and matching,
molecular composition, InChI and bounded V2000, V3000 and SDF import and export.
The loader checks each operation against the advertised capabilities.

## Packaging boundary

The native-wheel input manifest is version 4 and seals the specific installed RDKit
and Boost-header trees used to rebuild the adapter. It records the profile, source
archive facts, required headers, and native-library aliases and digests. A replacement
adapter build must validate that manifest before it reuses the native input tree.

The macOS arm64 bundle contains the adapter and its RDKit dependencies.
The staged `build/runtime/engine-v1/ferrum-engine-bundle-v1.json` records
the exact filenames and digests for the build.

Compiled Boost libraries, Python RDKit, SWIG, Boost.Python, NumPy, and every path
under `OTHER_REPOS` are outside this product boundary. Boost headers are a controlled
build input only; they are not a shipped dynamic dependency.

The source version is rolling rather than a permanent compatibility pin. A release
build selects the latest official stable RDKit tag, records that exact tag and archive
SHA-256 for reproducibility, and compares codec semantics with the previous stable
release. An older tag is not retained merely because a cached build exists.

## Consequences

The adapter is replaceable for LGPL relinking without widening the Rust or Python
surface. Adding a native operation requires an intentional ABI and `ChemEngine`
design review, a stated default, wire validation, semantic tests, and package-closure
review. It may not bypass the boundary for convenience.

The native operation generates coordinates, and M4c now records exact same-platform
parity plus a ULP-derived tolerance in `../reports/coordinate_parity_v1.md`. M20
retains future platform expansion. The one-time orientation measurement remains
archived in [`rdkit_layout_orientation.json`](../reports/rdkit_layout_orientation.json),
not a pytest case.

The document writer kekulizes aromatic input before insertion. CDML retains
formal charges, isotopes, explicit hydrogen counts, multiplicity, directed
bonds and stereo references. An explicit zero blocks hydrogen inference.
Automatic radical marks follow the atom's neighbors when coordinates change.
The writer rejects unrepresentable facts, including source atom maps and
unsupported chirality, before changing the document.
