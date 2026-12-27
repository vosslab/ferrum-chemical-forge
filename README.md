# Ferrum Chemical Forge

A pre-alpha chemistry-drawing application for chemists and developers that combines a
Rust-owned document and chemistry core with a PySide6 editor, CLI, and reaction animation.

> Status: Ferrum currently runs only from a macOS arm64 checkout. Its bounded Rust,
> PyO3, and Qt workflows have local automated evidence, but it is not release-ready,
> does not claim complete historical-feature parity, and still needs native-window
> visual and accessibility acceptance before broader adoption.

## One document, several routes

Ferrum makes the chemical document, rather than either interface, the source of truth.
Rust owns CDML records, validation, document history, chemistry boundaries, and render
plans. Its public Rust API, `ferrum` CLI, and `ferrum-qt` desktop editor consume those
same issued facts, so a drawing can move between scripted inspection and interactive
authoring without a second chemistry implementation.

The editor and command line are two ways to work with one Rust-governed chemical
document. The current implementation lets you:

- Inspect, validate, rewrite, render, convert, and run versioned document operations
  through the local CLI.
- Author supported CDML drawings in the PySide6 editor, with save, Undo/Redo, and
  Rust-produced SVG, PDF, and transparent PNG artifacts.
- Generate graph-derived Haworth, Fischer, and chair carbohydrate projections as editable
  CDML or rendered artifacts.
- Validate, inspect, render, and animate reaction scenes from a versioned JSON contract.
- Preserve admitted CDML structure and persistent identity during structural rewrite;
  rewrites deliberately do not promise byte-for-byte preservation.
- Receive typed refusals for unsupported files and document features instead of silent
  changes to the active document.

## Current renderer evidence

Ferrum's molecule labels use the Rust-selected, byte-verified Atkinson Hyperlegible
Next Regular resource. All 14 fixed native and installed-Qt glyph-bond cases, plus a
one-time 80-scene style/rotation matrix, pass the automated pixel policy; this is
evidence for that bounded renderer contract, not a substitute for the remaining
native-window human review. See
[docs/GLYPH_BOND_MEASUREMENT.md](docs/GLYPH_BOND_MEASUREMENT.md) for the measurement
boundary and [docs/ROADMAP.md](docs/ROADMAP.md) for the remaining release work.

## Compare Haworth projections

The [Haworth gallery](docs/HAWORTH_GALLERY.md) shows 336 drawings on 84 plates,
including all 192 aldoheptose and 2-ketoheptose projections.
Compare alpha and beta glucopyranose below, or follow ribose from a five-membered ring
to a six-membered ring. Each plate gives the short sugar codes for both series.

<!-- screenshots:begin (managed by screenshot-docs) -->

