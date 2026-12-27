# Release history

Ferrum has not published a consumer release. The local Rust workspace identifies
the current development work as `26.12.0`. It is not a shipped version or an
upgrade target. A versioned release entry is added only after a human approves
the release gate and creates its `v*` tag.

## Unreleased local development work

### Highlights

- Rust and Python document APIs now support mapped coordinates. The PIP2
  cleavage example places DAG and IP3 through the same revision and
  stereochemistry checks as regenerated coordinates.
- Ferrum now provides Rust-owned Haworth, Fischer, and chair projection APIs,
  with CLI commands and editable CDML and SVG output for configured sugars.
- The local reaction workflow uses `ferrum-reaction-v2`, with bounded external
  CDML or trusted inline SMILES inputs, deterministic sampling, inspection,
  still rendering, and looping WebP output.
- Static SVG, PDF, and transparent PNG artifacts support typed atom and bond
  highlights without changing the CDML chemistry. Whole-artifact requests
  refuse incomplete render plans.

### Notable fixes

- Coordinate regeneration and native export retain admitted tetrahedral and E/Z
  configuration across direct conversion, SDF opening, selected-root export,
  and batch V2000 export.
- Haworth drawings retain their projection during coordinate editing. Sugar
  writers share configured graph and layout facts, avoiding stereo loss in
  editable carbohydrate exports.
- Native render observations report incomplete SVG, PDF, and PNG targets,
  while the editor continues to show partial observations.
- Label placement keeps both bonds visible around constrained internal NH and
  CH groups and removes a false backward bond-extension collision.

### Compatibility notes

- `ferrum-reaction-v2` replaces the earlier pre-production reaction-animation
  contract. Local scripts and consumers use the version 2 schema and
  operations.
- Two redundant root scripts were retired. Local toolchain updates use
  `./devel/update_rust.sh`, and GUI-tour capture uses
  `source source_me.sh && python3 devel/capture_gui_screenshots.py`.
- The runnable local build is the current product boundary. No distributed
  consumer wheel, installer, or upgrade path exists.

### Validation

- The [CHANGELOG.md](CHANGELOG.md) records CLI, Rust adapter, PyO3, Qt, SVG,
  PNG, RGBA, and decoded WebP regression checks for the current work.
- Focused gallery checks verify fatty-acid and peptide structures against
  PubChem standard InChIs. Carbohydrate audits check projection geometry,
  stereochemistry, labels, and exported ink.
- `devel/verify_python_wheel.sh` built and imported the local wheel in an
  isolated CPython 3.12 environment. Maturin inherits its version from Cargo,
  and the Qt client requires `ferrum-chem>=26.12`.
- These are local development receipts, not release acceptance. A published
  artifact and release-gate evidence do not exist.
