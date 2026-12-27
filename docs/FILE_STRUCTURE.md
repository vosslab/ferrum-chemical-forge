# File structure

## Top-level layout

```text
ferrum-chemical-forge/
+- AGENTS.md                    Repository workflow
+- README.md                    Project scope and entry point
+- data/                        Tracked chemistry and catalog data
+- devel/                       Maintainer scripts
+- docs/                        Reference docs, plans, and audits
+- examples/                    Structure and reaction examples
+- measure_stack/               Independent raster measurement tooling
+- packages/
|  +- ferrum-rust/              Rust workspace and local CLI
|  `- ferrum-chem-qt.app/       PySide6 desktop application
+- tests/                       Repository and end-to-end checks
+- tools/                       Supporting developer tools
+- workflows/                   Checked workflow inputs
+- build.sh                     Local build route
+- check_rust.sh                Rust formatting, lint, and test route
+- all_test.sh                  Aggregate test route
`- source_me.sh                 Python 3.12 environment setup
```

## Rust workspace

[../packages/ferrum-rust/Cargo.toml](../packages/ferrum-rust/Cargo.toml) lists
the 15 workspace crates.

- `core`, `domain`, `geometry`, and `chemistry` provide shared foundations and
  chemistry integration.
- `document`, `document-model`, `document-projection`, and `document-render`
  own CDML records, document sessions, projections, and document-facing render
  or interaction preparation.
- `graph-lowering` converts projection facts to chemistry graph facts.
- `render` owns render plans, molecular depiction, reaction-scene lowering,
  font resources, and artifact backends.
- `render-contract` holds narrow shared rendering contracts.
- `template-catalog` and `catalog-placement` own catalog content and placement.
- `api` owns the `ferrum` binary, CLI verbs, operation protocol, reaction
  facade, PyO3 bindings, and SVG or PNG reaction still output plus WebP
  animation output.
- `api-python` packages the extension wheel.

The reaction implementation is in
[../packages/ferrum-rust/crates/api/src/reaction/](../packages/ferrum-rust/crates/api/src/reaction/).
The renderer-side reaction scene is in
[../packages/ferrum-rust/crates/render/src/reaction_scene.rs](../packages/ferrum-rust/crates/render/src/reaction_scene.rs).

## Desktop application

[../packages/ferrum-chem-qt.app/pyproject.toml](../packages/ferrum-chem-qt.app/pyproject.toml)
defines the `ferrum-qt` package and console entry point.

- `ferrum_qt/cli.py` starts the desktop command.
- `ferrum_qt/app.py` creates the application and window.
- `ferrum_qt/ferrum/` contains vertical product features.
- `ferrum_qt/canvas/` projects Rust-issued render facts into Qt graphics items.
- `ferrum_qt/actions/`, `dialogs/`, `themes/`, `resources/`, and `widgets/`
  own their named desktop concerns.
- `tests/` contains focused desktop tests.

## Tests and developer tooling

- [../tests/](../tests/) holds policy checks, Python support, and repository
  tests.
- [../tests/e2e/](../tests/e2e/) holds built-artifact scenarios for the CLI,
  PyO3 extension, Qt application, rendering, reactions, and interchange.
- [../measure_stack/](../measure_stack/) holds independent raster measurement
  code, fixtures, and tests.
- [../devel/](../devel/) holds build, release, gallery, measurement, and
  documentation helpers.

## Generated artifacts

- `build/` contains local build output and the selected local runtime.
- Rust `target/` directories contain Cargo output.
- `dist/`, `sdist/`, `site/`, and `*.egg-info/` contain Python packaging
  output.
- Root `output*/` directories contain disposable developer evidence.
- `graphify-out/` contains regenerated navigation evidence.
- `OTHER_REPOS/` contains ignored historical reference material and is not a
  product dependency.

These paths are covered by [.gitignore](../.gitignore).

## Documentation map

- [../README.md](../README.md) introduces the project and current scope.
- [INSTALL.md](INSTALL.md) and [USAGE.md](USAGE.md) cover local setup and
  supported workflows.
- [CODE_ARCHITECTURE.md](CODE_ARCHITECTURE.md) maps ownership and data flow.
- [FERRUM_API_CONTRACT.md](FERRUM_API_CONTRACT.md), [REACTION_API.md](REACTION_API.md),
  [QT_CONTRACT.md](QT_CONTRACT.md), and [FILE_FORMATS.md](FILE_FORMATS.md)
  describe public boundaries.
- [active_plans/](active_plans/) contains active plans, decisions, and audits.
- [CHANGELOG.md](CHANGELOG.md) records implementation history.

## Where to add work

- Add Rust code and its focused tests to the smallest responsible crate.
- Add public operation, CLI, and PyO3 composition to `api`.
- Add desktop behavior to its current `ferrum_qt` owner.
- Add artifact-dependent coverage to [../tests/e2e/](../tests/e2e/).
- Add durable reference material to `docs/` and active planning material to
  `docs/active_plans/`.
