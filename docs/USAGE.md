# Usage

Ferrum works from this checkout's local program. Use the Rust CLI for document
and molecular-interchange work, and the PySide6 application for interactive
CDML drawing. Build first as described in [INSTALL.md](INSTALL.md). The
canonical selected program is `build/current`; `build/bin` is its stable
shorter launcher path.

## Quick start

Build, inspect a CDML document, and render an SVG:

```bash
./build.sh
build/bin/ferrum inspect drawing.cdml
build/bin/ferrum render drawing.cdml --output drawing.svg
```

```bash
build/bin/ferrum-qt
build/bin/ferrum-qt drawing.cdml
```

Ferrum Qt starts with a blank US Letter portrait page when opened without a
file. **File > New** uses the same 8.5 by 11 inch page (612 by 792 points).
Existing CDML documents use their saved paper settings or the drawing
standard's settings, with A4 portrait as the built-in fallback.

For repository Python tools or tests, first select the staged extension from
the same local program:

```bash
source source_me.sh && pytest tests/
```

## Place attached hydrogen labels

Render the [neutral ATP example](../examples/structures/atp_neutral_acid.cdml) to see
the adjacent ribose hydroxyl groups face outward as HO and OH.

```bash
build/bin/ferrum render examples/structures/atp_neutral_acid.cdml --output atp.svg
```

Set `explicit_hydrogens="1" hydrogens="on"` on an oxygen or nitrogen in CDML.
Ferrum keeps the element centered on its authored point. It prefers the
usual left or right position for H. When both bonds in a horizontal C-NH-C
chain occupy those positions, Ferrum centers H above or below N. Both
bonds still end at the nitrogen. A count travels with its H as a subscript.
Use a separate H atom with its own ID and bond for a hydrogen that moves
between atoms.

`validate` checks the document. To check whether its layout can be drawn,
run `render`. SVG, PDF, and transparent PNG export require a complete render
plan. If Ferrum omits a molecule member or cannot render a target, it refuses
the whole artifact and reports the affected member or target. The editor keeps
the diagnostic observation for repair.

## Glyph-bond measurement evidence

`measure_stack/` is a maintainer-quality, independent pixel measurement lane;
it is not a product command or the normal pytest suite. The Rust producer and
the real Qt consumer write ignored JSON reports, annotated overlays, and
contact sheets. Rust owns all geometry corrections. The current Rust and Qt
strict receipts are green, and the optional Qt baseline freezes the
accepted-zero classification.

```bash
devel/run_measure_stack_rust.sh
./build.sh
devel/run_measure_stack_qt.sh --strict
```

For the closed contract's synthetic pixel-oracle check, run:

```bash
source source_me.sh && python3 -m measure_stack.runner \
  --output-dir output_measure_stack_runner --fail-on-violation
```

The checkout includes a maintainer glyph-bond measurement guide with the layer
model, statistics, result interpretation, policy, corpus, and current strict
evidence. The selected product face is Atkinson Hyperlegible Next Regular,
owned by Rust's `molecule_label()` role.

After changing the vendored font families or their catalog, verify every font,
license, distribution form, byte length, and digest explicitly:

```bash
source source_me.sh && python3 \
  packages/ferrum-rust/devel/verify_vendored_font_catalog.py
```

## CLI discovery

```bash
build/bin/ferrum --help
build/bin/ferrum formats
build/bin/ferrum formats --json
```

`formats` reports declared input and output eligibility without reading a
source. Use `--json` for the versioned response.

## Common document tasks

Inspect or validate a CDML document. Each accepts a named path or `-`; `--json`
returns the complete operation envelope.

```bash
build/bin/ferrum inspect drawing.cdml
build/bin/ferrum validate drawing.cdml --level typed
build/bin/ferrum inspect drawing.cdml --json
```

Rewrite a structurally admitted document, or render it as SVG, PDF, or
transparent PNG. Ferrum infers a named render format from the output suffix;
use `--to` when writing to standard output or a suffix it cannot infer.

```bash
build/bin/ferrum rewrite drawing.cdml --output normalized.cdml
build/bin/ferrum render drawing.cdml --output drawing.pdf
build/bin/ferrum render drawing.cdml --to png --output drawing.png
```

Structural rewriting preserves admitted CDML structure and identity, not bytes.
See [FILE_FORMATS.md](FILE_FORMATS.md) for the authoritative file contract.

## Stereochemical drawings

