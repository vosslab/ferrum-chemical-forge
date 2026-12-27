# Frequently asked questions

## What is Ferrum?

Ferrum is a pre-production chemical-document platform. The Rust engine owns
chemistry, document state, file formats, and rendering. Ferrum Qt is the
PySide6 desktop client. It presents Rust-issued render data and sends bounded
user actions to the engine. See [QT_CONTRACT.md](QT_CONTRACT.md) for the
current ownership boundary.

## How does Ferrum use historical migration evidence?

Ferrum is being built as the replacement direction, but complete migration
parity is not yet claimed. Historical OASA and BKChem material is read-only
migration evidence: Ferrum reimplements needed behavior as Rust-owned
contracts instead of retaining a Python chemistry or document model. That
material is not a runtime dependency, compatibility target, or fallback. The
remaining scope and acceptance ledger is
[FULL_PARITY_RUST_FIRST.md](active_plans/active/FULL_PARITY_RUST_FIRST.md).

## How do the command line and desktop relate?

`ferrum` is the Rust command-line tool and `ferrum-qt` is the PySide6 desktop
application. Both use the same Rust-owned chemistry and document contracts.
Build the checkout with `./build.sh`, then use the launchers in `build/bin/`.
[USAGE.md](USAGE.md) lists supported commands and desktop workflows.

## Which file formats can I use?

Use `build/bin/ferrum formats` for the current list and [FILE_FORMATS.md](FILE_FORMATS.md)
for the limits of each format. CDML is Ferrum's editable format. The
desktop additionally has bounded File/Open profiles for CD-SVG, CML/CML2,
SDF, and input-only CDXML simple molecules. The conversion registry is a
separate, declared capability; Ferrum is not a general chemical file converter.

An accepted interchange import becomes a new clean CDML document only after
the complete Rust render observation has no suppression, plan issues, or member
issues. A refusal therefore publishes neither a new desktop tab nor a CLI
output artifact. CDX, compressed input, arbitrary SVG, and CDXML outside the
declared simple-molecule profile are refused. [USAGE.md](USAGE.md) lists the
current commands and format workflows.

## Why can a drawing be wrong if Ferrum uses RDKit?

RDKit supplies Ferrum with chemistry results and 2D coordinates through a
private adapter. Ferrum prepares the stereo graph, fits the coordinates to
the page, places labels, clips bonds and draws the final image. Each step
can affect the result. For example, a correct C-N-C graph once lost both
bonds when the attached H blocked their paths. Ferrum now places H above
or below N in that case. The [measurement guide](GLYPH_BOND_MEASUREMENT.md)
explains how to check both the exported graph and the visible bond ends.

## Why does the repository include Atkinson Hyperlegible Mono?

Atkinson Hyperlegible Mono Regular keeps columns aligned in the Molecule Report
and Atom Oxidation State detail views. Rust verifies the bundled Mono face
before Qt registers it. Chemical labels use the verified proportional Atkinson
Hyperlegible Next Regular face and Rust-issued glyph positions. Both font
families ship with their license and source records. See
[PROVENANCE.md](PROVENANCE.md) for the selected resources and font catalog.

## How are Wavy, Bold, and Dashed CDXML bonds imported?

The bounded CDXML importer accepts `Display="Wavy"`, `Display="Bold"`, and
`Display="Dash"` only on an ordinary single bond: `Order` must be omitted or
`"1"`, and the bond cannot also carry stereochemical direction. Ferrum stores
the result as its own fixed-single presentation: `s1` (Wavy), `b1` (Bold), or
`d1` (Dashed). It does not retain raw CDXML display data or source layout.

The Rust renderer generates the corresponding geometry for every target,
including SVG, PDF, PNG, and the Qt projection. A non-single or otherwise
unsupported displayed bond receives a typed refusal before publication. The
exact grammar, render geometry, losses, and atomicity rules are in
[the CDXML import decision](active_plans/decisions/m2_cdxml_simple_molecule_import_v1.md).

## What can I edit in Ferrum Qt?

Ferrum Qt currently exposes a growing bounded set of Rust-owned workflows,
including atom and bond authoring, supported bond presentations, selection,
rings, reactions, templates, Undo/Redo, CDML publication, and SVG/PDF/PNG
artifact export. The current visible routes are documented in
[GUI_TOUR.md](GUI_TOUR.md). Unsupported requests receive typed refusals and
recovery guidance; the desktop does not delegate them to legacy code.

For step-by-step workflows, use [USAGE.md](USAGE.md). The parity ledger is the
source of truth for work that remains.

## Is Ferrum ready for production work?

No. Ferrum is a local-checkout, pre-alpha build, not a released desktop
distribution. Local automated Rust, PyO3, Qt, and end-to-end evidence covers
bounded behavior, but full migration parity, human desktop/accessibility
acceptance, remote CI, and release-artifact validation remain open. The
supported local route is macOS arm64 with Rust 1.101.0 or newer and Python 3.12;
[INSTALL.md](INSTALL.md) defines the exact build and runtime environment.