[![Alpha and beta glucopyranose in the D and L series](docs/screenshots/haworth_glucopyranose.webp)](docs/HAWORTH_GALLERY.md#glucopyranose)

## Follow a hydrogen bond

In the [beta-sheet gallery](docs/BETA_SHEET_GALLERY.md), follow the dashed
lines from each amide hydrogen to a carbonyl oxygen. The middle strand below
runs alongside A and opposite C. The [close-up](docs/BETA_SHEET_GALLERY.md#follow-one-residue)
shows how that switch changes the partners of a single residue.

[![Mixed beta sheet with three parallel and three antiparallel hydrogen bonds](docs/screenshots/beta_sheet_mixed.webp)](docs/BETA_SHEET_GALLERY.md)

## Compare common fatty acids

The [fatty-acid gallery](docs/FATTY_ACID_GALLERY.md) shows 23 acids at a
common scale. Compare stearic, oleic and elaidic acids below, then follow
the last double bond in each [omega-3 chain](docs/FATTY_ACID_GALLERY.md#omega-3-fatty-acids).

[![Three 18-carbon acids with a single, cis double or trans double bond at carbon 9](docs/screenshots/fatty_acids_cis_trans.webp)](docs/FATTY_ACID_GALLERY.md)

## Compare steroid structures

Find the OH group that distinguishes cortisol from cortisone. The
[steroid gallery](docs/STEROID_GALLERY.md) puts cholesterol, adrenal and sex
hormones, and anabolic steroids side by side at the same bond scale.

[![Cholesterol, progesterone and related steroids, including cortisol and cortisone](docs/screenshots/steroids_origins.webp)](docs/STEROID_GALLERY.md)

## Follow glucose to pyruvate

The [glycolysis gallery](docs/GLYCOLYSIS_GALLERY.md) shows all ten reactions
as individual loops. Below, aldolase breaks the red bond between carbons 3 and 4.
Follow the gold half through [step 5](docs/GLYCOLYSIS_GALLERY.md#5-triose-phosphate-isomerase)
to see how both halves yield the same three-carbon sugar phosphate.

[![Aldolase splits fructose 1,6-bisphosphate into gold and teal three-carbon products](docs/screenshots/glycolysis_04_aldolase.webp)](docs/GLYCOLYSIS_GALLERY.md)

## The desktop workspace

The editor opens CDML drawings and displays the same Rust-rendered structures.
See [docs/GUI_TOUR.md](docs/GUI_TOUR.md) for all 14 scenes and the capture workflow.

![Editable stereochemical sucrose drawing in the Ferrum workspace](docs/screenshots/workspace.webp)
![Native ANKLE pentapeptide import with one 40-atom molecular graph](docs/screenshots/pentapeptide_import.webp)
![Distearoylphosphatidylcholine with eight oxygen SMARTS matches](docs/screenshots/smarts_result.webp)
![Adenine-thymine base pair with two noncovalent Watson-Crick hydrogen-bond guides](docs/screenshots/presentation_vector.webp)
![Template Catalog showing the selected alpha-D-glucofuranose before placement](docs/screenshots/template_catalog.webp)
<!-- screenshots:end -->

## Quick start

The current local route requires macOS arm64, Rust 1.101.0 or newer, Python 3.12, and
the dependencies described in [docs/INSTALL.md](docs/INSTALL.md). From a checkout,
build the CLI, private native runtime, and Qt launcher:

```bash
./build.sh
build/bin/ferrum --version
build/bin/ferrum formats
```

The build stays below `build/`: it neither installs Ferrum globally nor discovers a
per-user engine. `ferrum formats` is the first useful result; it prints the declared
input/output catalog and whether each route requires the local chemistry runtime.

To launch the desktop workspace after the same build, use an active macOS desktop
session:

```bash
build/bin/ferrum-qt
```

## A small CLI transformation

Ferrum's conversion route accepts only its declared format catalog. This verified
example turns a SMILES record into a V2000 molfile on standard output:

```bash
printf 'CCO\n' | build/bin/ferrum convert - --from smiles --to molblock_v2000
```

The result is a three-atom, two-bond V2000 record. Add `--output ethanol.mol` to
publish it as a new file. Use [docs/USAGE.md](docs/USAGE.md) before applying
interchange routes in a workflow: CML/CML2, CDXML, CD-SVG, and document artifacts have
deliberately bounded admission and publication rules.

## Chemistry and reactions

Ferrum creates Haworth, Fischer, and chair projections from configured carbohydrate
SMILES and writes SVG. The Haworth CLI also accepts sugar codes and can write editable
CDML. Ferrum prepares reaction scenes from CDML or trusted SMILES, derives chemical
changes, and produces SVG, PNG, or looping WebP output. Start with
[docs/USAGE.md](docs/USAGE.md) for projection commands and
[docs/REACTION_COOKBOOK.md](docs/REACTION_COOKBOOK.md) for a runnable reaction sequence.
Follow [glycolysis steps 4 and 5](docs/REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5)
to see how two three-carbon fragments become matching products.

## What is supported today

CDML is Ferrum's sole editable document, session, history, and Qt-local format. Desktop
**File > Open** supports native CDML, decoded CD-SVG, bounded CML/CML2 and CDXML
simple-molecule inputs, plus trusted-runtime SDF (`.sdf` and `.sd`) records. Interchange
opens create a clean CDML document, and the first Save or Save As publishes CDML.

Ferrum can render a complete supported document as SVG, PDF, or transparent PNG. It is
not a general-purpose chemistry converter, general SVG editor, or finished replacement
for its historical predecessors. Consult [docs/FILE_FORMATS.md](docs/FILE_FORMATS.md)
before relying on a file route; it owns accepted profiles, resource limits, conversion
losses, and refusals.

## Documentation routes

Start with the route that matches your task:

- [docs/INSTALL.md](docs/INSTALL.md) - macOS dependencies, local build, staged runtime,
  and verification.
- [docs/USAGE.md](docs/USAGE.md) - CLI discovery, document workflows, and protocol examples.
- [docs/FILE_FORMATS.md](docs/FILE_FORMATS.md) - admitted files, conversion boundaries,
  and artifact publication rules.
- [docs/GUI_TOUR.md](docs/GUI_TOUR.md) - desktop workflow and reproducible screenshot
  capture.
- [docs/REACTION_API.md](docs/REACTION_API.md) - Rust reaction API, versioned JSON, and
  output contracts.
- [docs/REACTION_COOKBOOK.md](docs/REACTION_COOKBOOK.md) - progressive CLI reaction
  examples.
- [docs/FERRUM_API_CONTRACT.md](docs/FERRUM_API_CONTRACT.md) - versioned operation
  envelopes, results, and typed failures.
- [docs/CODE_ARCHITECTURE.md](docs/CODE_ARCHITECTURE.md) - Rust, PyO3, and Qt ownership
  boundaries and render data flow.
- [docs/FILE_STRUCTURE.md](docs/FILE_STRUCTURE.md) - repository layout, crate roles, and
  code locations.
- [docs/SECURITY_DECISIONS.md](docs/SECURITY_DECISIONS.md) - restrictive parser and
  security-boundary decisions.
- [docs/ROADMAP.md](docs/ROADMAP.md) - pre-alpha milestones, evidence, and remaining
  parity and release work.

## Provenance and licenses

Ferrum's PySide6 application is AGPL-3.0-only under
[LICENSE.AGPL-3.0](LICENSE.AGPL-3.0); the Ferrum-Chem Rust workspace is LGPL-3.0-only
under [LICENSE.LGPL-3.0](LICENSE.LGPL-3.0). [docs/PROVENANCE.md](docs/PROVENANCE.md)
records the code boundary, lineage, notices, and limits of the current pre-production
claim.