Start from isomeric SMILES when the configuration matters. `convert` records
the configured centers, named alkene ligands and wedge or hash marks in CDML.
It centers the finished drawing at a mean non-hydrogen bond length of 24 points,
with the 12-point atom-label default (a 2:1 bond-to-label ratio). Explicit
terminal covalent bonds to H are 18 points at that scale. A long
molecule can turn a quarter turn to fit the portrait page. Ferrum enlarges
the page if needed to leave room for labels. For separate ions with no bonds,
the closest pair sets the drawing scale.

`coords` regenerates ordinary drawings at their existing usable bond scale.
If that scale is below 18 points, it uses the 24-point standard. Ferrum
grows the page when the regenerated geometry needs more room at that scale.
It checks the relative sides of the named ligands on every configured double
bond. A wedge and a hash can switch when the new layout reverses the order of
ligands on the page. The chemical configuration stays the same.

Ferrum tries rigid moves around single bonds to separate crossing branches.
On regeneration it also tries to unfold terminal chains with multiple cis
bends. A move can lengthen the end-to-end span without stretching the bonds.

The search spends fewer trials on larger graphs and skips these optional
moves above 999 atoms or bonds. Stereo validation still applies. A branch
attached to a bridged ring can still cross a ring bond in the projection.
At a crossing between unrelated straight bonds, Ferrum can cut a short gap in
one single-bond stroke to show a bridge rather than a junction. The gap is a
depiction treatment, not a chemical break. Both bond ends and both atoms stay
in place. Multiple bonds keep their continuous lanes.
For a specific arrangement, supply [mapped coordinates](#matched-and-slide-scale-structures).

Ferrum uses PostScript points for geometry, labels, strokes, and scene sizes.
CDML accepts bare values and `pt`, `px`, `cm`, `mm`, or `in` suffixes for
lengths. Legacy `px` means points. Ferrum writes generated or changed lengths
as bare points and preserves authored values on untouched records. Paper
dimensions use millimetres. PNG and reaction raster output use one pixel per
point. Gallery capture may set a named `PIXELS_PER_POINT` density.

```bash
printf '%s\n' 'OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O' > beta_d_glucose.smi
build/bin/ferrum convert beta_d_glucose.smi --to cdml -o beta_d_glucose.cdml
build/bin/ferrum coords beta_d_glucose.cdml -o beta_d_glucose_laid_out.cdml
build/bin/ferrum render beta_d_glucose_laid_out.cdml -o beta_d_glucose.svg
```

Inspect the CDML if a pipeline will consume the molecule again. A configured
structure contains `stereoSemantics` and `stereoDepictions` records. Ferrum
refuses a conversion when it cannot represent required chemistry facts.

## Skeletal drawings

Use `--skeletal` to suppress labels only for eligible neutral carbon atoms.
Their vertices and all connected bonds, including stereobonds, remain visible.
Only a bonded carbon with no formal charge, isotope, atom number, marks or
custom label text can become a bare vertex. A hydrogen count alone keeps
that vertex skeletal. Isolated atoms keep their labels, including CH4, NH3
and H2O for the ordinary neutral forms. Explicit hydrogen counts take
precedence. A separate hydrogen atom keeps its own label, bond and ID.

In skeletal mode, a neutral terminal oxygen or nitrogen with one single bond
can show OH or NH2 without caller-side hydrogen counting. This includes
adenine's terminal amino group in ATP. The renderer honors an explicit
hydrogen count on nitrogen and suppresses inference for charged or isotopic
atoms, explicit zero counts, and disabled hydrogen labels. The underlying
CDML stays unchanged.

```bash
build/bin/ferrum render examples/structures/atp_neutral_acid.cdml \
  --skeletal --to svg -o atp_skeletal.svg
```

## Static highlights

Use repeated `--highlight-atom` and `--highlight-bond` flags to add color
underlays to an ordinary static drawing. Each target is a literal CDML ID,
followed by `=` and a six-digit RGB value. Highlights leave the CDML unchanged
and render below molecular ink, including stereobonds and labels.

```bash
build/bin/ferrum render examples/structures/atp_neutral_acid.cdml \
  --skeletal \
  --highlight-atom p_alpha=F9B233 \
  --highlight-atom p_beta=7DCAB5 \
  --highlight-atom p_gamma=EB7DA6 \
  --highlight-bond b_palpha_obeta=4E79A7 \
  --to svg -o atp_highlighted.svg
```

An unknown target, a target of the wrong kind, or an invalid color returns a
render refusal. The same flags work for SVG, PDF, and transparent PNG output.

## Matched and slide-scale structures

The [examples/structures/phosphoinositide/README.md](../examples/structures/phosphoinositide/README.md)
generator creates matched PIP2, DAG, and IP3 CDML views. Its
[mapped coordinate API](../examples/structures/phosphoinositide/README.md#mapped-coordinate-api)
shows how to place an existing molecule from Rust or Python while keeping
the chemical graph and the drawing synchronized.

```bash
source source_me.sh && python3 examples/structures/phosphoinositide/generate_matched_views.py \
  --output-dir /private/tmp/ferrum-phosphoinositide
```

For a 680-pixel POPC panel, use a CDML `standard` with `line_width="2"`,
`bond_width="8"`, and `wedge_width="12"`. The
[tests/e2e/e2e_lipid_strokes.py](../tests/e2e/e2e_lipid_strokes.py) contract
checks the resulting two-pixel bond ink, cis double-bond separation, and
glycerol stereobond against the final positions of its neighbors.

The [packages/ferrum-rust/crates/api/examples/coordination_chlorophyll.rs](../packages/ferrum-rust/crates/api/examples/coordination_chlorophyll.rs)
example renders chlorophyll a and b with temporary, clipped dashed Mg--N links.

```bash
(
  cd packages/ferrum-rust
  cargo run --release --locked -p ferrum-api --example coordination_chlorophyll -- \
    ../../build/runtime/python/.dylibs/libferrum_chem.dylib /private/tmp/ferrum-chlorophyll
)
```

## Carbohydrate projections

The [Haworth gallery](galleries/HAWORTH_GALLERY.md) compares 336 projections on 84 plates.
Use the short code under a plate, its ring form and the anomer to recreate a
drawing. For example, the lower right panel of [xylofuranose](galleries/HAWORTH_GALLERY.md#xylofuranose)
is beta-L-xylofuranose.

```bash
build/bin/ferrum haworth --sugar-code ALRLM --ring furanose --anomer beta -o xylose.svg
build/bin/ferrum haworth --sugar-code ALRLM --ring furanose --anomer beta --cdml -o xylose.cdml
build/bin/ferrum convert xylose.cdml --to smiles -o -
build/bin/ferrum convert xylose.cdml --to molblock_v2000 -o xylose.mol
```

Each code character describes one backbone carbon. Start with `A` for an aldose
or `MK` for a 2-ketose. Interior `R` and `L` give the hydroxyl side in the Fischer
projection. Lowercase `d` means deoxy, as in `AdRDM` for 2-deoxy-D-ribose.
The final `DM` or `LM` gives the series and terminal CH2OH. The ring closes
at C4 or C5 for an aldose and C5 or C6 for a 2-ketose, in furanose and
pyranose order. The closing carbon needs a hydroxyl. Extra carbons after
closure form a configured side chain ending in CH2OH. The CLI accepts up
to seven carbons and supports deoxy positions inside the ring. SVG output
passes through the same Rust graph and CDML projection as `--cdml`.

When a two-carbon arm points into a pyranose, the projection places OH and
CH2OH at different heights and keeps opposite corners aligned. Interior
labels use 75% of the normal size. The label solver can flip OH to HO while
keeping the oxygen and its bond fixed.

To compare both ring sizes of D-glycero-D-gluco-heptose, run

```bash
build/bin/ferrum haworth --sugar-code ARLRRDM --ring pyranose --anomer alpha -o heptopyranose.svg
build/bin/ferrum haworth --sugar-code ARLRRDM --ring furanose --anomer alpha -o heptofuranose.svg
```

Ferrum accepts isomeric SMILES for carbohydrate projections. Each command
writes SVG and uses the source graph as the authority for atom identity,
connectivity, and stereochemistry. A positional `-` reads the SMILES from
standard input.

`data/sugar_codes.yaml` identifies `ARLRDM` as D-glucose. The code alone
does not select a ring size or anomer. Use the configured SMILES below for
the two pyranoses. The catalog also offers both D-glucofuranose anomers.

```bash
build/bin/ferrum haworth 'OC[C@H]1O[C@H](O)[C@H](O)[C@@H](O)[C@@H]1O' \
  -o alpha_d_glucose_haworth.svg
build/bin/ferrum haworth --cdml 'OC[C@H]1O[C@H](O)[C@H](O)[C@@H](O)[C@@H]1O' \
  -o alpha_d_glucose_haworth.cdml
build/bin/ferrum haworth 'OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O' \
  -o beta_d_glucose_haworth.svg
build/bin/ferrum fischer 'O=C[C@H](O)[C@@H](O)[C@H](O)[C@H](O)CO' \
  -o d_glucose_fischer.svg
build/bin/ferrum chair 'OC[C@H]1O[C@@H](O)[C@H](O)[C@@H](O)[C@@H]1O' \
  -o beta_d_glucose_chair.svg
build/bin/ferrum haworth - -o glycogen.svg < examples/structures/glycogen_branch.smi
```

The [glycogen example](../examples/structures/glycogen_branch.smi) joins two
alpha(1-4) glucose trimers. The upper trimer donates its C1 to C6 of the
middle residue below. The free reducing end is alpha.

Use `haworth --cdml` to inspect or edit the graph projection. Ferrum writes
the configured centers to [stereoSemantics](CDML_FORMAT_SPEC.md#haworth-sugar-drawings)
so SMILES and molfile exports distinguish the two anomers. Catalog glucose uses
the same writer. Recreate older drawings that lack these records from the
sugar code, ring and anomer or the original isomeric SMILES.

The molecule's `projection` attribute records `haworth`, `fischer` or `chair`.
Generic layout can flip the ring while leaving its original front edge marked.
For this reason, `coords` and Clean Geometry decline named projections.
Use the [mapped coordinate API](../examples/structures/phosphoinositide/README.md#mapped-coordinate-api)
to supply your own positions. To make a separate ordinary drawing from the
configured xylose example, run

```bash
build/bin/ferrum convert xylose.cdml --to smiles -o - | \
  build/bin/ferrum convert - --from smiles --to cdml -o xylose_ordinary.cdml
```

The bond records identify the heavy front edge, directed shoulders and back edges. Terminal CH2OH
groups retain both atoms and the C-O bond. The SVG uses a fitted viewport and
draws that group as one abbreviation. Ferrum needs the reducing end configured
when the projection would otherwise have to choose an anomer.

`fischer` accepts unbranched open-chain aldoses and 2-ketoses, including
D-fructose and the achiral three-carbon case dihydroxyacetone.
`chair` accepts one unambiguous pyranose ring. `haworth` accepts configured
five- or six-membered carbohydrate rings and linked glycosides. Each command
refuses unsupported topology or stereochemical facts instead of changing a
structure into a different projection.

Rust callers can use `sugar_code_graph_v1("ALRLM", RingForm::Furanose, AnomerV1::Beta)`
from `ferrum_api::sugar_projection` to build a graph without a chemistry engine.
Atom 0 is the ring oxygen. Carbon indices match the Fischer numbering, so
the anomeric carbon is 1 in an aldose and 2 in a ketose. The remaining
oxygens follow in carbon order.
For SMILES, use `ferrum_api::sugar_projection::render_sugar_projection_svg_v1`
with `SugarProjectionStyleV1::{Haworth, Fischer, Chair}` and their existing
`ChemEngine`. For a decoded `MolGraph`, pass the graph and style to
`sugar_projection_graph_cdml_v1` or `render_sugar_projection_graph_svg_v1` in
the same module. The CDML function returns text or `SugarProjectionCdmlErrorV1`.
SVG functions return text or `SugarProjectionErrorV1`.

### Refresh the Haworth gallery

After the local build, install the [development dependencies](../pip_requirements-dev.txt)
and the WebP encoder (`brew install webp`). From the repository root, run

```bash
source source_me.sh && python3 devel/capture_haworth_gallery.py
```

[haworth_series.py](../devel/haworth_series.py) enumerates the allowed ring closures
from [sugar_codes.yaml](../data/sugar_codes.yaml). The capture command verifies the
projected substituent faces against the sugar codes and checks the CLI's SVG ink.
It keeps the intermediate SVG and CDML files in a temporary directory, publishes
the comparison plates under `docs/screenshots/haworth/` and writes a local report at
`output/haworth/gallery_measurements.json`.
Add `--check-cdml` to verify just the structural projections without publishing
plates. Use `--ferrum PATH` to exercise a specific build. All inputs come from
this checkout.

## Refresh the biochemistry galleries

The [beta sheets](galleries/BETA_SHEET_GALLERY.md) and [fatty acids](galleries/FATTY_ACID_GALLERY.md)
use the local CLI, [development dependencies](../pip_requirements-dev.txt)
and `cwebp` from `brew install webp`. After `./build.sh`, run

```bash
source source_me.sh && python3 devel/capture_biochemistry_galleries.py
```

Add `--check` to render into temporary storage, check the drawings, decode
the published plates and verify the index and image links without replacing files.
The [capture script](../devel/capture_biochemistry_galleries.py) starts from
[local PubChem records](../data/pubchem_molecules_data.yml) and needs no
network connection. It arranges the molecules in memory, checks their standard
InChIs, then measures the CLI's [rendered ink](GLYPH_BOND_MEASUREMENT.md#skeletal-gallery-checks).
Only the WebP plates and the fatty acid index are published.

To rebuild the [steroid comparisons](galleries/STEROID_GALLERY.md) or
[glycolysis animations](galleries/GLYCOLYSIS_GALLERY.md), run the corresponding command.

```bash
source source_me.sh && python3 devel/capture_steroid_gallery.py
source source_me.sh && python3 devel/capture_glycolysis_gallery.py
```

The steroid command also accepts `--check`. It uses Python RDKit to find the
same ring junctions in each drawing and places ring D at the upper right.
Wedges point to substituents and explicit junction hydrogens. The command
checks the standard InChI against the source after alignment and again
after reading the wedges from a 2D molfile.

The glycolysis command uses RDKit to check hydrogen counts and compare the
stereochemistry and connectivity of each intermediate across adjacent steps.
Step 2 includes continuous ring opening, open-chain isomerization and ring
closure, using the full reaction script.
It uses Cargo, WebP tools and ImageMagick to compare decoded animations with
the public Rust API's SVG samples and writes `output/glycolysis_playback.json`.
OpenCV finds the area used across all frames of each loop, including brief
bond accents and the molecule names authored in each reaction's
[`molecule_names` arrays](REACTION_API.md#molecule-names). Ferrum's native
renderer draws the names and replaces them at the authored chemistry commits.
It adds 12 pixels of padding on each side and uses
`img2webp` to encode the cropped loop losslessly. It checks every frame and
its duration before updating the ten WebPs under `docs/screenshots/glycolysis/`.
The source reaction scripts keep their full canvases.

For the [split and join demonstration](REACTION_COOKBOOK.md#inspect-a-split-and-join),
run the following command with OpenCV's `imreadanimation` function and Homebrew's WebP tools.

```bash
source source_me.sh && python3 devel/capture_reaction_accents.py
```

The script pairs two CLI animations on their original timelines and uses
`img2webp` to encode the result. To refresh the remaining documentation images,
follow the [Haworth commands](#refresh-the-haworth-gallery) and the
[Qt capture command](GUI_TOUR.md#capture-command). The README previews use
the same full-resolution files as the galleries and tour.

## Reaction animations

Pass a `ferrum-reaction-v2` JSON script to the reaction commands. The script references
separate CDML drawings and may use inline SMILES. A target drawing gives Ferrum the next
chemical structure and pose. Ferrum derives its changes and choreographs the movement. Run
from the checkout root after building the local CLI.

```bash
build/bin/ferrum reaction schema
build/bin/ferrum reaction validate examples/reactions/highlight_oxygen.json
build/bin/ferrum reaction inspect examples/reactions/highlight_oxygen.json --json
build/bin/ferrum reaction inspect examples/reactions/highlight_oxygen.json --at-ms 1500 --json
build/bin/ferrum reaction render examples/reactions/highlight_oxygen.json --at-ms 1500 \
  -o halo.svg
build/bin/ferrum reaction animate examples/reactions/highlight_oxygen.json -o ethanol.webp
```

- Pass a regular file directly. Use `-` to read piped UTF-8 JSON from standard input and
  give `--base-dir` when the JSON references CDML. Named animation and CDML sources refuse
  symlinks, traversal, and other nonregular paths.
- Use `--at-ms` with `inspect` or `render` to select a single frame. A named `.svg` or `.png`
  selects the still format, and `.webp` selects the animated format for `animate`.
- With output omitted or `-o -`, use `--to svg`, `--to png`, or `--to webp` to select
  bytes on standard output. Use the same flag for a named output with no recognized
  extension. A recognized extension must agree with the explicit format.
- Choose a new file for named output. The CLI publishes the complete artifact on success.
- `validate` checks each resolved structure, correspondence, chemistry, movement, and render
  geometry at every animation sample. The animation audit measures strict native glyph
  attachment for every visible bond terminal. A positive split fragment keeps both terminals, with
  2.5 stroke widths of length on each side and a center gap of at least one stroke width. Ferrum
  refuses a bond too short to satisfy those measurements.
  Use `--json` for `{"valid":true}`, or run
  `inspect --json` for the typed timeline and state report. Failures produce a diagnostic on
  standard error and a nonzero status. Use the operation protocol for versioned success and
  refusal envelopes.
- With `animation.style` omitted, Ferrum selects `energetic` for chemistry changes and `smooth`
  for position-only steps. `instant` is a deliberate end-of-step cut and rejects paths, motions,
  and an earlier commit time.

Try [AMP and NAD labels](REACTION_COOKBOOK.md#label-a-cofactor),
[a Haworth ring with moving colors](REACTION_COOKBOOK.md#split-a-haworth-ring)
or [a bond break and join](REACTION_COOKBOOK.md#inspect-a-split-and-join).
See [glycolysis](REACTION_COOKBOOK.md#follow-glycolysis-steps-4-and-5) for a
mapped transfer and [estradiol](REACTION_COOKBOOK.md#rotate-a-steroid) for
a configured SMILES pose. See [REACTION_API.md](REACTION_API.md) for
authoring, limits, and the Rust API.

## Molecular interchange

Convert one declared molecular-interchange source through the local program.
Use `--from` for standard input or to override suffix-based detection.

```bash
build/bin/ferrum convert aspirin.smi --to sdf_v2000 --output aspirin.sdf
printf 'CCO\n' | build/bin/ferrum convert - --from smiles --to molblock_v2000 \
  --output ethanol.mol
build/bin/ferrum inspect-graph records.sdf --from sdf --json
```

Create a new CDML document from one declared interchange input with `open`:

```bash
build/bin/ferrum open molecule.cdxml --format cdxml --output molecule.cdml
```

`convert`, `open`, and `inspect-graph` accept only formats declared by
`formats`. CDML is Ferrum's sole editable document and session format. Read
[FILE_FORMATS.md](FILE_FORMATS.md) for accepted profiles, resource boundaries,
and refused formats.

## Desktop drawing

Use File > Open to load an eligible local document and author through the
visible tool and menu commands. Native CDML and decoded CD-SVG can replace a
pristine tab or open a new tab; CML, CDXML, and SDF always create a clean new
CDML tab. Save and Save As publish CDML; export commands produce SVG, PDF, or
transparent PNG. Native editing supports Undo/Redo and typed refusals without
changing the active document.

The bounded CDXML simple-molecule workflow preserves ordinary, wavy, bold, and
dashed single-bond presentation in the new editable document. Use the regular
File > Open dialog for a `.cdxml` file, then Save or Save As to choose its first
CDML destination. [FILE_FORMATS.md](FILE_FORMATS.md) owns the precise admission
grammar, conversion losses, limits, and refused CDXML features.

For an interactive tour, see [GUI_TOUR.md](GUI_TOUR.md). For exact external
operation envelopes and machine-facing result categories, see
[FERRUM_API_CONTRACT.md](FERRUM_API_CONTRACT.md).

## Machine protocol

For a verified workflow with structured results, see the
[CLI and API guide for AI agents](AGENT_GUIDE.md).

The protocol runner reads one UTF-8 JSON request or standard input and writes one response envelope:

```bash
build/bin/ferrum protocol schema
build/bin/ferrum protocol run request.json
build/bin/ferrum protocol run request.json --output response.json
```

Request payloads carry document or molecular-interchange text, not input file
paths. The generated schema and closed request and response contracts are in
[FERRUM_API_CONTRACT.md](FERRUM_API_CONTRACT.md).

## Inputs and outputs

- CDML is the native editable document input for `inspect`, `validate`,
  `rewrite`, `render`, and `coords`.
- Declared molecular-interchange inputs are discovered with `formats` and used
  by `convert`, `open`, or `inspect-graph` according to their eligibility.
- `render` writes complete SVG, PDF, or transparent PNG artifacts.
- `reaction` accepts reaction JSON and writes SVG or PNG stills or looping WebP animations.
- `open` writes a new CDML file; the desktop application's normal save path is
  also CDML.
- `protocol run` accepts JSON and writes one JSON response envelope.

## Known gaps

- Native desktop visual and accessibility acceptance remains outside the current
  automated verification scope.
